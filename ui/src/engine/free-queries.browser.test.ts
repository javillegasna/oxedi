import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import { ROW_CAP } from './index.ts';
import type { FileState, LoadedFile, QueryAnswer } from './index.ts';
import { otherSetOf } from '../../tests/core-files.ts';
import united from '../../../crates/oxedi_core/tests/samples/edi835_test_united.rmt?url';
import fixture from '../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?url';
import claim from '../../../crates/oxedi_core/tests/fixtures/837p/patient_claims.837?url';

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

async function opened(blob: Blob, masked: boolean): Promise<{ readonly file: LoadedFile; readonly session: FileSession }> {
  const session = new FileSession(engine, new SqlFileTables(engine, engine), failed, masked ? 'masked' : 'shown');
  const states: FileState[] = [];
  session.subscribe((state) => states.push(state));
  await session.open('file.835', blob);
  const last = states.at(-1);
  return { file: last?.kind === 'loaded' ? last.file : expect.unreachable(JSON.stringify(last)), session };
}

const loaded = async (url: string, masked: boolean) => opened(await (await fetch(url)).blob(), masked);

const rows = (answer: QueryAnswer) => (answer.kind === 'rows' ? answer : expect.unreachable(JSON.stringify(answer)));
const cellsOf = (answer: QueryAnswer, column: number) => {
  const cells = rows(answer).columns[column]?.cells;
  return cells?.kind === 'read' ? cells.value : expect.unreachable(JSON.stringify(cells));
};

test("the file's tables are views under their plain names, listed with their columns and no row count", async () => {
  const { file, session } = await loaded(fixture, false);
  const schema = await file.repository.schema();
  expect(schema.tables.map(({ name }) => name)).toEqual(expect.arrayContaining(['claims', 'diagnostics', 'elements', 'file', 'payments', 'segments', 'services']));
  const segments = schema.tables.find(({ name }) => name === 'segments');
  expect([segments?.rows, schema.unavailable]).toEqual([{ kind: 'none' }, []]);
  expect(segments?.columns.map(({ name }) => name)).toContain('raw');
  const answer = await file.repository.freeQuery('SELECT count(*) AS n, min(id) AS first FROM segments').answer;
  expect(rows(answer).columns.map(({ name, type }) => `${name} ${type}`)).toEqual(['n BIGINT', 'first VARCHAR']);
  await session.close();
});

test('masked, the views hold no raw text and the values the mask hides', async () => {
  const { file, session } = await loaded(fixture, true);
  const columns = (await file.repository.schema()).tables.find(({ name }) => name === 'segments')?.columns.map(({ name }) => name);
  expect(columns).not.toContain('raw');
  const refused = await file.repository.freeQuery('SELECT raw FROM segments').answer;
  expect(refused.kind).toBe('refused');
  await session.close();
});

test('a result past the cap is cut there and says so, and a refusal keeps the engine message', async () => {
  const { file, session } = await loaded(united, false);
  const building = performance.now();
  await file.repository.schema();
  console.info(`the first schema read of the united sample took ${(performance.now() - building).toFixed(0)} ms`);
  const started = performance.now();
  const answer = await file.repository.freeQuery('SELECT * FROM elements').answer;
  const took = performance.now() - started;
  console.info(`a capped query over the elements of the united sample took ${took.toFixed(0)} ms`);
  expect([rows(answer).rowCount, rows(answer).extent]).toEqual([ROW_CAP, { kind: 'cut', cap: ROW_CAP }]);
  expect(cellsOf(answer, 0).length).toBe(ROW_CAP);
  const whole = await file.repository.freeQuery('SELECT 1 AS one').answer;
  expect(rows(whole).extent).toEqual({ kind: 'whole' });
  const refused = await file.repository.freeQuery('SELEC 1').answer;
  expect(refused).toMatchObject({ kind: 'refused', message: expect.stringContaining('syntax error') });
  await session.close();
});

test('a cancelled statement answers cancelled, and the next statement runs', async () => {
  const { file, session } = await loaded(united, false);
  await file.repository.schema();
  const running = file.repository.freeQuery('SELECT count(*) FROM elements AS a, elements AS b');
  running.cancel();
  expect(await running.answer).toEqual({ kind: 'cancelled' });
  expect(cellsOf(await file.repository.freeQuery('SELECT 2 AS two').answer, 0)).toEqual([2]);
  await session.close();
});

test("an 837P's own tables are listed, those named from a digit too, and read under their quoted names", async () => {
  for (const masked of [false, true]) {
    const { file, session } = await loaded(claim, masked);
    const { tables, unavailable } = await file.repository.schema();
    const names = tables.map(({ name }) => name);
    expect(names).toEqual(expect.arrayContaining(['2000A', '2300', '2400', 'diagnostics', 'edges', 'segments']));
    expect([names.includes('claims'), unavailable]).toEqual([false, []]);
    const answer = await file.repository.freeQuery('SELECT claim_information_clm01, claim_information_clm02 FROM "2300" ORDER BY "row"').answer;
    const hidden = expect.stringMatching(/^[0-9a-f]{16}$/);
    expect([cellsOf(answer, 0), cellsOf(answer, 1)]).toEqual(masked ? [[hidden, hidden], [null, null]] : [['CLAIM0902A', 'CLAIM0902B'], ['100.00', '110.00']]);
    await session.close();
  }
});

test("a file of a set no built-in reads has its tables listed with the engine's reason, read once for all, and its own pieces stay readable", async () => {
  const { file, session } = await opened(otherSetOf(await (await fetch(claim)).text()), false);
  const { tables, unavailable } = await file.repository.schema();
  expect(unavailable.map(({ name }) => name)).toEqual(expect.arrayContaining(['claims', 'payments', 'diagnostics']));
  expect(unavailable.map(({ name }) => name)).not.toContain('segments');
  expect(unavailable[0]?.reason).toMatch(/^Invalid Input Error: read_x12: .*ST01 holds "270"/);
  expect(tables.map(({ name }) => name)).toContain('segments');
  expect(rows(await file.repository.freeQuery('SELECT count(*) FROM segments').answer).rowCount).toBe(1);
  await session.close();
});
