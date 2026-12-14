// The overview bar's model as pure functions: each row's coverage and the starts, once per data in
// O(segments + spans); then per frame the bins, the spans and the marks in a window, and zoom and pan.
import type { Level } from '../ox-level-mark/ox-level-mark.ts';

/** A stretch of segments (0-based, both ends included) with its label. */
export interface OverviewSpan {
  readonly first: number;
  readonly last: number;
  readonly label: string;
}

/** One row of the bar: a level, what it holds, and its spans, disjoint and in order. */
export interface OverviewRow {
  readonly level: Level;
  readonly label: string;
  readonly spans: readonly OverviewSpan[];
}

/** A mark at a segment, such as a finding there, with its label. */
export interface OverviewMark {
  readonly segment: number;
  readonly label: string;
}

/** A boundary at a segment: a major one (drawn as a line) or a minor one (a thin tick). */
export interface OverviewTick {
  readonly segment: number;
  readonly kind: 'major' | 'minor';
  readonly label: string;
}

/** The segments the bar shows: from `first` (0-based), `count` of them. */
export interface OverviewWindow {
  readonly first: number;
  readonly count: number;
}

/** A segment the bar points at: none, or one (0-based). */
export type OverviewPoint = { readonly kind: 'none' } | { readonly kind: 'segment'; readonly segment: number };

/** A stretch the bar brackets: none, or segments `first` to `last` (0-based, both included). */
export type OverviewRange = { readonly kind: 'none' } | { readonly kind: 'range'; readonly first: number; readonly last: number };

/** A row ready to draw: its spans, and the prefix sum of its covered segments (`total + 1` long). */
export interface PreparedRow {
  readonly row: OverviewRow;
  readonly covered: Int32Array;
}

/** The data ready to draw, once per data. */
export interface Prepared {
  readonly total: number;
  readonly rows: readonly PreparedRow[];
  readonly marks: readonly OverviewMark[];
  readonly ticks: readonly OverviewTick[];
  /** Every span's first segment, sorted, for moves to the next start. */
  readonly starts: Int32Array;
}

const clampIndex = (value: number, total: number): number => Math.min(Math.max(Math.trunc(value), 0), Math.max(total - 1, 0));

// A difference array marks where coverage starts and stops; one pass turns it into the prefix sum.
function coverageOf(spans: readonly OverviewSpan[], total: number): Int32Array {
  const change = new Int32Array(total + 1);
  for (const { first, last } of spans) {
    const [open, close] = [clampIndex(first, total), clampIndex(last, total) + 1];
    change[open] = (change[open] ?? 0) + 1;
    change[close] = (change[close] ?? 0) - 1;
  }
  const covered = new Int32Array(total + 1);
  let open = 0;
  for (let at = 0; at < total; at += 1) {
    open += change[at] ?? 0;
    covered[at + 1] = (covered[at] ?? 0) + (open > 0 ? 1 : 0);
  }
  return covered;
}

/** The data ready to draw: O(total + spans + marks log marks), once per data. */
export function prepare(total: number, rows: readonly OverviewRow[], marks: readonly OverviewMark[], ticks: readonly OverviewTick[]): Prepared {
  const starts = Int32Array.from(rows.flatMap(({ spans }) => spans.map(({ first }) => first))).sort();
  return {
    total,
    rows: rows.map((row) => ({ row, covered: coverageOf(row.spans, total) })),
    marks: [...marks].sort((a, b) => a.segment - b.segment),
    ticks: [...ticks].sort((a, b) => a.segment - b.segment),
    starts,
  };
}

/** The window over all of a file of `total` segments. */
export const wholeOf = (total: number): OverviewWindow => ({ first: 0, count: Math.max(total, 1) });

/** `window` kept inside the file and at least `least` segments wide (as many as the file has, if fewer). */
export function clampWindow({ first, count }: OverviewWindow, total: number, least: number): OverviewWindow {
  const width = Math.min(Math.max(Math.round(count), Math.min(least, total), 1), Math.max(total, 1));
  return { first: Math.min(Math.max(Math.round(first), 0), Math.max(total - width, 0)), count: width };
}

