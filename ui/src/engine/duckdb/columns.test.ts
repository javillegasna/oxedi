import { Type } from 'apache-arrow';
import { expect, test } from 'vitest';
import { ResultReader, typeText } from './columns.ts';

const INT = { typeId: Type.Int, children: null, bitWidth: 64, isSigned: true };
const TEXT = { typeId: Type.Utf8, children: null };
const ODD = { typeId: Type.Interval, children: null };
const fields = [{ name: 'n', type: INT }, { name: 'name', type: TEXT }, { name: 'span', type: ODD }];
// A batch of `count` rows whose columns hold the row's index, its text, and a value no cell reads.
const batch = (count: number, from: number) => ({
  numRows: count,
  schema: { fields },
  getChildAt: (index: number) => ({ get: (row: number) => [BigInt(from + row), `r${from + row}`, { months: 1 }][index] }),
});

test.each([
  [INT, 'BIGINT'],
  [{ typeId: Type.Int, children: null, bitWidth: 16, isSigned: false }, 'USMALLINT'],
  [{ typeId: Type.Float, children: null, precision: 2 }, 'DOUBLE'],
  [{ typeId: Type.Decimal, children: null, precision: 38, scale: 2 }, 'DECIMAL(38,2)'],
  [{ typeId: Type.List, children: [{ name: 'item', type: TEXT }] }, 'VARCHAR[]'],
  [{ typeId: Type.Struct, children: [{ name: 'id', type: INT }, { name: 'at', type: { typeId: Type.Date, children: null } }] }, 'STRUCT(id BIGINT, at DATE)'],
  [ODD, 'Interval'],
])('the type %o is written %s', (type, text) => {
  expect(typeText(type)).toBe(text);
});

test('batches are read by column up to the cap, and a column no cell reads is refused alone with the reason', () => {
  const reader = new ResultReader(fields, 5);
  expect([reader.add(batch(3, 0)), reader.add(batch(3, 3)), reader.full]).toEqual([true, false, true]);
  const answer = reader.answer({ kind: 'cut', cap: 5 });
  expect(answer).toEqual({
    kind: 'rows',
    rowCount: 5,
    extent: { kind: 'cut', cap: 5 },
    columns: [
      { name: 'n', type: 'BIGINT', cells: { kind: 'read', value: [0n, 1n, 2n, 3n, 4n] } },
      { name: 'name', type: 'VARCHAR', cells: { kind: 'read', value: ['r0', 'r1', 'r2', 'r3', 'r4'] } },
      { name: 'span', type: 'Interval', cells: { kind: 'unavailable', reason: 'column or field "span" of Arrow type Interval has no cell type in the engine · CAST it in the query to VARCHAR, BIGINT, DOUBLE or BLOB' } },
    ],
  });
});

test('a result with no rows keeps its columns and is whole', () => {
  expect(new ResultReader(fields.slice(0, 1), 5).answer({ kind: 'whole' })).toEqual({
    kind: 'rows',
    rowCount: 0,
    extent: { kind: 'whole' },
    columns: [{ name: 'n', type: 'BIGINT', cells: { kind: 'read', value: [] } }],
  });
});
