// The loaded file: its mask, what is read of it, its state machine and the session that runs it.
export { MaskKey } from './mask.ts';
export type { Mask, MaskKind } from './mask.ts';
export { DIAGNOSTIC_COUNT, FILE_SUMMARY, SEGMENT_COUNT, ShapeError, readFacts, readFile } from './reads.ts';
export type { Fact, FileFacts, FileQuery, FileSummary } from './reads.ts';
export { FileSession } from './session.ts';
export { LARGE_FILE_BYTES } from './states.ts';
export type { FileState } from './states.ts';
export { SEGMENT_ROWS_SQL, displayText, readSegmentRows } from './segment-rows.ts';
export type { SegmentId, SegmentRange, SegmentRow, SegmentText } from './segment-rows.ts';
