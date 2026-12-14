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

test('a frame of 30,000 segments and 3,000 loops on seven rows costs less than a few milliseconds', () => {
  const loops: [number, number][] = Array.from({ length: 3000 }, (_, at) => [at * 10, at * 10 + 8]);
  const prepared = prepare(30_000, Array.from({ length: 7 }, () => row(loops)), Array.from({ length: 2000 }, (_, at) => ({ segment: at * 15, label: 'm' })), []);
  const out = new Float32Array(1200);
  const started = performance.now();
  for (let frame = 0; frame < 10; frame += 1) {
    const window = { first: frame * 100, count: 30_000 - frame * 200 };
    for (const each of prepared.rows) {
      fillBins(each, window, out);
      modeOf(each, window, out.length);
    }
    pinsOf(prepared.marks, window, out.length, 14);
  }
  expect((performance.now() - started) / 10).toBeLessThan(5);
});
