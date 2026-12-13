// The in-memory adapter of the FileTables port, for tests and stories: each build answers with the
// data it was given, and its repository reads that data, refusing once its file is not current.
import type { FileHandle } from '../ports/files.ts';
import { guardOf } from '../ports/repository.ts';
import type { FileFacts, FileRepository, LoadedFile, MaskKind, SegmentRange, SegmentRow } from '../ports/repository.ts';
import type { Built, FileTables, Mask } from '../ports/tables.ts';

/** The segments of a range as the file holds them, shown; a masked repository hides their text. */
export type SegmentsOf = (range: SegmentRange) => readonly SegmentRow[];

/** What a build answers: a file's facts and segments, a refusal with its reason, or never. */
export type FixedFile =
  | { readonly kind: 'file'; readonly facts: FileFacts; readonly segments: SegmentsOf }
  | { readonly kind: 'refused'; readonly reason: string }
  | { readonly kind: 'never' };

const hidden = (row: SegmentRow): SegmentRow => ({ ...row, text: { kind: 'hidden' } });

function repositoryOf(segments: SegmentsOf, mask: MaskKind, live: () => boolean): FileRepository {
  const guard = guardOf(live);
  return {
    // The answer arrives a task later, as an engine's would, and is checked again when it does.
    segments: async (range) => {
      guard('the segments were not read');
      const rows = segments(range);
      await Promise.resolve();
      guard('the segments were not read');
      return mask === 'masked' ? rows.map(hidden) : rows;
    },
  };
}

/** A loaded file over `file`'s data under `mask`, for a view's tests and stories; it is always current. */
export const loadedFileOf = ({ facts, segments }: Extract<FixedFile, { readonly kind: 'file' }>, mask: MaskKind): LoadedFile =>
  Object.freeze({ facts, mask, repository: repositoryOf(segments, mask, () => true) });

/** Answers each build with what `reply` gives at that moment; `calls` keeps every build and drop. */
export class FixedTables implements FileTables {
  readonly #reply: () => FixedFile;
  readonly calls: string[] = [];

  constructor(reply: FixedFile | (() => FixedFile)) {
    this.#reply = typeof reply === 'function' ? reply : () => reply;
  }

  async build(handle: FileHandle, mask: Mask, live: () => boolean): Promise<Built> {
    this.calls.push(`build ${handle} ${mask.kind}`);
    const reply = this.#reply();
    switch (reply.kind) {
      case 'file':
        return { facts: reply.facts, repository: repositoryOf(reply.segments, mask.kind, live) };
      case 'refused':
        throw new Error(reply.reason);
      case 'never':
        return new Promise(() => {});
    }
  }

  async drop(): Promise<void> {
    this.calls.push('drop');
  }
}
