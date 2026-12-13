// The element's engine: its ports are built through the seam on first use and dropped on stop, so
// nothing of the engine is requested before a file is opened, and a new engine-base takes effect.
import type { EngineUrls } from '../engine/host.ts';
import type { Built, EngineLifecycle, EngineState, FileHandle, FileRegistry, FileTables, Mask } from '../engine/index.ts';

/** What the element runs on: an engine's file registry, its lifecycle, and the tables it reads a file into. */
export interface Ports {
  readonly tables: FileTables;
  readonly files: FileRegistry;
  readonly lifecycle: EngineLifecycle;
}

/** The seam: ports for the engine at `urls`; `releaseFailed` receives what a release rejected with. */
export type MakePorts = (urls: EngineUrls, releaseFailed: (error: Error) => void) => Ports;

type Made = { readonly kind: 'none' } | { readonly kind: 'built'; readonly ports: Ports; readonly unsubscribe: () => void };

/** Builds its ports with `make` when first used and forwards to them; `stop` drops them. */
export class DeferredEngine implements FileTables, FileRegistry, EngineLifecycle {
  readonly #make: () => Ports;
  readonly #listeners = new Set<(state: EngineState) => void>();
  #built: Made = { kind: 'none' };
  #state: EngineState = { kind: 'idle' };

  /** `make` may throw, as an engine-base the engine cannot use does; the call that built then fails. */
  constructor(make: () => Ports) {
    this.#make = make;
  }

  subscribe(listener: (state: EngineState) => void): () => void {
    this.#listeners.add(listener);
    listener(this.#state);
    return () => this.#listeners.delete(listener);
  }

  async start(): Promise<void> {
    await this.#ports().lifecycle.start();
  }

  /** Stops the engine and drops its ports; the next use builds them again. */
  async stop(): Promise<void> {
    const built = this.#built;
    if (built.kind === 'none') return;
    this.#built = { kind: 'none' };
    try {
      await built.ports.lifecycle.stop();
    } finally {
      built.unsubscribe();
    }
  }

  async build(handle: FileHandle, mask: Mask, live: () => boolean): Promise<Built> {
    return this.#ports().tables.build(handle, mask, live);
  }

  // The tables of an engine that was stopped went with it: there is nothing left to drop.
  async drop(): Promise<void> {
    if (this.#built.kind === 'built') await this.#built.ports.tables.drop();
  }

  // Loading a file is the one use that needs a running engine: each registration starts it, or
  // joins the boot that runs, so an opened file that is never loaded requests nothing.
  async register(bytes: Uint8Array): Promise<FileHandle> {
    const ports = this.#ports();
    await ports.lifecycle.start();
    return ports.files.register(bytes);
  }

  // A handle of an engine that was stopped went with it: there is nothing left to release.
  async release(handle: FileHandle): Promise<void> {
    if (this.#built.kind === 'built') await this.#built.ports.files.release(handle);
  }

  #ports(): Ports {
    if (this.#built.kind === 'built') return this.#built.ports;
    const ports = this.#make();
    const unsubscribe = ports.lifecycle.subscribe((state) => this.#tell(state));
    this.#built = { kind: 'built', ports, unsubscribe };
    return ports;
  }

  #tell(state: EngineState): void {
    this.#state = state;
    for (const listener of this.#listeners) listener(state);
  }
}
