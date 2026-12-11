// The runner both state machines share: it holds the phase, moves it only through the machine's
// transition, tells observers each new phase's projection and releases what a move leaves behind.

/** The next phase, and what the move leaves behind for the runner to release. */
export interface Move<P, H> {
  readonly phase: P;
  readonly release: readonly H[];
}

export const to = <P, H>(phase: P): Move<P, H> => ({ phase, release: [] });

/** A phase that waits for work; at most one phase of a machine does. */
interface Waiting {
  readonly work: Promise<unknown>;
}

/** Whether `phase` waits for `work`: the result of any other work is stale. */
export const isCurrent = <P extends object>(phase: P, work: Promise<unknown>): phase is Extract<P, Waiting> =>
  'work' in phase && phase.work === work;

/** A release that rejected with something other than an Error: what was released, and the reason in full. */
export class ReleaseError extends Error {
  override readonly name = 'ReleaseError';

  constructor(what: string, reason: string) {
    super(`${what} was not released: ${reason} · reload the page, and report it when it persists`);
  }
}

/** The one place a release's rejection becomes an Error: itself when it is one, else a ReleaseError. */
export const releaseErrorOf = (what: string, error: unknown): Error =>
  error instanceof Error ? error : new ReleaseError(what, String(error));

/**
 * What makes a machine: its transition, what observers see of a phase, how a leftover is freed and
 * what it is called, and where a release that fails ends, so that none rejects into a chain nobody awaits.
 */
export interface Rules<P, E, S, H> {
  readonly transition: (phase: P, event: E) => Move<P, H>;
  readonly project: (phase: P) => S;
  readonly release: (held: H) => Promise<void>;
  readonly releases: string;
  readonly releaseFailed: (error: Error) => void;
}

export class Machine<P extends object, E, S, H> {
  #phase: P;
  readonly #rules: Rules<P, E, S, H>;
  readonly #listeners = new Set<(state: S) => void>();

  constructor(initial: P, rules: Rules<P, E, S, H>) {
    this.#phase = initial;
    this.#rules = rules;
  }

  get phase(): P {
    return this.#phase;
  }

  /** Calls `listener` with the state now and on every change; the returned function unsubscribes. */
  subscribe(listener: (state: S) => void): () => void {
    this.#listeners.add(listener);
    listener(this.#rules.project(this.#phase));
    return () => this.#listeners.delete(listener);
  }

  /** Moves the machine; resolves, and never rejects, when what the move leaves behind is released. */
  // Async only for the releases: the phase moves before the first await.
  async send(event: E): Promise<void> {
    const before = this.#phase;
    const { phase, release } = this.#rules.transition(before, event);
    this.#phase = phase;
    if (phase !== before) for (const listener of this.#listeners) listener(this.#rules.project(phase));
    const failed = (error: unknown): void => this.#rules.releaseFailed(releaseErrorOf(this.#rules.releases, error));
    await Promise.all(release.map((held) => this.#rules.release(held).catch(failed)));
  }

  /** Returns `work`, and sends `landed(value)` or `failed(error)` when it settles. */
  track<T>(work: Promise<T>, landed: (value: T) => E, failed: (error: unknown) => E): Promise<T> {
    work.then(
      (value) => this.send(landed(value)),
      (error: unknown) => this.send(failed(error)),
    );
    return work;
  }

  /** The phase once it waits for no work. */
  async settled(): Promise<P> {
    const phase = this.#phase;
    if (!('work' in phase)) return phase;
    await Promise.resolve(phase.work).catch(() => undefined);
    return this.settled();
  }
}
