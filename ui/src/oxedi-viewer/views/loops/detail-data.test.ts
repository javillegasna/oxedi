import { expect, test } from 'vitest';
import { isPointed, piecesOf, rowsOf } from './detail-data.ts';
import type { ShownDetail } from './detail-data.ts';

// SVC*HC:99213*~ as the core splits it: a composite, then an empty element.
const DETAIL: ShownDetail = {
  kind: 'shown',
  segment: 21,
  id: { kind: 'named', id: 'SVC' },
  line: 'SVC*HC:99213*',
  delimiters: { element: '*', component: ':', terminator: '~' },
  elements: [
    {
      position: 1,
      name: { kind: 'not-given' },
      components: [
        { position: 1, name: { kind: 'not-given' }, value: 'HC', start: 4, end: 6 },
        { position: 2, name: { kind: 'named', name: 'procedure_code' }, value: '99213', start: 7, end: 12 },
      ],
      start: 4,
      end: 12,
    },
    { position: 2, name: { kind: 'named', name: 'amount' }, components: [{ position: 1, name: { kind: 'named', name: 'amount' }, value: '', start: 13, end: 13 }], start: 13, end: 13 },
  ],
};

test('the line is the identifier, each element after its delimiter with its components keyed, then the terminator', () => {
  expect(piecesOf(DETAIL)).toEqual([
    { kind: 'id', text: 'SVC' },
    { kind: 'delimiter', text: '*' },
    {
      kind: 'element',
      key: '1',
      label: '01',
      parts: [{ kind: 'value', key: '1.1', text: 'HC', label: '01-1' }, { kind: 'delimiter', text: ':' }, { kind: 'value', key: '1.2', text: '99213', label: '01-2' }],
    },
    { kind: 'delimiter', text: '*' },
    { kind: 'element', key: '2', label: '02', parts: [{ kind: 'value', key: '2.1', text: '', label: '02' }] },
    { kind: 'delimiter', text: '~' },
  ]);
});

test('a repetition follows the separator the line has before it', () => {
  const value = (text: string, start: number) => ({
    position: 1,
    name: { kind: 'not-given' as const },
    components: [{ position: 1, name: { kind: 'not-given' as const }, value: text, start, end: start + 1 }],
    start,
    end: start + 1,
  });
  const pieces = piecesOf({ ...DETAIL, id: { kind: 'named', id: 'DMG' }, line: 'DMG*A^B', elements: [value('A', 4), value('B', 6)] });
  expect(pieces.flatMap((piece) => (piece.kind === 'delimiter' ? [piece.text] : []))).toEqual(['*', '^', '~']);
});

test('the table has a row per element and per component of a composite, each choosing its place', () => {
  const text = (value: string) => ({ kind: 'shown', text: value });
  expect(rowsOf(DETAIL).map(({ key, label, name, value, level, choice }) => [key, label, name.kind, value, level, choice])).toEqual([
    ['1', '01', 'not-given', text('HC:99213'), 'element', { kind: 'element', segment: 21, element: 1 }],
    ['1.1', '01-1', 'not-given', text('HC'), 'component', { kind: 'component', segment: 21, element: 1, component: 1 }],
    ['1.2', '01-2', 'named', text('99213'), 'component', { kind: 'component', segment: 21, element: 1, component: 2 }],
    ['2', '02', 'named', text(''), 'element', { kind: 'element', segment: 21, element: 2 }],
  ]);
  const hidden = rowsOf({
    kind: 'hidden',
    segment: 21,
    id: DETAIL.id,
    elements: DETAIL.elements.map(({ position, name, components }) => ({ position, name, components: components.map((part) => ({ position: part.position, name: part.name })) })),
  });
  expect(hidden.map(({ key, value }) => [key, value.kind])).toEqual([['1', 'hidden'], ['1.1', 'hidden'], ['1.2', 'hidden'], ['2', 'hidden']]);
});

test('an element is pointed at itself or through one of its components, and nothing is when none is', () => {
  const pointed = { kind: 'piece', key: '1.2' } as const;
  expect([isPointed(pointed, '1'), isPointed(pointed, '1.2'), isPointed(pointed, '1.1'), isPointed({ kind: 'none' }, '1')]).toEqual([true, true, false, false]);
});
