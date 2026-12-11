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

/** A query refused or failed: why, the SQL, and what to do. */
export class QueryError extends Error {
  override readonly name = 'QueryError';

  constructor(readonly sql: string, what: string, fix: string) {
    super(`${what} · query ${JSON.stringify(sql)} · ${fix}`);
  }
}

export const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));
