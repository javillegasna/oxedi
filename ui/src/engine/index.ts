// What views import: the Queries and FileRegistry ports, their in-memory adapters, and what a file
// reads as. The host element alone imports host.ts, which boots the engine behind the ports.
export { FileError, QueryError } from './ports/index.ts';
export type { Cell, FileHandle, FileRegistry, Queries, QueryFailure, Rows, SqlValue } from './ports/index.ts';
export { ShapeError } from './file/index.ts';
export type { Fact, FileFacts, FileState, FileSummary, MaskKind } from './file/index.ts';
export { FixedFiles, FixedQueries } from './memory/index.ts';
export type { Answer } from './memory/index.ts';
