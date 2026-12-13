import { describe, expect, test } from 'vitest';
import { renderedOf, revealOffset, windowOf } from './window.ts';

const SCROLL = { count: 30_000, rowHeight: 21, offset: 0, viewport: 210, overscan: 5 };

describe('windowOf', () => {
  test.each([
    ['the top of a long list', SCROLL, { kind: 'rows', first: 0, last: 14 }],
    ['the middle, widened on both sides', { ...SCROLL, offset: 21 * 15_000 }, { kind: 'rows', first: 14_995, last: 15_014 }],
    ['a row cut by the viewport counts', { ...SCROLL, offset: 21 * 100 + 10 }, { kind: 'rows', first: 95, last: 115 }],
    ['the end, kept inside the list', { ...SCROLL, offset: 21 * 29_995 }, { kind: 'rows', first: 29_990, last: 29_999 }],
    ['a list shorter than the viewport', { ...SCROLL, count: 3 }, { kind: 'rows', first: 0, last: 2 }],
    ['an offset past the end', { ...SCROLL, count: 3, offset: 9_999 }, { kind: 'rows', first: 2, last: 2 }],
    ['no rows', { ...SCROLL, count: 0 }, { kind: 'empty' }],
    ['a viewport not measured yet', { ...SCROLL, viewport: 0 }, { kind: 'empty' }],
  ] as const)('%s', (_, scroll, range) => {
    expect(windowOf(scroll)).toEqual(range);
  });
});

describe('renderedOf', () => {
  const range = { kind: 'rows', first: 10, last: 12 } as const;
  test('adds the focused row when it lies outside the window, in order', () => {
    expect([renderedOf(range, 11, 100), renderedOf(range, 2, 100), renderedOf(range, 50, 100)]).toEqual([
      [10, 11, 12],
      [2, 10, 11, 12],
      [10, 11, 12, 50],
    ]);
  });
  test('keeps only rows of the list', () => {
    expect([renderedOf(range, 100, 100), renderedOf({ kind: 'empty' }, 0, 1), renderedOf({ kind: 'empty' }, 0, 0)]).toEqual([[10, 11, 12], [0], []]);
  });
});

test('revealOffset scrolls a row into view by the least, and leaves a row in view alone', () => {
  expect([revealOffset(5, 21, 210, 210), revealOffset(25, 21, 210, 210), revealOffset(12, 21, 210, 210)]).toEqual([105, 336, 210]);
});
