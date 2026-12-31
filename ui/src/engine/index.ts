// What views import: the contracts, the repository a loaded file is read through and its types, and
// the in-memory adapters for tests and stories; no SQL leaves the engine. The host element alone
// imports host.ts, which builds the engine and the SQL tables behind the ports.
export { FileError, StaleError } from './ports/index.ts';
export type { BootStage, Built, EngineLifecycle, EngineState, FileHandle, FileRegistry, FileTables, Mask, MaskSecret } from './ports/index.ts';
export type { Fact, FileFacts, FileRepository, FileSummary, LoadedFile, LoopParent, LoopRow, MaskKind, ComponentDetail, ElementDetail, ElementName, HiddenComponent, HiddenElement, LineDelimiters, SegmentDetail, DiagnosticPlace, DiagnosticRow, PathStep, ReporterCode, SnipLevel, SegmentId, SegmentRange, SegmentRow, SegmentText } from './ports/index.ts';
export type { FileState } from './file/index.ts';
export { FixedFiles, FixedLifecycle, FixedTables, emptyFileOf, loadedFileOf } from './memory/index.ts';
export type { BootOutcome, DetailsOf, DiagnosticsOf, FixedFile, LoopsOf, SegmentsOf } from './memory/index.ts';
export { NO_TABLES, freeOver, runningOf } from './memory/index.ts';
export type { FixedAnswer, FreeOf } from './memory/index.ts';
export { ROW_CAP } from './ports/index.ts';
export type { Cell, Extent, QueryAnswer, Reference, ResultColumn, RunningQuery, RowCount, Schema, SchemaColumn, SchemaTable, UnavailableTable } from './ports/index.ts';
