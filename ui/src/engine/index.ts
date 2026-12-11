// What views import: the Queries port and its in-memory adapter. The host element alone imports
// host.ts, which boots the engine behind the port.
export { QueryError } from './port.ts';
export type { Cell, Queries, Rows, SqlValue } from './port.ts';
export { FixedQueries } from './fixed.ts';
export type { Answer } from './fixed.ts';
