// The in-memory lifecycle, for tests and stories: an engine that boots to the outcome it is given.
import type { EngineLifecycle, EngineState } from '../ports/lifecycle.ts';

/** How a boot ends: ready with a version, or failed at a stage. */
export type BootOutcome = Extract<EngineState, { readonly kind: 'ready' | 'failed' }>;

/** Boots to `outcome` when it settles; a boot that never settles keeps the engine starting. */
export class FixedLifecycle implements EngineLifecycle {
  #state: EngineState = { kind: 'idle' };
  readonly #outcome: Promise<BootOutcome>;
  readonly #listeners = new Set<(state: EngineState) => void>();

  constructor(outcome: Promise<BootOutcome> = Promise.resolve({ kind: 'ready', version: 'memory' })) {
    this.#outcome = outcome;
  }

  subscribe(listener: (state: EngineState) => void): () => void {
    this.#listeners.add(listener);
    listener(this.#state);
    return () => this.#listeners.delete(listener);
  }

  async start(): Promise<void> {
    if (this.#state.kind !== 'ready') this.#move({ kind: 'starting' });
    const outcome = await this.#outcome;
    if (this.#state.kind !== 'stopped') this.#move(outcome);
    if (outcome.kind === 'failed') throw new Error(outcome.message);
  }

  async stop(): Promise<void> {
    this.#move({ kind: 'stopped' });
  }

  #move(state: EngineState): void {
    this.#state = state;
    for (const listener of this.#listeners) listener(state);
  }
}
