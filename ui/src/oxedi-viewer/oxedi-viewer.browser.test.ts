import { afterEach, expect, test, vi } from 'vitest';
import balancedUrl from '../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?url';
import unitedUrl from '../../../crates/oxedi_core/tests/samples/edi835_test_united.rmt?url';
import eyemedUrl from '../../../crates/oxedi_core/tests/samples/edi835_test_eyemed.RMT?url';
import { CORE_FILES, NOT_AN_INTERCHANGE } from '../../tests/core-files.ts';
import { LARGE_FILE_BYTES } from '../engine/host.ts';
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

const blobOf = async (url: string): Promise<Blob> => (await fetch(url)).blob();

// Clicks the element's own button whose text is `label`, once it is rendered.
async function press(viewer: HTMLElement, label: string): Promise<void> {
  const button = () => [...(viewer.shadowRoot?.querySelectorAll('ox-button') ?? [])].find((each) => each.textContent?.trim() === label);
  await expect.poll(button).toBeTruthy();
  button()?.click();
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
  await press(viewer, 'Try the sample');
  await expect.poll(() => texts('dd'), { timeout: 30_000 }).toEqual(READOUT);
  expect(loaded.map(({ name, size }) => [name, size])).toEqual([['balanced_5010_sample.txt', 1597]]);
});

// A file the engine refuses shows its reason over the intake, and the next file still loads.
test('a file that is not an interchange shows the engine reason, and another file then loads', async () => {
  const { viewer, loaded, errors, texts } = mounted('/engine/');
  const refused = CORE_FILES.find(([path]) => path === NOT_AN_INTERCHANGE)?.[1] ?? expect.unreachable(`no ${NOT_AN_INTERCHANGE}`);
  await viewer.open(await blobOf(refused), 'st.txt');
  await expect.poll(() => texts('ox-alert'), { timeout: 30_000 }).toEqual([expect.stringMatching(/^The file was not read .*is not an X12 interchange/)]);
  expect(errors).toEqual([{ where: 'file', message: expect.stringContaining('is not an X12 interchange') }]);
  expect(viewer.shadowRoot?.textContent).toContain('Choose a file');
  await viewer.open(await blobOf(balancedUrl), 'balanced.835');
  await expect.poll(() => texts('dd'), { timeout: 30_000 }).toEqual(READOUT);
  expect(texts('ox-alert')).toEqual([]);
  expect(loaded.map(({ name }) => name)).toEqual(['balanced.835']);
});

