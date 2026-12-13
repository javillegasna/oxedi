import { expect, test } from 'vitest';
import { FixedQueries } from '../memory/fixed.ts';
import type { Answer } from '../memory/fixed.ts';
import { handleOf } from '../ports/files.ts';
import { QueryError } from '../ports/queries.ts';
import type { QueryFailure, Rows, SqlValue } from '../ports/queries.ts';
import { buildSql, buildTables, dropSql, dropTables } from './build.ts';
import { MaskKey } from './mask.ts';
import type { Mask } from './mask.ts';
import { FILE_SUMMARY } from './reads.ts';
import { FILE_TABLES } from './tables.ts';

const HANDLE = handleOf('fixed-1.x12');
const SHOWN: Mask = { kind: 'shown' };
const written = (n: bigint): Rows => ({ columns: ['Count'], rows: [[n]] });
const SUMMARY: Rows = {
  columns: ['spec_version', 'transaction_set', 'segments', 'bytes', 'element', 'component', 'segment', 'repetition'],
  rows: [['5010', '835', 62n, 1597n, '*', ':', '~', '^']],
};
const [FILE, SEGMENTS, DIAGNOSTICS] = FILE_TABLES;
const failing = (failure: QueryFailure) => (): Rows => {
  throw new QueryError('', failure, 'Invalid Input Error: read_835: not this set');
};

// Answers a 5010 835 under `mask`, with `changed` answered its own way, and keeps every statement run.
function engine(mask: Mask, changed: Readonly<Record<string, Answer>> = {}) {
  const ran: [string, readonly SqlValue[]][] = [];
  const fixed = new FixedQueries({
    [buildSql(FILE, mask.kind)]: written(1n),
    [buildSql(SEGMENTS, mask.kind)]: written(63n),
    [buildSql(DIAGNOSTICS, mask.kind)]: written(0n),
    [FILE_SUMMARY.sql]: SUMMARY,
    ...Object.fromEntries(FILE_TABLES.map(({ name }) => [dropSql(name), { columns: [], rows: [] }])),
    ...changed,
  });
  return { ran, queries: { run: (sql: string, params: readonly SqlValue[]) => (ran.push([sql, params]), fixed.run(sql, params)) } };
}

test('the build statements read every table from read_835, the masked ones with the key, into fixed temp tables', () => {
  expect(FILE_TABLES.map((table) => buildSql(table, 'masked'))).toEqual([
    "CREATE OR REPLACE TEMP TABLE oxedi_file AS SELECT * FROM read_835(?, table_name := 'file', mask_key := ?)",
    "CREATE OR REPLACE TEMP TABLE oxedi_segments AS SELECT * FROM read_835(?, table_name := 'segments', mask_key := ?)",
    "CREATE OR REPLACE TEMP TABLE oxedi_diagnostics AS SELECT * FROM read_835(?, table_name := 'diagnostics', mask_key := ?)",
  ]);
  expect([buildSql(SEGMENTS, 'shown'), dropSql('oxedi_segments')]).toEqual([
    "CREATE OR REPLACE TEMP TABLE oxedi_segments AS SELECT * FROM read_835(?, table_name := 'segments')",
    'DROP TABLE IF EXISTS temp.oxedi_segments',
  ]);
});

test('a masked build binds the handle and the hex of the key, and its counts are the rows each build wrote', async () => {
  const key = MaskKey.random();
  const { ran, queries } = engine({ kind: 'masked', key });
  const facts = await buildTables(queries, HANDLE, { kind: 'masked', key });
  expect([facts.summary.bytes, facts.segments, facts.diagnostics]).toEqual([1597, { kind: 'read', value: 63 }, { kind: 'read', value: 0 }]);
  expect(ran.map(([, params]) => params)).toEqual([...Array(3).fill([HANDLE, key.sqlValue()]), []]);
});

test("a table the engine refuses is dropped, not built, and its fact keeps the engine's reason in full", async () => {
  const { ran, queries } = engine(SHOWN, { [buildSql(DIAGNOSTICS, 'shown')]: failing('data-refused') });
  const facts = await buildTables(queries, HANDLE, SHOWN);
  expect(facts.diagnostics).toEqual({ kind: 'unavailable', reason: 'Invalid Input Error: read_835: not this set' });
  expect(ran.map(([sql]) => sql).slice(2, 4)).toEqual([buildSql(DIAGNOSTICS, 'shown'), dropSql('oxedi_diagnostics')]);
});

test('a refused file table, a build that fails and a broken summary fail the build', async () => {
  const fails = (changed: Readonly<Record<string, Answer>>) => buildTables(engine(SHOWN, changed).queries, HANDLE, SHOWN);
  await expect(fails({ [buildSql(FILE, 'shown')]: failing('data-refused') })).rejects.toThrow(QueryError);
  await expect(fails({ [buildSql(SEGMENTS, 'shown')]: failing('query-failed') })).rejects.toThrow(QueryError);
  await expect(fails({ [FILE_SUMMARY.sql]: written(1n) })).rejects.toThrow('file summary: column "spec_version" is not among');
  await expect(fails({ [buildSql(SEGMENTS, 'shown')]: { columns: ['count'], rows: [[63n]] } })).rejects.toThrow('oxedi_segments build: column "Count"');
});

test('dropping drops every table, by its qualified name', async () => {
  const { ran, queries } = engine(SHOWN);
  await dropTables(queries);
  expect(ran).toEqual(FILE_TABLES.map(({ name }) => [dropSql(name), []]));
});
