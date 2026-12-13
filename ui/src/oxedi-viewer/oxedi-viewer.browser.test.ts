import { afterEach, expect, test } from 'vitest';
import balancedUrl from '../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?url';
import './oxedi-viewer.ts';
import type { ErrorDetail, LoadedDetail } from './oxedi-viewer.ts';

afterEach(() => document.body.replaceChildren());

// The side panel's values for the fixture balanced_5010_sample.txt, as the engine reads it.
const READOUT = ['835', '5010', '62', '1597', '* : ~ ^', '63', '0'];

function mounted(base: string) {
  const viewer = document.createElement('oxedi-viewer');
  viewer.setAttribute('engine-base', base);
  const loaded: LoadedDetail[] = [];
  const errors: ErrorDetail[] = [];
  viewer.addEventListener('oxedi-loaded', (event) => loaded.push(event.detail));
  viewer.addEventListener('oxedi-error', (event) => errors.push(event.detail));
  document.body.append(viewer);
  const texts = (selector: string) => [...(viewer.shadowRoot?.querySelectorAll(selector) ?? [])].map((e) => (e.textContent ?? '').replace(/\s+/g, ' ').trim());
  return { viewer, loaded, errors, texts };
}

test('the element on the real engine opens a fixture and shows its summary', async () => {
  const { viewer, loaded, texts } = mounted('/engine/');
  await viewer.open(await (await fetch(balancedUrl)).blob(), 'balanced.835');
  await expect.poll(() => texts('dd')).toEqual(READOUT);
  expect(loaded.map(({ name, size }) => [name, size])).toEqual([['balanced.835', 1597]]);
});

test('an engine-base that serves no engine shows the card and fires oxedi-error', async () => {
  const { viewer, errors, texts } = mounted('/nowhere/');
  await viewer.open(new Blob(['ISA~']), 'a.835');
  const card = `The engine did not start the engine's worker did not load · ${location.origin}/nowhere/duckdb/`;
  await expect.poll(() => texts('ox-alert')).toEqual([expect.stringContaining(card)]);
  expect(errors).toEqual([{ where: 'engine', message: expect.stringContaining("the engine's worker did not load") }]);
});

test('the embedded sample opens through the intake and loads on the real engine', async () => {
  const { viewer, loaded, texts } = mounted('/engine/');
  await viewer.updateComplete;
  const sample = [...(viewer.shadowRoot?.querySelectorAll('ox-button') ?? [])].find((button) => button.textContent?.trim() === 'Try the sample');
  sample?.click();
  await expect.poll(() => texts('dd'), { timeout: 30_000 }).toEqual(READOUT);
  expect(loaded.map(({ name, size }) => [name, size])).toEqual([['balanced_5010_sample.txt', 1597]]);
});
