import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import type { FileState, QueryAnswer } from './index.ts';
import united from '../../../crates/oxedi_core/tests/samples/edi835_test_united.rmt?url';

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

const temporaryTables = async (): Promise<number> => Number((await engine.runFree('SELECT count(*) FROM duckdb_tables() WHERE temporary', [])).rows[0]?.[0]);

// Each way a statement's read can end, the statement, whether it is cancelled at once, and what it answers.
const ENDINGS: readonly [string, string, boolean, Partial<QueryAnswer>][] = [
  ['cut at the cap', 'SELECT * FROM elements', false, { kind: 'rows', extent: { kind: 'cut', cap: 10_000 } }],
  ['cancelled', 'SELECT count(*) FROM elements AS a, elements AS b', true, { kind: 'cancelled' }],
  ['refused before it runs', 'SELEC 1', false, { kind: 'refused' }],
  ['stopped by an error while it streams', "SELECT CASE WHEN range < 5000 THEN range ELSE error('stopped at 5000') END AS n FROM range(100000)", false, { kind: 'refused' }],
  ['read with a column no cell reads', 'SELECT segment, INTERVAL 1 DAY AS span FROM segments LIMIT 100', false, { kind: 'rows', extent: { kind: 'whole' } }],
];

// The SQL view's own sequence: its tables, a statement, its tables read again, then the file closed.
test.each(ENDINGS)('after a statement %s, the tables are read again and closing the file drops them', async (_, statement, cancelled, expected) => {
  const session = new FileSession(engine, new SqlFileTables(engine, engine), failed, 'shown');
  const states: FileState[] = [];
  session.subscribe((state) => states.push(state));
  await session.open('edi835_test_united.rmt', await (await fetch(united)).blob());
  const last = states.at(-1);
  const { repository } = last?.kind === 'loaded' ? last.file : expect.unreachable(JSON.stringify(last));
  await repository.schema();
  const running = repository.freeQuery(statement);
  if (cancelled) running.cancel();
  expect(await running.answer).toMatchObject(expected);
  const again = await repository.schema();
  expect(again.tables.map(({ name }) => name)).toContain('claims');
  await session.close();
  expect(await temporaryTables()).toBe(0);
});
