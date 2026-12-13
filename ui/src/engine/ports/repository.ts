// The loaded file as the views read it: one object per load, its facts and its repository, with the
// types they hold. No SQL, no handle and no key appear here.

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

/**
 * What the views read of the loaded file, already under its mask. Once the file closes or its mask
 * changes, every call is refused with the reason, never answered from the tables built since.
 */
export interface FileRepository {
  /** The segments of `range` in file order; past the end there are none. */
  segments(range: SegmentRange): Promise<readonly SegmentRow[]>;
  /** Every loop instance in file order, or unavailable with the engine's reason. */
  loops(): Promise<Fact<readonly LoopRow[]>>;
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
