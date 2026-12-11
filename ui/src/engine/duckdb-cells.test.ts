import { Type } from 'apache-arrow';
import { describe, expect, test } from 'vitest';
import { CellError, readRows } from './duckdb-cells.ts';

const INT = { typeId: Type.Int, children: null };
const LIST = { name: 'codes', type: { typeId: Type.List, children: [{ name: 'item', type: INT }] } };
const STRUCT = { name: 'payer', type: { typeId: Type.Struct, children: [{ name: 'id', type: INT }] } };
const DECIMAL = { name: 'amount', type: { typeId: Type.Decimal, children: null, scale: 2 } };
const bigNum = (text: string) => ({ [Symbol.for('isArrowBigNum')]: true, toString: () => text });

// A one-row table whose column `field` holds `value`, as Arrow's `get` would return it.
function oneCell(field: typeof LIST | typeof STRUCT | typeof DECIMAL, value: unknown) {
  return readRows({ numRows: 1, schema: { fields: [field] }, getChildAt: () => ({ get: () => value }) });
}

describe('readRows', () => {
  test('reads a list from any iterable and a struct from an object of fields', () => {
    expect(oneCell(LIST, new Set([1, 2])).rows).toEqual([[[1, 2]]]);
    expect(oneCell(STRUCT, { id: 7 }).rows).toEqual([[{ id: 7 }]]);
  });

  test("reads a decimal from Arrow's unscaled integer, its point `scale` digits from the right", () => {
    expect([oneCell(DECIMAL, bigNum('-1205')).rows, oneCell(DECIMAL, bigNum('5')).rows]).toEqual([[['-12.05']], [['0.05']]]);
  });

  test.each([
    ['a number as a list', LIST, 5, 'column or field "codes" of Arrow type List holds a number where an iterable list was expected'],
    ['a string as a struct', STRUCT, 'x', 'column or field "payer" of Arrow type Struct holds a string where an object of fields was expected'],
    ['a string as a list item', LIST, ['x'], 'column or field "item" of Arrow type Int holds a string where a number or a bigint was expected'],
    ['a number as a decimal', DECIMAL, 12.05, 'column or field "amount" of Arrow type Decimal holds a number where Arrow\'s decimal was expected'],
    ['a decimal of other text', DECIMAL, bigNum('1e3'), 'column or field "amount" of Arrow type Decimal holds a decimal whose text is not Arrow\'s unscaled integer'],
  ])('refuses %s', (_, field, value, what) => {
    expect(() => oneCell(field, value)).toThrow(CellError);
    expect(() => oneCell(field, value)).toThrow(`${what} · CAST it in the query to VARCHAR, BIGINT, DOUBLE or BLOB`);
  });
});
