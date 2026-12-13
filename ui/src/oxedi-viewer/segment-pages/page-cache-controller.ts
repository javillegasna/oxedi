// Runs the page cache for its view: it feeds the cache its events, reads the pages the cache asks
// for from the loaded file's repository and asks the view to render again when a page changes.
import type { ReactiveControllerHost } from 'lit';
import type { LoadedFile } from '../../engine/index.ts';
import { EMPTY_CACHE, transition } from './page-cache.ts';
import type { PageCache, PageEvent } from './page-cache.ts';

const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/** The file whose segments are read: the loaded file, or none. */
export type PagedFile = LoadedFile | { readonly kind: 'none' };

const NONE: PagedFile = { kind: 'none' };
const isLoaded = (file: PagedFile): file is LoadedFile => 'repository' in file;

export class PageCacheController {
  readonly #host: ReactiveControllerHost;
  #file: PagedFile = NONE;
  #cache: PageCache = EMPTY_CACHE;

  constructor(host: ReactiveControllerHost) {
    this.#host = host;
  }

  get cache(): PageCache {
    return this.#cache;
  }

  /** The rows from `first` to `last` (0-based, included) are shown: their pages are read when absent. */
  shown(first: number, last: number): void {
    this.#send({ kind: 'range-shown', first, last });
  }

  /** Another file, or the same one under another mask, or none: the cache starts again from it. */
  fileChanged(file: PagedFile): void {
    this.#file = file;
    this.#send({ kind: 'file-changed', ready: isLoaded(file) });
  }

  #send(event: PageEvent): void {
    const before = this.#cache;
    const { cache, load } = transition(before, event);
    this.#cache = cache;
    if (cache.pages !== before.pages) this.#host.requestUpdate();
    const file = this.#file;
    if (!isLoaded(file)) return;
    for (const { page, range } of load) {
      const generation = cache.generation;
      file.repository.segments(range).then(
        (rows) => this.#send({ kind: 'page-arrived', generation, page, rows }),
        (error: unknown) => this.#send({ kind: 'page-failed', generation, page, reason: reasonOf(error) }),
      );
    }
  }
}
