// The Loops view's tree as pure functions: the loops and the file's segments as nodes built once
// per file, the flat list of visible rows rebuilt on each expand, collapse or reveal, and the
// moves of the tree's keys.
import type { LoopRow } from '../../../engine/index.ts';

/** A child of a node: a loop, or a run of the node's own segments (0-based, both included). */
export type Child = { readonly kind: 'loop'; readonly loop: number } | { readonly kind: 'segments'; readonly first: number; readonly last: number };

/** The loops with the children of each in file order; the roots hold the loops with no parent and any piece outside them. */
export interface Tree {
  readonly loops: readonly LoopRow[];
  readonly roots: readonly Child[];
  readonly children: readonly (readonly Child[])[];
  /** Per loop, its child loops plus its own segments. */
  readonly counts: readonly number[];
}

const sizeOf = (child: Child): number => (child.kind === 'loop' ? 1 : child.last - child.first + 1);

// The child loops of a span with its own segments in the gaps between them, in file order.
function interleave(loops: readonly LoopRow[], inner: readonly number[], first: number, last: number): Child[] {
  const children: Child[] = [];
  let next = first;
  for (const loop of inner) {
    const at = loops[loop];
    if (at === undefined) continue;
    if (at.first > next) children.push({ kind: 'segments', first: next, last: at.first - 1 });
    children.push({ kind: 'loop', loop });
    next = at.last + 1;
  }
  if (next <= last) children.push({ kind: 'segments', first: next, last });
  return children;
}

/** The tree of `loops` over a file of `total` segments: O(loops), once per file. */
export function treeOf(loops: readonly LoopRow[], total: number): Tree {
  const inner: number[][] = loops.map(() => []);
  const roots: number[] = [];
  loops.forEach((loop, at) => (loop.parent.kind === 'root' ? roots : (inner[loop.parent.index] ?? [])).push(at));
  const children = loops.map((loop, at) => interleave(loops, inner[at] ?? [], loop.first, loop.last));
  const counts = children.map((list) => list.reduce((sum, child) => sum + sizeOf(child), 0));
  return { loops, roots: interleave(loops, roots, 0, total - 1), children, counts };
}

/** A visible row: a loop with its child count and whether it is open, or a segment. */
export type TreeRow =
  | { readonly kind: 'loop'; readonly loop: number; readonly open: boolean; readonly count: number; readonly place: Place }
  | { readonly kind: 'segment'; readonly segment: number; readonly place: Place };

/** Where a row sits: its depth (0 at the roots), its 1-based position among its siblings, their number, and its parent row. */
export interface Place {
  readonly depth: number;
  readonly position: number;
  readonly siblings: number;
  readonly parent: { readonly kind: 'root' } | { readonly kind: 'row'; readonly index: number };
}

/** The first segment a row stands for. */
export const startOf = (tree: Tree, row: TreeRow): number => (row.kind === 'segment' ? row.segment : (tree.loops[row.loop]?.first ?? 0));

/**
 * The segments the rows `first` to `last` stand for: from the first row's first segment to the last
 * row's last; an open loop's segments are its rows below, so as the last row it stands for its first
 * only. With collapsed loops a few rows can stand for most of the file.
 */
export function segmentsOf(tree: Tree, rows: readonly TreeRow[], first: number, last: number): { readonly first: number; readonly last: number } {
  const [top, bottom] = [rows[first], rows[last]];
  return { first: top === undefined ? 0 : startOf(tree, top), last: bottom === undefined ? 0 : endOf(tree, bottom) };
}

// A closed loop stands for all its segments; an open one, whose segments are the rows below it, for its first.
const endOf = (tree: Tree, row: TreeRow): number => (row.kind === 'loop' && !row.open ? (tree.loops[row.loop]?.last ?? 0) : startOf(tree, row));

/** The visible rows when the loops in `closed` are collapsed: O(visible rows), each expand, collapse or reveal. */
export function visibleRows(tree: Tree, closed: ReadonlySet<number>): readonly TreeRow[] {
  const rows: TreeRow[] = [];
  const walk = (list: readonly Child[], depth: number, parent: Place['parent']): void => {
    const siblings = list.reduce((sum, child) => sum + sizeOf(child), 0);
    let position = 0;
    for (const child of list) {
      if (child.kind === 'segments') {
        for (let segment = child.first; segment <= child.last; segment += 1) {
          position += 1;
          rows.push({ kind: 'segment', segment, place: { depth, position, siblings, parent } });
        }
        continue;
      }
      position += 1;
      const open = !closed.has(child.loop);
      const index = rows.length;
      rows.push({ kind: 'loop', loop: child.loop, open, count: tree.counts[child.loop] ?? 0, place: { depth, position, siblings, parent } });
      if (open) walk(tree.children[child.loop] ?? [], depth + 1, { kind: 'row', index });
    }
  };
  walk(tree.roots, 0, { kind: 'root' });
  return rows;
}

