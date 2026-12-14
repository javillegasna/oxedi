import { expect, test } from 'vitest';
import { FixedQueries } from '../memory/fixed.ts';
import { freeOver } from '../memory/free.ts';
import { handleOf } from '../ports/files.ts';
import { QueryError } from '../ports/queries.ts';
import type { Rows, SqlValue } from '../ports/queries.ts';
import { MaskKey } from './mask.ts';
import { QueryTables, schemaOf } from './query-tables.ts';

const HANDLE = handleOf('fixed-1.x12');
const NONE: Rows = { columns: [], rows: [] };
const SCHEMA: Rows = {
  columns: ['table_name', 'estimated_size', 'column_name', 'data_type'],
  rows: [['claims', 2n, 'row', 'BIGINT'], ['claims', 2n, 'claim_id', 'VARCHAR'], ['mine', 1n, 'x', 'INTEGER']],
};
const LISTED: Rows = { columns: ['table_name'], rows: [['claims'], ['services'], ['Bad Name']] };

// The free connection's statements, kept in order; `services` is refused as another set's would be.
function free() {
  const ran: [string, readonly SqlValue[]][] = [];
  const fixed = new FixedQueries({
    [`SELECT table_name FROM (SELECT table_name, row_number() OVER () AS ordinal FROM oxedi_schema(version := ?)) AS listed GROUP BY table_name ORDER BY min(ordinal)`]: LISTED,
    [`CREATE OR REPLACE TEMP TABLE "claims" AS SELECT * FROM read_835(?, table_name := 'claims', mask_key := ?)`]: { columns: ['Count'], rows: [[2n]] },
    [`CREATE OR REPLACE TEMP TABLE "services" AS SELECT * FROM read_835(?, table_name := 'services', mask_key := ?)`]: () => {
      throw new QueryError('', 'data-refused', 'Invalid Input Error: read_835: not this set');
    },
    [`SELECT t.table_name, t.estimated_size, c.column_name, c.data_type FROM duckdb_tables() AS t JOIN duckdb_columns() AS c USING (database_name, schema_name, table_name) WHERE t.temporary ORDER BY t.table_name, c.column_index`]: SCHEMA,
    'DROP TABLE IF EXISTS temp."claims"': NONE,
  });
  const queries = { run: (sql: string, params: readonly SqlValue[]) => (ran.push([sql, params]), fixed.run(sql, params)) };
  return { ran, queries };
}

test('the file tables are built once under the mask with plain names, and the schema lists every temp table and the refused ones', async () => {
  const key = MaskKey.random();
  const { ran, queries } = free();
  const tables = new QueryTables(freeOver(queries), HANDLE, { kind: 'masked', key }, '5010', () => undefined);
  const schema = await tables.schema();
  await tables.schema();
  expect(schema).toEqual({
    tables: [
      { name: 'claims', rows: 2, columns: [{ name: 'row', type: 'BIGINT' }, { name: 'claim_id', type: 'VARCHAR' }] },
      { name: 'mine', rows: 1, columns: [{ name: 'x', type: 'INTEGER' }] },
    ],
    unavailable: [
      { name: 'services', reason: 'Invalid Input Error: read_835: not this set' },
      { name: 'Bad Name', reason: 'the engine names it "Bad Name", which is not a plain lowercase name' },
    ],
  });
  expect(ran.map(([, params]) => params)).toEqual([['5010'], [HANDLE, key.sqlValue()], [HANDLE, key.sqlValue()], [], []]);
  await tables.drop();
  expect(ran.at(-1)?.[0]).toBe('DROP TABLE IF EXISTS temp."claims"');
});

test('a statement runs once the tables are built, and a cancel before then answers cancelled without sending it', async () => {
  const { queries } = free();
  const answer = { kind: 'refused', message: 'Parser Error: syntax error at or near "selec"' } as const;
  const tables = new QueryTables(freeOver(queries, { schema: schemaOf(SCHEMA, []), answer: () => answer }), HANDLE, { kind: 'masked', key: MaskKey.random() }, '5010', () => undefined);
  const sent = tables.freeQuery('selec 1');
  const cancelled = tables.freeQuery('select 1');
  cancelled.cancel();
  expect([await sent.answer, await cancelled.answer]).toEqual([answer, { kind: 'cancelled' }]);
});
