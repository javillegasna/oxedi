import { expect, test } from 'vitest';
import type { DiagnosticRow } from '../../../engine/index.ts';
import { ALL, choicesOf, countsOf, filterOf, passes, valueOf } from './filter.ts';

const at = (level: 1 | 2 | 3): DiagnosticRow => ({ level, kind: 'K', rule: 'r', place: { kind: 'file' }, path: [], datum: '', origin: 'oxedi', code: { kind: 'none' } });
const ROWS = [at(2), at(1), at(2), at(3), at(2)];

test('the counts come from the rows in one pass, and label each choice', () => {
  expect(choicesOf(countsOf(ROWS)).map(({ value, label }) => [value, label])).toEqual([
    ['all', 'All 5'],
    ['1', 'Level 1 integrity 1'],
    ['2', 'Level 2 requirements 3'],
    ['3', 'Level 3 balancing 1'],
  ]);
});

test('a choice value names its filter and back, an unknown one is all, and a filter keeps its level', () => {
  expect([filterOf('2'), filterOf('9'), valueOf(filterOf('3')), valueOf(ALL)]).toEqual([{ kind: 'level', level: 2 }, ALL, '3', 'all']);
  expect([ROWS.filter((row) => passes(filterOf('2'), row)).length, ROWS.filter((row) => passes(ALL, row)).length]).toEqual([3, 5]);
});
