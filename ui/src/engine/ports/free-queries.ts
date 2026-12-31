// The port a person's own SQL goes through: their statement in, a typed answer out, with a row cap
// and a cancel, and no engine named.
import type { Cell, Rows, SqlValue } from './queries.ts';
import type { Fact } from './repository.ts';

/** The most rows an answer holds; a result with more is cut there and says so. */
export const ROW_CAP = 10_000;

/** One column of a result: its name, its type as the engine writes it, and its cells, or why they could not be read. */
export interface ResultColumn {
  readonly name: string;
  readonly type: string;
  readonly cells: Fact<readonly Cell[]>;
}

/** Whether an answer holds every row of the result, or only the first `cap`. */
export type Extent = { readonly kind: 'whole' } | { readonly kind: 'cut'; readonly cap: number };

/** What a statement gave: its rows by column, the engine's refusal with its message, or nothing, as it was cancelled. */
export type QueryAnswer =
  | { readonly kind: 'rows'; readonly rowCount: number; readonly columns: readonly ResultColumn[]; readonly extent: Extent }
  | { readonly kind: 'refused'; readonly message: string }
  | { readonly kind: 'cancelled' };

/**
 * A statement on its way: its answer, and a cancel that makes the answer `cancelled` when it lands before
 * the result. The engine's refusal is an answer; the promise rejects only when the tables it reads could
 * not be built or the file is no longer the current one.
 */
export interface RunningQuery {
  readonly answer: Promise<QueryAnswer>;
  cancel(): void;
}

/** A column a query can read, by name and type. */
export interface SchemaColumn {
  readonly name: string;
  readonly type: string;
}

/** A column that holds the `row` of another table, as the engine's schema reports it. */
export interface Reference {
  readonly column: string;
  readonly table: string;
}

/** How many rows a name holds: its count, or none where the engine gives none without reading it whole. */
export type RowCount = { readonly kind: 'count'; readonly rows: number } | { readonly kind: 'none' };

/** A table or view a query can read: its name, its row count when it has one, its columns, and its references, outermost first. */
export interface SchemaTable {
  readonly name: string;
  readonly rows: RowCount;
  readonly columns: readonly SchemaColumn[];
  readonly references: readonly Reference[];
}

/** A table of the file the engine refuses for it, with its reason. */
export interface UnavailableTable {
  readonly name: string;
  readonly reason: string;
}

/** What a query can read: the tables and views there are, and the file's tables the engine refuses. */
export interface Schema {
  readonly tables: readonly SchemaTable[];
  readonly unavailable: readonly UnavailableTable[];
}

/**
 * The engine's connection for a person's own statements, apart from the one the viewer reads through,
 * so that a statement running or streaming never stands in the way of the viewer's reads.
 */
export interface FreeQueries {
  /** Runs one statement of the engine's own on that connection, with its bound values, whole. */
  runFree(sql: string, params: readonly SqlValue[]): Promise<Rows>;
  /** Sends a person's statement, reading at most `cap` rows of its result. */
  send(statement: string, cap: number): RunningQuery;
}
