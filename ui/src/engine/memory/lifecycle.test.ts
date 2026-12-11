import { expect, test } from 'vitest';
import type { EngineState } from '../ports/lifecycle.ts';
import { FixedLifecycle } from './lifecycle.ts';

test('FixedLifecycle boots to its outcome, fails as told, and stays stopped once stopped', async () => {
  const seen: EngineState[] = [];
  const ready = new FixedLifecycle();
  ready.subscribe((state) => seen.push(state));
  await ready.start();
  await ready.stop();
  expect(seen).toEqual([{ kind: 'idle' }, { kind: 'starting' }, { kind: 'ready', version: 'memory' }, { kind: 'stopped' }]);
  const failing = new FixedLifecycle(Promise.resolve({ kind: 'failed', stage: 'wasm', message: 'no wasm' }));
  await expect(failing.start()).rejects.toThrow('no wasm');
});