// The fixture with newlines after IEA, trailing trivia the engine keeps, is one byte over the
// threshold; it stays in memory. Cancel goes back to the intake and Read it loads it.
test('a file over the size threshold asks first: Cancel leaves the intake, Read it loads the file', async () => {
  const { viewer, loaded, texts } = mounted('/engine/');
  const fixture = await blobOf(balancedUrl);
  const large = new Blob([fixture, new Uint8Array(LARGE_FILE_BYTES - fixture.size + 1).fill(0x0a)]);
  const asked = async () => {
    await viewer.open(large, 'large.835');
    await expect.poll(() => texts('[part="question"] p')).toEqual(['large.835 is 20.0 MB. Reading a file this large can take a while and use a lot of memory.']);
  };
  await asked();
  await press(viewer, 'Cancel');
  await expect.poll(() => viewer.shadowRoot?.querySelector('[part="intake"]')).toBeTruthy();
  expect([texts('[part="question"]'), texts('ox-alert'), loaded]).toEqual([[], [], []]);

  await asked();
  await press(viewer, 'Read it');
  await expect.poll(() => texts('dd'), { timeout: 60_000 }).toEqual([...READOUT.slice(0, 3), String(LARGE_FILE_BYTES + 1), ...READOUT.slice(4)]);
  expect(loaded.map(({ name, size }) => [name, size])).toEqual([['large.835', LARGE_FILE_BYTES + 1]]);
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

const viewOf = (viewer: HTMLElement, tag: 'oxedi-loops-view' | 'oxedi-text-view' | 'oxedi-diagnostics-view') => viewer.shadowRoot?.querySelector(tag)?.shadowRoot;
const activeTab = (viewer: HTMLElement) => viewer.shadowRoot?.querySelector('ox-tab[aria-selected="true"]')?.textContent?.trim();
const clickOn = (element: Element | null | undefined): void => (element instanceof HTMLElement ? element.click() : expect.unreachable('nothing to click'));
const segmentShown = (viewer: HTMLElement) => viewer.shadowRoot?.querySelector('oxedi-file-overview')?.shadowRoot?.querySelector('ox-overview-bar')?.bracket;

// A diagnostic's card opens Loops at its segment, the detail's link opens Text at that line, and the
// overview brackets the lines Text shows.
test('the views connect: a card to Loops, the detail to Text, and the bracket follows the view shown', async () => {
  const { viewer } = mounted('/engine/');
  await viewer.open(await (await fetch(eyemedUrl)).blob(), 'eyemed.835');
  await expect.poll(() => activeTab(viewer), { timeout: 30_000 }).toBe('Loops');
  viewer.shadowRoot?.querySelectorAll('ox-tab')[1]?.click();
  await expect.poll(() => viewOf(viewer, 'oxedi-diagnostics-view')?.querySelectorAll('ox-alert ox-button').length ?? 0, { timeout: 30_000 }).toBeGreaterThan(0);
  const action = viewOf(viewer, 'oxedi-diagnostics-view')?.querySelector('ox-alert ox-button');
  const segment = Number(action?.getAttribute('label')?.match(/segment (\d+)$/)?.[1]);
  clickOn(action);
  await expect.poll(() => activeTab(viewer)).toBe('Loops');
  await expect.poll(() => viewOf(viewer, 'oxedi-loops-view')?.activeElement?.getAttribute('aria-selected'), { timeout: 10_000 }).toBe('true');

  const link = () => viewOf(viewer, 'oxedi-loops-view')?.querySelector('oxedi-segment-detail')?.shadowRoot?.querySelector('h3 ox-button');
  await expect.poll(() => link()?.getAttribute('label'), { timeout: 10_000 }).toBe(`Show in Text, segment ${segment}`);
  clickOn(link());
  await expect.poll(() => activeTab(viewer)).toBe('Text');
  await expect.poll(() => viewOf(viewer, 'oxedi-text-view')?.activeElement?.getAttribute('data-index'), { timeout: 10_000 }).toBe(String(segment));
  await expect.poll(() => {
    const range = segmentShown(viewer);
    return range?.kind === 'range' && range.first <= segment && segment <= range.last;
  }).toBe(true);
});

// On the big sample, a show intent for a segment near the end reveals it in Loops, from collapsed
// transactions, and in Text, each with the focus on it; the times are printed.
test('a show intent reveals a far segment of the big sample in Loops and in Text', async () => {
  const { viewer, texts } = mounted('/engine/');
  await viewer.open(await (await fetch(unitedUrl)).blob(), 'united.835');
  await expect.poll(() => viewOf(viewer, 'oxedi-loops-view')?.querySelector('[part="tree"] [role="treeitem"]'), { timeout: 30_000 }).toBeTruthy();
  const pieces = Number(texts('dd')[5]);
  const segment = pieces - 10;
  const frame = viewer.shadowRoot?.querySelector('[part="frame"]');
  const timed = async (view: string, focused: () => string | null | undefined, expected: string): Promise<number> => {
    const started = performance.now();
    frame?.dispatchEvent(new CustomEvent('oxedi-show', { detail: { view, selection: { kind: 'segment', segment } }, bubbles: true }));
    await expect.poll(focused, { timeout: 10_000, interval: 5 }).toBe(expected);
    return Math.round(performance.now() - started);
  };
  const loops = await timed('loops', () => viewOf(viewer, 'oxedi-loops-view')?.activeElement?.getAttribute('aria-selected'), 'true');
  const text = await timed('text', () => viewOf(viewer, 'oxedi-text-view')?.activeElement?.getAttribute('data-index'), String(segment));
  console.info(`reveal of segment ${segment} of ${pieces}: Loops ${loops} ms, Text ${text} ms`);
});
