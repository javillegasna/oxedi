import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import { loadedFileOf } from '../../../engine/index.ts';
import type { DiagnosticRow, MaskKind } from '../../../engine/index.ts';
import { AN_835, DIAGNOSED, SOME_DIAGNOSTICS, read, refused } from '../../../../.storybook/files.ts';
import type { StoryFile } from '../../../../.storybook/files.ts';
import { rendered } from '../../../../.storybook/stories.ts';
import type { ShowDetail } from '../../navigation.ts';
import { NOTHING } from '../../selection.ts';
import type { Selection } from '../../selection.ts';
import './diagnostics-view.ts';
import { MAX_CARDS } from './diagnostics-view.ts';
import type { OxediDiagnosticsView } from './diagnostics-view.ts';

const meta: Meta = { title: 'oxedi-viewer/views/diagnostics', component: 'oxedi-diagnostics-view', parameters: { themes: 'both' } };

export default meta;

// `count` diagnostics cycling through the three levels, each at its own segment of the 835.
const many = (count: number): readonly DiagnosticRow[] =>
  Array.from({ length: count }, (_, at) => ({ ...(SOME_DIAGNOSTICS[at % 3] ?? SOME_DIAGNOSTICS[0]), place: { kind: 'segment', segment: at % 63 } }) as DiagnosticRow);
const withRows = (rows: readonly DiagnosticRow[]): StoryFile => ({ ...AN_835, facts: { ...AN_835.facts, diagnostics: read(rows.length) }, diagnostics: () => ({ kind: 'read', value: rows }) });
const of = (file: StoryFile, mask: MaskKind = 'shown') => html`<oxedi-diagnostics-view style="height: 30rem" .file=${loadedFileOf(file, mask)}></oxedi-diagnostics-view>`;
const cards = (view: OxediDiagnosticsView) => [...(view.shadowRoot?.querySelectorAll('ox-alert') ?? [])];
const note = (view: OxediDiagnosticsView) => view.shadowRoot?.querySelector('.note')?.textContent ?? '';

export const NoDiagnostic: StoryObj = {
  render: () => of(AN_835),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(view.shadowRoot?.querySelector('.head p')?.textContent).toBe('The engine reported no diagnostic for this file.'));
    await expect([cards(view).length, view.shadowRoot?.querySelector('ox-choice-group')]).toEqual([0, null]);
  },
};

// A few: each card with its level, rule name, sentence, place, path, and its line with the element at fault underlined.
export const AFew: StoryObj = {
  render: () => of(DIAGNOSED),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(cards(view).length).toBe(3));
    const first = cards(view)[0];
    await expect([first?.querySelector('[slot="word"]')?.textContent, first?.querySelector('[slot="title"]')?.textContent]).toEqual(['SNIP 2', 'TypeMismatch']);
    await expect(first?.querySelector('[slot="where"] span')?.textContent).toBe('element 2, segment 53');
    await waitFor(() => expect(first?.querySelector('[slot="raw"] mark.fault')?.textContent).toBe(first?.querySelector('[slot="raw"]')?.textContent?.split('*')[2]));
  },
};

export const TwentyFive: StoryObj = {
  render: () => of(withRows(many(25))),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(cards(view).length).toBe(25));
    await expect(note(view)).toBe('');
  },
};

// Past the bound only the first cards are drawn, and the view says how many more there are.
export const OverTheBound: StoryObj = {
  render: () => of(withRows(many(MAX_CARDS + 37))),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(cards(view).length).toBe(MAX_CARDS));
    await expect(note(view)).toBe(`37 more diagnostics are not drawn: the view draws the first ${MAX_CARDS}.`);
  },
};

// Masked, a card's line says its text is hidden; the engine masks the values its sentence quotes.
export const Masked: StoryObj = {
  render: () => of(DIAGNOSED, 'masked'),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(cards(view)[0]?.querySelector('[slot="raw"]')?.textContent).toBe('text hidden while masked'));
    await expect(view.shadowRoot?.querySelector('mark.fault')).toBeNull();
  },
};

