import { expect, test } from 'vitest';
import { keyAction } from './keys.ts';
import { prepare } from './model.ts';

const prepared = prepare(
  100,
  [{ level: 'loop-1', label: 'L', spans: [{ first: 10, last: 19, label: 'a' }, { first: 40, last: 49, label: 'b' }] }],
  [],
  [{ segment: 30, kind: 'minor', label: 'T 2' }, { segment: 70, kind: 'minor', label: 'T 3' }],
);
const at = (segment: number) => ({ kind: 'segment', segment }) as const;
const whole = { first: 0, count: 100 };

test('the arrows move one segment, with Shift to the next start; Page keys by boundary; Home and End to the ends', () => {
  const keys: readonly [string, boolean][] = [['ArrowRight', false], ['ArrowLeft', false], ['ArrowRight', true], ['ArrowLeft', true], ['PageDown', false], ['PageUp', false], ['Home', false], ['End', false]];
  expect(keys.map(([key, shift]) => keyAction(key, shift, at(35), whole, prepared, 10))).toEqual(
    [36, 34, 40, 10, 70, 30, 0, 99].map((segment) => ({ kind: 'pick', segment })),
  );
  expect([keyAction('ArrowLeft', false, at(0), whole, prepared, 10), keyAction('ArrowRight', false, { kind: 'none' }, { first: 50, count: 20 }, prepared, 10)]).toEqual([
    { kind: 'pick', segment: 0 },
    { kind: 'pick', segment: 51 },
  ]);
});

test('plus and minus zoom around the cursor, 0 shows the whole file, other keys do nothing', () => {
  expect([keyAction('+', false, at(50), whole, prepared, 10), keyAction('-', false, at(50), { first: 25, count: 50 }, prepared, 10), keyAction('0', false, at(50), { first: 25, count: 50 }, prepared, 10), keyAction('x', false, at(50), whole, prepared, 10)]).toEqual([
    { kind: 'window', window: { first: 25, count: 50 } },
    { kind: 'window', window: { first: 0, count: 100 } },
    { kind: 'window', window: { first: 0, count: 100 } },
    { kind: 'none' },
  ]);
});
