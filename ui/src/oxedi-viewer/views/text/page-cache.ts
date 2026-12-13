// The segments read so far, by page, as one state machine: a range shown asks for the pages it needs,
// an answer fills its page, and another loaded file (a new file or mask) empties the cache and reads
// the range shown last from it.
import type { SegmentRange, SegmentRow } from '../../../engine/index.ts';

/** Segments in a page; page `n` holds segments from `n * PAGE_SIZE` on. */
export const PAGE_SIZE = 200;

/** A page's state; a page never asked for is absent. */
export type Page =
  | { readonly kind: 'absent' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'loaded'; readonly rows: readonly SegmentRow[] }
  | { readonly kind: 'failed'; readonly reason: string };

/** The rows shown last: none yet, or from `first` to `last` (0-based, included). */
export type Shown = { readonly kind: 'none' } | { readonly kind: 'rows'; readonly first: number; readonly last: number };

/**
 * The pages asked for in this `generation`, the count of loaded files seen so far; nothing is read
 * while there is no loaded file (`ready` false).
 */
export interface PageCache {
  readonly generation: number;
  readonly ready: boolean;
  readonly shown: Shown;
  readonly pages: ReadonlyMap<number, Exclude<Page, { readonly kind: 'absent' }>>;
}

export type PageEvent =
  | { readonly kind: 'range-shown'; readonly first: number; readonly last: number }
  | { readonly kind: 'page-arrived'; readonly generation: number; readonly page: number; readonly rows: readonly SegmentRow[] }
  | { readonly kind: 'page-failed'; readonly generation: number; readonly page: number; readonly reason: string }
  | { readonly kind: 'file-changed'; readonly ready: boolean };

/** The cache after an event, and the pages to read now, each with its segment range. */
export interface PageMove {
  readonly cache: PageCache;
  readonly load: readonly { readonly page: number; readonly range: SegmentRange }[];
}

export const EMPTY_CACHE: PageCache = { generation: 0, ready: false, shown: { kind: 'none' }, pages: new Map() };

const ABSENT: Page = { kind: 'absent' };

export const pageOf = (cache: PageCache, page: number): Page => cache.pages.get(page) ?? ABSENT;

/** The page that holds segment `index` (0-based). */
export const pageIndex = (index: number): number => Math.floor(index / PAGE_SIZE);

const stay = (cache: PageCache): PageMove => ({ cache, load: [] });

// The pages of the range shown that are absent are marked loading and read, when there is a file.
function loaded(cache: PageCache): PageMove {
  if (!cache.ready || cache.shown.kind === 'none') return stay(cache);
  const { first, last } = cache.shown;
  const wanted = Array.from({ length: pageIndex(last) - pageIndex(first) + 1 }, (_, at) => pageIndex(first) + at);
  const absent = wanted.filter((page) => !cache.pages.has(page));
  if (absent.length === 0) return stay(cache);
  const pages = new Map(cache.pages);
  for (const page of absent) pages.set(page, { kind: 'loading' });
  return { cache: { ...cache, pages }, load: absent.map((page) => ({ page, range: { first: page * PAGE_SIZE, limit: PAGE_SIZE } })) };
}

function shown(cache: PageCache, first: number, last: number): PageMove {
  if (!Number.isSafeInteger(first) || !Number.isSafeInteger(last) || first < 0 || last < first) return stay(cache);
  return loaded({ ...cache, shown: { kind: 'rows', first, last } });
}

// An answer for an earlier file or mask, or for a page no longer loading, is dropped, not written.
function settled(cache: PageCache, generation: number, page: number, value: Exclude<Page, { readonly kind: 'absent' }>): PageMove {
  if (generation !== cache.generation || pageOf(cache, page).kind !== 'loading') return stay(cache);
  return stay({ ...cache, pages: new Map(cache.pages).set(page, value) });
}

/** The one place the cache changes. */
export function transition(cache: PageCache, event: PageEvent): PageMove {
  switch (event.kind) {
    case 'range-shown':
      return shown(cache, event.first, event.last);
    case 'page-arrived':
      return settled(cache, event.generation, event.page, { kind: 'loaded', rows: event.rows });
    case 'page-failed':
      return settled(cache, event.generation, event.page, { kind: 'failed', reason: event.reason });
    // A new generation keeps the range shown, and reads it from the new file when there is one.
    case 'file-changed':
      return loaded({ ...cache, generation: cache.generation + 1, ready: event.ready, pages: new Map() });
  }
}

/** What the cache holds for segment `index`: not read yet, a failed page with its reason, or the row. */
export type CachedRow =
  | { readonly kind: 'pending' }
  | { readonly kind: 'failed'; readonly reason: string }
  | { readonly kind: 'row'; readonly row: SegmentRow };

const PENDING: CachedRow = { kind: 'pending' };

export function rowAt(cache: PageCache, index: number): CachedRow {
  const page = pageOf(cache, pageIndex(index));
  switch (page.kind) {
    case 'absent':
    case 'loading':
      return PENDING;
    case 'failed':
      return { kind: 'failed', reason: page.reason };
    case 'loaded': {
      const row = page.rows[index - pageIndex(index) * PAGE_SIZE];
      return row === undefined ? PENDING : { kind: 'row', row };
    }
  }
}
