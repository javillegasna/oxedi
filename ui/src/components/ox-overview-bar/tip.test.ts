import { expect, test } from 'vitest';
import { prepare } from './model.ts';
import { tipOf } from './tip.ts';

const prepared = prepare(
  100,
  [
    { level: 'transaction', label: 'transaction', spans: [{ first: 0, last: 99, label: 'transaction#1' }] },
    { level: 'loop-1', label: 'depth 1', spans: [10, 20, 30].map((first) => ({ first, last: first + 5, label: `L#${first}` })) },
  ],
  [{ segment: 12, label: 'SNIP 2 · TypeMismatch' }, { segment: 13, label: 'SNIP 3 · BalanceMismatch' }],
  [],
);

test('a pixel says its segments, each row there, and the marks of the pin under it', () => {
  expect(tipOf(prepared, { first: 0, count: 100 }, 100, 12)).toEqual({
    first: 12,
    last: 12,
    rows: [
      { level: 'transaction', label: 'transaction', text: 'transaction#1' },
      { level: 'loop-1', label: 'depth 1', text: 'L#10' },
    ],
    marks: ['SNIP 2 · TypeMismatch', 'SNIP 3 · BalanceMismatch'],
  });
});

test('a wide pixel counts the spans it covers, and a pixel far from a pin has no mark', () => {
  expect(tipOf(prepared, { first: 0, count: 100 }, 2, 0)).toMatchObject({ first: 0, last: 49, rows: [{ text: 'transaction#1' }, { text: '3 spans, L#10 to L#30' }] });
  expect(tipOf(prepared, { first: 0, count: 100 }, 100, 60).marks).toEqual([]);
});
