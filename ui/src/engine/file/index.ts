// The loaded file: its mask, one module per table it is read into and the facade over them, what is
// read of them, its state machine and the session that runs it.
export { MaskKey } from './mask.ts';
export type { Mask, MaskKind } from './mask.ts';
export { ShapeError, readFile } from './reads.ts';
export type { Fact, FileFacts, FileQuery, FileSummary } from './reads.ts';
export { FILE, FILE_SUMMARY } from './tables/file.ts';
export { DIAGNOSTICS } from './tables/diagnostics.ts';
export { SEGMENTS, SEGMENT_ROWS_SQL, displayText, readSegmentRows } from './tables/segments.ts';
export type { SegmentId, SegmentRange, SegmentRow, SegmentText } from './tables/segments.ts';
export { buildSql, dropSql } from './tables/table.ts';
export { FileSession } from './session.ts';
export { LARGE_FILE_BYTES } from './states.ts';
export type { FileState } from './states.ts';
