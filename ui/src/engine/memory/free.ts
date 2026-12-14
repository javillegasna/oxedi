// The in-memory side of a person's own statements, for tests and stories: a file's schema and the
// answer each statement lands with, and a free connection over fixed queries.
import type { FreeQueries, QueryAnswer, RunningQuery, Schema } from '../ports/free-queries.ts';
import type { Queries } from '../ports/queries.ts';

/** What a statement lands with: an answer, or nothing until it is cancelled. */
export type FixedAnswer = QueryAnswer | { readonly kind: 'never' };

/** A file's tables for a person's statements: its schema, and the answer of each statement. */
export interface FreeOf {
  readonly schema: Schema;
  readonly answer: (statement: string) => FixedAnswer;
}

/** A file whose statements find no table: the schema is empty and every statement is refused as DuckDB would. */
export const NO_TABLES: FreeOf = {
  schema: { tables: [], unavailable: [] },
  answer: (statement) => ({ kind: 'refused', message: `Catalog Error: no table exists for ${JSON.stringify(statement)}` }),
};

/** A running statement that lands with `fixed` a task later, or, cancelled first, with `cancelled`. */
export function runningOf(fixed: FixedAnswer): RunningQuery {
  let cancel = (): void => undefined;
  const cancelled = new Promise<QueryAnswer>((done) => (cancel = () => done({ kind: 'cancelled' })));
  const landed = fixed.kind === 'never' ? cancelled : Promise.race([cancelled, Promise.resolve().then(() => fixed)]);
  return { answer: landed, cancel };
}

/** The free connection over `queries`: the engine's statements answered as `queries` answers them, a person's as `free` gives. */
export const freeOver = (queries: Queries, free: FreeOf = NO_TABLES): FreeQueries => ({
  runFree: (sql, params) => queries.run(sql, params),
  send: (statement) => runningOf(free.answer(statement)),
});
