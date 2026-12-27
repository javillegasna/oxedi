import { expect, test } from 'vitest';
import { faultOf, placeText } from './diagnostic-card.ts';

test('a place reads as its positions and segment number, and a diagnostic of no segment says so', () => {
  expect(
    [
      { kind: 'file' },
      { kind: 'segment', segment: 0 },
      { kind: 'element', segment: 53, element: 2 },
      { kind: 'component', segment: 7, element: 3, component: 1 },
    ].map((place) => placeText(place as Parameters<typeof placeText>[0])),
  ).toEqual(['no segment', 'segment 0', 'element 2, segment 53', 'element 3, component 1, segment 7']);
});

test('the fault is the component or the whole element the place names, and none for a segment or a missing position', () => {
  const detail = {
    kind: 'shown',
    segment: 7,
    id: { kind: 'named', id: 'SVC' },
    line: 'SVC*HC:99213*100',
    delimiters: { element: '*', component: ':', terminator: '~' },
    elements: [
      {
        position: 1,
        name: { kind: 'not-given' },
        components: [
          { position: 1, name: { kind: 'not-given' }, value: 'HC', start: 4, end: 6 },
          { position: 2, name: { kind: 'not-given' }, value: '99213', start: 7, end: 12 },
        ],
        start: 4,
        end: 12,
      },
    ],
  } as const;
  expect([
    faultOf(detail, { kind: 'element', segment: 7, element: 1 }),
    faultOf(detail, { kind: 'component', segment: 7, element: 1, component: 2 }),
    faultOf(detail, { kind: 'segment', segment: 7 }),
    faultOf(detail, { kind: 'element', segment: 7, element: 9 }),
  ]).toEqual([{ kind: 'span', start: 4, end: 12 }, { kind: 'span', start: 7, end: 12 }, { kind: 'none' }, { kind: 'none' }]);
  const [element] = detail.elements;
  const repeats = { ...detail, elements: [element, { ...element, start: 13, end: 16 }] };
  expect(faultOf(repeats, { kind: 'component', segment: 7, element: 1, component: 2 })).toEqual({ kind: 'span', start: 4, end: 16 });
});
