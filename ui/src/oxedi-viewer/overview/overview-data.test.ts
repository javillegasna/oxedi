import { expect, test } from 'vitest';
import type { DiagnosticRow, LoopRow } from '../../engine/index.ts';
import { describeOf, overviewOf } from './overview-data.ts';

const loop = (name: string, ordinal: number, depth: number, first: number, last: number): LoopRow => ({ name, ordinal, depth, parent: { kind: 'root' }, first, last });
const LOOPS = [
  loop('interchange', 1, 0, 0, 99),
  loop('group', 1, 1, 1, 98),
  loop('transaction', 1, 2, 2, 97),
  loop('2000', 1, 3, 10, 40),
  loop('2100', 1, 4, 11, 20),
  loop('A', 1, 6, 12, 15),
  loop('B', 1, 7, 13, 14),
  loop('2100', 2, 4, 21, 40),
];
const DIAGNOSTIC: DiagnosticRow = { level: 2, kind: 'TypeMismatch', rule: 'r', place: { kind: 'element', segment: 12, element: 2 }, path: [], datum: '', origin: 'oxedi', code: { kind: 'none' } };

test('a row per level present, the deepest levels as one row of their outermost loops, a mark per placed diagnostic, a boundary per group and transaction', () => {
  const data = overviewOf(LOOPS, [DIAGNOSTIC, { ...DIAGNOSTIC, place: { kind: 'file' } }]);
  expect(data.rows.map(({ level, label, spans }) => [level, label, spans.map(({ label: span }) => span)])).toEqual([
    ['interchange', 'interchange · 1 loop', ['interchange#1']],
    ['group', 'group · 1 loop', ['group#1']],
    ['transaction', 'transaction · 1 loop', ['transaction#1']],
    ['loop-1', '2000 · 1 loop', ['2000#1']],
    ['loop-2', '2100 · 2 loops', ['2100#1', '2100#2']],
    ['deeper', 'A, B · 2 loops', ['A#1']],
  ]);
  expect([data.marks, data.ticks]).toEqual([
    [{ segment: 12, label: 'SNIP 2 · TypeMismatch' }],
    [{ segment: 1, kind: 'major', label: 'group#1' }, { segment: 2, kind: 'minor', label: 'transaction#1' }],
  ]);
});

test('the spoken value says the segment of the total, its identifier, its innermost loop and its transaction', () => {
  const data = overviewOf(LOOPS, []);
  expect([describeOf(data, 13, 100, 'CLP'), describeOf(data, 15, 100, 'REF'), describeOf(data, 0, 100, '')]).toEqual([
    'Segment 14 of 100, CLP, loop B#1, transaction 1 of 1',
    'Segment 16 of 100, REF, loop A#1, transaction 1 of 1',
    'Segment 1 of 100, loop interchange#1',
  ]);
});
