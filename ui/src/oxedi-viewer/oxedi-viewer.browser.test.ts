import { afterEach, expect, test, vi } from 'vitest';
import balancedUrl from '../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?url';
import unitedUrl from '../../../crates/oxedi_core/tests/samples/edi835_test_united.rmt?url';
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

// The SQL tab end to end on the real engine, as the try page embeds the element: an example, its CSV,
// a capped statement, the mask switched, then Close.
test('the SQL view runs an example, exports it, cuts a long result, keeps its text across a mask change, and closes', async () => {
  const { viewer } = mounted('/engine/');
  await viewer.open(await (await fetch(unitedUrl)).blob(), 'united.835');
  const root = () => viewer.shadowRoot ?? expect.unreachable('no shadow root');
  await expect.poll(() => [...root().querySelectorAll('ox-tab')].map((tab) => tab.textContent?.trim()), { timeout: 30_000 }).toContain('SQL');
  [...root().querySelectorAll('ox-tab')].find((tab) => tab.textContent?.trim() === 'SQL')?.click();
  const sql = () => root().querySelector('oxedi-sql-view')?.shadowRoot ?? expect.unreachable('no SQL view');
  const button = (label: RegExp) => [...sql().querySelectorAll('ox-button')].find((each) => label.test(each.textContent ?? '')) ?? expect.unreachable(`no button ${label}`);
  const note = () => sql().querySelector('.result .note')?.textContent?.trim() ?? '';
  await expect.poll(() => [...sql().querySelectorAll('.tables summary .table')].map((each) => each.textContent), { timeout: 30_000 }).toContain('claims');

  button(/Claims and their payment/).click();
  await viewer.updateComplete;
  button(/^Run/).click();
  await expect.poll(note, { timeout: 30_000 }).toMatch(/^[\d,]+ rows? in [\d,]+ ms$/);
  const saved: Blob[] = [];
  const made = vi.spyOn(URL, 'createObjectURL').mockImplementation((blob) => (blob instanceof Blob && saved.push(blob), 'blob:result'));
  const clicked = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => undefined);
  button(/Export CSV/).click();
  made.mockRestore();
  clicked.mockRestore();
  expect((await (saved[0] ?? expect.unreachable('nothing saved')).text()).split('\r\n')[0]).toBe('claim_id,claim_status,charge_amount,payment_amount,unpaid');

  const input = sql().querySelector('ox-sql-editor')?.shadowRoot?.querySelector('textarea') ?? expect.unreachable('no text area');
  input.value = 'SELECT * FROM elements';
  input.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  button(/^Run/).click();
  await expect.poll(note, { timeout: 30_000 }).toMatch(/^The first 10,000 rows in \d+ ms; the result has more and was cut there$/);
  await expect.poll(() => sql().querySelector('.read-failed')).toBeNull();

  root().querySelector('ox-switch')?.click();
  await expect.poll(() => viewer.getAttribute('mask'), { timeout: 30_000 }).toBe('shown');
  await expect.poll(() => sql().querySelector('ox-sql-editor')?.value, { timeout: 30_000 }).toBe('SELECT * FROM elements');
  await expect.poll(() => [...sql().querySelectorAll('.tables summary .table')].map((each) => each.textContent), { timeout: 30_000 }).toContain('elements');
  button(/^Run/).click();
  await expect.poll(note, { timeout: 30_000 }).toMatch(/^The first 10,000 rows/);

  [...root().querySelectorAll('ox-button')].find((each) => each.getAttribute('label')?.startsWith('Close'))?.click();
  await expect.poll(() => root().textContent?.includes('Choose a file'), { timeout: 30_000 }).toBe(true);
});
