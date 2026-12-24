import { expect, test } from 'vitest';
import { FixedQueries } from '../memory/fixed.ts';
import { freeOver } from '../memory/free.ts';
import { handleOf } from '../ports/files.ts';
import { QueryError } from '../ports/queries.ts';
import type { Rows, SqlValue } from '../ports/queries.ts';
import type { Mask } from '../ports/tables.ts';
import { MaskKey } from './mask.ts';
import { QueryViews, readOf, schemaOf, viewSql } from './query-views.ts';

const HANDLE = handleOf('fixed-1.x12');
const MASKED: Mask = { kind: 'masked', key: MaskKey.random() };
const NONE: Rows = { columns: [], rows: [] };
const ONE: Rows = { columns: ['1'], rows: [[1]] };
const SCHEMA: Rows = {
  columns: ['table_name', 'column_name', 'data_type', 'estimated_size'],
  rows: [['claims', 'row', 'BIGINT', null], ['claims', 'claim_id', 'VARCHAR', null], ['mine', 'x', 'INTEGER', 1n]],
};
const LISTED: Rows = { columns: ['table_name'], rows: [['claims'], ['services'], ['segments'], ['Bad Name']] };
const refused = (): Rows => {
  throw new QueryError('', 'data-refused', 'Invalid Input Error: read_x12: not this set');
};

// The free connection's statements, kept in order: `*` holds claims and services and is refused, as an
// 837's would be, and segments, outside it, reads.
function free(mask: Mask) {
  const ran: [string, readonly SqlValue[]][] = [];
  const fixed = new FixedQueries({
    [`SELECT table_name FROM (SELECT table_name, row_number() OVER () AS ordinal FROM oxedi_schema(version := ?)) AS listed GROUP BY table_name ORDER BY min(ordinal)`]: LISTED,
    ...Object.fromEntries(['claims', 'services', 'segments'].map((name) => [viewSql(name, HANDLE, mask), NONE])),
    [`DESCRIBE SELECT unnest(tables) FROM ${readOf('*', HANDLE, mask)}`]: { columns: ['column_name', 'column_type'], rows: [['claims', 'STRUCT'], ['services', 'STRUCT']] },
    [`SELECT 1 FROM ${readOf('*', HANDLE, mask)} LIMIT 1`]: refused,
    [`SELECT 1 FROM ${readOf('segments', HANDLE, mask)} LIMIT 1`]: ONE,
    [`SELECT c.table_name, c.column_name, c.data_type, t.estimated_size FROM duckdb_columns() AS c LEFT JOIN duckdb_tables() AS t USING (database_name, schema_name, table_name) WHERE c.database_name = 'temp' ORDER BY c.table_name, c.column_index`]: SCHEMA,
    ...Object.fromEntries(['claims', 'services', 'segments'].map((name) => [`DROP VIEW IF EXISTS temp."${name}"`, NONE])),
  });
  const queries = { run: (sql: string, params: readonly SqlValue[]) => (ran.push([sql, params]), fixed.run(sql, params)) };
  return { said: () => ran.map(([sql]) => sql), queries };
}

test('a view writes the handle and, masked, the key as literals', () => {
  expect(viewSql('claims', HANDLE, { kind: 'shown' })).toBe(`CREATE OR REPLACE TEMP VIEW "claims" AS SELECT * FROM read_x12('fixed-1.x12', table_name := 'claims')`);
  expect(viewSql('claims', HANDLE, MASKED)).toBe(
    `CREATE OR REPLACE TEMP VIEW "claims" AS SELECT * FROM read_x12('fixed-1.x12', table_name := 'claims', mask_key := '${MASKED.kind === 'masked' ? MASKED.key.sqlValue() : ''}')`,
  );
});

test('the views are made once, `*` answers for the spec tables in one read, and the schema counts only tables', async () => {
  const { said, queries } = free(MASKED);
  const views = new QueryViews(freeOver(queries), HANDLE, MASKED, '5010', () => undefined);
  const schema = await views.schema();
  await views.schema();
  expect(schema).toEqual({
    tables: [
      { name: 'claims', rows: { kind: 'none' }, columns: [{ name: 'row', type: 'BIGINT' }, { name: 'claim_id', type: 'VARCHAR' }] },
      { name: 'mine', rows: { kind: 'count', rows: 1 }, columns: [{ name: 'x', type: 'INTEGER' }] },
    ],
    unavailable: [
      { name: 'claims', reason: 'Invalid Input Error: read_x12: not this set' },
      { name: 'services', reason: 'Invalid Input Error: read_x12: not this set' },
    ],
  });
  expect(said().filter((sql) => sql.startsWith('SELECT 1 FROM'))).toHaveLength(2);
  await views.drop();
  expect(said().slice(-3)).toEqual(['DROP VIEW IF EXISTS temp."claims"', 'DROP VIEW IF EXISTS temp."services"', 'DROP VIEW IF EXISTS temp."segments"']);
});

test('a statement runs once the views are made, and a cancel before then answers cancelled without sending it', async () => {
  const { queries } = free(MASKED);
  const answer = { kind: 'refused', message: 'Parser Error: syntax error at or near "selec"' } as const;
  const views = new QueryViews(freeOver(queries, { schema: schemaOf(SCHEMA, []), answer: () => answer }), HANDLE, MASKED, '5010', () => undefined);
  const sent = views.freeQuery('selec 1');
  const cancelled = views.freeQuery('select 1');
  cancelled.cancel();
  expect([await sent.answer, await cancelled.answer]).toEqual([answer, { kind: 'cancelled' }]);
});
