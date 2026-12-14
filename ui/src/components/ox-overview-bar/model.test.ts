import { expect, test } from 'vitest';
import { clampWindow, fillBins, modeOf, nextStart, pan, pinsOf, prepare, segmentAt, spansIn, wholeOf, xOf, zoom } from './model.ts';
import type { OverviewRow } from './model.ts';

const row = (spans: readonly [number, number][]): OverviewRow => ({ level: 'loop-1', label: 'L', spans: spans.map(([first, last]) => ({ first, last, label: `L#${first}` })) });

test('a row covers its spans, and a pixel holds the share of its segments that are covered', () => {
  const prepared = prepare(10, [row([[2, 4], [7, 7]])], [], []);
  const out = new Float32Array(5);
  fillBins(prepared.rows[0] ?? expect.unreachable('no row'), wholeOf(10), out);
  expect([...out]).toEqual([0, 1, 0.5, 0.5, 0]);
  const zoomed = new Float32Array(4);
  fillBins(prepared.rows[0] ?? expect.unreachable('no row'), { first: 3, count: 2 }, zoomed);
  expect([...zoomed]).toEqual([1, 1, 1, 1]);
});

test('the spans in view come from two searches, and a crowded row draws its density', () => {
  const prepared = prepare(100, [row([[0, 9], [10, 19], [20, 29], [30, 39]])], [], []);
  const only = prepared.rows[0] ?? expect.unreachable('no row');
  expect([spansIn(only, { first: 15, count: 10 }), spansIn(only, { first: 40, count: 60 })]).toEqual([{ from: 1, to: 3 }, { from: 4, to: 4 }]);
  expect([modeOf(only, wholeOf(100), 20), modeOf(only, wholeOf(100), 10)]).toEqual(['bands', 'density']);
});

test('zoom keeps its anchor in place, pan and clamp keep the window inside the file and at its least width', () => {
  expect(zoom(wholeOf(1000), 0.5, 500, 1000, 10)).toEqual({ first: 250, count: 500 });
  expect(zoom({ first: 0, count: 20 }, 0.1, 0, 1000, 10)).toEqual({ first: 0, count: 10 });
  expect([pan({ first: 900, count: 100 }, 50, 1000, 10), pan({ first: 10, count: 100 }, -50, 1000, 10)]).toEqual([{ first: 900, count: 100 }, { first: 0, count: 100 }]);
  expect([clampWindow({ first: 5, count: 4000 }, 1000, 10), clampWindow({ first: 0, count: 1 }, 3, 10)]).toEqual([{ first: 0, count: 1000 }, { first: 0, count: 3 }]);
  expect([segmentAt(50, { first: 100, count: 200 }, 100), xOf(150, { first: 100, count: 200 }, 100)]).toEqual([200, 25]);
});

test('marks closer than a pin merge into one pin with their range, and only those in view count', () => {
  const marks = prepare(1000, [], [{ segment: 10, label: 'a' }, { segment: 900, label: 'd' }, { segment: 12, label: 'b' }, { segment: 500, label: 'c' }], []).marks;
  expect(pinsOf(marks, wholeOf(1000), 1000, 14).map(({ first, last, marks: inside }) => [first, last, inside.length])).toEqual([[10, 12, 2], [500, 500, 1], [900, 900, 1]]);
  expect(pinsOf(marks, { first: 400, count: 200 }, 1000, 14).map(({ first }) => first)).toEqual([500]);
});

test('the next and previous start of any row, or the segment itself past the ends', () => {
  const { starts } = prepare(100, [row([[0, 9], [20, 29]]), row([[5, 6], [40, 41]])], [], []);
  expect([nextStart(starts, 6, 1), nextStart(starts, 20, -1), nextStart(starts, 5, -1), nextStart(starts, 40, 1), nextStart(starts, 0, -1)]).toEqual([20, 5, 0, 40, 0]);
});

// Wraps a list or typed array so that every read of an element is counted.
function counted<T extends object>(target: T): { readonly list: T; readonly reads: () => number } {
  let reads = 0;
  const list = new Proxy(target, {
    get: (inner, key) => {
      if (typeof key === 'string' && /^\d+$/.test(key)) reads += 1;
      return Reflect.get(inner, key, inner);
    },
  });
  return { list, reads: () => reads };
}

// One loop of 9 segments every 10, and a mark every 15 segments, over a file of `total` segments.
function frameReads(total: number) {
  const loops: [number, number][] = Array.from({ length: total / 10 }, (_, at) => [at * 10, at * 10 + 8]);
  const marks = Array.from({ length: total / 15 }, (_, at) => ({ segment: at * 15, label: 'm' }));
  const prepared = prepare(total, [row(loops)], marks, []);
  const only = prepared.rows[0] ?? expect.unreachable('no row');
  const [covered, spans, sorted] = [counted(only.covered), counted(only.row.spans), counted(prepared.marks)];
  const watched = { row: { ...only.row, spans: spans.list }, covered: covered.list };
  const window = { first: total / 2 - 750, count: 1500 };
  fillBins(watched, window, new Float32Array(1200));
  const fill = covered.reads();
  spansIn(watched, window);
  const pins = pinsOf(sorted.list, window, 1200, 14);
  return { fill, spans: spans.reads(), marks: sorted.reads(), pins: pins.length, logSpans: Math.ceil(Math.log2(loops.length + 1)), logMarks: Math.ceil(Math.log2(marks.length + 1)) };
}

test('a frame reads two prefix sums per pixel, whatever the file, and searches the spans and marks it does not show', () => {
  const [small, large] = [frameReads(3000), frameReads(300_000)];
  expect([small.fill, large.fill]).toEqual([2400, 2400]);
  expect(small.pins).toBe(large.pins);
  for (const reads of [small, large]) {
    expect(reads.spans).toBeLessThanOrEqual(2 * reads.logSpans);
    // A binary search to the first mark in view, then each mark in view and the one that ends the walk.
    expect(reads.marks).toBeLessThanOrEqual(reads.logMarks + 1500 / 15 + 1);
  }
});

test('fillBins writes one share per pixel of the buffer it is given and returns nothing', () => {
  const prepared = prepare(10, [row([[0, 9]])], [], []);
  const out = new Float32Array(7).fill(-1);
  expect(fillBins(prepared.rows[0] ?? expect.unreachable('no row'), wholeOf(10), out)).toBeUndefined();
  expect([...out]).toEqual([1, 1, 1, 1, 1, 1, 1]);
});
