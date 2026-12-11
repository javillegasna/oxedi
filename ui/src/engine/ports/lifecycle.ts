// The engine's lifecycle as its host sees it: the states it goes through, and start and stop.

/** Where a boot stopped: the worker, the wasm, opening the database, or loading the extension. */
export type BootStage = 'worker' | 'wasm' | 'open' | 'extension';

/** What observers see of the engine: no handles. */
export type EngineState =
  | { readonly kind: 'idle' | 'starting' | 'stopped' }
  | { readonly kind: 'ready'; readonly version: string }
  | { readonly kind: 'failed'; readonly stage: BootStage; readonly message: string };

/** An engine that boots when asked and says which state it is in. */
export interface EngineLifecycle {
  /** Calls `listener` with the state now and on every change; the returned function unsubscribes. */
  subscribe(listener: (state: EngineState) => void): () => void;
  /** Boots, or joins the boot that runs; rejects when it fails, as the failed state says. */
  start(): Promise<void>;
  stop(): Promise<void>;
}
