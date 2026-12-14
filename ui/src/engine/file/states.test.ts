import { describe, expect, test } from 'vitest';
import { LARGE_FILE_BYTES, fileStateOf, transition } from './states.ts';
import type { FileEvent, FilePhase, Load, Reading } from './states.ts';
import { handleOf } from '../ports/files.ts';
import { MaskKey } from './mask.ts';
import { emptyFileOf, loadedFileOf } from '../memory/tables.ts';
import type { Mask } from './mask.ts';
import type { FileFacts, FileRepository, LoadedFile } from '../ports/repository.ts';

// Files are compared by identity: the machine passes them on and never reads them.
expect.addEqualityTesters([(a, b) => (a instanceof Blob && b instanceof Blob ? a === b : undefined)]);

const KEY = MaskKey.random();
const MASKED: Mask = { kind: 'masked', key: KEY };
const SHOWN: Mask = { kind: 'shown' };
const [H1, H2] = [handleOf('fixed-1.x12'), handleOf('fixed-2.x12')];
const FACTS = { segments: { kind: 'read', value: 63 }, diagnostics: { kind: 'read', value: 0 } } as FileFacts;
const REPOSITORY: FileRepository = loadedFileOf(emptyFileOf(FACTS), 'masked').repository;
const LEASE = Symbol('load');
const fileOf = (mask: Mask['kind']): LoadedFile => ({ facts: FACTS, mask, repository: REPOSITORY });
const SMALL = new Blob(['ISA']);
// One byte over the limit, from one MiB part repeated.
const MIB = new Blob([new Uint8Array(1024 * 1024)]);
const LARGE = new Blob([...Array<Blob>(LARGE_FILE_BYTES / MIB.size).fill(MIB), 'x']);
// Labelled, so that equality tells the loads apart.
const pending = (label: string): Promise<Reading> => Object.assign(new Promise<Reading>(() => {}), { label });
const [WORK, OTHER, NEXT] = [pending('work'), pending('other'), pending('next')];

const named = { name: 'a.835', size: 3, mask: MASKED };
const EMPTY: FilePhase = { kind: 'empty', mask: MASKED };
const TOO_LARGE: FilePhase = { ...named, kind: 'too-large', size: LARGE.size, file: LARGE };
const LOADING: FilePhase = { ...named, kind: 'loading', work: WORK };
const LOADED_FILE = fileOf('masked');
const LOADED: FilePhase = { ...named, kind: 'loaded', handle: H1, lease: LEASE, file: LOADED_FILE };
const FAILED: FilePhase = { kind: 'failed', mask: MASKED, error: new Error('not X12') };
const loadingAs = (name: string, size: number, mask: Mask): FilePhase => ({ kind: 'loading', name, size, mask, work: NEXT });

const open = (file: Blob): FileEvent => ({ kind: 'open', name: 'b.835', file });
const reading = (mask: Mask['kind']): Reading => ({ handle: H2, lease: LEASE, file: fileOf(mask) });
const loaded = (work: Promise<Reading>, mask: Mask['kind'] = 'masked'): FileEvent => ({ kind: 'loaded', work, reading: reading(mask) });
const MASK_OFF: FileEvent = { kind: 'mask-off' };

// Each row: the phase, the event, the next phase, the handles released, and the loads started.
const ROWS: readonly [string, FilePhase, FileEvent, FilePhase, readonly string[], readonly [unknown, string][]][] = [
  ['open from empty loads the bytes with the mask', EMPTY, open(SMALL), loadingAs('b.835', 3, MASKED), [], [[{ kind: 'file', file: SMALL }, 'masked']]],
  ['open over a loaded file releases it', LOADED, open(SMALL), loadingAs('b.835', 3, MASKED), [H1], [[{ kind: 'file', file: SMALL }, 'masked']]],
  ['open while loading leaves that load stale', LOADING, open(SMALL), loadingAs('b.835', 3, MASKED), [], [[{ kind: 'file', file: SMALL }, 'masked']]],
  ['open over 20 MiB waits for confirmation', EMPTY, open(LARGE), { kind: 'too-large', name: 'b.835', size: LARGE.size, mask: MASKED, file: LARGE }, [], []],
  ['confirm loads a file that waits', TOO_LARGE, { kind: 'confirm' }, loadingAs('a.835', LARGE.size, MASKED), [], [[{ kind: 'file', file: LARGE }, 'masked']]],
  ['confirm with nothing waiting changes nothing', LOADED, { kind: 'confirm' }, LOADED, [], []],
  ['cancel drops a file that waits', TOO_LARGE, { kind: 'cancel' }, EMPTY, [], []],
  ['cancel with nothing waiting changes nothing', LOADING, { kind: 'cancel' }, LOADING, [], []],
  ['a mask change reads a loaded file again from its handle', LOADED, MASK_OFF, loadingAs('a.835', 3, SHOWN), [], [[{ kind: 'registered', handle: H1 }, 'shown']]],
  ['a mask change while loading waits for the landing', LOADING, MASK_OFF, { ...LOADING, mask: SHOWN }, [], []],
  ['a mask change with no file is kept for the next', EMPTY, MASK_OFF, { kind: 'empty', mask: SHOWN }, [], []],
  ['the mask already on changes nothing', FAILED, { kind: 'mask-on', key: KEY }, FAILED, [], []],
  ['the current load lands', LOADING, loaded(WORK), { ...named, kind: 'loaded', handle: H2, lease: LEASE, file: fileOf('masked') }, [], []],
  ['a landing read with the old mask reads again', LOADING, loaded(WORK, 'shown'), loadingAs('a.835', 3, MASKED), [], [[{ kind: 'registered', handle: H2 }, 'masked']]],
  ['a stale load landing releases its handle', LOADING, loaded(OTHER), LOADING, [H2], []],
  ['a load landing after a close releases its handle', EMPTY, loaded(WORK), EMPTY, [H2], []],
  ['the current load fails', LOADING, { kind: 'failed', work: WORK, error: FAILED.error }, FAILED, [], []],
  ['a stale load failing changes nothing', LOADING, { kind: 'failed', work: OTHER, error: FAILED.error }, LOADING, [], []],
  ['close releases a loaded file', LOADED, { kind: 'close' }, EMPTY, [H1], []],
  ['close while loading leaves that load stale', LOADING, { kind: 'close' }, EMPTY, [], []],
];

describe('the file transition', () => {
  test.each(ROWS)('%s', (_, phase, event, next, released, loads) => {
    const started: [unknown, string][] = [];
    const load: Load = (source, mask) => (started.push([source, mask.kind]), NEXT);
    const move = transition(phase, event, load);
    expect(move).toEqual({ phase: next, release: released });
    expect(started).toEqual(loads);
  });

  test('observers see no handle, no key and no file to read, and a loaded file as its load built it', () => {
    const seen = [EMPTY, TOO_LARGE, LOADING, LOADED, FAILED].map((phase) => JSON.stringify(fileStateOf(phase)));
    expect(seen.join()).not.toMatch(new RegExp(`${H1}|${KEY.sqlValue()}|"file":\\{\\}|work`));
    expect(fileStateOf(LOADED)).toEqual({ kind: 'loaded', name: 'a.835', size: 3, mask: 'masked', file: LOADED_FILE });
    expect(fileStateOf(FAILED)).toEqual({ kind: 'failed', mask: 'masked', message: 'not X12' });
  });
});
