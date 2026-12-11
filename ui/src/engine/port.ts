// The port views query through: SQL and its bound values in, typed rows out, with no engine named.

/**
 * One value of a result: SQL NULL is `null`; BIGINT and HUGEINT a `bigint`; DECIMAL its exact text;
 * DATE its `YYYY-MM-DD` text; BLOB a `Uint8Array`; LIST an array; STRUCT an object by field name.
 */
export type Cell = null | boolean | number | bigint | string | Uint8Array | readonly Cell[] | { readonly [field: string]: Cell };

/** A result: column names, and one array of cells per row in column order. */
export interface Rows {
  readonly columns: readonly string[];
  readonly rows: readonly (readonly Cell[])[];
}

/** A value bound to a `?` of the query, never written into its text. */
export type SqlValue = string | number | boolean;

/** What a view needs of the engine: one query with its bound values, answered as rows. */
export interface Queries {
  run(sql: string, params: readonly SqlValue[]): Promise<Rows>;
}

/** What a refused call to a stopped, idle or failed engine is told to do. */
export const START_FIRST = 'call start() and wait for it first';

/**
 * Why a query did not answer: the engine was not running, the engine refused the data the query
 * reads (a file it cannot read), or the query itself failed. Each has its own fix.
 */
export type QueryFailure = 'not-running' | 'data-refused' | 'query-failed';

const FIXES: Record<QueryFailure, string> = {
  'not-running': START_FIRST,
  'data-refused': "give the query data the engine reads; the reason is the engine's",
  'query-failed': 'correct the query',
};

/** A query that did not answer: the reason, the SQL, and the fix for its kind of failure. */
export class QueryError extends Error {
  override readonly name = 'QueryError';

  constructor(readonly sql: string, readonly failure: QueryFailure, readonly reason: string) {
    super(`${reason} · query ${JSON.stringify(sql)} · ${FIXES[failure]}`);
  }
}

export const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));
