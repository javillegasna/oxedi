import { expect, test } from 'vitest';
import { runSteps } from './steps.ts';
import type { BootStep } from './steps.ts';

test('runSteps runs the steps in order and names the stage and URL of the one that fails', async () => {
  const done: string[] = [];
  const context = { urls: { worker: '/w.js', wasm: '/d.wasm', extensions: '/x' } };
  const step = (stage: 'wasm' | 'open', fails: boolean): BootStep<typeof context, string> => ({
    stage,
    url: 'wasm',
    failure: `${stage} failed`,
    run: async () => (fails ? Promise.reject(new Error('gone')) : (done.push(stage), stage)),
  });
  await expect(runSteps(context, [step('wasm', false)], step('open', false), new Promise(() => {}))).resolves.toBe('open');
  await expect(runSteps(context, [step('open', true)], step('wasm', false), new Promise(() => {}))).rejects.toMatchObject({
    stage: 'open',
    message: 'open failed: gone · /d.wasm · reload the page, and report it when it persists',
  });
  expect(done).toEqual(['wasm', 'open']);
});
