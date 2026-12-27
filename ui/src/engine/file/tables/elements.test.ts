import { expect, test } from 'vitest';
import { handleOf } from '../../ports/files.ts';
import type { Cell, Rows } from '../../ports/queries.ts';
import { ShapeError } from '../reads.ts';
import { MASKED_DETAIL_SQL, SHOWN_DETAIL_SQL, decodeDetail, detailStatement } from './elements.ts';

const DELIMITERS = { element: '*', component: ':', terminator: '~' };
const SHOWN = ['kind', 'element', 'component', 'start', 'end', 'name', 'segment_start', 'raw'];
const bytes = (text: string) => new TextEncoder().encode(text);
// `\nSVC*HC:99213*É*~` at byte 100: the line break before it, a composite, a non-ASCII value, an empty element.
const RAW = bytes('\nSVC*HC:99213*É**~');
const shownRows = (raw: Uint8Array, ...rows: (readonly Cell[])[]): Rows => ({ columns: SHOWN, rows: rows.map((row) => [...row, 100n, raw]) });
const ROWS = shownRows(
  RAW,
  ['id', null, null, 101n, 104n, null],
  ['composite', 1n, null, 105n, 113n, 'composite_medical_procedure'],
  ['component', 1n, 1n, 105n, 107n, null],
  ['component', 1n, 2n, 108n, 113n, 'procedure_code'],
  ['simple', 2n, null, 114n, 116n, 'amount'],
  ['simple', 3n, null, 117n, 117n, null],
);

test('one statement reads the window the segments asked span and keeps those segments, the key bound only under the mask', () => {
  const handle = handleOf('fixed-1.x12');
  const key = { sqlValue: () => 'ab' };
  expect([detailStatement(handle, { kind: 'shown' }, [7]), detailStatement(handle, { kind: 'masked', key }, [40, 7, 12])]).toEqual([
    { sql: SHOWN_DETAIL_SQL, params: [handle, 7, 1, '7'] },
    { sql: MASKED_DETAIL_SQL, params: [handle, 'ab', 7, 34, '40,7,12'] },
  ]);
  expect([SHOWN_DETAIL_SQL, MASKED_DETAIL_SQL].map((sql) => sql.includes('e.repetition NULLS FIRST, e.component NULLS FIRST'))).toEqual([true, true]);
  expect(SHOWN_DETAIL_SQL).toContain("FROM read_x12(?, table_name := 'elements', segment_range := {'first': ?::BIGINT, 'count': ?::BIGINT}) e\nJOIN temp.oxedi_segments s USING (segment)");
});

test("the line is the segment's bytes cut at the engine's offsets, a value its own slice, a name where the spec gives one", () => {
  const detail = decodeDetail(21, ROWS, 'shown', DELIMITERS);
  if (detail.kind !== 'shown') return expect.unreachable(detail.kind);
  expect([detail.id, detail.line]).toEqual([{ kind: 'named', id: 'SVC' }, 'SVC*HC:99213*É*']);
  expect(detail.elements.map(({ position, name, start, end, components }) => [position, name, start, end, components.map(({ value, name: part, start: from, end: to }) => [value, part.kind, from, to])])).toEqual([
    [1, { kind: 'named', name: 'composite_medical_procedure' }, 4, 12, [['HC', 'not-given', 4, 6], ['99213', 'named', 7, 12]]],
    [2, { kind: 'named', name: 'amount' }, 13, 14, [['É', 'named', 13, 14]]],
    [3, { kind: 'not-given' }, 15, 15, [['', 'not-given', 15, 15]]],
  ]);
});

test('bytes that are not UTF-8 are written \\xNN in the line and the value, and the offsets count what is shown', () => {
  const raw = Uint8Array.from([...bytes('N1*'), 0xc9, 0x41, ...bytes('~')]);
  const detail = decodeDetail(3, shownRows(raw, ['id', null, null, 100n, 102n, null], ['simple', 1n, null, 103n, 105n, 'name']), 'shown', DELIMITERS);
  expect(detail).toMatchObject({ line: 'N1*\\xc9A', elements: [{ start: 3, end: 8, components: [{ value: '\\xc9A' }] }] });
});

test('masked, a segment is its identifier and its elements by position and name, with no value', () => {
  const rows: Rows = {
    columns: ['kind', 'element', 'component', 'name', 'id'],
    rows: [['id', null, null, null, 'SVC'], ['composite', 1n, null, 'procedure', 'SVC'], ['component', 1n, 1n, 'qualifier', 'SVC'], ['component', 1n, 2n, null, 'SVC'], ['simple', 2n, null, 'amount', 'SVC']],
  };
  expect(decodeDetail(21, rows, 'masked', DELIMITERS)).toEqual({
    kind: 'hidden',
    segment: 21,
    id: { kind: 'named', id: 'SVC' },
    elements: [
      { position: 1, name: { kind: 'named', name: 'procedure' }, components: [{ position: 1, name: { kind: 'named', name: 'qualifier' } }, { position: 2, name: { kind: 'not-given' } }] },
      { position: 2, name: { kind: 'named', name: 'amount' }, components: [{ position: 1, name: { kind: 'named', name: 'amount' } }] },
    ],
  });
});

test('a segment with no row is unavailable; an unknown kind, a stray component or an offset outside the segment is refused', () => {
  expect(decodeDetail(62, { columns: SHOWN, rows: [] }, 'shown', DELIMITERS)).toEqual({ kind: 'unavailable', segment: 62, reason: 'segment 62 has no text, so the engine gives it no element' });
  expect(() => decodeDetail(1, shownRows(RAW, ['id', null, null, 101n, 104n, null], ['repeat', 1n, null, 105n, 106n, null]), 'shown', DELIMITERS)).toThrow('column "kind" is "repeat", expected id, simple, composite or component');
  expect(() => decodeDetail(1, shownRows(RAW, ['id', null, null, 101n, 104n, null], ['component', 1n, 1n, 105n, 106n, null]), 'shown', DELIMITERS)).toThrow(ShapeError);
  expect(() => decodeDetail(1, shownRows(RAW, ['id', null, null, 101n, 104n, null], ['simple', 1n, null, 105n, 900n, null]), 'shown', DELIMITERS)).toThrow('bytes 105 to 900 is outside the segment');
});