/** The loops collapsed when a file opens: every loop below the transactions (depth 3 and deeper) that holds anything. */
export const belowTransactions = (tree: Tree): ReadonlySet<number> =>
  new Set(tree.loops.flatMap((loop, at) => (loop.depth >= 3 && (tree.counts[at] ?? 0) > 0 ? [at] : [])));

/** `closed` without the loops that hold `segment`: O(depth × log children), by a binary search per level. */
export function reveal(tree: Tree, closed: ReadonlySet<number>, segment: number): ReadonlySet<number> {
  const open = new Set(closed);
  let list = tree.roots;
  for (;;) {
    const holder = holderOf(tree, list, segment);
    if (holder === undefined) return open;
    open.delete(holder);
    list = tree.children[holder] ?? [];
  }
}

// The child loop of `list` that holds `segment`: the last child starting at or before it, when it reaches it.
function holderOf(tree: Tree, list: readonly Child[], segment: number): number | undefined {
  let [low, high] = [0, list.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    const child = list[middle];
    if (child !== undefined && (child.kind === 'loop' ? (tree.loops[child.loop]?.first ?? 0) : child.first) <= segment) low = middle + 1;
    else high = middle;
  }
  const child = list[low - 1];
  return child?.kind === 'loop' && (tree.loops[child.loop]?.last ?? -1) >= segment ? child.loop : undefined;
}

/** The row that shows `segment`: its own row, or the collapsed loop that holds it; O(log rows). */
export function rowOf(tree: Tree, rows: readonly TreeRow[], segment: number): number {
  let [low, high] = [0, rows.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    const row = rows[middle];
    if (row !== undefined && startOf(tree, row) <= segment) low = middle + 1;
    else high = middle;
  }
  return Math.max(low - 1, 0);
}

/** What a key does at a row: move the focus, open or close a loop, or nothing. */
export type Move =
  | { readonly kind: 'focus'; readonly index: number }
  | { readonly kind: 'open' | 'close'; readonly loop: number }
  | { readonly kind: 'none' };

const NONE: Move = { kind: 'none' };
const focus = (rows: readonly TreeRow[], index: number): Move => ({ kind: 'focus', index: Math.min(Math.max(index, 0), rows.length - 1) });

// Right opens a closed loop and enters an open one; Left closes an open loop and leaves anything else.
function sideways(rows: readonly TreeRow[], at: number, key: 'ArrowRight' | 'ArrowLeft'): Move {
  const row = rows[at];
  if (row === undefined) return NONE;
  if (key === 'ArrowRight') return row.kind !== 'loop' || row.count === 0 ? NONE : row.open ? focus(rows, at + 1) : { kind: 'open', loop: row.loop };
  if (row.kind === 'loop' && row.open && row.count > 0) return { kind: 'close', loop: row.loop };
  return row.place.parent.kind === 'row' ? focus(rows, row.place.parent.index) : NONE;
}

/** The move of the APG tree's `key` at row `at`, `page` rows for Page Up and Page Down: O(1). */
export function move(rows: readonly TreeRow[], at: number, key: string, page: number): Move {
  switch (key) {
    case 'ArrowDown':
      return focus(rows, at + 1);
    case 'ArrowUp':
      return focus(rows, at - 1);
    case 'PageDown':
      return focus(rows, at + page);
    case 'PageUp':
      return focus(rows, at - page);
    case 'Home':
      return focus(rows, 0);
    case 'End':
      return focus(rows, rows.length - 1);
    case 'ArrowRight':
    case 'ArrowLeft':
      return sideways(rows, at, key);
    default:
      return NONE;
  }
}

/** The next loop row after `at`, wrapping, whose name starts with `typed`: one pass over the rows per key. */
export function typeAhead(tree: Tree, rows: readonly TreeRow[], at: number, typed: string): Move {
  const prefix = typed.toLowerCase();
  for (let step = 1; step <= rows.length; step += 1) {
    const index = (at + step) % rows.length;
    const row = rows[index];
    if (row?.kind === 'loop' && (tree.loops[row.loop]?.name.toLowerCase().startsWith(prefix) ?? false)) return { kind: 'focus', index };
  }
  return NONE;
}
