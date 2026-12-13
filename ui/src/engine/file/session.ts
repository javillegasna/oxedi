// Runs the file machine for one viewer: it loads through the two ports, and makes the viewer's mask
// key, which never leaves it.
import { fileStateOf, transition } from './states.ts';
import type { FileEvent, FilePhase, FileState, Load, Reading, Source } from './states.ts';
import { FileError } from '../ports/files.ts';
import type { FileHandle, FileRegistry } from '../ports/files.ts';
import { Machine, releaseErrorOf } from '../machine/machine.ts';
import { MaskKey } from './mask.ts';
import type { Mask, MaskKind } from './mask.ts';
import { reasonOf } from '../ports/queries.ts';
import type { Queries } from '../ports/queries.ts';
import { buildTables, dropTables } from './build.ts';
import { readSegmentRows } from './segment-rows.ts';
import type { SegmentRange, SegmentRow } from './segment-rows.ts';

const errorOf = (error: unknown): Error =>
  error instanceof Error ? error : new FileError('the file was not loaded', reasonOf(error), 'reload the page, and report it when it persists');

const RELEASES = 'a file registered with the engine';
const TABLES = "the viewer's tables of a file";

const bytesOf = (file: Blob): Promise<Uint8Array> =>
  file.arrayBuffer().then(
    (buffer) => new Uint8Array(buffer),
    (error: unknown) => {
      throw new FileError('the file was not read', reasonOf(error), 'choose it again: it may have moved or changed since');
    },
  );

/** One viewer's file: each method sends its event and resolves once no load runs. */
export class FileSession {
  readonly #key = MaskKey.random();
  readonly #files: FileRegistry;
  readonly #queries: Queries;
  readonly #releaseFailed: (error: Error) => void;
  readonly #machine: Machine<FilePhase, FileEvent, FileState, FileHandle>;
  // The tables have fixed names, so their work runs one step at a time, in the order it was asked;
  // only that work reads and sets whether the engine holds them.
  #tables: Promise<unknown> = Promise.resolve();
  #built = false;

  /**
   * `releaseFailed` receives, as an Error, what a release or a drop of the file's tables that failed
   * rejected with: the engine may still hold that data. Patient data starts as `mask` says: masked unless the host chooses shown.
   */
  constructor(files: FileRegistry, queries: Queries, releaseFailed: (error: Error) => void, mask: MaskKind = 'masked') {
    this.#files = files;
    this.#queries = queries;
    this.#releaseFailed = releaseFailed;
    const initial: Mask = mask === 'masked' ? { kind: 'masked', key: this.#key } : { kind: 'shown' };
    this.#machine = new Machine<FilePhase, FileEvent, FileState, FileHandle>(
      { kind: 'empty', mask: initial },
      {
        transition: (phase, event) => transition(phase, event, this.#load),
        project: fileStateOf,
        release: (handle) => files.release(handle),
        releases: RELEASES,
        releaseFailed,
      },
    );
  }

  /** Calls `listener` with the state now and on every change; the returned function unsubscribes. */
  subscribe(listener: (state: FileState) => void): () => void {
    return this.#machine.subscribe(listener);
  }

  /** Opens `file` as `name`, replacing the file and its tables; its bytes are read only when it loads. */
  async open(name: string, file: Blob): Promise<void> {
    const dropped = this.#drop();
    await this.#run({ kind: 'open', name, file });
    await dropped;
  }

  /** Loads a file that waits for confirmation because it is larger than LARGE_FILE_BYTES. */
  confirm(): Promise<void> {
    return this.#run({ kind: 'confirm' });
  }

  cancel(): Promise<void> {
    return this.#run({ kind: 'cancel' });
  }

  mask(): Promise<void> {
    return this.#run({ kind: 'mask-on', key: this.#key });
  }

  unmask(): Promise<void> {
    return this.#run({ kind: 'mask-off' });
  }

  /** Closes the file and drops its tables, after any load that runs has built its own. */
  async close(): Promise<void> {
    const dropped = this.#drop();
    await this.#run({ kind: 'close' });
    await dropped;
  }

  /** Segments of the loaded file in `range`, read from its table under its mask; refused while no file is loaded. */
  async segments(range: SegmentRange): Promise<readonly SegmentRow[]> {
    const phase = this.#machine.phase;
    if (phase.kind !== 'loaded') throw new FileError('the segments were not read', `the file is ${phase.kind}`, 'open a file and wait for it to load');
    return readSegmentRows(this.#queries, phase.mask.kind, range);
  }

  #serial<T>(work: () => Promise<T>): Promise<T> {
    const run = this.#tables.then(work);
    this.#tables = run.catch(() => undefined);
    return run;
  }

  // Runs after the loads asked before it, and only when one built: the engine may not even run.
  // A drop that fails ends in the sink.
  #drop(): Promise<void> {
    return this.#serial(async () => {
      if (!this.#built) return;
      this.#built = false;
      await dropTables(this.#queries);
    }).catch(this.#dropFailed);
  }

  readonly #dropFailed = (failure: unknown): void => this.#releaseFailed(releaseErrorOf(TABLES, failure));

  async #run(event: FileEvent): Promise<void> {
    await this.#machine.send(event);
    await this.#machine.settled();
  }

  readonly #load: Load = (source, mask) => {
    const work = this.#serial(() => this.#read(source, mask));
    const failed = (error: unknown): FileEvent => ({ kind: 'failed', work, error: errorOf(error) });
    return this.#machine.track(work, (reading) => ({ kind: 'loaded', work, reading }), failed);
  };

  async #read(source: Source, mask: Mask): Promise<Reading> {
    const handle = source.kind === 'file' ? await this.#files.register(await bytesOf(source.file)) : source.handle;
    try {
      const facts = await buildTables(this.#queries, handle, mask);
      this.#built = true;
      return { handle, mask: mask.kind, facts };
    } catch (error) {
      this.#built = false;
      await dropTables(this.#queries).catch(this.#dropFailed);
      await this.#files.release(handle).catch((failure: unknown) => this.#releaseFailed(releaseErrorOf(RELEASES, failure)));
      throw error;
    }
  }
}
