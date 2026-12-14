// What the frame shows of a loaded file, as data: what a view is to it, the rows of its side panel
// and the items of its status bar, each derived from the facts by a pure function.
import { html } from 'lit';
import type { TemplateResult } from 'lit';
import type { Fact, FileFacts, FileSummary, LoadedFile, MaskKind } from '../engine/index.ts';
import type { Arrival } from './navigation.ts';
import { selectionText } from './selection.ts';
import type { Selection } from './selection.ts';

/** What a view is given before any file: no file at all. */
export const NO_FILE = { kind: 'none' } as const;

/** A view's file: the loaded file, one object per load, or none. */
export type ViewedFile = LoadedFile | typeof NO_FILE;

export const isLoaded = (file: ViewedFile): file is LoadedFile => 'repository' in file;

/** A fact as the frame shows it: its text, or the engine's reason it has none. */
export type Shown = { readonly kind: 'read'; readonly text: string } | { readonly kind: 'unavailable'; readonly reason: string };

const read = (text: string): Shown => ({ kind: 'read', text });

/** The one place that tells a read fact from one the engine refused: `onRead` or `onRefused` gives the result. */
export const byFact = <T>(fact: Fact<number>, onRead: (value: number) => T, onRefused: (reason: string) => T): T =>
  fact.kind === 'read' ? onRead(fact.value) : onRefused(fact.reason);

export const shownOf = (fact: Fact<number>): Shown =>
  byFact<Shown>(fact, (value) => read(String(value)), (reason) => ({ kind: 'unavailable', reason }));

/** Beside a tab's label: nothing, or a count with the noun it counts. */
export type TabCount = { readonly kind: 'none' } | { readonly kind: 'count'; readonly count: number; readonly unit: string };

export const NO_COUNT: TabCount = { kind: 'none' };

/** A count the engine refused shows nothing on its tab; the side panel gives the reason. */
export const counted = (fact: Fact<number>, unit: string): TabCount =>
  byFact<TabCount>(fact, (count) => ({ kind: 'count', count, unit }), () => NO_COUNT);

/** What a view kept of a file: nothing yet, or its text. */
export type Kept = { readonly kind: 'none' } | { readonly kind: 'kept'; readonly text: string };

/**
 * The text each view keeps for the open file, by view id, held by the host: a mask change rebuilds the
 * views but keeps it, and a closed or newly opened file starts a new one. It knows no view's data.
 */
export class ViewMemory {
  readonly #texts = new Map<string, string>();

  text(view: string): Kept {
    const text = this.#texts.get(view);
    return text === undefined ? { kind: 'none' } : { kind: 'kept', text };
  }

  keep(view: string, text: string): void {
    this.#texts.set(view, text);
  }
}

/**
 * What a view's row renders from: the loaded file, the selection, the file's facts (the side panel's
 * template, which the view places or leaves out), the text the views keep for the file, and whether
 * a show intent just opened this view.
 */
export interface ViewInput {
  readonly file: LoadedFile;
  readonly selection: Selection;
  readonly facts: TemplateResult;
  readonly memory: ViewMemory;
  readonly arrival: Arrival;
}

/** One view of the loaded file, as data: its tab's id and label, its count from the facts, and its body. */
export interface ViewRow {
  readonly id: string;
  readonly label: string;
  readonly count: (facts: FileFacts) => TabCount;
  readonly render: (input: ViewInput) => TemplateResult;
}

/** A view that is not built yet: its panel says so in one sentence. */
export const notBuilt = (row: Omit<ViewRow, 'render'>, sentence: string): ViewRow => ({
  ...row,
  render: () => html`<p class="empty">${sentence}</p>`,
});

/** One row of the side panel: what it is, and its value or why the engine gave none. */
export interface MetaRow {
  readonly label: string;
  readonly shown: Shown;
}

const delimiters = (s: FileSummary): string =>
  `${s.elementDelimiter} ${s.componentDelimiter} ${s.segmentTerminator} ${s.repetitionDelimiter ?? 'none'}`;

export function metadataOf({ summary, segments, diagnostics }: FileFacts): readonly MetaRow[] {
  return [
    { label: 'Transaction set', shown: read(summary.transactionSet) },
    { label: 'Version', shown: read(summary.specVersion) },
    { label: 'Segments', shown: read(String(summary.segments)) },
    { label: 'Bytes', shown: read(String(summary.bytes)) },
    { label: 'Delimiters', shown: read(delimiters(summary)) },
    { label: 'Pieces', shown: shownOf(segments) },
    { label: 'Diagnostics', shown: shownOf(diagnostics) },
  ];
}

/** One item of the status bar: its short text, and the longer words a pointer or reader is given. */
export interface StatusItem {
  readonly text: string;
  readonly title: string;
}

const MASKED: Readonly<Record<MaskKind, StatusItem>> = {
  masked: { text: 'masked', title: 'Patient data is masked' },
  shown: { text: 'unmasked', title: 'Patient data is shown' },
};

const diagnosticsItem = (fact: Fact<number>): StatusItem =>
  byFact<StatusItem>(
    fact,
    (count) => ({ text: `${count} diagnostics`, title: 'Diagnostics the engine reported' }),
    (reason) => ({ text: 'diagnostics unavailable', title: reason }),
  );

export function statusOf({ summary, diagnostics }: FileFacts, mask: MaskKind, selection: Selection): readonly StatusItem[] {
  return [
    { text: `${summary.transactionSet} ${summary.specVersion}`, title: 'Transaction set and version' },
    { text: `${summary.segments} segments`, title: 'Segments in the file' },
    diagnosticsItem(diagnostics),
    MASKED[mask],
    { text: selectionText(selection), title: 'The selected place in the file' },
  ];
}

/**
 * The event a failed read's button closes the file with. It crosses the view's shadow root, and the
 * frame stops it and closes the file as its title bar's Close does, so it never leaves the viewer.
 */
export const closeFileEvent = (): Event => new Event('oxedi-close-file', { bubbles: true, composed: true });

/** A read that failed: what was not read with the reason, and a button that closes the file, back to the intake. */
export const readFailed = (sentence: string): TemplateResult =>
  html`<div class="read-failed" role="alert">
    <p class="note">${sentence}</p>
    <ox-button size="sm" @click=${(event: Event) => event.target?.dispatchEvent(closeFileEvent())}>Close the file</ox-button>
  </div>`;

declare global {
  interface HTMLElementEventMap {
    'oxedi-close-file': Event;
  }
}
