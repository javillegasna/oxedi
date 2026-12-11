import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import type { Plugin } from 'vite';

const DIST = new URL('node_modules/@duckdb/duckdb-wasm/dist/', import.meta.url);
/** The oxedi extension that `make duckdb-wasm` builds. */
const EXTENSION = fileURLToPath(new URL('../build/wasm_eh/extension/oxedi/oxedi.duckdb_extension.wasm', import.meta.url));
export const ENGINE_BASE = '/engine/';

// The version DuckDB-WASM's engine reports and puts in the path it asks the repository for, not
// the one the extension is built for; a bump that moves it fails ui-engine-test naming the new path.
const DUCKDB_WASM_VERSION = 'v2.0.1';
const EXTENSION_PATH = `extensions/${DUCKDB_WASM_VERSION}/wasm_eh/oxedi.duckdb_extension.wasm`;

export interface EngineFile {
  readonly body: Buffer;
  readonly type: string;
}

const file = (path: string | URL): EngineFile => ({
  body: readFileSync(path),
  type: String(path).endsWith('.wasm') ? 'application/wasm' : 'text/javascript',
});

/** The files served under ENGINE_BASE, by their path below it; the extension only once built. */
export function engineFiles(): Map<string, EngineFile> {
  const files = new Map(
    ['duckdb-browser-base.worker.js', 'duckdb-base.wasm'].map((name) => [`duckdb/${name}`, file(new URL(name, DIST))]),
  );
  if (existsSync(EXTENSION)) files.set(EXTENSION_PATH, file(EXTENSION));
  return files;
}

/** Serves the engine's files under ENGINE_BASE in the dev and test servers, and copies them into a build. */
export function engineFilesPlugin(): Plugin {
  const files = engineFiles();
  return {
    name: 'oxedi-engine-files',
    configureServer(server) {
      server.middlewares.use(ENGINE_BASE, (request, response, next) => {
        const found = files.get(new URL(request.url ?? '/', 'http://engine').pathname.slice(1));
        if (found === undefined) return next();
        response.setHeader('content-type', found.type);
        response.end(found.body);
      });
    },
    generateBundle() {
      for (const [path, { body }] of files) this.emitFile({ type: 'asset', fileName: `${ENGINE_BASE.slice(1)}${path}`, source: body });
    },
  };
}
