// A person's statement on the free connection: its result streamed a batch at a time until the cap,
// the rest cancelled, and a cancel from the person turning whatever lands next into `cancelled`.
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
    // The connection takes no other statement while a result is open: one not read to its end is cancelled first.
    if (!depleted) await free.cancelSent().catch(() => false);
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
