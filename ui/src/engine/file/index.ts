// The loaded file: its mask, the tables it is read into, what is read of them, its state machine and the session that runs it.
export { MaskKey } from './mask.ts';
export type { Mask, MaskKind } from './mask.ts';
export { FILE_SUMMARY, ShapeError, readFile } from './reads.ts';
export { buildSql, dropSql } from './build.ts';
export { FILE_TABLES } from './tables.ts';
export type { Fact, FileFacts, FileQuery, FileSummary } from './reads.ts';
export { FileSession } from './session.ts';
export { LARGE_FILE_BYTES } from './states.ts';
export type { FileState } from './states.ts';
export { SEGMENT_ROWS_SQL, displayText, readSegmentRows } from './segment-rows.ts';
export type { SegmentId, SegmentRange, SegmentRow, SegmentText } from './segment-rows.ts';
