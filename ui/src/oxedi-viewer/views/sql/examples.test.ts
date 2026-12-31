import { expect, test } from 'vitest';
import type { Schema, SchemaTable } from '../../../engine/index.ts';
import { examplesOf } from './examples.ts';
import { sqlName } from './schema-list.ts';

// A table of `rows` rows under the tables of `above`, outermost first, with the columns `data` after its own.
const table = (name: string, rows: number, above: readonly string[], ...data: string[]): SchemaTable => ({
  name,
  rows: { kind: 'count', rows },
  references: above.map((each) => ({ column: each, table: each })),
  columns: ['row', 'segment', ...above, ...data].map((column) => ({ name: column, type: column.endsWith('ctx01') ? 'STRUCT(ctx01_01 VARCHAR)[]' : 'VARCHAR' })),
});
const schemaOf = (...tables: SchemaTable[]): Schema => ({ tables, unavailable: [] });
const labels = (schema: Schema) => examplesOf(schema).map(({ label }) => label);
const statementOf = (schema: Schema, label: string) => examplesOf(schema).find((example) => example.label === label)?.statement;

// The tables of a 999 as the engine lists them, in name order: a loop chain, a segment table with rows and one without.
const A_999 = schemaOf(
  table('2000', 2, ['transaction'], 'ak201', 'ak202'),
  table('2100', 1, ['transaction', '2000'], 'ik301', 'ik302', 'ik303', 'ik304', 'business_unit_identifier_ctx01'),
  table('2100_segment_context', 0, ['transaction', '2000', '2100'], 'ctx01'),
  table('2110', 1, ['transaction', '2000', '2100'], 'ik401'),
  table('2110_element_context', 1, ['transaction', '2000', '2100', '2110'], 'ctx01'),
  table('edges', 6, [], 'kind'),
  table('transaction', 1, [], 'st01'),
  { ...table('segments', 0, [], 'id'), rows: { kind: 'none' } },
);

test('the examples are made from the tables with rows: the largest, the deepest loop and a table no other refers to beside their parents, and a list unnested', () => {
  expect(labels(A_999)).toEqual(['Rows of 2000', '2110 joined to 2100', '2110_element_context joined to 2110', 'Repetitions of business_unit_identifier_ctx01']);
  expect(statementOf(A_999, 'Rows of 2000')).toBe('SELECT "row", ak201, ak202\nFROM "2000"\nORDER BY "row"');
  expect(statementOf(A_999, '2110 joined to 2100')).toBe(
    'SELECT parent.ik301, parent.ik302, child."row", child.ik401\nFROM "2110" AS child\nLEFT JOIN "2100" AS parent ON child."2100" = parent."row"\nORDER BY child."row"',
  );
  expect(statementOf(A_999, 'Repetitions of business_unit_identifier_ctx01')).toBe('SELECT "row", unnest(business_unit_identifier_ctx01, recursive := true)\nFROM "2100"');
});

test('a written example is offered only when the file has every column it reads, whatever its set', () => {
  const claims = table('claims', 0, [], 'claim_id', 'claim_status', 'charge_amount', 'payment_amount');
  const pieces = [table('diagnostics', 0, [], 'level', 'rule', 'datum'), table('segments', 0, [], 'id')];
  expect(labels(schemaOf(claims, ...pieces))).toEqual(['Claims and their payment', 'Segments with diagnostics']);
  expect(labels(schemaOf(table('claims', 0, [], 'claim_id'), ...pieces))).toEqual(['Segments with diagnostics']);
  expect(labels(schemaOf())).toEqual([]);
});

test.each([
  ['claims', 'claims'],
  ['claim_information_clm01', 'claim_information_clm01'],
  ['2300', '"2300"'],
  ['2000A', '"2000A"'],
  ['group', '"group"'],
  ['end', '"end"'],
  ['group_code', 'group_code'],
  ['my "table"', '"my ""table"""'],
])('the name %s is written %s in a statement', (name, written) => {
  expect(sqlName(name)).toBe(written);
});
