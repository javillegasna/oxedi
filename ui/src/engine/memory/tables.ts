// The in-memory adapter of the FileTables port, for tests and stories: each build answers with the
// data it was given, and its repository reads that data, refusing once its file is not current.
import type { FileHandle } from '../ports/files.ts';
import { guardOf } from '../ports/repository.ts';
import type { DiagnosticRow, Fact, FileFacts, FileRepository, LoadedFile, LoopRow, MaskKind, SegmentDetail, SegmentRange, SegmentRow } from '../ports/repository.ts';
import type { Built, FileTables, Mask } from '../ports/tables.ts';
import { NO_TABLES, runningOf } from './free.ts';
import type { FreeOf } from './free.ts';

/** The segments of a range as the file holds them, shown; a masked repository hides their text. */
export type SegmentsOf = (range: SegmentRange) => readonly SegmentRow[];

/** The file's loops, or unavailable with the engine's reason; one that throws is a read that failed. */
export type LoopsOf = () => Fact<readonly LoopRow[]>;

/** A segment's detail as the file holds it, shown or unavailable; a masked repository hides a shown one. */
export type DetailsOf = (segment: number) => Exclude<SegmentDetail, { readonly kind: 'hidden' }>;

/** The file's diagnostics as the engine reports them under the mask, or unavailable; one that throws is a read that failed. */
export type DiagnosticsOf = () => Fact<readonly DiagnosticRow[]>;

/** What a build answers: a file's facts, segments, loops, segment details and diagnostics, a refusal with its reason, or never. */
export type FixedFile =
  | {
      readonly kind: 'file';
      readonly facts: FileFacts;
      readonly segments: SegmentsOf;
      readonly loops: LoopsOf;
      readonly details: DetailsOf;
      readonly diagnostics: DiagnosticsOf;
      readonly free: FreeOf;
    }
  | { readonly kind: 'refused'; readonly reason: string }
  | { readonly kind: 'never' };

const hidden = (row: SegmentRow): SegmentRow => ({ ...row, text: { kind: 'hidden' } });

type FileData = Extract<FixedFile, { readonly kind: 'file' }>;

function repositoryOf({ segments, loops, details, diagnostics, free }: FileData, mask: MaskKind, live: () => boolean): FileRepository {
  const guard = guardOf(live);
  const repository: FileRepository = {
    // The answer arrives a task later, as an engine's would, and is checked again when it does.
    segments: async (range) => {
      guard('the segments were not read');
      const rows = segments(range);
      await Promise.resolve();
      guard('the segments were not read');
      return mask === 'masked' ? rows.map(hidden) : rows;
    },
    loops: async () => {
      guard('the loops were not read');
      const answer = loops();
      await Promise.resolve();
      guard('the loops were not read');
      return answer;
    },
    segmentDetail: async (segment) => (await repository.segmentDetails([segment]))[0] ?? { kind: 'unavailable', segment, reason: `segment ${segment} was not read` },
    segmentDetails: async (segments) => {
      guard('the segments were not read');
      const answers = segments.map((segment) => details(segment));
      await Promise.resolve();
      guard('the segments were not read');
      return answers.map((detail): SegmentDetail => {
        if (mask === 'shown' || detail.kind !== 'shown') return detail;
        const elements = detail.elements.map(({ position, name, components }) => ({ position, name, components: components.map((part) => ({ position: part.position, name: part.name })) }));
        return { kind: 'hidden', segment: detail.segment, id: detail.id, elements };
      });
    },
    diagnostics: async () => {
      guard('the diagnostics were not read');
      const answer = diagnostics();
      await Promise.resolve();
      guard('the diagnostics were not read');
      return answer;
    },
    freeQuery: (statement) => {
      guard('the statement was not run');
      return runningOf(free.answer(statement));
    },
    schema: async () => {
      guard('the tables were not listed');
      await Promise.resolve();
      return free.schema;
    },
  };
  return repository;
}

/** A file of `facts` whose every read finds nothing: no segment, loop, segment detail or diagnostic. */
export const emptyFileOf = (facts: FileFacts): FileData => ({
  kind: 'file',
  facts,
  segments: () => [],
  loops: () => ({ kind: 'read', value: [] }),
  details: (segment) => ({ kind: 'unavailable', segment, reason: `segment ${segment} is not in the file` }),
  diagnostics: () => ({ kind: 'read', value: [] }),
  free: NO_TABLES,
});

/** A loaded file over `file`'s data under `mask`, for a view's tests and stories; it is always current. */
export const loadedFileOf = (file: FileData, mask: MaskKind): LoadedFile =>
  Object.freeze({ facts: file.facts, mask, repository: repositoryOf(file, mask, () => true) });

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
        return { facts: reply.facts, repository: repositoryOf(reply, mask.kind, live) };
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
