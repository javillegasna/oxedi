// What views import: the ports, their in-memory adapters, what a file reads as and its queries.
// The host element alone imports host.ts, which boots the engine behind the ports.
export { FileError, QueryError } from './ports/index.ts';
export type { BootStage, Cell, EngineLifecycle, EngineState, FileHandle, FileRegistry, Queries, QueryFailure, Rows, SqlValue } from './ports/index.ts';
export { DIAGNOSTICS, FILE, FILE_SUMMARY, SEGMENTS, SEGMENT_ROWS_SQL, ShapeError, buildSql, dropSql } from './file/index.ts';
export type { Fact, FileFacts, FileRepository, FileState, FileSummary, LoadedFile, MaskKind, SegmentId, SegmentRange, SegmentRow, SegmentText } from './file/index.ts';
export { FixedFiles, FixedLifecycle, FixedQueries } from './memory/index.ts';
export type { Answer, BootOutcome } from './memory/index.ts';
