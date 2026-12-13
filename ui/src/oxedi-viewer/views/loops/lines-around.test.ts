import { expect, test } from 'vitest';
import { AROUND, aroundOf } from './lines-around.ts';

test('the lines around a segment are four on each side, cut at the file ends', () => {
  expect([aroundOf(10, 100), aroundOf(1, 100), aroundOf(98, 100), aroundOf(0, 1)]).toEqual([
    { first: 10 - AROUND, last: 10 + AROUND },
    { first: 0, last: 5 },
    { first: 94, last: 99 },
    { first: 0, last: 0 },
  ]);
});
