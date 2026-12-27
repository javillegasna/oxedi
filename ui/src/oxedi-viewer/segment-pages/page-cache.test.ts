import type { ReactiveControllerHost } from 'lit';
import { describe, expect, test } from 'vitest';
import { emptyFileOf, loadedFileOf } from '../../engine/index.ts';
import type { FileFacts, LoadedFile, SegmentRange, SegmentRow } from '../../engine/index.ts';
import { EMPTY_CACHE, PAGE_SIZE, pageOf, rowAt, transition } from './page-cache.ts';
import type { PageCache, PageEvent } from './page-cache.ts';
import { PageCacheController } from './page-cache-controller.ts';

const row = (segment: number): SegmentRow => ({ segment, id: { kind: 'named', id: 'LX' }, text: { kind: 'shown', text: `LX*${segment}~` } });
const ROWS = [row(0), row(1)];
const READY: PageCache = { ...EMPTY_CACHE, ready: true };
const SHOWN = { kind: 'rows', first: 150, last: 450 } as const;
const LOADING: PageCache = { generation: 3, ready: true, shown: { kind: 'rows', first: 0, last: 10 }, pages: new Map([[0, { kind: 'loading' }]]) };

// Each row: the cache, the event, the pages after it, the generation after it and the pages to read.
const ROWS_TABLE: readonly [string, PageCache, PageEvent, Record<number, string>, number, readonly number[]][] = [
  ['a range shown asks for every absent page it covers', READY, { kind: 'range-shown', first: 150, last: 450 }, { 0: 'loading', 1: 'loading', 2: 'loading' }, 0, [0, 1, 2]],
  ['a range shown before the file is ready reads nothing yet', EMPTY_CACHE, { kind: 'range-shown', first: 150, last: 450 }, {}, 0, []],
  ['a loaded file reads the range shown last', { ...EMPTY_CACHE, shown: SHOWN }, { kind: 'file-changed', ready: true }, { 0: 'loading', 1: 'loading', 2: 'loading' }, 1, [0, 1, 2]],
  ['a page already asked for is not asked again', LOADING, { kind: 'range-shown', first: 0, last: 10 }, { 0: 'loading' }, 3, []],
  ['a range out of order asks for nothing', READY, { kind: 'range-shown', first: 10, last: 0 }, {}, 0, []],
  ['an answer fills its page', LOADING, { kind: 'page-arrived', generation: 3, page: 0, rows: ROWS }, { 0: 'loaded' }, 3, []],
  ['a failure marks its page', LOADING, { kind: 'page-failed', generation: 3, page: 0, reason: 'gone' }, { 0: 'failed' }, 3, []],
  ['a late answer for another file or mask is dropped', LOADING, { kind: 'page-arrived', generation: 2, page: 0, rows: ROWS }, { 0: 'loading' }, 3, []],
  ['an answer for a page not asked for is dropped', LOADING, { kind: 'page-arrived', generation: 3, page: 7, rows: ROWS }, { 0: 'loading' }, 3, []],
  ['no file empties the cache and reads nothing', LOADING, { kind: 'file-changed', ready: false }, {}, 4, []],
  ['another loaded file empties the cache and reads the range shown from it', LOADING, { kind: 'file-changed', ready: true }, { 0: 'loading' }, 4, [0]],
];

describe('the page cache', () => {
  test('no file keeps the range shown and reads nothing, then a loaded file reads that range again', () => {
    const emptied = transition(LOADING, { kind: 'file-changed', ready: false }).cache;
    expect([emptied.ready, emptied.shown, transition(emptied, { kind: 'range-shown', first: 0, last: 10 }).load]).toEqual([false, LOADING.shown, []]);
    expect(transition(emptied, { kind: 'file-changed', ready: true }).load.map(({ page }) => page)).toEqual([0]);
  });

  test.each(ROWS_TABLE)('%s', (_, cache, event, pages, generation, load) => {
    const move = transition(cache, event);
    expect(Object.fromEntries([...move.cache.pages].map(([page, value]) => [page, value.kind]))).toEqual(pages);
    expect([move.cache.generation, move.load.map(({ page }) => page)]).toEqual([generation, load]);
  });

  test('reads a page as a range of PAGE_SIZE segments from its first', () => {
    expect(transition(READY, { kind: 'range-shown', first: 401, last: 401 }).load).toEqual([{ page: 2, range: { first: 2 * PAGE_SIZE, limit: PAGE_SIZE } }]);
  });
});

const FACTS: FileFacts = { summary: { specVersion: '5010', transactionSet: '835', guide: 'X221A1', segments: 2, bytes: 9, elementDelimiter: '*', componentDelimiter: ':', segmentTerminator: '~', repetitionDelimiter: null }, segments: { kind: 'read', value: 2 }, diagnostics: { kind: 'read', value: 0 } };
const EMPTY = loadedFileOf(emptyFileOf(FACTS), 'shown');
const fileOf = (read: (range: SegmentRange) => Promise<readonly SegmentRow[]>): LoadedFile => ({ ...EMPTY, repository: { ...EMPTY.repository, segments: read } });

function controller() {
  let updates = 0;
  const host: ReactiveControllerHost = {
    addController: () => undefined,
    removeController: () => undefined,
    requestUpdate: () => void (updates += 1),
    updateComplete: Promise.resolve(true),
  };
  return { cache: new PageCacheController(host), updates: () => updates };
}
const settle = () => new Promise((done) => setTimeout(done));

test('the controller reads the pages the cache asks for, and asks the host to render each change', async () => {
  const asked: SegmentRange[] = [];
  const { cache, updates } = controller();
  cache.fileChanged(fileOf(async (range) => (asked.push(range), ROWS)));
  cache.shown(0, 10);
  await settle();
  expect([asked, pageOf(cache.cache, 0), updates()]).toEqual([[{ first: 0, limit: PAGE_SIZE }], { kind: 'loaded', rows: ROWS }, 3]);
});

test('the controller drops an answer that lands after the file changed, and records a failure with its reason', async () => {
  let answer: (rows: readonly SegmentRow[]) => void = () => undefined;
  const { cache } = controller();
  cache.fileChanged(fileOf(() => new Promise((done) => (answer = done))));
  cache.shown(0, 10);
  cache.fileChanged({ kind: 'none' });
  answer(ROWS);
  await settle();
  expect(pageOf(cache.cache, 0)).toEqual({ kind: 'absent' });
  const failing = controller();
  failing.cache.fileChanged(fileOf(async () => Promise.reject(new Error('the segments were not read: the file is empty'))));
  failing.cache.shown(0, 10);
  await settle();
  expect(pageOf(failing.cache.cache, 0)).toEqual({ kind: 'failed', reason: 'the segments were not read: the file is empty' });
});

test('rowAt reads a segment from its page: pending, failed with its reason, or its row', () => {
  const cache: PageCache = { ...EMPTY_CACHE, pages: new Map([[0, { kind: 'loaded', rows: ROWS }], [1, { kind: 'failed', reason: 'gone' }], [2, { kind: 'loading' }]]) };
  expect([rowAt(cache, 1), rowAt(cache, 5), rowAt(cache, PAGE_SIZE), rowAt(cache, 2 * PAGE_SIZE), rowAt(cache, 9 * PAGE_SIZE)]).toEqual([
    { kind: 'row', row: ROWS[1] },
    { kind: 'pending' },
    { kind: 'failed', reason: 'gone' },
    { kind: 'pending' },
    { kind: 'pending' },
  ]);
});
