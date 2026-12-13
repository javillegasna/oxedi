// The rows a virtual list renders: those the viewport shows, a few more on each side, and the row
// that holds focus when it has scrolled away.

/** Indexes are 0-based; `last` is included. */
export type Range = { readonly kind: 'empty' } | { readonly kind: 'rows'; readonly first: number; readonly last: number };

export interface Scroll {
  /** Rows in the list. */
  readonly count: number;
  /** In pixels, every row the same. */
  readonly rowHeight: number;
  /** In pixels, from the top of the first row. */
  readonly offset: number;
  /** The viewport's height, in pixels. */
  readonly viewport: number;
  /** Rows rendered beyond each edge of the viewport. */
  readonly overscan: number;
}

const clamp = (value: number, low: number, high: number): number => Math.min(Math.max(value, low), high);

/** The rows the viewport shows, widened by `overscan` on each side and kept inside the list. */
export function windowOf({ count, rowHeight, offset, viewport, overscan }: Scroll): Range {
  if (count <= 0 || rowHeight <= 0 || viewport <= 0) return { kind: 'empty' };
  const top = Math.floor(Math.max(offset, 0) / rowHeight);
  const bottom = Math.ceil((Math.max(offset, 0) + viewport) / rowHeight) - 1;
  const first = clamp(top - overscan, 0, count - 1);
  return { kind: 'rows', first, last: clamp(bottom + overscan, first, count - 1) };
}

/** The indexes to render: the window's, and `kept` (the focused row) when it lies outside, in order. */
export function renderedOf(range: Range, kept: number, count: number): readonly number[] {
  if (range.kind === 'empty') return kept >= 0 && kept < count ? [kept] : [];
  const inside = Array.from({ length: range.last - range.first + 1 }, (_, at) => range.first + at);
  if (kept < 0 || kept >= count || (kept >= range.first && kept <= range.last)) return inside;
  return kept < range.first ? [kept, ...inside] : [...inside, kept];
}

/** The offset that brings row `index` into a viewport at `offset`, or `offset` when it is already in view. */
export function revealOffset(index: number, rowHeight: number, offset: number, viewport: number): number {
  const top = index * rowHeight;
  if (top < offset) return top;
  if (top + rowHeight > offset + viewport) return top + rowHeight - viewport;
  return offset;
}
