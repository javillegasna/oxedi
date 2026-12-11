// The engine's lifecycle as one state machine: each state carries its data, transition() moves it.
import { bootErrorOf } from './steps.ts';
import type { BootStage, EngineBootError } from './steps.ts';

/** What a boot yields: the handles of a running engine, and its version. */
export interface Versioned {
  readonly version: string;
}

export type Phase<R> =
  | { readonly kind: 'idle' }
  | { readonly kind: 'starting'; readonly boot: Promise<R> }
  | { readonly kind: 'ready'; readonly running: R }
  | { readonly kind: 'failed'; readonly error: EngineBootError }
  | { readonly kind: 'stopped' };

export type Event<R> =
  | { readonly kind: 'start'; readonly begin: () => Promise<R> }
  | { readonly kind: 'booted'; readonly boot: Promise<R>; readonly running: R }
  | { readonly kind: 'boot-failed'; readonly boot: Promise<R>; readonly error: EngineBootError }
  | { readonly kind: 'stop' };

/** The next phase, and the running handles the move leaves behind, for the caller to release. */
export interface Move<R> {
  readonly phase: Phase<R>;
  readonly release: readonly R[];
}

const to = <R>(phase: Phase<R>): Move<R> => ({ phase, release: [] });
const isCurrent = <R>(phase: Phase<R>, boot: Promise<R>): boolean => phase.kind === 'starting' && phase.boot === boot;

const isBusy = <R>(phase: Phase<R>): boolean => phase.kind === 'starting' || phase.kind === 'ready';

/** The one place the lifecycle moves: one case per event, one line per outcome. */
export function transition<R>(phase: Phase<R>, event: Event<R>): Move<R> {
  switch (event.kind) {
    // A start joins a boot that runs or succeeded; from idle, failed or stopped it boots anew.
    case 'start':
      return to(isBusy(phase) ? phase : { kind: 'starting', boot: event.begin() });
    // A boot that lands after a stop or a newer start is stale: its handles are released.
    case 'booted':
      return isCurrent(phase, event.boot) ? to({ kind: 'ready', running: event.running }) : { phase, release: [event.running] };
    case 'boot-failed':
      return to(isCurrent(phase, event.boot) ? { kind: 'failed', error: event.error } : phase);
    // A stop in any phase stops; a running engine's handles are released.
    case 'stop':
      return { phase: { kind: 'stopped' }, release: phase.kind === 'ready' ? [phase.running] : [] };
  }
}

/** What observers see of a phase: no handles. */
export type EngineState =
  | { readonly kind: 'idle' | 'starting' | 'stopped' }
  | { readonly kind: 'ready'; readonly version: string }
  | { readonly kind: 'failed'; readonly stage: BootStage; readonly message: string };

export function stateOf<R extends Versioned>(phase: Phase<R>): EngineState {
  if (phase.kind === 'ready') return { kind: 'ready', version: phase.running.version };
  if (phase.kind === 'failed') return { kind: 'failed', stage: phase.error.stage, message: phase.error.message };
  return { kind: phase.kind };
}

/** Runs the machine: the methods send events and wait; `release` frees a running engine's handles. */
export class Lifecycle<R extends Versioned> {
  #phase: Phase<R> = { kind: 'idle' };
  readonly #listeners = new Set<(state: EngineState) => void>();

  readonly #boot: () => Promise<R>;
  readonly #release: (running: R) => Promise<void>;

  constructor(boot: () => Promise<R>, release: (running: R) => Promise<void>) {
    this.#boot = boot;
    this.#release = release;
  }

  /** Calls `listener` with the state now and on every change; the returned function unsubscribes. */
  subscribe(listener: (state: EngineState) => void): () => void {
    this.#listeners.add(listener);
    listener(stateOf(this.#phase));
    return () => this.#listeners.delete(listener);
  }

  /** Boots, or joins the boot that runs; rejects with its EngineBootError when it fails. */
  async start(): Promise<void> {
    this.#send({ kind: 'start', begin: () => this.#begin() });
    const phase = this.#phase;
    if (phase.kind === 'starting') await phase.boot.catch(() => undefined);
    if (this.#phase.kind === 'failed') throw this.#phase.error;
  }

  async stop(): Promise<void> {
    await this.#send({ kind: 'stop' });
  }

  /** The running engine: waits for a boot that runs, and in any other phase throws `refused(phase)`. */
  protected async running(refused: (phase: string) => Error): Promise<R> {
    const phase = this.#phase;
    if (phase.kind === 'ready') return phase.running;
    if (phase.kind !== 'starting') throw refused(phase.kind);
    await phase.boot.catch(() => undefined);
    return this.running(refused);
  }

  #begin(): Promise<R> {
    const boot = this.#boot();
    boot.then(
      (running) => this.#send({ kind: 'booted', boot, running }),
      (error: unknown) => this.#send({ kind: 'boot-failed', boot, error: bootErrorOf(error, 'worker', 'the worker', 'the engine did not boot') }),
    );
    return boot;
  }

  // Async only for the releases: the phase moves before the first await.
  async #send(event: Event<R>): Promise<void> {
    const before = this.#phase;
    const { phase, release } = transition(before, event);
    this.#phase = phase;
    if (phase !== before) for (const listener of this.#listeners) listener(stateOf(phase));
    await Promise.all(release.map((running) => this.#release(running)));
  }
}
