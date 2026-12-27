// The loaded file as the views read it: one object per load, its facts and its repository, with the
// types they hold. No SQL, no handle and no key appear here.
import type { RunningQuery, Schema } from './free-queries.ts';

/** Patient data as the file holds it, or masked. */
export type MaskKind = 'shown' | 'masked';

/** A fact the engine may refuse for a file it reads: read, or unavailable with the engine's reason in full. */
export type Fact<T> = { readonly kind: 'read'; readonly value: T } | { readonly kind: 'unavailable'; readonly reason: string };

/** The `file` table's row: the spec the file was read with, its size and its delimiters. */
export interface FileSummary {
  readonly specVersion: string;
  readonly transactionSet: string;
  /** Segments that have an identifier. */
  readonly segments: number;
  readonly bytes: number;
  readonly elementDelimiter: string;
  readonly componentDelimiter: string;
  readonly segmentTerminator: string;
  /** `null` when the file has none, as a 4010 file. */
  readonly repetitionDelimiter: string | null;
  /** The guide of that spec, such as X221A1. */
  readonly guide: string;
}

/** What the viewer shows of a loaded file: the summary every file has, and the counts the engine may refuse. */
export interface FileFacts {
  readonly summary: FileSummary;
  readonly segments: Fact<number>;
  readonly diagnostics: Fact<number>;
}

export type SegmentId = { readonly kind: 'named'; readonly id: string } | { readonly kind: 'unnamed' };

/** A segment's text for display, or hidden: a masked read never carries the original bytes. */
export type SegmentText = { readonly kind: 'shown'; readonly text: string } | { readonly kind: 'hidden' };

export interface SegmentRow {
  /** 0-based, the file's order. */
  readonly segment: number;
  readonly id: SegmentId;
  readonly text: SegmentText;
}

/** Segments from `first` (0-based), at most `limit` of them. */
export interface SegmentRange {
  readonly first: number;
  readonly limit: number;
}

/** The loop that holds a loop: none for a root (an interchange), or the index of its loop in the list. */
export type LoopParent = { readonly kind: 'root' } | { readonly kind: 'loop'; readonly index: number };

/** One loop instance of the file, as the loops come in file order. */
export interface LoopRow {
  readonly name: string;
  /** 1-based, counted per loop name across the file, as the engine's paths and diagnostics show it. */
  readonly ordinal: number;
  /** 0 for an interchange, one more per loop that holds it. */
  readonly depth: number;
  /** A 0-based index into the same list, always of an earlier loop. */
  readonly parent: LoopParent;
  /** 0-based, the first and last segment of the loop and the loops it holds, both included. */
  readonly first: number;
  readonly last: number;
}

/** What an element or a component is called: the name the spec gives it, or none when it defines none. */
export type ElementName = { readonly kind: 'named'; readonly name: string } | { readonly kind: 'not-given' };

/** One value of an element: its 1-based position, its name, its text, and where it sits in the segment's line. */
export interface ComponentDetail {
  readonly position: number;
  readonly name: ElementName;
  readonly value: string;
  /** 0-based offsets into the segment's `line`, `end` one past the last character. */
  readonly start: number;
  readonly end: number;
}

/**
 * One element of a segment: a simple one holds one component, a composite two or more, as the core
 * splits them. One that repeats is given once per repetition, each at the same position.
 */
export interface ElementDetail {
  /** 1-based, as X12 numbers them: position 1 is `XX01`. */
  readonly position: number;
  readonly name: ElementName;
  readonly components: readonly ComponentDetail[];
  /** 0-based offsets into the segment's `line`, `end` one past the last character. */
  readonly start: number;
  readonly end: number;
}

/** The characters a segment's line is written with. */
export interface LineDelimiters {
  readonly element: string;
  readonly component: string;
  readonly terminator: string;
}

/** A component while masked: its position and name, and no value or place in the line. */
export interface HiddenComponent {
  /** 1-based. */
  readonly position: number;
  readonly name: ElementName;
}

/** An element while masked: its position, name and components, and no value or place in the line. */
export interface HiddenElement {
  /** 1-based, as X12 numbers them. */
  readonly position: number;
  readonly name: ElementName;
  /** One for a simple element, two or more for a composite. */
  readonly components: readonly HiddenComponent[];
}

