// What the frame shows of a loaded file, as data: its tabs, the rows of its side panel and the items
// of its status bar, each derived from the facts by a pure function.
import type { Fact, FileFacts, FileSummary, LoadedFile, MaskKind } from '../engine/index.ts';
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

export type TabId = 'loops' | 'diagnostics' | 'text' | 'sql';

/** Beside a tab's label: nothing, or a count with the noun it counts. */
export type TabCount = { readonly kind: 'none' } | { readonly kind: 'count'; readonly count: number; readonly unit: string };

const NO_COUNT: TabCount = { kind: 'none' };

// A count the engine refused shows nothing on its tab; the side panel gives the reason.
const counted = (fact: Fact<number>, unit: string): TabCount =>
  byFact<TabCount>(fact, (count) => ({ kind: 'count', count, unit }), () => NO_COUNT);

/** What a tab's panel holds: a view that is not built yet, said in one sentence, or the Text view. */
export type TabBody = { readonly kind: 'empty'; readonly text: string } | { readonly kind: 'text' };

/** One tab: its id, its label, its count from the facts, whether its panel holds the side panel, and its body. */
export interface Tab {
  readonly id: TabId;
  readonly label: string;
  readonly count: (facts: FileFacts) => TabCount;
  readonly side: boolean;
  readonly body: TabBody;
}

const empty = (text: string): TabBody => ({ kind: 'empty', text });

export const TABS: readonly Tab[] = [
  { id: 'loops', label: 'Loops', count: () => NO_COUNT, side: true, body: empty('The loops of the file are not shown here yet.') },
  {
    id: 'diagnostics',
    label: 'Diagnostics',
    count: (facts) => counted(facts.diagnostics, 'diagnostics'),
    side: false,
    body: empty('The diagnostics of the file are not listed here yet.'),
  },
  { id: 'text', label: 'Text', count: () => NO_COUNT, side: false, body: { kind: 'text' } },
  { id: 'sql', label: 'SQL', count: () => NO_COUNT, side: false, body: empty('Queries over the file cannot be written here yet.') },
];

export const FIRST_TAB: TabId = 'loops';

/** The tab named `name`, or `current` when no tab has that name. */
export const tabIdOf = (name: string, current: TabId): TabId => TABS.find((tab) => tab.id === name)?.id ?? current;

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
