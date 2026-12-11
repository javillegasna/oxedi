import { afterEach, describe, expect, test } from 'vitest';
import { QueryError } from '../ports/queries.ts';
import { DuckDbEngine } from './adapter.ts';
import { engineUrls } from './base.ts';
import type { EngineState } from '../ports/lifecycle.ts';
import { EngineBootError } from './steps.ts';

const engines: DuckDbEngine[] = [];
function engine(base: string): { engine: DuckDbEngine; states: EngineState['kind'][] } {
  const made = new DuckDbEngine(engineUrls(base, location.href), (error) => expect.unreachable(String(error)));
  const states: EngineState['kind'][] = [];
  made.subscribe((state) => states.push(state.kind));
  engines.push(made);
  return { engine: made, states };
}
afterEach(() => Promise.all(engines.splice(0).map((made) => made.stop())));

describe('DuckDbEngine', () => {
  test('boots from /engine/ with the oxedi extension and reads its schema', async () => {
    const { engine: ready, states } = engine('/engine/');
    await Promise.all([ready.start(), ready.start()]);
    expect(states).toEqual(['idle', 'starting', 'ready']);
    const schema = await ready.run("SELECT * FROM oxedi_schema() WHERE table_name = 'claims' AND position = 1", []);
    expect(schema.columns).toEqual(['table_name', 'column_name', 'column_type', 'parent', 'position']);
    expect(schema.rows).toEqual([['claims', expect.any(String), expect.any(String), null, 1]]);
  });

  test('reads each kind of value as its cell type', async () => {
    const { engine: ready } = engine('/engine/');
    await ready.start();
    const sql = `SELECT 9007199254740993::BIGINT AS big, NULL AS nothing, DATE '2024-02-29' AS day,
      -12.05::DECIMAL(9, 2) AS amount, [1, 2] AS list, {'a': 'x'} AS struct, 'ab'::BLOB AS blob, ? AS bound`;
    const { rows } = await ready.run(sql, ['bound']);
    expect(rows).toEqual([[9007199254740993n, null, '2024-02-29', '-12.05', [1, 2], { a: 'x' }, new Uint8Array([97, 98]), 'bound']]);
  });

  test('a base with no engine fails at the worker, names its URL, and boots again on retry', async () => {
    const { engine: missing, states } = engine('/nowhere/');
    const failure = await missing.start().catch((error: unknown) => error);
    expect(failure).toBeInstanceOf(EngineBootError);
    expect(failure).toMatchObject({ stage: 'worker', url: `${location.origin}/nowhere/duckdb/duckdb-browser-base.worker.js` });
    await expect(missing.start()).rejects.toBeInstanceOf(EngineBootError);
    expect(states).toEqual(['idle', 'starting', 'failed', 'starting', 'failed']);
  });

  test('a stopped engine refuses queries until it starts again', async () => {
    const { engine: stopped, states } = engine('/engine/');
    await stopped.start();
    await stopped.stop();
    await expect(stopped.run('SELECT 1', [])).rejects.toBeInstanceOf(QueryError);
    await stopped.start();
    await expect(stopped.run('SELECT 1 AS one', [])).resolves.toEqual({ columns: ['one'], rows: [[1]] });
    expect(states).toEqual(['idle', 'starting', 'ready', 'stopped', 'starting', 'ready']);
  });
});
