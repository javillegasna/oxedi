// The real adapter: DuckDB-WASM with the oxedi extension, its boot, its lifecycle and its cells.
export { DuckDbEngine } from './adapter.ts';
export { EngineBaseError, engineUrls } from './base.ts';
export type { EngineBaseProblem } from './base.ts';
export { CellError } from './cells.ts';
export type { EngineState } from './lifecycle.ts';
export { EngineBootError } from './steps.ts';
export type { BootStage, EngineUrls } from './steps.ts';
