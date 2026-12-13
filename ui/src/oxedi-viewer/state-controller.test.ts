import type { ReactiveController, ReactiveControllerHost } from 'lit';
import { expect, test } from 'vitest';
import { FixedFiles, FixedLifecycle, FixedTables } from '../engine/index.ts';
import type { EngineState } from '../engine/index.ts';
import { DeferredEngine } from './deferred-engine.ts';
import type { Ports } from './deferred-engine.ts';
import { StateController } from './state-controller.ts';
import type { Observable } from './state-controller.ts';

// A host that records its controllers and counts the updates asked of it.
function host() {
  const controllers: ReactiveController[] = [];
  let updates = 0;
  const made: ReactiveControllerHost = {
    addController: (controller) => void controllers.push(controller),
    removeController: () => undefined,
    requestUpdate: () => void (updates += 1),
    updateComplete: Promise.resolve(true),
  };
  return { made, controllers, updates: () => updates };
}

test('a StateController holds the state, follows it only while connected, and asks for an update each time', async () => {
  const { made, controllers, updates } = host();
  const lifecycle = new FixedLifecycle();
  const controller = new StateController(made, lifecycle);
  expect([controller.state, controllers]).toEqual([{ kind: 'idle' }, [controller]]);
  controller.hostConnected();
  await lifecycle.start();
  expect([controller.state, updates()]).toEqual([{ kind: 'ready', version: 'memory' }, 3]);
  controller.hostDisconnected();
  await lifecycle.stop();
  expect([controller.state, updates()]).toEqual([{ kind: 'ready', version: 'memory' }, 3]);
  controller.hostConnected();
  expect(controller.state).toEqual({ kind: 'stopped' });
});

test('a StateController refuses a source that does not call a new listener at once', () => {
  const silent: Observable<number> = { subscribe: () => () => undefined };
  expect(() => new StateController(host().made, silent)).toThrow('the source did not call a new listener with its state');
});

test('a DeferredEngine builds its ports on first use, forwards their states, and builds anew after a stop', async () => {
  const built: Ports[] = [];
  const engine = new DeferredEngine(() => {
    const ports = { tables: new FixedTables({ kind: 'never' }), files: new FixedFiles(), lifecycle: new FixedLifecycle() };
    built.push(ports);
    return ports;
  });
  const seen: EngineState['kind'][] = [];
  engine.subscribe((state) => seen.push(state.kind));
  expect(built).toHaveLength(0);
  await engine.start();
  const handle = await engine.register(new Uint8Array(1));
  await engine.stop();
  await engine.release(handle);
  await engine.start();
  expect([built.length, seen]).toEqual([2, ['idle', 'idle', 'starting', 'ready', 'ready', 'stopped', 'idle', 'starting', 'ready']]);
});

test('a DeferredEngine starts the engine for the first registration, and not before', async () => {
  const engine = new DeferredEngine(() => ({ tables: new FixedTables({ kind: 'never' }), files: new FixedFiles(), lifecycle: new FixedLifecycle() }));
  const seen: EngineState['kind'][] = [];
  engine.subscribe((state) => seen.push(state.kind));
  expect(seen).toEqual(['idle']);
  await engine.register(new Uint8Array(1));
  expect(seen).toEqual(['idle', 'idle', 'starting', 'ready']);
});

test('a DeferredEngine whose seam throws fails the call that built it, and builds nothing', async () => {
  const engine = new DeferredEngine(() => {
    throw new Error('engine-base "" is empty');
  });
  await expect(engine.start()).rejects.toThrow('engine-base "" is empty');
  const handle = await new FixedFiles().register(new Uint8Array(1));
  await expect(engine.release(handle)).resolves.toBeUndefined();
});
