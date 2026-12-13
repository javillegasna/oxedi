import { expect, test } from 'vitest';
import type { Cell, Rows } from '../../ports/queries.ts';
import { ShapeError } from '../reads.ts';
import { LOOPS_SQL, decodeLoops } from './edges.ts';

const COLUMNS = ['name', 'ordinal', 'first', 'last', 'parent_loop', 'parent_ordinal'];
const rows = (...cells: (readonly Cell[])[]): Rows => ({ columns: COLUMNS, rows: cells });

test('the loops read joins the built segments and edges tables in the temp catalog, outer loops first', () => {
  expect(LOOPS_SQL).toContain('FROM temp.oxedi_segments s LEFT JOIN temp.oxedi_edges e');
  expect(LOOPS_SQL).toMatch(/ORDER BY first, last DESC$/);
});

test('a loop without a parent is a root, a depth is one more than its parent, and a parent spans the loops it holds', () => {
  const loops = decodeLoops(
    rows(['interchange', 1n, 0n, 9n, null, null], ['group', 1n, 1n, 8n, 'interchange', 1n], ['A', 1n, 2n, 2n, 'group', 1n], ['B', 4n, 3n, 6n, 'A', 1n]),
  );
  expect(loops.map(({ name, ordinal, depth, parent, first, last }) => [name, ordinal, depth, parent, first, last])).toEqual([
    ['interchange', 1, 0, { kind: 'root' }, 0, 9],
    ['group', 1, 1, { kind: 'loop', index: 0 }, 1, 8],
    ['A', 1, 2, { kind: 'loop', index: 1 }, 2, 6],
    ['B', 4, 3, { kind: 'loop', index: 2 }, 3, 6],
  ]);
});

test('a loop that comes before its parent, a missing column or a text ordinal is refused', () => {
  expect(() => decodeLoops(rows(['A', 1n, 2n, 2n, 'group', 1n]))).toThrow(ShapeError);
  expect(() => decodeLoops(rows(['A', 1n, 2n, 2n, 'group', 1n]))).toThrow('loops: loop A#1 is before its parent group, expected after it');
  expect(() => decodeLoops({ columns: COLUMNS.slice(1), rows: [[1n, 0n, 0n, null, null]] })).toThrow('column "name" is not among');
  expect(() => decodeLoops(rows(['interchange', '1', 0n, 0n, null, null]))).toThrow('column "ordinal" is a string');
});
