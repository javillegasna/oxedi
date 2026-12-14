import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from '../../../engine/host.ts';
import type { FileState, MaskKind } from '../../../engine/index.ts';
import { EXAMPLES } from './examples.ts';
import fixture from '../../../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?url';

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
