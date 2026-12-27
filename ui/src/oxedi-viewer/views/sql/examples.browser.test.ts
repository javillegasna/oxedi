import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from '../../../engine/host.ts';
import type { FileState, LoadedFile, MaskKind } from '../../../engine/index.ts';
import { examplesOf } from './examples.ts';
import { sqlName } from './schema-list.ts';
import claims from '../../../../../crates/oxedi_core/tests/fixtures/837p/patient_claims.837?url';
import faults from '../../../../../crates/oxedi_core/tests/fixtures/837p/hierarchy_faults.837?url';
import findings from '../../../../../crates/oxedi_core/tests/fixtures/masked_findings_5010_sample.txt?url';
import united from '../../../../../crates/oxedi_core/tests/samples/edi835_test_united.rmt?url';

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

async function opened(url: string, mask: MaskKind): Promise<{ readonly session: FileSession; readonly file: LoadedFile }> {
  const session = new FileSession(engine, new SqlFileTables(engine, engine), failed, mask);
  const states: FileState[] = [];
  session.subscribe((state) => states.push(state));
  await session.open('a file', await (await fetch(url)).blob());
  const last = states.at(-1);
  return { session, file: last?.kind === 'loaded' ? last.file : expect.unreachable(JSON.stringify(last)) };
}

// A fixture of each set, with claims and diagnostics.
const FIXTURES = [['835', findings], ['837', faults]] as const;
const MASKS = ['shown', 'masked'] as const;
const CASES = FIXTURES.flatMap(([set, url]) => examplesOf(set).flatMap(({ label, statement }) => MASKS.map((mask) => ({ set, url, label, statement, mask }))));

test.each(CASES)('the example "$label" of an $set runs over a file read $mask and gives rows', async ({ set, url, statement, mask }) => {
  const { session, file } = await opened(url, mask);
  const answer = await file.repository.freeQuery(statement).answer;
  await session.close();
  expect(file.facts.summary.transactionSet).toBe(set);
  expect(answer).toMatchObject({ kind: 'rows', extent: { kind: 'whole' } });
  expect(answer.kind === 'rows' ? [answer.rowCount > 0, answer.columns.every(({ cells }) => cells.kind === 'read')] : []).toEqual([true, true]);
});

test('each service line of the 837P joins the claim that holds it, with its code and charge', async () => {
  const { session, file } = await opened(claims, 'shown');
  const answer = await file.repository.freeQuery(examplesOf('837')[1]?.statement ?? '').answer;
  await session.close();
  const read = answer.kind === 'rows' ? answer.columns.map(({ cells }) => (cells.kind === 'read' ? cells.value : [])) : [];
  expect(read.slice(1)).toEqual([['CLAIM0902A', 'CLAIM0902B', 'CLAIM0902B'], ['99213', '99212', '90460'], ['100.00', '80.00', '30.00']]);
});

test.each(FIXTURES)('every table of an %s, and every column of it, is read by the name the list shows', async (_, url) => {
  const { session, file } = await opened(url, 'masked');
  const { tables } = await file.repository.schema();
  const refused: string[] = [];
  for (const { name, columns } of tables) {
    const answer = await file.repository.freeQuery(`SELECT ${columns.map((column) => sqlName(column.name)).join(', ')} FROM ${sqlName(name)} LIMIT 0`).answer;
    if (answer.kind !== 'rows') refused.push(`${name}: ${JSON.stringify(answer)}`);
  }
  await session.close();
  expect(refused).toEqual([]);
});

const megabytes = async (): Promise<number> => Number((await engine.run('SELECT sum(memory_usage_bytes) FROM duckdb_memory()', [])).rows[0]?.[0]) / 1e6;

test.each([false, true])('on the united sample (masked %s), opening the SQL names and running the examples keeps the engine memory', async (masked) => {
  const { session, file } = await opened(united, masked ? 'masked' : 'shown');
  const before = await megabytes();
  const listing = performance.now();
  await file.repository.schema();
  const first = Math.round(performance.now() - listing);
  const times: Record<string, number[]> = {};
  for (const { label, statement } of [...examplesOf('835'), { label: 'capped elements', statement: 'SELECT * FROM elements' }]) {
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
