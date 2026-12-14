import { describe, expect, test } from 'vitest';
import type { EngineState, FileFacts, FileState } from '../engine/index.ts';
import { emptyFileOf, loadedFileOf } from '../engine/index.ts';
import { MISSING_BASE, eventsOf, viewOf } from './view.ts';
import type { Base, View } from './view.ts';

const URLS: Base = { kind: 'urls', urls: { worker: '/w.js', wasm: '/d.wasm', extensions: '/x' } };
const REFUSED: Extract<Base, { kind: 'refused' }> = { kind: 'refused', message: 'engine-base "" is empty · write /engine/' };
const FACTS = { segments: { kind: 'read', value: 63 } } as FileFacts;
const named = { name: 'a.835', size: 1597, mask: 'masked' } as const;
const LOADED = loadedFileOf(emptyFileOf(FACTS), 'masked');

const ENGINE: Record<EngineState['kind'], EngineState> = {
  idle: { kind: 'idle' },
  starting: { kind: 'starting' },
  ready: { kind: 'ready', version: 'v1' },
  stopped: { kind: 'stopped' },
  failed: { kind: 'failed', stage: 'wasm', message: 'no wasm' },
};
const FILE: Record<FileState['kind'], FileState> = {
  empty: { kind: 'empty', mask: 'masked' },
  'too-large': { ...named, kind: 'too-large' },
  loading: { ...named, kind: 'loading' },
  loaded: { ...named, kind: 'loaded', file: LOADED },
  failed: { kind: 'failed', mask: 'masked', message: 'not X12' },
};
const ENGINES = Object.keys(ENGINE) as EngineState['kind'][];
const FILES = Object.keys(FILE) as FileState['kind'][];

// Each row: engine-base, the engine states, the file states, and the view every combination shows.
const ROWS: readonly [string, Base, readonly EngineState['kind'][], readonly FileState['kind'][], View][] = [
  ['a refused engine-base hides everything else', REFUSED, ENGINES, FILES, { kind: 'misconfigured', message: REFUSED.message }],
  ['a missing engine-base hides everything else', { kind: 'absent' }, ENGINES, FILES, { kind: 'misconfigured', message: MISSING_BASE }],
  ['an engine that did not boot comes before the file', URLS, ['failed'], FILES, { kind: 'failed', where: 'engine', message: 'no wasm' }],
  ['no file, whatever the engine does', URLS, ['idle', 'starting', 'ready', 'stopped'], ['empty'], { kind: 'empty' }],
  ['a large file waits for its answer', URLS, ['idle', 'starting', 'ready', 'stopped'], ['too-large'], { kind: 'too-large', name: 'a.835', size: 1597 }],
  ['a load on an engine not ready shows it starting', URLS, ['idle', 'starting', 'stopped'], ['loading'], { kind: 'starting', name: 'a.835', size: 1597 }],
  ['a load on a ready engine', URLS, ['ready'], ['loading'], { kind: 'loading', name: 'a.835', size: 1597 }],
  ['a loaded file', URLS, ['idle', 'starting', 'ready', 'stopped'], ['loaded'], { ...named, kind: 'loaded', file: LOADED }],
  ['a file that was not read', URLS, ['idle', 'starting', 'ready', 'stopped'], ['failed'], { kind: 'failed', where: 'file', message: 'not X12' }],
];

describe('viewOf', () => {
  test.each(ROWS)('%s', (_, base, engines, files, view) => {
    for (const engine of engines) for (const file of files) expect(viewOf(base, ENGINE[engine], FILE[file])).toEqual(view);
  });

  test('the rows cover every combination exactly once', () => {
    const covered = ROWS.flatMap(([, base, engines, files]) => engines.flatMap((e) => files.map((f) => `${base.kind} ${e} ${f}`)));
    expect(new Set(covered).size).toBe(covered.length);
    expect(covered.filter((row) => row.startsWith('urls'))).toHaveLength(ENGINES.length * FILES.length);
  });
});

test('a missing engine-base says to add the attribute, apart from an empty one', () => {
  expect(MISSING_BASE).toBe(
    'the element has no engine-base attribute · add one naming the same-origin folder that serves the engine, such as engine-base="/engine/"',
  );
});

describe('eventsOf', () => {
  const loaded: View = { ...named, kind: 'loaded', file: LOADED };
  const failed: View = { kind: 'failed', where: 'file', message: 'not X12' };

  test('oxedi-loaded fires on entering loaded, with no handle and no key, and not again while it stays', () => {
    expect(eventsOf({ kind: 'loading', name: 'a.835', size: 1597 }, loaded)).toEqual([
      { type: 'oxedi-loaded', detail: { name: 'a.835', size: 1597, facts: FACTS } },
    ]);
    expect(eventsOf(loaded, loaded)).toEqual([]);
  });

  test('oxedi-error fires on entering a problem, once, and again for another problem', () => {
    expect(eventsOf({ kind: 'empty' }, failed)).toEqual([{ type: 'oxedi-error', detail: { where: 'file', message: 'not X12' } }]);
    expect(eventsOf(failed, failed)).toEqual([]);
    expect(eventsOf(failed, { kind: 'misconfigured', message: 'm' })).toEqual([
      { type: 'oxedi-error', detail: { where: 'engine-base', message: 'm' } },
    ]);
    expect(eventsOf(failed, { kind: 'empty' })).toEqual([]);
  });
});
