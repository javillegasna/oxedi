import { expect, test } from 'vitest';
import { placeText } from './diagnostic-card.ts';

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
