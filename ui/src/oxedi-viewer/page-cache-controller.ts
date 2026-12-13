// Runs the page cache for its host: it feeds the cache its events, reads the pages the cache asks for
// and asks the host to render again when a page changes.
import type { ReactiveControllerHost } from 'lit';
import type { SegmentRange, SegmentRow } from '../engine/index.ts';
import { EMPTY_CACHE, transition } from './page-cache.ts';
import type { PageCache, PageEvent } from './page-cache.ts';

const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/** Reads a range of the loaded file's segments, as FileSession.segments does. */
export type ReadSegments = (range: SegmentRange) => Promise<readonly SegmentRow[]>;

export class PageCacheController {
  readonly #host: ReactiveControllerHost;
  readonly #read: ReadSegments;
  #cache: PageCache = EMPTY_CACHE;

  constructor(host: ReactiveControllerHost, read: ReadSegments) {
    this.#host = host;
    this.#read = read;
  }

  get cache(): PageCache {
    return this.#cache;
  }

  /** The rows from `first` to `last` (0-based, included) are shown: their pages are read when absent. */
  shown(first: number, last: number): void {
    this.#send({ kind: 'range-shown', first, last });
  }

  /** The file is loaded with its current mask: the range shown last is read for it. */
  fileReady(): void {
    this.#send({ kind: 'file-ready' });
  }

  fileClosed(): void {
    this.#send({ kind: 'file-closed' });
  }

  maskChanged(): void {
    this.#send({ kind: 'mask-changed' });
  }

  #send(event: PageEvent): void {
    const before = this.#cache;
    const { cache, load } = transition(before, event);
    this.#cache = cache;
    if (cache.pages !== before.pages) this.#host.requestUpdate();
    for (const { page, range } of load) {
      const generation = cache.generation;
      this.#read(range).then(
        (rows) => this.#send({ kind: 'page-arrived', generation, page, rows }),
        (error: unknown) => this.#send({ kind: 'page-failed', generation, page, reason: reasonOf(error) }),
      );
    }
  }
}
