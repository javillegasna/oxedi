import type { EngineUrls } from './steps.ts';

export type EngineBaseProblem = 'empty' | 'malformed' | 'cross-origin' | 'not-a-folder';

const EXAMPLE = 'write the same-origin path that serves the engine, such as /engine/';

/** An `engine-base` value the engine cannot use: which problem, the value, and what to write. */
export class EngineBaseError extends Error {
  override readonly name = 'EngineBaseError';

  constructor(readonly problem: EngineBaseProblem, readonly value: string, what: string, fix: string) {
    super(`engine-base ${JSON.stringify(value)} ${what} · ${fix}`);
  }
}

function parse(value: string, page: string): URL {
  try {
    return new URL(value, page);
  } catch {
    throw new EngineBaseError('malformed', value, 'is not a URL', EXAMPLE);
  }
}

function folderOf(value: string, page: string): URL {
  if (value.trim() === '') throw new EngineBaseError('empty', value, 'is empty', 'give it a value: the same-origin path that serves the engine, such as /engine/');
  const base = parse(value, page);
  const origin = new URL(page).origin;
  if (base.origin !== origin) {
    throw new EngineBaseError('cross-origin', value, `is on ${base.origin}, not on this page's ${origin}`, EXAMPLE);
  }
  if (!base.pathname.endsWith('/') || base.search !== '' || base.hash !== '') {
    const what = 'is not a folder: it must end with / and hold no query or fragment';
    throw new EngineBaseError('not-a-folder', value, what, `write ${base.pathname.replace(/\/?$/, '/')}`);
  }
  return base;
}

/** The engine's URLs under `value`, resolved against the page's URL `page`. */
export function engineUrls(value: string, page: string): EngineUrls {
  const base = folderOf(value, page);
  const at = (path: string): string => new URL(path, base).href;
  return {
    worker: at('duckdb/duckdb-browser-base.worker.js'),
    wasm: at('duckdb/duckdb-base.wasm'),
    extensions: at('extensions'),
  };
}
