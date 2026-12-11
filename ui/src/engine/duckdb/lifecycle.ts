// The engine's lifecycle as one state machine: each state carries its data, transition() moves it.
import { Machine, isCurrent, to } from '../machine/machine.ts';
import type { Move } from '../machine/machine.ts';
import { bootErrorOf } from './steps.ts';
import type { BootStage, EngineBootError } from './steps.ts';

/** What a boot yields: the handles of a running engine, and its version. */
export interface Versioned {
  readonly version: string;
}

export type Phase<R> =
  | { readonly kind: 'idle' }
  | { readonly kind: 'starting'; readonly work: Promise<R> }
  | { readonly kind: 'ready'; readonly running: R }
  | { readonly kind: 'failed'; readonly error: EngineBootError }
  | { readonly kind: 'stopped' };

export type Event<R> =
  | { readonly kind: 'start'; readonly begin: () => Promise<R> }
  | { readonly kind: 'booted'; readonly work: Promise<R>; readonly running: R }
  | { readonly kind: 'boot-failed'; readonly work: Promise<R>; readonly error: EngineBootError }
  | { readonly kind: 'stop' };

const isBusy = <R>(phase: Phase<R>): boolean => phase.kind === 'starting' || phase.kind === 'ready';

/** The one place the lifecycle moves: one case per event, one line per outcome. */
export function transition<R>(phase: Phase<R>, event: Event<R>): Move<Phase<R>, R> {
  switch (event.kind) {
    // A start joins a boot that runs or succeeded; from idle, failed or stopped it boots anew.
    case 'start':
      return to(isBusy(phase) ? phase : { kind: 'starting', work: event.begin() });
    // A boot that lands after a stop or a newer start is stale: its handles are released.
    case 'booted':
      return isCurrent(phase, event.work) ? to({ kind: 'ready', running: event.running }) : { phase, release: [event.running] };
    case 'boot-failed':
      return to(isCurrent(phase, event.work) ? { kind: 'failed', error: event.error } : phase);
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

/**
 * Runs the machine: the methods send events and wait; `release` frees a running engine's handles,
 * and `releaseFailed` receives, as an Error, what a release that failed rejected with.
 */
export class Lifecycle<R extends Versioned> {
  readonly #boot: () => Promise<R>;
  readonly #machine: Machine<Phase<R>, Event<R>, EngineState, R>;

  constructor(boot: () => Promise<R>, release: (running: R) => Promise<void>, releaseFailed: (error: Error) => void) {
    this.#boot = boot;
    const rules = { transition, project: stateOf, release, releases: 'the running engine', releaseFailed };
    this.#machine = new Machine<Phase<R>, Event<R>, EngineState, R>({ kind: 'idle' }, rules);
  }

  /** Calls `listener` with the state now and on every change; the returned function unsubscribes. */
  subscribe(listener: (state: EngineState) => void): () => void {
    return this.#machine.subscribe(listener);
  }

  /** Boots, or joins the boot that runs; rejects with its EngineBootError when it fails. */
  async start(): Promise<void> {
    this.#machine.send({ kind: 'start', begin: () => this.#begin() });
    const phase = await this.#machine.settled();
    if (phase.kind === 'failed') throw phase.error;
  }

  async stop(): Promise<void> {
    await this.#machine.send({ kind: 'stop' });
  }

  /** The running engine: waits for a boot that runs, and in any other phase throws `refused(phase)`. */
  protected async running(refused: (phase: string) => Error): Promise<R> {
    const phase = await this.#machine.settled();
    if (phase.kind === 'ready') return phase.running;
    throw refused(phase.kind);
  }

  #begin(): Promise<R> {
    const work = this.#boot();
    const failed = (error: unknown): Event<R> => ({ kind: 'boot-failed', work, error: bootErrorOf(error, 'worker', 'the worker', 'the engine did not boot') });
    return this.#machine.track(work, (running) => ({ kind: 'booted', work, running }), failed);
  }
}
