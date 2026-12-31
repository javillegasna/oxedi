import { expect, test } from 'vitest';
import { cellText, csvOf, gridColumnOf, refusalsOf, rowsLine, textAt } from './result.ts';
import type { Rows } from './result.ts';

const ROWS: Rows = {
  kind: 'rows',
  rowCount: 2,
  extent: { kind: 'whole' },
  columns: [
    { name: 'claim_id', type: 'VARCHAR', cells: { kind: 'read', value: ['CLM-1', 'a "b", c'] } },
    { name: 'paid', type: 'DECIMAL(38,2)', cells: { kind: 'read', value: ['12.05', null] } },
    { name: 'span', type: 'Interval', cells: { kind: 'unavailable', reason: 'column "span" has no cell type' } },
  ],
};

test.each([
  [null, 'NULL'],
  [12n, '12'],
  [true, 'true'],
  [new Uint8Array([0x41, 0x0a]), 'A\\x0A'],
  [['a', null], '[a, NULL]'],
  [{ id: 7, name: 'x' }, "{'id': 7, 'name': x}"],
  [[{ id: 'A' }, { id: null }], "[{'id': A}, {'id': NULL}]"],
])('the cell %o reads %s', (cell, text) => {
  expect(cellText(cell)).toBe(text);
});

test('columns are headed by their type, numbers keep to the end, and a column not shown says so with its reason', () => {
  expect(ROWS.columns.map(gridColumnOf)).toEqual([
    { name: 'claim_id', detail: 'VARCHAR', align: 'start', fit: 'text' },
    { name: 'paid', detail: 'DECIMAL(38,2)', align: 'end', fit: 'text' },
    { name: 'span', detail: 'Interval · not shown', align: 'start', fit: 'text' },
  ]);
  const nested = (type: string) => gridColumnOf({ name: 'held', type, cells: { kind: 'read', value: [] } });
  expect(['STRUCT(ctx01_01 VARCHAR, ctx01_02 VARCHAR)[]', 'DATE[]', 'STRUCT(id BIGINT)'].map(nested)).toEqual([
    { name: 'held', detail: 'STRUCT[]', align: 'start', fit: 'wide' },
    { name: 'held', detail: 'DATE[]', align: 'start', fit: 'wide' },
    { name: 'held', detail: 'STRUCT', align: 'start', fit: 'wide' },
  ]);
  expect([textAt(ROWS, 1, 1), textAt(ROWS, 0, 2), refusalsOf(ROWS)]).toEqual(['NULL', '', ['column "span" has no cell type']]);
});

test('the line says the rows, the time, and when the result was cut', () => {
  expect(rowsLine(ROWS, 12.4)).toBe('2 rows in 12 ms');
  expect(rowsLine({ ...ROWS, rowCount: 10_000, extent: { kind: 'cut', cap: 10_000 } }, 1530)).toBe('The first 10,000 rows in 1,530 ms; the result has more and was cut there');
});

test('the CSV quotes a field with a comma or a quote, and leaves a NULL and a column not shown empty', () => {
  expect(csvOf(ROWS)).toBe('claim_id,paid,span\r\nCLM-1,12.05,\r\n"a ""b"", c",,\r\n');
});