/** The window `factor` times as wide (under 1 zooms in), keeping `anchor` at the same place in it. */
export function zoom(window: OverviewWindow, factor: number, anchor: number, total: number, least: number): OverviewWindow {
  const count = window.count * factor;
  const share = window.count === 0 ? 0 : (anchor - window.first) / window.count;
  return clampWindow({ first: anchor - share * count, count }, total, least);
}

/** The window moved by `delta` segments. */
export const pan = (window: OverviewWindow, delta: number, total: number, least: number): OverviewWindow =>
  clampWindow({ first: window.first + delta, count: window.count }, total, least);

/** The segment at pixel `x` of a strip `width` pixels wide showing `window`. */
export const segmentAt = (x: number, { first, count }: OverviewWindow, width: number): number => first + Math.floor((Math.min(Math.max(x, 0), width - 1) * count) / width);

/** The pixel where `segment` starts in a strip `width` pixels wide showing `window`. */
export const xOf = (segment: number, { first, count }: OverviewWindow, width: number): number => ((segment - first) * width) / count;

/**
 * Each pixel's share (0 to 1) of segments inside the row's spans, written into `out` (one per pixel,
 * reused between frames): two lookups per pixel, O(width).
 */
export function fillBins({ covered }: PreparedRow, { first, count }: OverviewWindow, out: Float32Array): void {
  const width = out.length;
  for (let x = 0; x < width; x += 1) {
    const from = first + Math.floor((x * count) / width);
    const to = Math.max(first + Math.floor(((x + 1) * count) / width), from + 1);
    out[x] = ((covered[to] ?? 0) - (covered[from] ?? 0)) / (to - from);
  }
}

// The first index whose key is at least `value`, in a list sorted by that key.
function lowerBound<T>(list: readonly T[], value: number, key: (item: T) => number): number {
  let [low, high] = [0, list.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    const item = list[middle];
    if (item !== undefined && key(item) < value) low = middle + 1;
    else high = middle;
  }
  return low;
}

/** The spans of a row the window shows, as a range of indices: two binary searches, O(log spans). */
export function spansIn({ row }: PreparedRow, { first, count }: OverviewWindow): { readonly from: number; readonly to: number } {
  return { from: lowerBound(row.spans, first, (span) => span.last), to: lowerBound(row.spans, first + count, (span) => span.first) };
}

/** Bands when the spans in view leave at least `minimum` pixels each; otherwise the density of the row. */
export function modeOf(prepared: PreparedRow, window: OverviewWindow, width: number, minimum = 5): 'bands' | 'density' {
  const { from, to } = spansIn(prepared, window);
  return to - from <= width / minimum ? 'bands' : 'density';
}

/** Marks that fall within one pin's width, merged: where the pin sits, the range it covers and its marks. */
export interface Pin {
  readonly x: number;
  readonly first: number;
  readonly last: number;
  readonly marks: readonly OverviewMark[];
}

/** The pins of the marks in view, those closer than `pinWidth` pixels merged: O(log marks + marks in view). */
export function pinsOf(marks: readonly OverviewMark[], window: OverviewWindow, width: number, pinWidth: number): readonly Pin[] {
  const pins: { x: number; first: number; last: number; marks: OverviewMark[] }[] = [];
  const end = window.first + window.count;
  for (let at = lowerBound(marks, window.first, (mark) => mark.segment); at < marks.length; at += 1) {
    const mark = marks[at];
    if (mark === undefined || mark.segment >= end) break;
    const x = xOf(mark.segment, window, width);
    const last = pins.at(-1);
    if (last !== undefined && x - last.x < pinWidth) {
      last.marks.push(mark);
      last.last = mark.segment;
    } else pins.push({ x, first: mark.segment, last: mark.segment, marks: [mark] });
  }
  return pins;
}

/** The next start after `segment` (or before it, with `step` -1), or `segment` when there is none. */
export function nextStart(starts: Int32Array, segment: number, step: 1 | -1): number {
  let [low, high] = [0, starts.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if ((starts[middle] ?? 0) <= segment) low = middle + 1;
    else high = middle;
  }
  const at = step === 1 ? low : low - 1 - (starts[low - 1] === segment ? 1 : 0);
  return starts[at] ?? segment;
}
