// The files the viewer's stories and its views' stories read, as the in-memory tables answer them:
// what the engine reports for the fixture balanced_5010_sample.txt, and made-up files at size.
import type { Fact, FileFacts, FixedFile, SegmentId, SegmentsOf } from '../src/engine/index.ts';
import fixture from '../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?raw';

/** A file a build answers with its facts and segments. */
export type StoryFile = Extract<FixedFile, { readonly kind: 'file' }>;

export const read = (value: number): Fact<number> => ({ kind: 'read', value });

/** What the engine reports of a file, from its transaction set, its sizes and its diagnostics. */
export const factsOf = (set: string, segments: number, bytes: number, pieces: number, diagnostics: Fact<number>): FileFacts => ({
  summary: { specVersion: '5010', transactionSet: set, segments, bytes, elementDelimiter: '*', componentDelimiter: ':', segmentTerminator: '~', repetitionDelimiter: '^' },
  segments: read(pieces),
  diagnostics,
});

/** read_835's refusal of `what`, naming the handle the in-memory registry makes. */
export const refused = (what: string): string => `Invalid Input Error: read_835: "fixed-1.x12"${what}`;

/** Segments the engine does not read: every range fails with the refusal of `what`. */
export const failing =
  (what: string): SegmentsOf =>
  () => {
    throw new Error(refused(what));
  };

// The pieces of balanced_5010_sample.txt as the engine cuts them: each line break opens the next.
const PIECES = fixture.match(/\n?[^~]*~|\n+$/g) ?? [];
const fromFixture = (index: number): string => PIECES[index] ?? '';
const synthetic = (index: number): string => `ROW*${index}~`;
const idOf = (piece: string): SegmentId => {
  const id = /^\n?([^*~\n]+)\*/.exec(piece)?.[1];
  return id === undefined ? { kind: 'unnamed' } : { kind: 'named', id };
};

// The rows of a range, built only for that range; a masked repository hides their text.
const segmentRows =
  (piece: (index: number) => string, total: number): SegmentsOf =>
  ({ first, limit }) =>
    Array.from({ length: Math.max(Math.min(limit, total - first), 0) }, (_, at) => {
      const segment = first + at;
      return { segment, id: idOf(piece(segment)), text: { kind: 'shown', text: piece(segment).replace(/^\n+/, '') } };
    });

export const AN_835: StoryFile = { kind: 'file', facts: factsOf('835', 62, 1597, 63, read(0)), segments: segmentRows(fromFixture, 63) };

// A made-up file of 30,000 segments, for the Text view at size.
export const THIRTY_THOUSAND: StoryFile = {
  kind: 'file',
  facts: factsOf('835', 30_000, 300_000, 30_000, read(0)),
  segments: segmentRows(synthetic, 30_000),
};
