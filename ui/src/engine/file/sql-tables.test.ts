import { expect, test } from 'vitest';
import { FixedQueries } from '../memory/fixed.ts';
import type { Answer } from '../memory/fixed.ts';
import { freeOver } from '../memory/free.ts';
import { handleOf } from '../ports/files.ts';
import { QueryError } from '../ports/queries.ts';
import type { QueryFailure, Rows, SqlValue } from '../ports/queries.ts';
import { StaleError } from '../ports/repository.ts';
import { MaskKey } from './mask.ts';
import type { Mask, MaskKind } from './mask.ts';
import { SqlFileTables } from './sql-tables.ts';
import { DIAGNOSTICS, DIAGNOSTICS_SQL } from './tables/diagnostics.ts';
import { EDGES, LOOPS_SQL } from './tables/edges.ts';
import { SHOWN_DETAIL_SQL } from './tables/elements.ts';
import { FILE, FILE_SUMMARY } from './tables/file.ts';
import { SEGMENTS, SEGMENT_ROWS_SQL } from './tables/segments.ts';
import { NO_SET, buildSql as buildSqlOf, dropSql, setNamed } from './tables/table.ts';
import type { Table } from './tables/table.ts';

const HANDLE = handleOf('fixed-1.x12');
const SHOWN: Mask = { kind: 'shown' };
const TABLES = [FILE, SEGMENTS, DIAGNOSTICS, EDGES];
const LIVE = () => true;
// Every table but `file` names the set and guide the `file` table reports, an 835's unless the test says another.
const buildSql = (table: Table<unknown>, mask: MaskKind, set = '835'): string => buildSqlOf(table, mask, table === FILE ? NO_SET : setNamed(set, 'X221A1'));
const written = (n: bigint): Rows => ({ columns: ['Count'], rows: [[n]] });
const SUMMARY: Rows = {
  columns: ['spec_version', 'transaction_set', 'segments', 'bytes', 'element', 'component', 'segment', 'repetition', 'guide'],
  rows: [['5010', '835', 62n, 1597n, '*', ':', '~', '^', 'X221A1']],
};
const failing = (failure: QueryFailure) => (): Rows => {
  throw new QueryError('', failure, 'Invalid Input Error: read_x12: not this set');
};

// Answers a 5010 835 under either mask, `changed` its own way, and keeps every statement run.
function engine(changed: Readonly<Record<string, Answer>> = {}) {
  const ran: [string, readonly SqlValue[]][] = [];
  const counts = [written(1n), written(63n), written(0n), written(0n)];
  const fixed = new FixedQueries({
    ...Object.fromEntries(TABLES.flatMap((table, at) => (['shown', 'masked'] as const).map((mask) => [buildSql(table, mask), counts[at] ?? written(0n)]))),
    ...Object.fromEntries(TABLES.map(({ name }) => [dropSql(name), { columns: [], rows: [] }])),
    [FILE_SUMMARY.sql]: SUMMARY,
    [SEGMENT_ROWS_SQL]: { columns: ['segment', 'id', 'raw'], rows: [[0n, 'ISA', new TextEncoder().encode('ISA*00~')]] },
    ...changed,
  });
  const queries = { run: (sql: string, params: readonly SqlValue[]) => (ran.push([sql, params]), fixed.run(sql, params)) };
  return { ran, said: () => ran.map(([sql]) => sql), tables: new SqlFileTables(queries, freeOver(queries)) };
}

test('the build statements read every table from read_x12, the masked ones with the key, into fixed temp tables', () => {
  expect(TABLES.map((table) => buildSql(table, 'masked', '837'))).toEqual([
    "CREATE OR REPLACE TEMP TABLE oxedi_file AS SELECT * FROM read_x12(?, table_name := 'file', mask_key := ?)",
    "CREATE OR REPLACE TEMP TABLE oxedi_segments AS SELECT * FROM read_x12(?, table_name := 'segments', transaction := '837', guide := 'X221A1', mask_key := ?)",
    "CREATE OR REPLACE TEMP TABLE oxedi_diagnostics AS SELECT * FROM read_x12(?, table_name := 'diagnostics', transaction := '837', guide := 'X221A1', mask_key := ?)",
    "CREATE OR REPLACE TEMP TABLE oxedi_edges AS SELECT * FROM read_x12(?, table_name := 'edges', transaction := '837', guide := 'X221A1', mask_key := ?)",
  ]);
  expect([buildSql(SEGMENTS, 'shown'), dropSql(SEGMENTS.name)]).toEqual([
    "CREATE OR REPLACE TEMP TABLE oxedi_segments AS SELECT * FROM read_x12(?, table_name := 'segments', transaction := '835', guide := 'X221A1')",
    'DROP TABLE IF EXISTS temp.oxedi_segments',
  ]);
});

