import { describe, expect, test } from 'vitest';
import { QueryError } from '../ports/queries.ts';
import { Lifecycle } from './lifecycle.ts';
import { EngineBootError } from './steps.ts';

interface Fake {
  readonly version: string;
}
class Probe extends Lifecycle<Fake> {
  query(sql: string): Promise<Fake> {
    return this.running((phase) => new QueryError(sql, 'not-running', `the engine is ${phase}`));
  }
}

function machine() {
  const boots: { resolve: (fake: Fake) => void; reject: (error: unknown) => void }[] = [];
  const released: Fake[] = [];
  const boot = () => new Promise<Fake>((resolve, reject) => boots.push({ resolve, reject }));
  const engine = new Probe(boot, async (fake) => void released.push(fake), (error) => expect.unreachable(String(error)));
  const states: string[] = [];
  engine.subscribe((state) => states.push(state.kind));
  return { engine, boots, released, states, settle: () => new Promise((done) => setTimeout(done)) };
}

const FAKE: Fake = { version: 'v0' };

describe('Lifecycle', () => {
  test('starts twice on one boot, and a start when ready changes nothing', async () => {
    const { engine, boots, states } = machine();
    const both = Promise.all([engine.start(), engine.start()]);
    boots[0]?.resolve(FAKE);
    await both;
    await engine.start();
    expect([boots.length, states]).toEqual([1, ['idle', 'starting', 'ready']]);
  });

  test('a failed boot rejects the starts that joined it, and the next start boots again', async () => {
    const { engine, boots, states } = machine();
    const started = engine.start();
    boots[0]?.reject(new EngineBootError('wasm', '/engine/duckdb/duckdb-base.wasm', 'no wasm'));
    await expect(started).rejects.toMatchObject({ stage: 'wasm', url: '/engine/duckdb/duckdb-base.wasm' });
    const again = engine.start();
    boots[1]?.reject(new TypeError('no worker'));
    await expect(again).rejects.toThrow('the engine did not boot: no worker');
    expect(states).toEqual(['idle', 'starting', 'failed', 'starting', 'failed']);
  });

  test('a stop while starting stops at once, and releases the boot when it lands', async () => {
    const { engine, boots, released, states, settle } = machine();
    const started = engine.start();
    await engine.stop();
    boots[0]?.resolve(FAKE);
    await started;
    await settle();
    expect([released, states]).toEqual([[FAKE], ['idle', 'starting', 'stopped']]);
  });

  test('a stop when ready releases the running engine', async () => {
    const { engine, boots, released } = machine();
    const started = engine.start();
    boots[0]?.resolve(FAKE);
    await started;
    await engine.stop();
    expect(released).toEqual([FAKE]);
  });

  test('a query waits for a boot that runs, and is refused when idle or stopped', async () => {
    const { engine, boots } = machine();
    await expect(engine.query('SELECT 1')).rejects.toThrow(new QueryError('SELECT 1', 'not-running', 'the engine is idle'));
    void engine.start();
    const waiting = engine.query('SELECT 1');
    boots[0]?.resolve(FAKE);
    await expect(waiting).resolves.toBe(FAKE);
    await engine.stop();
    await expect(engine.query('SELECT 1')).rejects.toBeInstanceOf(QueryError);
  });
});
