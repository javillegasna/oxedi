// The boot as data: each step names its stage, the URL it reaches for and what its failure says.
import { reasonOf } from '../ports/queries.ts';

/** The engine's same-origin URLs, from the fixed layout under the host page's `engine-base`. */
export interface EngineUrls {
  /** `<base>duckdb/duckdb-browser-base.worker.js`. */
  readonly worker: string;
  /** `<base>duckdb/duckdb-base.wasm`. */
  readonly wasm: string;
  /** `<base>extensions`, with no trailing slash: DuckDB appends `/<DuckDB version>/wasm_eh/<name>`. */
  readonly extensions: string;
}

export type BootStage = 'worker' | 'wasm' | 'open' | 'extension';

const FIXES: Record<BootStage, string> = {
  worker: 'serve duckdb-browser-base.worker.js of @duckdb/duckdb-wasm there, as JavaScript',
  wasm: 'serve duckdb-base.wasm of the same @duckdb/duckdb-wasm as the worker there, as application/wasm',
  open: 'reload the page, and report it when it persists',
  extension: 'serve the oxedi extension built for DuckDB-WASM under that repository',
};

/** A boot that failed: the stage, the URL it reached for, the engine's reason, what to do. */
export class EngineBootError extends Error {
  override readonly name = 'EngineBootError';

  constructor(readonly stage: BootStage, readonly url: string, what: string) {
    super(`${what} · ${url} · ${FIXES[stage]}`);
  }
}

/** One step of a boot over the context `C`, which holds the engine's URLs; `T` is what it yields. */
export interface BootStep<C extends { readonly urls: EngineUrls }, T> {
  readonly stage: BootStage;
  readonly url: keyof EngineUrls;
  readonly failure: string;
  readonly run: (context: C) => Promise<T>;
}

/** `error` as a boot error, said as `failure` at `stage` and `url` unless it already is one. */
export function bootErrorOf(error: unknown, stage: BootStage, url: string, failure: string): EngineBootError {
  return error instanceof EngineBootError ? error : new EngineBootError(stage, url, `${failure}: ${reasonOf(error)}`);
}

async function attempt<C extends { readonly urls: EngineUrls }, T>(step: BootStep<C, T>, context: C, broken: Promise<never>): Promise<T> {
  try {
    return await Promise.race([step.run(context), broken]);
  } catch (error) {
    throw bootErrorOf(error, step.stage, context.urls[step.url], step.failure);
  }
}

/** Runs `steps`, which yield nothing, in order, then `last`, whose result it returns; each races `broken`. */
export async function runSteps<C extends { readonly urls: EngineUrls }, R>(
  context: C,
  steps: readonly BootStep<C, void>[],
  last: BootStep<C, R>,
  broken: Promise<never>,
): Promise<R> {
  for (const step of steps) await attempt(step, context, broken);
  return attempt(last, context, broken);
}
