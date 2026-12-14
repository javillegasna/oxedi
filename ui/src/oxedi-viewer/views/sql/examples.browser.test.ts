import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from '../../../engine/host.ts';
import type { FileState, MaskKind } from '../../../engine/index.ts';
import { EXAMPLES } from './examples.ts';
import fixture from '../../../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?url';
import united from '../../../../../crates/oxedi_core/tests/samples/edi835_test_united.rmt?url';

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

const CASES = EXAMPLES.flatMap(({ label, statement }) => (['shown', 'masked'] as const).map((mask): [string, MaskKind, string] => [label, mask, statement]));

test.each(CASES)('the example "%s" runs over a file read %s and gives rows', async (_, mask, statement) => {
  const session = new FileSession(engine, new SqlFileTables(engine, engine), failed, mask);
  const states: FileState[] = [];
  session.subscribe((state) => states.push(state));
  await session.open('balanced_5010_sample.txt', await (await fetch(fixture)).blob());
  const last = states.at(-1);
  const file = last?.kind === 'loaded' ? last.file : expect.unreachable(JSON.stringify(last));
  const answer = await file.repository.freeQuery(statement).answer;
  await session.close();
  expect(answer).toMatchObject({ kind: 'rows', extent: { kind: 'whole' } });
  expect(answer.kind === 'rows' ? answer.columns.every(({ cells }) => cells.kind === 'read') : false).toBe(true);
});

const megabytes = async (): Promise<number> => Number((await engine.run('SELECT sum(memory_usage_bytes) FROM duckdb_memory()', [])).rows[0]?.[0]) / 1e6;

test.each([false, true])('on the united sample (masked %s), opening the SQL names and running the examples keeps the engine memory', async (masked) => {
  const session = new FileSession(engine, new SqlFileTables(engine, engine), failed, masked ? 'masked' : 'shown');
  const states: FileState[] = [];
  session.subscribe((state) => states.push(state));
  await session.open('edi835_test_united.rmt', await (await fetch(united)).blob());
  const last = states.at(-1);
  const file = last?.kind === 'loaded' ? last.file : expect.unreachable(JSON.stringify(last));
  const before = await megabytes();
  const opened = performance.now();
  await file.repository.schema();
  const first = Math.round(performance.now() - opened);
  const times: Record<string, number[]> = {};
  for (const { label, statement } of [...EXAMPLES, { label: 'capped elements', statement: 'SELECT * FROM elements' }]) {
    times[label] = [];
    for (let round = 0; round < 3; round += 1) {
      const started = performance.now();
      expect((await file.repository.freeQuery(statement).answer).kind).toBe('rows');
      times[label]?.push(Math.round(performance.now() - started));
    }
  }
  const after = await megabytes();
  console.info(`masked ${masked}: first open ${first} ms, memory ${before.toFixed(2)} MB before and ${after.toFixed(2)} MB after, times ${JSON.stringify(times)}`);
  expect(after - before).toBeLessThan(1);
  await session.close();
});
