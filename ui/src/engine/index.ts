// What views import: the Queries and FileRegistry ports, their in-memory adapters, and what a file
// reads as. The host element alone imports host.ts, which boots the engine behind the ports.
export { QueryError } from './port.ts';
export type { Cell, Queries, QueryFailure, Rows, SqlValue } from './port.ts';
export { FileError } from './files.ts';
export type { FileHandle, FileRegistry } from './files.ts';
export { ShapeError } from './reads.ts';
export type { Fact, FileFacts, FileSummary } from './reads.ts';
export type { FileState } from './file-states.ts';
export type { MaskKind } from './mask.ts';
export { FixedFiles, FixedQueries } from './fixed.ts';
export type { Answer } from './fixed.ts';
