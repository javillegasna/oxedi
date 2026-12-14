import { expect, test } from 'vitest';
import { moved } from './moves.ts';

const SIZE = { rows: 100, columns: 4, page: 10 };

test.each([
  ['ArrowDown', false, { row: -1, column: 2 }, { row: 0, column: 2 }],
  ['ArrowUp', false, { row: 0, column: 2 }, { row: -1, column: 2 }],
  ['ArrowUp', false, { row: -1, column: 2 }, { row: -1, column: 2 }],
  ['ArrowRight', false, { row: 5, column: 3 }, { row: 5, column: 3 }],
  ['PageDown', false, { row: 95, column: 1 }, { row: 99, column: 1 }],
  ['PageUp', false, { row: 5, column: 1 }, { row: -1, column: 1 }],
  ['Home', false, { row: 5, column: 3 }, { row: 5, column: 0 }],
  ['End', false, { row: 5, column: 0 }, { row: 5, column: 3 }],
  ['Home', true, { row: 50, column: 3 }, { row: -1, column: 0 }],
  ['End', true, { row: 5, column: 1 }, { row: 99, column: 3 }],
])('%s (corner %s) moves from %o to %o', (key, corner, at, to) => {
  expect(moved(key, corner, at, SIZE)).toEqual({ handled: true, to });
});

test('a key that moves nothing, or a grid with no column, leaves the cell where it is', () => {
  expect(moved('a', false, { row: 1, column: 1 }, SIZE)).toEqual({ handled: false, to: { row: 1, column: 1 } });
  expect(moved('ArrowDown', false, { row: 1, column: 1 }, { ...SIZE, columns: 0 })).toEqual({ handled: false, to: { row: 1, column: 1 } });
});
