// The DuckDB-WASM adapter of Queries: the only file that imports the engine library.
import { AsyncDuckDB, VoidLogger } from '@duckdb/duckdb-wasm';
import type { AsyncDuckDBConnection } from '@duckdb/duckdb-wasm';
import { readRows } from './duckdb-cells.ts';
import { QueryError, reasonOf } from './port.ts';
import type { Queries, Rows, SqlValue } from './port.ts';
import { Lifecycle } from './states.ts';
import { EngineBootError, runSteps } from './steps.ts';
import type { BootStep, EngineUrls } from './steps.ts';

interface Booting {
  readonly urls: EngineUrls;
  readonly db: AsyncDuckDB;
}

interface Running {
  readonly db: AsyncDuckDB;
  readonly connection: AsyncDuckDBConnection;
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
  run: async ({ db }) => ({ db, connection: await db.connect(), version: await db.getVersion() }),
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

async function query(connection: AsyncDuckDBConnection, sql: string, params: readonly SqlValue[]) {
  if (params.length === 0) return connection.query(sql);
  const statement = await connection.prepare(sql);
  try {
    return await statement.query(...params);
  } finally {
    await statement.close();
  }
}

/** DuckDB-WASM in its worker with the oxedi extension, answering the Queries port. */
export class DuckDbEngine extends Lifecycle<Running> implements Queries {
  constructor(readonly urls: EngineUrls) {
    super(
      () => boot(urls),
      ({ db }) => db.terminate(),
    );
  }

  async run(sql: string, params: readonly SqlValue[]): Promise<Rows> {
    const { connection } = await this.running(sql);
    try {
      return readRows(await query(connection, sql, params));
    } catch (error) {
      throw new QueryError(sql, `the query failed: ${reasonOf(error)}`, 'correct the query');
    }
  }
}