export const Unavailable: StoryObj = {
  render: () => of({ ...AN_835, diagnostics: () => ({ kind: 'unavailable', reason: refused(': segment #2 ST01 holds "837"') }) }),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(note(view)).toBe(`The engine does not give the diagnostics of this file: ${refused(': segment #2 ST01 holds "837"')}`));
  },
};

// The filter by keyboard shows one level at a time, from the rows already read.
export const FilterByKeyboard: StoryObj = {
  render: () => of(DIAGNOSED),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(cards(view).length).toBe(3));
    const group = view.shadowRoot?.querySelector('ox-choice-group');
    (group?.shadowRoot?.querySelector('[aria-checked="true"]') as HTMLElement | null)?.focus();
    await userEvent.keyboard('{ArrowRight}');
    await waitFor(() => expect(cards(view).map((card) => card.querySelector('[slot="word"]')?.textContent)).toEqual(['SNIP 1']));
    await userEvent.keyboard('{End}');
    await waitFor(() => expect(cards(view).map((card) => card.querySelector('[slot="word"]')?.textContent)).toEqual(['SNIP 3']));
  },
};

// Show in Loops asks for the place in the Loops view; the card a selection names is marked.
export const ShowInLoops: StoryObj = {
  render: () => of(DIAGNOSED),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    const asked: ShowDetail[] = [];
    view.addEventListener('oxedi-show', (event) => {
      asked.push(event.detail);
      view.selection = event.detail.selection;
    });
    await waitFor(() => expect(cards(view).length).toBe(3));
    const action = cards(view)[1]?.querySelector('ox-button');
    await expect(action?.getAttribute('label')).toBe('Show in Loops, segment 41');
    await userEvent.click(action ?? view);
    await expect(asked).toEqual([{ view: 'loops', selection: { kind: 'element', segment: 41, element: 2 } }]);
    await waitFor(() => expect(cards(view).map((card) => card.getAttribute('aria-current'))).toEqual([null, 'true', null]));
  },
};

// A short view of 25 cards, the last one at segment 24; a card is in view when it lies within the view's box.
const short = (selection: Selection) =>
  html`<oxedi-diagnostics-view style="height: 12rem" .selection=${selection} .file=${loadedFileOf(withRows(many(25)), 'shown')}></oxedi-diagnostics-view>`;
const inView = (view: OxediDiagnosticsView, card: Element | undefined): boolean => {
  if (card === undefined) return false;
  const [box, own] = [view.getBoundingClientRect(), card.getBoundingClientRect()];
  return own.top >= box.top - 1 && own.bottom <= box.bottom + 1;
};
const LAST: Selection = { kind: 'segment', segment: 24 };
// One panel: a reveal scrolls the heading out of the view's box, where the contrast check cannot tell
// what it sits on; both themes' cards are checked by the other stories.
const ONE_PANEL = { themes: 'os' };

// A selection made elsewhere after the cards are drawn scrolls its card into view.
export const RevealFromOutside: StoryObj = {
  parameters: ONE_PANEL,
  render: () => short(NOTHING),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(cards(view).length).toBe(25));
    view.selection = LAST;
    await waitFor(() => expect(cards(view).at(-1)?.getAttribute('aria-current')).toBe('true'));
    await waitFor(() => expect(inView(view, cards(view).at(-1))).toBe(true));
  },
};

// A selection given before the cards are read reveals its card once they are drawn and laid out.
export const RevealBeforeTheCards: StoryObj = {
  parameters: ONE_PANEL,
  render: () => short(LAST),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(cards(view).at(-1)?.getAttribute('aria-current')).toBe('true'));
    await waitFor(() => expect(inView(view, cards(view).at(-1))).toBe(true));
  },
};

// A selection made while the view is hidden reveals its card once the view is shown.
export const RevealOnceShown: StoryObj = {
  parameters: ONE_PANEL,
  render: () => short(NOTHING),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-diagnostics-view');
    await waitFor(() => expect(cards(view).length).toBe(25));
    view.hidden = true;
    view.selection = LAST;
    await view.updateComplete;
    view.hidden = false;
    await waitFor(() => expect(inView(view, cards(view).at(-1))).toBe(true));
  },
};
