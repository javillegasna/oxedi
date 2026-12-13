// What the element shows, derived from engine-base, the engine's state and the file's state, and
// the events a change of it fires.
import type { EngineUrls } from '../engine/host.ts';
import type { EngineState, FileFacts, FileState, LoadedFile, MaskKind } from '../engine/index.ts';

/** `engine-base` read: no attribute, the engine's URLs, or the message of why the value is refused. */
export type Base =
  | { readonly kind: 'absent' }
  | { readonly kind: 'urls'; readonly urls: EngineUrls }
  | { readonly kind: 'refused'; readonly message: string };

/** What an element with no engine-base attribute is told. */
export const MISSING_BASE =
  'the element has no engine-base attribute · add one naming the same-origin folder that serves the engine, such as engine-base="/engine/"';

/** Why the engine cannot be reached from `base`, which holds no URLs. */
export const baseProblem = (base: Exclude<Base, { readonly kind: 'urls' }>): string =>
  base.kind === 'absent' ? MISSING_BASE : base.message;

interface Named {
  readonly name: string;
  /** In bytes. */
  readonly size: number;
}

/** The one thing the element shows; its template switches on `kind`. */
export type View =
  | { readonly kind: 'misconfigured'; readonly message: string }
  | { readonly kind: 'empty' }
  | (Named & { readonly kind: 'starting' | 'too-large' | 'loading' })
  | (Named & { readonly kind: 'loaded'; readonly mask: MaskKind; readonly file: LoadedFile })
  | { readonly kind: 'failed'; readonly where: 'engine' | 'file'; readonly message: string };

// A load waits for the engine until it is ready, so a load on an engine that is not shows it starting.
function fileView(file: FileState, ready: boolean): View {
  switch (file.kind) {
    case 'empty':
      return { kind: 'empty' };
    case 'too-large':
      return { kind: 'too-large', name: file.name, size: file.size };
    case 'loading':
      return { kind: ready ? 'loading' : 'starting', name: file.name, size: file.size };
    case 'loaded':
      return { kind: 'loaded', name: file.name, size: file.size, mask: file.mask, file: file.file };
    case 'failed':
      return { kind: 'failed', where: 'file', message: file.message };
  }
}

/** A missing or refused engine-base comes first, then an engine that did not boot, then the file. */
export function viewOf(base: Base, engine: EngineState, file: FileState): View {
  if (base.kind !== 'urls') return { kind: 'misconfigured', message: baseProblem(base) };
  if (engine.kind === 'failed') return { kind: 'failed', where: 'engine', message: engine.message };
  return fileView(file, engine.kind === 'ready');
}

/** `oxedi-loaded`'s detail: what was read, with no handle and no key. */
export interface LoadedDetail extends Named {
  readonly facts: FileFacts;
}

/** `oxedi-error`'s detail: what failed, as the element shows it. */
export interface ErrorDetail {
  readonly where: 'engine-base' | 'engine' | 'file';
  readonly message: string;
}

export type ViewerEvent =
  | { readonly type: 'oxedi-loaded'; readonly detail: LoadedDetail }
  | { readonly type: 'oxedi-error'; readonly detail: ErrorDetail };

const errorsOf = (view: View): readonly ErrorDetail[] =>
  view.kind === 'misconfigured'
    ? [{ where: 'engine-base', message: view.message }]
    : view.kind === 'failed'
      ? [{ where: view.where, message: view.message }]
      : [];

const keyOf = ({ where, message }: ErrorDetail): string => `${where}\n${message}`;

/** The events of a move from `before` to `after`: each fires once, when its state is entered. */
export function eventsOf(before: View, after: View): readonly ViewerEvent[] {
  const shown = new Set(errorsOf(before).map(keyOf));
  const errors = errorsOf(after).filter((detail) => !shown.has(keyOf(detail)));
  const loaded: readonly ViewerEvent[] =
    after.kind === 'loaded' && before.kind !== 'loaded'
      ? [{ type: 'oxedi-loaded', detail: { name: after.name, size: after.size, facts: after.file.facts } }]
      : [];
  return [...loaded, ...errors.map((detail): ViewerEvent => ({ type: 'oxedi-error', detail }))];
}
