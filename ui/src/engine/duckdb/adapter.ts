// The DuckDB-WASM adapter of Queries: the only file that imports the engine library.
import { AsyncDuckDB, VoidLogger } from '@duckdb/duckdb-wasm';
import type { AsyncDuckDBConnection } from '@duckdb/duckdb-wasm';
import { readRows } from './cells.ts';
import { sendCapped } from './send.ts';
import { FileError, handleOf } from '../ports/files.ts';
import type { FileHandle, FileRegistry } from '../ports/files.ts';
import { QueryError, START_FIRST, reasonOf } from '../ports/queries.ts';
import type { Queries, QueryFailure, Rows, SqlValue } from '../ports/queries.ts';
import type { FreeQueries, RunningQuery } from '../ports/free-queries.ts';
import { Lifecycle } from './lifecycle.ts';
import { EngineBootError, runSteps } from './steps.ts';
import type { BootStep, EngineUrls } from './steps.ts';

interface Booting {
  readonly urls: EngineUrls;
  readonly db: AsyncDuckDB;
}

interface Running {
  readonly db: AsyncDuckDB;
  readonly connection: AsyncDuckDBConnection;
  // A person's own statements run here, so that one running or streaming never holds up the viewer's reads.
  readonly free: AsyncDuckDBConnection;
  readonly version: string;
}

// LOAD reaches the whole database, so the step's own connection is closed after it.
async function loadOxedi({ db }: Booting): Promise<void> {
  const connection = await db.connect();
  try {
    await connection.query('LOAD oxedi');
  } finally {
    await connection.close();
  }
}

const STEPS: readonly BootStep<Booting, void>[] = [
  {
    stage: 'wasm',
    url: 'wasm',
    failure: "the engine's wasm did not load",
    run: async ({ db, urls }) => {
      await db.instantiate(urls.wasm);
    },
  },
  {
    stage: 'open',
    url: 'extensions',
    failure: 'the database did not open',
    run: ({ db, urls }) => db.open({ extensionRepository: urls.extensions, allowUnsignedExtensions: true }),
  },
  { stage: 'extension', url: 'extensions', failure: 'the oxedi extension did not load from the repository', run: loadOxedi },
];

const CONNECT: BootStep<Booting, Running> = {
  stage: 'open',
  url: 'extensions',
  failure: 'no connection opened',
  run: async ({ db }) => ({ db, connection: await db.connect(), free: await db.connect(), version: await db.getVersion() }),
};

// AsyncDuckDB only logs a worker that did not load and leaves its requests pending.
function workerFailure(worker: Worker, url: string): Promise<never> {
  return new Promise((_, reject) => {
    const fail = (): void => reject(new EngineBootError('worker', url, "the engine's worker did not load"));
    worker.addEventListener('error', fail, { once: true });
  });
}

async function boot(urls: EngineUrls): Promise<Running> {
  const worker = new Worker(urls.worker);
  const booting = { urls, db: new AsyncDuckDB(new VoidLogger(), worker) };
  return runSteps(booting, STEPS, CONNECT, workerFailure(worker, urls.worker)).catch((error: unknown) => {
    worker.terminate();
    throw error;
  });
}

// DuckDB names its exception's type first; an Invalid Input Error is the engine refusing the data a
// query reads (read_835's refusals), any other type a query that failed.
const failureOf = (error: unknown): QueryFailure =>
  reasonOf(error).startsWith('Invalid Input Error:') ? 'data-refused' : 'query-failed';

async function query(connection: AsyncDuckDBConnection, sql: string, params: readonly SqlValue[]) {
  if (params.length === 0) return connection.query(sql);
  const statement = await connection.prepare(sql);
  try {
    return await statement.query(...params);
  } finally {
    await statement.close();
  }
}

// A registered file's name: a fresh UUID, so a file's own name never reaches SQL or the engine.
const FILE_SUFFIX = '.x12';
const REPORT = 'reload the page, and report it when it persists';

/**
 * DuckDB-WASM in its worker with the oxedi extension, answering the Queries and FileRegistry ports;
 * `releaseFailed` receives what a stop that did not terminate the worker rejected with.
 */
export class DuckDbEngine extends Lifecycle<Running> implements Queries, FreeQueries, FileRegistry {
  constructor(readonly urls: EngineUrls, releaseFailed: (error: Error) => void) {
    super(
      () => boot(urls),
      ({ db }) => db.terminate(),
      releaseFailed,
    );
  }

  run(sql: string, params: readonly SqlValue[]): Promise<Rows> {
    return this.#run(sql, params, ({ connection }) => connection);
  }

  runFree(sql: string, params: readonly SqlValue[]): Promise<Rows> {
    return this.#run(sql, params, ({ free }) => free);
  }

  send(statement: string, cap: number): RunningQuery {
    const free = this.running((phase) => new QueryError(statement, 'not-running', `the engine is ${phase}`)).then(({ free }) => free);
    return sendCapped(free, statement, cap);
  }

  async #run(sql: string, params: readonly SqlValue[], on: (running: Running) => AsyncDuckDBConnection): Promise<Rows> {
    const running = await this.running((phase) => new QueryError(sql, 'not-running', `the engine is ${phase}`));
    try {
      return readRows(await query(on(running), sql, params));
    } catch (error) {
      throw new QueryError(sql, failureOf(error), reasonOf(error));
    }
  }

  /** Registers `bytes` in the engine's file system, which takes them over: they read as empty after. */
  async register(bytes: Uint8Array): Promise<FileHandle> {
    const handle = handleOf(`${crypto.randomUUID()}${FILE_SUFFIX}`);
    await this.#onFiles('the file was not registered with the engine', (db) => db.registerFileBuffer(handle, bytes));
    return handle;
  }

  async release(handle: FileHandle): Promise<void> {
    await this.#onFiles('the file was not released from the engine', (db) => db.dropFile(handle));
  }

  async #onFiles(what: string, work: (db: AsyncDuckDB) => Promise<unknown>): Promise<void> {
    const { db } = await this.running((phase) => new FileError(what, `the engine is ${phase}`, START_FIRST));
    await work(db).catch((error: unknown) => {
      throw new FileError(what, reasonOf(error), REPORT);
    });
  }
}
