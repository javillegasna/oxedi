import { expect, test } from 'vitest';
import type { Cell, Rows } from '../../ports/queries.ts';
import { ShapeError } from '../reads.ts';
import { DIAGNOSTICS_SQL, decodeDiagnostics, pathOf } from './diagnostics.ts';

const COLUMNS = ['level', 'kind', 'rule', 'segment', 'element', 'component', 'path', 'datum', 'origin', 'code'];
const rows = (...cells: (readonly Cell[])[]): Rows => ({ columns: COLUMNS, rows: cells });
const row = (level: Cell, segment: Cell, element: Cell, component: Cell, path: Cell, code: Cell = null): readonly Cell[] => [
  level,
  'TypeMismatch',
  'element DTM02 (date) is not a valid DT',
  segment,
  element,
  component,
  path,
  '2024017',
  'oxedi',
  code,
];

test('the read takes every column of the built table, in the order the engine wrote the rows', () => {
  expect(DIAGNOSTICS_SQL).toBe('SELECT level, kind, rule, segment, element, component, path, datum, origin, code FROM temp.oxedi_diagnostics ORDER BY rowid');
});

test('each row gives its level, its place by the positions it has, its path as loops and its code as one of two cases', () => {
  const decoded = decodeDiagnostics(
    rows(row(2n, 53n, 2n, null, 'interchange#1/group#1/2110#4'), row(1n, 0n, null, null, 'interchange#1', 'I10'), row(3n, 7n, 3n, 1n, ''), row(1n, null, null, null, '')),
  );
  expect(decoded.map(({ level, place, path, code }) => [level, place, path, code])).toEqual([
    [2, { kind: 'element', segment: 53, element: 2 }, [{ name: 'interchange', ordinal: 1 }, { name: 'group', ordinal: 1 }, { name: '2110', ordinal: 4 }], { kind: 'none' }],
    [1, { kind: 'segment', segment: 0 }, [{ name: 'interchange', ordinal: 1 }], { kind: 'code', code: 'I10' }],
    [3, { kind: 'component', segment: 7, element: 3, component: 1 }, [], { kind: 'none' }],
    [1, { kind: 'file' }, [], { kind: 'none' }],
  ]);
});

test('a level outside 1 to 3, a component without an element or a path not written name#ordinal is refused', () => {
  expect(() => decodeDiagnostics(rows(row(4n, 1n, null, null, '')))).toThrow('diagnostics: column "level" is 4, expected a SNIP level 1, 2 or 3');
  expect(() => decodeDiagnostics(rows(row(2n, 1n, null, 1n, '')))).toThrow(ShapeError);
  expect(() => pathOf('interchange#1/group')).toThrow('column "path" is "interchange#1/group", expected loops written name#ordinal joined by /');
  expect(() => pathOf('#1')).toThrow(ShapeError);
  expect(pathOf('2100#0#2')).toEqual([{ name: '2100#0', ordinal: 2 }]);
});