/**
 * One segment as the detail shows it: decoded into its elements, hidden while masked (its number,
 * identifier and structure with names, no value), or unavailable with the reason.
 */
export type SegmentDetail =
  | {
      readonly kind: 'shown';
      /** 0-based, the file's order. */
      readonly segment: number;
      readonly id: SegmentId;
      /** The segment's text without leading trivia and terminator. */
      readonly line: string;
      readonly delimiters: LineDelimiters;
      readonly elements: readonly ElementDetail[];
    }
  | { readonly kind: 'hidden'; readonly segment: number; readonly id: SegmentId; readonly elements: readonly HiddenElement[] }
  | { readonly kind: 'unavailable'; readonly segment: number; readonly reason: string };

/** The SNIP level of the rule a diagnostic reports, as the engine numbers it. */
export type SnipLevel = 1 | 2 | 3;

/** Where a diagnostic points: nowhere in a segment, or a segment, an element or a component (positions as in `Selection`). */
export type DiagnosticPlace =
  | { readonly kind: 'file' }
  | { readonly kind: 'segment'; readonly segment: number }
  | { readonly kind: 'element'; readonly segment: number; readonly element: number }
  | { readonly kind: 'component'; readonly segment: number; readonly element: number; readonly component: number };

/** One loop open at a diagnostic's place, named as the engine's paths and `edges` name it. */
export interface PathStep {
  readonly name: string;
  /** 1-based, counted per loop name across the file. */
  readonly ordinal: number;
}

/** Who else reported a diagnostic in its own words: no code, or that reporter's code. */
export type ReporterCode = { readonly kind: 'none' } | { readonly kind: 'code'; readonly code: string };

/** One diagnostic of the file, in the order the engine reported them. */
export interface DiagnosticRow {
  readonly level: SnipLevel;
  /** The rule's name, such as `CodeNotInList`. */
  readonly kind: string;
  /** The rule as a sentence with its values. */
  readonly rule: string;
  readonly place: DiagnosticPlace;
  /** The loops open at the place, outermost first; none at the root. */
  readonly path: readonly PathStep[];
  /** The offending value, masked by the engine under the mask. */
  readonly datum: string;
  readonly origin: string;
  readonly code: ReporterCode;
}

/**
 * What the views read of the loaded file, already under its mask. Once the file closes or its mask
 * changes, every call is refused with the reason, never answered from the tables built since.
 */
export interface FileRepository {
  /** The segments of `range` in file order; past the end there are none. */
  segments(range: SegmentRange): Promise<readonly SegmentRow[]>;
  /** Every loop instance in file order, or unavailable with the engine's reason. */
  loops(): Promise<Fact<readonly LoopRow[]>>;
  /** Segment `segment` (0-based) decoded into its elements, or hidden or unavailable. */
  segmentDetail(segment: number): Promise<SegmentDetail>;
  /** The details of `segments` (0-based) in the order asked, read together; none when none is asked. */
  segmentDetails(segments: readonly number[]): Promise<readonly SegmentDetail[]>;
  /** Every diagnostic in the order reported, or unavailable with the engine's reason. */
  diagnostics(): Promise<Fact<readonly DiagnosticRow[]>>;
  /** Runs a person's own `statement` over the file's tables under the mask, cancellable; at most ROW_CAP rows come back. */
  freeQuery(statement: string): RunningQuery;
  /** The tables a person's own statement can read, with their columns, and the file's tables the engine refused. */
  schema(): Promise<Schema>;
}

/** A call on the repository of a file that closed or whose mask changed since: what was not read. */
export class StaleError extends Error {
  override readonly name = 'StaleError';

  constructor(what: string) {
    super(`${what}: the file was closed or its mask changed since this repository was handed out · read from the loaded file the viewer holds now`);
  }
}

/** Throws a StaleError saying `what` failed once `live` says false. */
export const guardOf =
  (live: () => boolean) =>
  (what: string): void => {
    if (!live()) throw new StaleError(what);
  };

/** The loaded file, one object per load: a new file or a new mask is a new object. */
export interface LoadedFile {
  readonly facts: FileFacts;
  readonly mask: MaskKind;
  readonly repository: FileRepository;
}
