// A Lit controller that follows a state machine while its host is connected.
import type { ReactiveController, ReactiveControllerHost } from 'lit';

/** A source that calls a new listener with its state at once, then on every change. */
export interface Observable<S> {
  subscribe(listener: (state: S) => void): () => void;
}

// The state the source holds now: it calls a new listener at once, so the first call is it.
function now<S>(source: Observable<S>): S {
  const seen: S[] = [];
  source.subscribe((state) => seen.push(state))();
  for (const state of seen) return state;
  throw new Error('the source did not call a new listener with its state; subscribe must call it at once');
}

/** Holds `source`'s state for the host: subscribed while connected, and asking for an update on each state. */
export class StateController<S> implements ReactiveController {
  readonly #host: ReactiveControllerHost;
  readonly #source: Observable<S>;
  #state: S;
  #unsubscribe: () => void = () => undefined;

  constructor(host: ReactiveControllerHost, source: Observable<S>) {
    this.#host = host;
    this.#source = source;
    this.#state = now(source);
    host.addController(this);
  }

  get state(): S {
    return this.#state;
  }

  hostConnected(): void {
    this.#unsubscribe = this.#source.subscribe((state) => {
      this.#state = state;
      this.#host.requestUpdate();
    });
  }

  hostDisconnected(): void {
    this.#unsubscribe();
  }
}
