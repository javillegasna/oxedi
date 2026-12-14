// The in-memory adapters of the ports, for tests and stories.
export { FixedFiles, FixedQueries } from './fixed.ts';
export type { Answer } from './fixed.ts';
export { FixedLifecycle } from './lifecycle.ts';
export type { BootOutcome } from './lifecycle.ts';
export { FixedTables, emptyFileOf, loadedFileOf } from './tables.ts';
export { NO_TABLES, freeOver, runningOf } from './free.ts';
export type { FixedAnswer, FreeOf } from './free.ts';
export type { DetailsOf, DiagnosticsOf, FixedFile, LoopsOf, SegmentsOf } from './tables.ts';
