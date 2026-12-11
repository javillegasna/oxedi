// The engine's lifecycle as one state machine: each state carries its data, transition() moves it.
import { QueryError } from './port.ts';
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

// A boot that lands after a stop, or after a newer start, is stale: its handles are released.
const MOVES = {
  start: <R>(phase: Phase<R>, begin: () => Promise<R>): Move<R> =>
    to(phase.kind === 'starting' || phase.kind === 'ready' ? phase : { kind: 'starting', boot: begin() }),
  booted: <R>(phase: Phase<R>, boot: Promise<R>, running: R): Move<R> =>
    isCurrent(phase, boot) ? to({ kind: 'ready', running }) : { phase, release: [running] },
  failed: <R>(phase: Phase<R>, boot: Promise<R>, error: EngineBootError): Move<R> =>
    to(isCurrent(phase, boot) ? { kind: 'failed', error } : phase),
  stop: <R>(phase: Phase<R>): Move<R> => ({ phase: { kind: 'stopped' }, release: phase.kind === 'ready' ? [phase.running] : [] }),
};

/** The one place the lifecycle moves. */
export function transition<R>(phase: Phase<R>, event: Event<R>): Move<R> {
  switch (event.kind) {
    case 'start':
      return MOVES.start(phase, event.begin);
    case 'booted':
      return MOVES.booted(phase, event.boot, event.running);
    case 'boot-failed':
      return MOVES.failed(phase, event.boot, event.error);
    case 'stop':
      return MOVES.stop(phase);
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

  constructor(
    private readonly boot: () => Promise<R>,
    private readonly release: (running: R) => Promise<void>,
  ) {}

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

  /** The running engine for `sql`: waits for a boot that runs, refuses in any other phase. */
  protected async running(sql: string): Promise<R> {
    const phase = this.#phase;
    if (phase.kind === 'ready') return phase.running;
    if (phase.kind !== 'starting') throw new QueryError(sql, `the engine is ${phase.kind}`, 'call start() and wait for it first');
    await phase.boot.catch(() => undefined);
    return this.running(sql);
  }

  #begin(): Promise<R> {
    const boot = this.boot();
    boot.then(
      (running) => this.#send({ kind: 'booted', boot, running }),
      (error: unknown) => this.#send({ kind: 'boot-failed', boot, error: bootErrorOf(error, 'worker', 'the worker', 'the engine did not boot') }),
    );
    return boot;
  }

  #send(event: Event<R>): Promise<unknown> {
    const before = this.#phase;
    const { phase, release } = transition(before, event);
    this.#phase = phase;
    if (phase !== before) for (const listener of this.#listeners) listener(stateOf(phase));
    return Promise.all(release.map((running) => this.release(running)));
  }
}
