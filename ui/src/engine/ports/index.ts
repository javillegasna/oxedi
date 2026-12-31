// The contracts the engine is used through, naming no engine: the Queries, FileRegistry and
// FileTables ports, and the repository a loaded file is read through.
export { QueryError } from './queries.ts';
export { ROW_CAP } from './free-queries.ts';
export type { Extent, FreeQueries, QueryAnswer, Reference, ResultColumn, RunningQuery, RowCount, Schema, SchemaColumn, SchemaTable, UnavailableTable } from './free-queries.ts';
export type { Cell, Queries, QueryFailure, Rows, SqlValue } from './queries.ts';
export type { BootStage, EngineLifecycle, EngineState } from './lifecycle.ts';
export { FileError } from './files.ts';
export type { FileHandle, FileRegistry } from './files.ts';
export type { Fact, FileFacts, FileRepository, FileSummary, LoadedFile, LoopParent, LoopRow, MaskKind, ComponentDetail, ElementDetail, ElementName, HiddenComponent, HiddenElement, LineDelimiters, SegmentDetail, DiagnosticPlace, DiagnosticRow, PathStep, ReporterCode, SnipLevel, SegmentId, SegmentRange, SegmentRow, SegmentText } from './repository.ts';
export type { Built, FileTables, Mask, MaskSecret } from './tables.ts';
export { StaleError, guardOf } from './repository.ts';