test('the set the file table reports is named in every other build and to a statement of a person, and one that is not a set fails the build', async () => {
  const summaryOf = (set: string): Rows => ({ ...SUMMARY, rows: SUMMARY.rows.map(([version, , ...rest]) => [version ?? null, set, ...rest]) });
  const { said, tables } = engine({
    [FILE_SUMMARY.sql]: summaryOf('837'),
    ...Object.fromEntries(TABLES.map((table) => [buildSql(table, 'shown', '837'), written(1n)])),
  });
  const { facts, repository } = await tables.build(HANDLE, SHOWN, LIVE);
  expect([facts.summary.transactionSet, facts.diagnostics]).toEqual(['837', { kind: 'read', value: 1 }]);
  expect(said()).toEqual([buildSql(FILE, 'shown'), FILE_SUMMARY.sql, ...TABLES.slice(1).map((table) => buildSql(table, 'shown', '837'))]);
  await expect(repository.schema()).rejects.toThrow(QueryError);
  expect(said().at(-1)).toContain("oxedi_schema(version := ?, transaction := '837', guide := 'X221A1')");
  await expect(engine({ [FILE_SUMMARY.sql]: summaryOf("8'7") }).tables.build(HANDLE, SHOWN, LIVE)).rejects.toThrow('is not three digits');
});

test('a masked build binds the handle and the hex of the key, and its counts are the rows each build wrote', async () => {
  const key = MaskKey.random();
  const { ran, tables } = engine();
  const { facts } = await tables.build(HANDLE, { kind: 'masked', key }, LIVE);
  expect([facts.summary.bytes, facts.segments, facts.diagnostics]).toEqual([1597, { kind: 'read', value: 63 }, { kind: 'read', value: 0 }]);
  expect(ran.map(([, params]) => params)).toEqual([[HANDLE, key.sqlValue()], [], ...Array(3).fill([HANDLE, key.sqlValue()])]);
});

test("a table the engine refuses is not built, a held one of that name is dropped, and its count keeps the engine's reason", async () => {
  let refusing = false;
  const refusal = failing('data-refused');
  const { said, tables } = engine({ [buildSql(DIAGNOSTICS, 'shown')]: () => (refusing ? refusal() : written(0n)) });
  await tables.build(HANDLE, SHOWN, LIVE);
  refusing = true;
  const { facts } = await tables.build(HANDLE, SHOWN, LIVE);
  expect(facts.diagnostics).toEqual({ kind: 'unavailable', reason: 'Invalid Input Error: read_x12: not this set' });
  expect(said().slice(-3, -1)).toEqual([buildSql(DIAGNOSTICS, 'shown'), dropSql(DIAGNOSTICS.name)]);
  await tables.drop();
  expect(said().slice(-3)).toEqual([dropSql(FILE.name), dropSql(SEGMENTS.name), dropSql(EDGES.name)]);
});

test('a refused file table, a build that fails and a broken result fail the build', async () => {
  const fails = (changed: Readonly<Record<string, Answer>>) => engine(changed).tables.build(HANDLE, SHOWN, LIVE);
  await expect(fails({ [buildSql(FILE, 'shown')]: failing('data-refused') })).rejects.toThrow(QueryError);
  await expect(fails({ [buildSql(SEGMENTS, 'shown')]: failing('query-failed') })).rejects.toThrow(QueryError);
  await expect(fails({ [FILE_SUMMARY.sql]: written(1n) })).rejects.toThrow('file summary: column "spec_version" is not among');
  await expect(fails({ [buildSql(SEGMENTS, 'shown')]: { columns: ['count'], rows: [[63n]] } })).rejects.toThrow('oxedi_segments build: column "Count"');
});

test('dropping drops each table held once, and nothing when none is held', async () => {
  const { said, tables } = engine({ [buildSql(SEGMENTS, 'shown')]: failing('query-failed') });
  await tables.drop();
  await tables.build(HANDLE, SHOWN, LIVE).catch(() => undefined);
  await tables.drop();
  await tables.drop();
  expect(said()).toEqual([buildSql(FILE, 'shown'), FILE_SUMMARY.sql, buildSql(SEGMENTS, 'shown'), dropSql(FILE.name)]);
});

