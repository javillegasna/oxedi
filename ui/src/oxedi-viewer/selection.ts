// The place in the loaded file that the views share: nothing, a segment, or an element or a component
// inside one. Only `transition` changes it.

/**
 * What is selected. `segment` is 0-based, as the engine's `segments.segment`; `element` and
 * `component` are 1-based, as `diagnostics` gives them.
 */
export type Selection =
  | { readonly kind: 'none' }
  | { readonly kind: 'segment'; readonly segment: number }
  | { readonly kind: 'element'; readonly segment: number; readonly element: number }
  | { readonly kind: 'component'; readonly segment: number; readonly element: number; readonly component: number };

export const NOTHING: Selection = { kind: 'none' };

/** What happens to the frame: a view selects, the file closes, or the mask or the tab changes. */
export type SelectionEvent =
  | { readonly kind: 'select'; readonly selection: Selection }
  | { readonly kind: 'file-closed' }
  | { readonly kind: 'mask-changed' }
  | { readonly kind: 'tab-changed' };

const isIndex = (value: number, first: number): boolean => Number.isSafeInteger(value) && value >= first;

/** Whether every position of `selection` is a whole number from its base up. */
export function isValid(selection: Selection): boolean {
  switch (selection.kind) {
    case 'none':
      return true;
    case 'segment':
      return isIndex(selection.segment, 0);
    case 'element':
      return isIndex(selection.segment, 0) && isIndex(selection.element, 1);
    case 'component':
      return isIndex(selection.segment, 0) && isIndex(selection.element, 1) && isIndex(selection.component, 1);
  }
}

/** A closed file clears the selection; the mask and the tab keep it; a position out of its base is refused. */
export function transition(selection: Selection, event: SelectionEvent): Selection {
  switch (event.kind) {
    case 'select':
      return isValid(event.selection) ? event.selection : selection;
    case 'file-closed':
      return NOTHING;
    case 'mask-changed':
    case 'tab-changed':
      return selection;
  }
}

/** The selection as the status bar reads it, positions in their own base. */
export function selectionText(selection: Selection): string {
  switch (selection.kind) {
    case 'none':
      return 'no segment selected';
    case 'segment':
      return `segment ${selection.segment}`;
    case 'element':
      return `segment ${selection.segment}, element ${selection.element}`;
    case 'component':
      return `segment ${selection.segment}, element ${selection.element}, component ${selection.component}`;
  }
}

/** `oxedi-select`'s detail: the place a view's user chose. */
export interface SelectDetail {
  readonly selection: Selection;
}

/** The event a view announces a choice with: it bubbles to the frame, and stays inside the viewer. */
export const selectEvent = (selection: Selection): CustomEvent<SelectDetail> =>
  new CustomEvent('oxedi-select', { detail: { selection }, bubbles: true });

declare global {
  interface HTMLElementEventMap {
    'oxedi-select': CustomEvent<SelectDetail>;
  }
}
