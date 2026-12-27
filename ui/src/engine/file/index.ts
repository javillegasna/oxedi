// The loaded file: its mask, one module per table it is read into, the facade over them that answers
// the FileTables port, its state machine and the session that runs it.
export { MaskKey } from './mask.ts';
export type { Mask, MaskKind } from './mask.ts';
export { ShapeError, readFile } from './reads.ts';
export type { FileQuery } from './reads.ts';
export type { Fact, FileFacts, FileRepository, FileSummary, LoadedFile, SegmentId, SegmentRange, SegmentRow, SegmentText } from '../ports/repository.ts';
export { SqlFileTables } from './sql-tables.ts';
export { FILE, FILE_SUMMARY } from './tables/file.ts';
export { DIAGNOSTICS } from './tables/diagnostics.ts';
export { SEGMENTS, SEGMENT_ROWS_SQL, displayText } from './tables/segments.ts';
export { NO_SET, buildSql, dropSql } from './tables/table.ts';
export { FileSession } from './session.ts';
export { LARGE_FILE_BYTES } from './states.ts';
export type { FileState } from './states.ts';
