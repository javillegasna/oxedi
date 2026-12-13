import { describe, expect, test } from 'vitest';
import { NOTHING, selectionText, transition } from './selection.ts';
import type { Selection, SelectionEvent } from './selection.ts';

const SEGMENT: Selection = { kind: 'segment', segment: 0 };
const ELEMENT: Selection = { kind: 'element', segment: 17, element: 3 };
const COMPONENT: Selection = { kind: 'component', segment: 17, element: 3, component: 1 };

// Each row: the selection, the event, the selection after it.
const ROWS: readonly [string, Selection, SelectionEvent, Selection][] = [
  ['a view selects a segment', NOTHING, { kind: 'select', selection: SEGMENT }, SEGMENT],
  ['a view selects an element', SEGMENT, { kind: 'select', selection: ELEMENT }, ELEMENT],
  ['a view selects a component', ELEMENT, { kind: 'select', selection: COMPONENT }, COMPONENT],
  ['a view clears it', COMPONENT, { kind: 'select', selection: NOTHING }, NOTHING],
  ['a closed file clears it', COMPONENT, { kind: 'file-closed' }, NOTHING],
  ['the mask keeps it', ELEMENT, { kind: 'mask-changed' }, ELEMENT],
  ['a tab change keeps it', ELEMENT, { kind: 'tab-changed' }, ELEMENT],
  ['a negative segment is refused', ELEMENT, { kind: 'select', selection: { kind: 'segment', segment: -1 } }, ELEMENT],
  ['an element 0 is refused, as elements count from 1', SEGMENT, { kind: 'select', selection: { kind: 'element', segment: 0, element: 0 } }, SEGMENT],
  ['a fractional component is refused', SEGMENT, { kind: 'select', selection: { ...COMPONENT, component: 1.5 } }, SEGMENT],
];

describe('the selection', () => {
  test.each(ROWS)('%s', (_, selection, event, next) => {
    expect(transition(selection, event)).toEqual(next);
  });

  test('reads in the status bar with each position in its base', () => {
    expect([NOTHING, SEGMENT, ELEMENT, COMPONENT].map(selectionText)).toEqual([
      'no segment selected',
      'segment 0',
      'segment 17, element 3',
      'segment 17, element 3, component 1',
    ]);
  });
});
