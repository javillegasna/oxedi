// A person's statement on the free connection: its result streamed a batch at a time until the cap,
// the rest released, and a cancel from the person turning whatever lands next into `cancelled`.
import type { AsyncDuckDBConnection } from '@duckdb/duckdb-wasm';
import { ResultReader } from './columns.ts';
import type { ArrowField } from './cells.ts';
import { reasonOf } from '../ports/queries.ts';
import type { QueryAnswer, RunningQuery } from '../ports/free-queries.ts';

const CANCELLED: QueryAnswer = { kind: 'cancelled' };

// The reader knows its schema only once a batch has arrived; a result with no batch is read from it after.
function fieldsOf(schema: unknown): readonly ArrowField[] {
  const fields: unknown = typeof schema === 'object' && schema !== null && 'fields' in schema ? schema.fields : [];
  return Array.isArray(fields) ? fields : [];
}

/**
 * Frees the connection of a streamed result left before its end. DuckDB-WASM 1.33 has no call that
 * closes one: its stream iterator has only `next`, which releases the result when a fetch comes back
 * empty, so `return` or `cancel` on the Arrow reader never reaches the engine; `cancelSent` cancels only
 * a statement still pending; `close` disconnects, dropping the connection's temporary tables; and a whole
 * statement (`query`) is refused while the result is open. Reading the rest to its end would cost the
 * whole result, so a one-row statement is started instead, which replaces the open result, and read.
 */
async function releaseOpenResult(free: AsyncDuckDBConnection): Promise<void> {
  const reader = await free.send('SELECT 1 AS released', true);
  await reader.readAll();
}

async function streamed(free: AsyncDuckDBConnection, statement: string, cap: number, stopped: () => boolean): Promise<QueryAnswer> {
  const reader = await free.send(statement, true);
  let result: ResultReader | 'none' = 'none';
  let depleted = false;
  try {
    for await (const batch of reader) {
      if (stopped()) return CANCELLED;
      result = result === 'none' ? new ResultReader(fieldsOf(batch.schema), cap) : result;
      if (!result.add(batch)) return result.answer({ kind: 'cut', cap });
    }
    depleted = true;
    if (stopped()) return CANCELLED;
    return (result === 'none' ? new ResultReader(fieldsOf(reader.schema), cap) : result).answer({ kind: 'whole' });
  } finally {
    // Every way out before the end (the cap, a cancel, a thrown error) leaves the result open.
    if (!depleted) await releaseOpenResult(free);
  }
}

/** Sends `statement` on `connection` once it opens; the answer never rejects: a failure is the engine's refusal. */
export function sendCapped(connection: Promise<AsyncDuckDBConnection>, statement: string, cap: number): RunningQuery {
  let cancelled = false;
  const stopped = (): boolean => cancelled;
  const answer = connection
    .then((free) => streamed(free, statement, cap, stopped))
    .catch((error: unknown): QueryAnswer => (cancelled ? CANCELLED : { kind: 'refused', message: reasonOf(error) }));
  return {
    answer,
    cancel: () => {
      cancelled = true;
      // A cancel that reaches no running statement changes nothing: the next batch or answer reads the flag.
      void connection.then((free) => free.cancelSent()).catch(() => false);
    },
  };
}
