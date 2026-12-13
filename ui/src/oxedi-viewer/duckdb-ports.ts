// The production factory of the element's `makePorts` seam, apart from the seam itself so that the
// seam's tests run in Node without loading DuckDB-WASM.
import { DuckDbEngine } from '../engine/host.ts';
import type { MakePorts } from './deferred-engine.ts';

/** The production seam: DuckDB-WASM with the oxedi extension behind every port. */
export const duckDbPorts: MakePorts = (urls, releaseFailed) => {
  const engine = new DuckDbEngine(urls, releaseFailed);
  return { queries: engine, files: engine, lifecycle: engine };
};
