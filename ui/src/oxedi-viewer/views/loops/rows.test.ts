import { expect, test } from 'vitest';
import { nameOf, treeItemOf } from './rows.ts';
import type { TreeRow } from './tree.ts';

const place = { depth: 2, position: 3, siblings: 5, parent: { kind: 'root' } } as const;

test('a loop is named by its name and its ordinal across the file, as the engine names it', () => {
  expect(nameOf({ name: '2100', ordinal: 611, depth: 4, parent: { kind: 'root' }, first: 0, last: 1 })).toBe('2100#611');
});

test("a row's place reads as a 1-based level, its place among its siblings, and whether a loop with children is open", () => {
  const rows: readonly TreeRow[] = [
    { kind: 'loop', loop: 0, open: true, count: 2, place },
    { kind: 'loop', loop: 1, open: false, count: 2, place },
    { kind: 'loop', loop: 2, open: true, count: 0, place },
    { kind: 'segment', segment: 9, place },
  ];
  expect(rows.map(treeItemOf)).toEqual(
    ['open', 'closed', 'leaf', 'leaf'].map((expanded) => ({ level: 3, position: 3, siblings: 5, expanded })),
  );
});
