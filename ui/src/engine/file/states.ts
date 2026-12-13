// The viewer's file as one state machine: each phase carries its data, transition() moves it, and
// observers see a projection with no handle and no key.
import type { FileHandle } from '../ports/files.ts';
import { isCurrent, to } from '../machine/machine.ts';
import type { Move } from '../machine/machine.ts';
import type { Mask, MaskKey, MaskKind } from './mask.ts';
import type { LoadedFile } from '../ports/repository.ts';

/** A file larger than this, 20 MiB, waits for the user's confirmation before it loads. */
export const LARGE_FILE_BYTES = 20 * 1024 * 1024;

/** What a load reads: a file it reads and registers, or a file registered already. */
export type Source = { readonly kind: 'file'; readonly file: Blob } | { readonly kind: 'registered'; readonly handle: FileHandle };

/** What a load lands with: the handle it holds, the lease its repository checks, and the loaded file. */
export interface Reading {
  readonly handle: FileHandle;
  /** Unique to this load: its repository answers while the loaded phase holds this lease. */
  readonly lease: symbol;
  readonly file: LoadedFile;
}

/** Starts a load, which holds its handle until it lands and releases it itself when it fails. */
export type Load = (source: Source, mask: Mask) => Promise<Reading>;

interface Named {
  readonly name: string;
  /** In bytes. */
  readonly size: number;
  readonly mask: Mask;
}

export type FilePhase =
  | { readonly kind: 'empty'; readonly mask: Mask }
  | (Named & { readonly kind: 'too-large'; readonly file: Blob })
  | (Named & { readonly kind: 'loading'; readonly work: Promise<Reading> })
  | (Named & { readonly kind: 'loaded'; readonly handle: FileHandle; readonly lease: symbol; readonly file: LoadedFile })
  | { readonly kind: 'failed'; readonly mask: Mask; readonly error: Error };

export type FileEvent =
  // A Blob, a File from a picker or a drop, holds its size and reads its bytes only when a load asks.
  | { readonly kind: 'open'; readonly name: string; readonly file: Blob }
  | { readonly kind: 'confirm' | 'cancel' | 'mask-off' | 'close' }
  | { readonly kind: 'mask-on'; readonly key: MaskKey }
  | { readonly kind: 'loaded'; readonly work: Promise<Reading>; readonly reading: Reading }
  | { readonly kind: 'failed'; readonly work: Promise<Reading>; readonly error: Error };

type FileMove = Move<FilePhase, FileHandle>;

const held = (phase: FilePhase): readonly FileHandle[] => (phase.kind === 'loaded' ? [phase.handle] : []);

const loading = ({ name, size, mask }: Named, source: Source, load: Load): FilePhase => ({
  kind: 'loading',
  name,
  size,
  mask,
  work: load(source, mask),
});

function opened(name: string, file: Blob, mask: Mask, load: Load): FilePhase {
  const named = { name, size: file.size, mask };
  return named.size > LARGE_FILE_BYTES ? { ...named, kind: 'too-large', file } : loading(named, { kind: 'file', file }, load);
}

// A loaded file reads again from its handle, which passes to the load; a load that runs reads
// again when it lands.
function masked(phase: FilePhase, mask: Mask, load: Load): FilePhase {
  if (phase.mask.kind === mask.kind) return phase;
  if (phase.kind !== 'loaded') return { ...phase, mask };
  return loading({ ...phase, mask }, { kind: 'registered', handle: phase.handle }, load);
}

function landed(phase: FilePhase, { work, reading }: { readonly work: Promise<Reading>; readonly reading: Reading }, load: Load): FileMove {
  if (!isCurrent(phase, work)) return { phase, release: [reading.handle] };
  if (reading.file.mask !== phase.mask.kind) return to(loading(phase, { kind: 'registered', handle: reading.handle }, load));
  const { handle, lease, file } = reading;
  return to({ kind: 'loaded', name: phase.name, size: phase.size, mask: phase.mask, handle, lease, file });
}

/** The one place the file moves: one case per event; `load` starts the loads a move begins. */
export function transition(phase: FilePhase, event: FileEvent, load: Load): FileMove {
  switch (event.kind) {
    // Opening replaces the file: a loaded one is released, a running load turns stale.
    case 'open':
      return { phase: opened(event.name, event.file, phase.mask, load), release: held(phase) };
    case 'confirm':
      return to(phase.kind === 'too-large' ? loading(phase, { kind: 'file', file: phase.file }, load) : phase);
    case 'cancel':
      return to(phase.kind === 'too-large' ? { kind: 'empty', mask: phase.mask } : phase);
    case 'mask-on':
      return to(masked(phase, { kind: 'masked', key: event.key }, load));
    case 'mask-off':
      return to(masked(phase, { kind: 'shown' }, load));
    // A stale landing releases its handle; a failed load released its own.
    case 'loaded':
      return landed(phase, event, load);
    case 'failed':
      return to(isCurrent(phase, event.work) ? { kind: 'failed', mask: phase.mask, error: event.error } : phase);
    case 'close':
      return { phase: { kind: 'empty', mask: phase.mask }, release: held(phase) };
  }
}

/** What observers see of the file: no handle and no key; a loaded file is the object its load built. */
export type FileState =
  | { readonly kind: 'empty'; readonly mask: MaskKind }
  | { readonly kind: 'too-large' | 'loading'; readonly name: string; readonly size: number; readonly mask: MaskKind }
  | { readonly kind: 'loaded'; readonly name: string; readonly size: number; readonly mask: MaskKind; readonly file: LoadedFile }
  | { readonly kind: 'failed'; readonly mask: MaskKind; readonly message: string };

export function fileStateOf(phase: FilePhase): FileState {
  const mask = phase.mask.kind;
  switch (phase.kind) {
    case 'empty':
      return { kind: phase.kind, mask };
    case 'too-large':
    case 'loading':
      return { kind: phase.kind, name: phase.name, size: phase.size, mask };
    case 'loaded':
      return { kind: phase.kind, name: phase.name, size: phase.size, mask, file: phase.file };
    case 'failed':
      return { kind: phase.kind, mask, message: phase.error.message };
  }
}
