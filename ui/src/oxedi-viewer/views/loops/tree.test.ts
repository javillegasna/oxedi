import { describe, expect, test } from 'vitest';
import type { LoopRow } from '../../../engine/index.ts';
import { belowTransactions, move, reveal, rowOf, segmentsOf, treeOf, typeAhead, visibleRows } from './tree.ts';
import type { TreeRow } from './tree.ts';

const loop = (name: string, depth: number, parent: number | 'root', first: number, last: number): LoopRow => ({
  name,
  ordinal: 1,
  depth,
  parent: parent === 'root' ? { kind: 'root' } : { kind: 'loop', index: parent },
  first,
  last,
});
// An envelope over segments 0 to 9 with a piece after it; A holds B, whose own segment comes before C's.
const LOOPS = [
  loop('interchange', 0, 'root', 0, 9),
  loop('group', 1, 0, 1, 8),
  loop('transaction', 2, 1, 2, 7),
  loop('A', 3, 2, 3, 6),
  loop('B', 4, 3, 4, 6),
  loop('C', 5, 4, 5, 6),
];
const TREE = treeOf(LOOPS, 11);
const label = (row: TreeRow): string => (row.kind === 'loop' ? `${LOOPS[row.loop]?.name}${row.open ? '' : '+'}` : String(row.segment));

describe('the tree', () => {
  test('gives each loop its own segments between its child loops, and the roots any piece outside the loops', () => {
    expect(TREE.roots).toEqual([{ kind: 'loop', loop: 0 }, { kind: 'segments', first: 10, last: 10 }]);
    expect(TREE.children[0]).toEqual([{ kind: 'segments', first: 0, last: 0 }, { kind: 'loop', loop: 1 }, { kind: 'segments', first: 9, last: 9 }]);
    expect(TREE.counts).toEqual([3, 3, 3, 2, 2, 2]);
  });

  test('lists the visible rows in file order, with depth, position among siblings and parent row', () => {
    const rows = visibleRows(TREE, new Set());
    expect(rows.map(label)).toEqual(['interchange', '0', 'group', '1', 'transaction', '2', 'A', '3', 'B', '4', 'C', '5', '6', '7', '8', '9', '10']);
    expect(rows[6]).toEqual({ kind: 'loop', loop: 3, open: true, count: 2, place: { depth: 3, position: 2, siblings: 3, parent: { kind: 'row', index: 4 } } });
    expect(rows.at(-1)?.place).toEqual({ depth: 0, position: 2, siblings: 2, parent: { kind: 'root' } });
  });

  test('hides what a collapsed loop holds, and a file opens collapsed below its transactions', () => {
    expect(visibleRows(TREE, belowTransactions(TREE)).map(label)).toEqual(['interchange', '0', 'group', '1', 'transaction', '2', 'A+', '7', '8', '9', '10']);
  });

  test('reveals a segment by opening the loops that hold it, and finds its row or the collapsed loop over it', () => {
    const closed = belowTransactions(TREE);
    expect([...reveal(TREE, closed, 5)]).toEqual([]);
    expect([...reveal(TREE, closed, 3)]).toEqual([4, 5]);
    const rows = visibleRows(TREE, closed);
    expect([rowOf(TREE, rows, 5), rowOf(TREE, rows, 8), rowOf(TREE, rows, 10)]).toEqual([6, 8, 10]);
  });
});

test('rows in view stand for the segments from the first row to the last, a closed loop for all of its own', () => {
  const closed = belowTransactions(TREE);
  const rows = visibleRows(TREE, closed);
  expect([segmentsOf(TREE, rows, 0, 3), segmentsOf(TREE, rows, 4, 6), segmentsOf(TREE, rows, 6, 10)]).toEqual([
    { first: 0, last: 1 },
    { first: 2, last: 6 },
    { first: 3, last: 10 },
  ]);
});

describe('the keys', () => {
  const rows = visibleRows(TREE, new Set([4]));
  test('move by row, by page and to the ends, never past them', () => {
    expect(['ArrowDown', 'ArrowUp', 'PageDown', 'PageUp', 'Home', 'End', 'Enter'].map((key) => move(rows, 2, key, 5))).toEqual([
      { kind: 'focus', index: 3 },
      { kind: 'focus', index: 1 },
      { kind: 'focus', index: 7 },
      { kind: 'focus', index: 0 },
      { kind: 'focus', index: 0 },
      { kind: 'focus', index: rows.length - 1 },
      { kind: 'none' },
    ]);
  });

  test('Right opens a closed loop and enters an open one; Left closes an open loop and goes up from anything else', () => {
    expect(rows.map(label).slice(6, 9)).toEqual(['A', '3', 'B+']);
    expect([move(rows, 8, 'ArrowRight', 1), move(rows, 6, 'ArrowRight', 1), move(rows, 7, 'ArrowRight', 1)]).toEqual([
      { kind: 'open', loop: 4 },
      { kind: 'focus', index: 7 },
      { kind: 'none' },
    ]);
    expect([move(rows, 6, 'ArrowLeft', 1), move(rows, 7, 'ArrowLeft', 1), move(rows, 0, 'ArrowLeft', 1)]).toEqual([
      { kind: 'close', loop: 3 },
      { kind: 'focus', index: 6 },
      { kind: 'close', loop: 0 },
    ]);
  });

  test('type-ahead finds the next loop by its name, wrapping, and nothing when no name starts so', () => {
    expect([typeAhead(TREE, rows, 6, 'gr'), typeAhead(TREE, rows, 0, 'b'), typeAhead(TREE, rows, 0, 'zz')]).toEqual([
      { kind: 'focus', index: 2 },
      { kind: 'focus', index: 8 },
      { kind: 'none' },
    ]);
  });
});

test('30,000 segments in 3,000 loops build and flatten fully open in linear time', () => {
  const big: LoopRow[] = [loop('interchange', 0, 'root', 0, 29_999), loop('group', 1, 0, 1, 29_998), loop('transaction', 2, 1, 2, 29_997)];
  for (let first = 3; first + 9 <= 29_996; first += 10) big.push(loop('L', 3, 2, first, first + 9));
  const tree = treeOf(big, 30_000);
  const started = performance.now();
  const rows = visibleRows(tree, new Set());
  expect([rows.length, rowOf(tree, rows, 29_999)]).toEqual([30_000 + big.length, rows.length - 1]);
  expect(performance.now() - started).toBeLessThan(200);
});
