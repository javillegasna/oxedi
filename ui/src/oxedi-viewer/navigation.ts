// How a view asks for the file to be shown elsewhere: an intent naming the view by its id in the views
// table and the selection to show there, which the host turns into the active tab and the selection,
// and the arrival it hands that view so the view moves the focus to what it reveals.
import type { Selection } from './selection.ts';

/** The ids a show intent names, the ones their rows in the views table carry. */
export const LOOPS_ID = 'loops';
export const TEXT_ID = 'text';

/** `oxedi-show`'s detail: the id of the view to show, from the views table, and the place to show in it. */
export interface ShowDetail {
  readonly view: string;
  readonly selection: Selection;
}

/** The intent a view fires to show `selection` in the view `view`; it bubbles to the frame. */
export const showEvent = (view: string, selection: Selection): CustomEvent<ShowDetail> =>
  new CustomEvent('oxedi-show', { detail: { view, selection }, bubbles: true });

/**
 * Whether a view was just opened by a show intent: none, or arrived, with the intent's turn so that
 * each intent is a new value; the view then moves the focus to the selection it reveals.
 */
export type Arrival = { readonly kind: 'none' } | { readonly kind: 'arrived'; readonly turn: number };

export const NOT_ARRIVED: Arrival = { kind: 'none' };

declare global {
  interface HTMLElementEventMap {
    'oxedi-show': CustomEvent<ShowDetail>;
  }
}