test('the repository reads its table, and refuses before the query or after the answer once its file is not current', async () => {
  let live = true;
  const { said, tables } = engine();
  const { repository } = await tables.build(HANDLE, SHOWN, () => live);
  const range = { first: 0, limit: 1 };
  expect((await repository.segments(range)).map(({ text }) => text)).toEqual([{ kind: 'shown', text: 'ISA*00~' }]);
  const asked = repository.segments(range);
  live = false;
  await expect(asked).rejects.toThrow(StaleError);
  const before = said().length;
  await expect(repository.segments(range)).rejects.toThrow(
    'the segments were not read: the file was closed or its mask changed since this repository was handed out · read from the loaded file the viewer holds now',
  );
  expect(said().length).toBe(before);
});

test('the loops are read once from the edges and segments tables, and are unavailable with the reason when edges was refused', async () => {
  const rows = { columns: ['name', 'ordinal', 'first', 'last', 'parent_loop', 'parent_ordinal'], rows: [['interchange', 1n, 0n, 1n, null, null]] };
  const { said, tables } = engine({ [LOOPS_SQL]: rows });
  const { repository } = await tables.build(HANDLE, SHOWN, LIVE);
  expect(await repository.loops()).toEqual({ kind: 'read', value: [{ name: 'interchange', ordinal: 1, depth: 0, parent: { kind: 'root' }, first: 0, last: 1 }] });
  expect(said().at(-1)).toBe(LOOPS_SQL);
  const refused = engine({ [buildSql(EDGES, 'shown')]: failing('data-refused') });
  const built = await refused.tables.build(HANDLE, SHOWN, LIVE);
  expect(await built.repository.loops()).toEqual({ kind: 'unavailable', reason: 'Invalid Input Error: read_x12: not this set' });
  expect(refused.said()).not.toContain(LOOPS_SQL);
});

test('a segment detail reads the elements of read_x12 for that segment, with the handle and the segment bound', async () => {
  const rows = { columns: ['segment', 'kind', 'element', 'component', 'start', 'end', 'name', 'segment_start', 'raw'], rows: [[0n, 'id', null, null, 0n, 3n, null, 0n, new TextEncoder().encode('ISA~')]] };
  const { ran, tables } = engine({ [SHOWN_DETAIL_SQL]: rows });
  const { repository } = await tables.build(HANDLE, SHOWN, LIVE);
  expect(await repository.segmentDetail(0)).toMatchObject({ kind: 'shown', segment: 0, id: { kind: 'named', id: 'ISA' }, line: 'ISA', elements: [] });
  expect(ran.at(-1)).toEqual([SHOWN_DETAIL_SQL, [HANDLE, 0, 1, '0']]);
  const details = await repository.segmentDetails([0, 2]);
  expect([details.map(({ kind }) => kind), ran.at(-1)]).toEqual([['shown', 'unavailable'], [SHOWN_DETAIL_SQL, [HANDLE, 0, 3, '0,2']]]);
  expect(await repository.segmentDetails([])).toEqual([]);
});

test('the diagnostics are read once from their built table, and are unavailable with the reason when it was refused', async () => {
  const rows = { columns: ['level', 'kind', 'rule', 'segment', 'element', 'component', 'path', 'datum', 'origin', 'code'], rows: [[1n, 'ByteOrderMark', 'a mark', 0n, null, null, 'interchange#1', '', 'oxedi', null]] };
  const { said, tables } = engine({ [DIAGNOSTICS_SQL]: rows });
  const { repository } = await tables.build(HANDLE, SHOWN, LIVE);
  expect(await repository.diagnostics()).toMatchObject({ kind: 'read', value: [{ level: 1, kind: 'ByteOrderMark', place: { kind: 'segment', segment: 0 } }] });
  expect(said().at(-1)).toBe(DIAGNOSTICS_SQL);
  const refused = engine({ [buildSql(DIAGNOSTICS, 'shown')]: failing('data-refused') });
  const built = await refused.tables.build(HANDLE, SHOWN, LIVE);
  expect(await built.repository.diagnostics()).toEqual({ kind: 'unavailable', reason: 'Invalid Input Error: read_x12: not this set' });
  expect(refused.said()).not.toContain(DIAGNOSTICS_SQL);
});
