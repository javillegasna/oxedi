import { expect, test } from 'vitest';
import { LEVELS, levelLabel, levelOf } from './ox-level-mark.ts';

test('a depth maps to its level, every depth past loop depth 3 to deeper and a negative one to the interchange', () => {
  expect([0, 1, 2, 3, 4, 5, 6, 40, -1, 2.7].map(levelOf)).toEqual([
    'interchange',
    'group',
    'transaction',
    'loop-1',
    'loop-2',
    'loop-3',
    'deeper',
    'deeper',
    'interchange',
    'transaction',
  ]);
});

test('every level has its own label', () => {
  expect(new Set(LEVELS.map(levelLabel)).size).toBe(LEVELS.length);
  expect(levelLabel('deeper')).toBe('Loop, depth 4 or deeper');
});
