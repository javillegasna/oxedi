import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import { LARGE_FILE_BYTES } from '../engine/host.ts';
import { DIAGNOSTIC_COUNT, FILE_SUMMARY, FixedFiles, FixedLifecycle, FixedQueries, QueryError, SEGMENT_COUNT } from '../engine/index.ts';
import type { Answer, BootOutcome, EngineState, MaskKind, Queries, Rows } from '../engine/index.ts';
import { OxediViewer } from './oxedi-viewer.ts';
import type { ErrorDetail, LoadedDetail, MakePorts } from './oxedi-viewer.ts';
import { MISSING_BASE } from './view.ts';

const meta: Meta = {
  title: 'oxedi-viewer',
  component: 'oxedi-viewer',
  parameters: { themes: 'both' },
};

export default meta;

const READY: Promise<BootOutcome> = Promise.resolve({ kind: 'ready', version: 'memory' });
const COLUMNS = ['spec_version', 'transaction_set', 'segments', 'bytes', 'element', 'component', 'segment', 'repetition'];
const summary = (set: string, segments: bigint, bytes: bigint): Rows => ({ columns: COLUMNS, rows: [['5010', set, segments, bytes, '*', ':', '~', '^']] });
const count = (n: bigint): Rows => ({ columns: ['count'], rows: [[n]] });
// The refusals read_835 gives, naming the handle the in-memory registry makes.
const NOT_X12 = ' is not an X12 interchange: input does not start with an ISA segment (found bytes [68 65 6c 6c 6f 2c 20 74])';
const NOT_THIS_SET =
  ': segment #2 ST01 holds "837", not a code the spec reads there ("835"), and the file declares no version the spec covers at GS08 ("005010X221A1"): it is another transaction set or guide than the spec reads; read it with a spec of its own, or leave it out of the paths';

type Reply = (sql: string) => Answer;
const answer = (rows: Rows): Reply => () => rows;
const refusal =
  (what: string): Reply =>
  (sql) =>
  () => {
    throw new QueryError(sql, 'data-refused', `Invalid Input Error: read_835: "fixed-1.x12"${what}`);
  };

/** A canned file: its name, bytes of its size, and the engine's reply to each query. */
interface Canned {
  readonly name: string;
  readonly file: Blob;
  readonly replies: readonly [summary: Reply, segments: Reply, diagnostics: Reply] | 'never';
}

// The 835 and the 837P reply what the engine reports for the fixtures balanced_5010_sample.txt and
// 837p/patient_claims.837, which the engine's browser tests read; `slow` never replies.
const CANNED = {
  'an 835': {
    name: 'balanced_5010_sample.txt',
    file: new Blob([new Uint8Array(1597)]),
    replies: [answer(summary('835', 62n, 1597n)), answer(count(63n)), answer(count(0n))],
  },
  'an 837P': {
    name: 'patient_claims.837',
    file: new Blob([new Uint8Array(1174)]),
    replies: [answer(summary('837', 46n, 1174n)), answer(count(47n)), refusal(NOT_THIS_SET)],
  },
  'not X12': { name: 'notes.txt', file: new Blob(['hello, this is not an X12 file']), replies: [refusal(NOT_X12), refusal(NOT_X12), refusal(NOT_X12)] },
  slow: { name: 'balanced_5010_sample.txt', file: new Blob([new Uint8Array(1597)]), replies: 'never' },
} satisfies Record<string, Canned>;
type Memory = keyof typeof CANNED;
const AN_835 = CANNED['an 835'];

const silent: Queries = { run: () => new Promise(() => {}) };

const MASKS: readonly MaskKind[] = ['shown', 'masked'];

function queriesOf({ replies }: Canned): Queries {
  if (replies === 'never') return silent;
  const [summary, segments, diagnostics] = replies;
  const each: readonly [Readonly<Record<MaskKind, string>>, Reply][] = [
    [FILE_SUMMARY.sql, summary],
    [SEGMENT_COUNT.sql, segments],
    [DIAGNOSTIC_COUNT.sql, diagnostics],
  ];
  return new FixedQueries(Object.fromEntries(MASKS.flatMap((mask) => each.map(([sql, reply]) => [sql[mask], reply(sql[mask])]))));
}

/** The element's ports in memory; it keeps what it built, for a story to look at. */
class MemoryEngine {
  readonly files: FixedFiles[] = [];
  readonly states: EngineState['kind'][] = [];

  constructor(
    readonly memory: Memory = 'an 835',
    readonly boot: Promise<BootOutcome> = READY,
  ) {}

  readonly make: MakePorts = () => {
    const files = new FixedFiles();
    const lifecycle = new FixedLifecycle(this.boot);
    lifecycle.subscribe((state) => this.states.push(state.kind));
    this.files.push(files);
    return { queries: queriesOf(CANNED[this.memory]), files, lifecycle };
  };
}

async function viewers(canvas: HTMLElement): Promise<[OxediViewer, ...OxediViewer[]]> {
  const [first, ...rest] = [...canvas.querySelectorAll('oxedi-viewer')];
  if (!(first instanceof OxediViewer)) throw new Error('the story rendered no defined <oxedi-viewer> in its canvas');
  await Promise.all([first, ...rest].map((each) => each.updateComplete));
  return [first, ...rest];
}

// The text the element shows, a space between the texts of different elements, as a reader hears it.
function shown(viewer: OxediViewer): string {
  const walker = document.createTreeWalker(viewer.shadowRoot ?? viewer, NodeFilter.SHOW_TEXT);
  let [text, parent]: [string, Node | null] = ['', null];
  while (walker.nextNode()) {
    const node = walker.currentNode;
    text += `${node.parentNode === parent ? '' : ' '}${node.textContent ?? ''}`;
    parent = node.parentNode;
  }
  return text.replace(/\s+/g, ' ').trim();
}
const showing = (viewer: OxediViewer, text: string): Promise<void> => waitFor(() => expect(shown(viewer)).toContain(text));

// Each panel's viewer gets its own in-memory engine and opens `file`, without waiting for the load.
async function openInEach(canvas: HTMLElement, memory: Memory, boot = READY, file = CANNED[memory].file): Promise<OxediViewer[]> {
  const all = await viewers(canvas);
  for (const each of all) {
    each.makePorts = new MemoryEngine(memory, boot).make;
    void each.open(file, CANNED[memory].name);
  }
  return all;
}

function recorded(viewer: OxediViewer): { readonly loaded: LoadedDetail[]; readonly errors: ErrorDetail[] } {
  const loaded: LoadedDetail[] = [];
  const errors: ErrorDetail[] = [];
  viewer.addEventListener('oxedi-loaded', (event) => loaded.push(event.detail));
  viewer.addEventListener('oxedi-error', (event) => errors.push(event.detail));
  return { loaded, errors };
}

const viewer = (base = '/engine/') => html`<oxedi-viewer engine-base=${base}></oxedi-viewer>`;

export const MissingEngineBase: StoryObj = {
  render: () => html`<oxedi-viewer></oxedi-viewer>`,
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    await expect(shown(first)).toContain(`The viewer cannot reach its engine ${MISSING_BASE}`);
    await expect(first.open(AN_835.file, AN_835.name)).rejects.toThrow(MISSING_BASE);
    first.setAttribute('engine-base', '');
    await first.updateComplete;
    await expect(shown(first)).toContain('engine-base "" is empty · give it a value: the same-origin path that serves the engine');
  },
};

export const CrossOriginEngineBase: StoryObj = {
  render: () => viewer('https://cdn.example/engine/'),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    await expect(shown(first)).toContain('engine-base "https://cdn.example/engine/" is on https://cdn.example, not on this page');
    const { errors } = recorded(first);
    first.setAttribute('engine-base', 'https://other.example/engine/');
    await first.updateComplete;
    await expect(errors).toEqual([{ where: 'engine-base', message: expect.stringContaining('"https://other.example/engine/" is on') }]);
  },
};

export const Empty: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    await expect(shown(first)).toContain('Drop an X12 file anywhere An 835 or an 837 is read right here, in this page. It is never uploaded. Choose a file Try the sample Mask patient data');
  },
};

export const TooLarge: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const large = new Blob([new Uint8Array(LARGE_FILE_BYTES + 1)]);
    const [first] = await openInEach(canvasElement, 'an 835', READY, large);
    await showing(first, 'balanced_5010_sample.txt is 20.0 MB. Reading a file this large can take a while');
  },
};

export const LargeFileStartsTheEngineOnlyWhenRead: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    const engine = new MemoryEngine();
    first.makePorts = engine.make;
    const large = new Blob([new Uint8Array(LARGE_FILE_BYTES + 1)]);
    await first.open(large, 'a.835');
    await first.cancel();
    await expect([engine.files.length, engine.states]).toEqual([0, []]);
    await first.open(large, 'a.835');
    await first.confirm();
    await showing(first, 'Segments 62');
    await expect([engine.files.length, engine.states.slice(0, 3)]).toEqual([1, ['idle', 'starting', 'ready']]);
  },
};

export const Starting: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await openInEach(canvasElement, 'slow', new Promise(() => {}));
    await showing(first, 'Starting the engine to read balanced_5010_sample.txt…');
  },
};

export const Loading: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await openInEach(canvasElement, 'slow');
    await showing(first, 'Reading balanced_5010_sample.txt…');
  },
};

export const Failed: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await openInEach(canvasElement, 'not X12');
    await showing(first, `The file was not read Invalid Input Error: read_835: "fixed-1.x12"${NOT_X12}`);
    await expect(shown(first)).toContain('Choose a file');
  },
};

export const Loaded: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const all = await viewers(canvasElement);
    const seen = recorded(all[0]);
    for (const each of all) each.makePorts = new MemoryEngine('an 835').make;
    await Promise.all(all.map((each) => each.open(AN_835.file, AN_835.name)));
    await showing(all[0], 'balanced_5010_sample.txt 1.6 KB Mask patient data Loops Diagnostics Text SQL');
    await expect(shown(all[0])).toContain('File Transaction set 835 Version 5010 Segments 62 Bytes 1597 Delimiters * : ~ ^');
    await expect(shown(all[0])).toContain('835 5010 62 segments 0 diagnostics masked no segment selected');
    await expect(shown(all[0])).toContain('Pieces 63 Diagnostics 0');
    await expect(seen.loaded.map(({ name, size }) => [name, size])).toEqual([[AN_835.name, 1597]]);
  },
};

export const DiagnosticsRefusedForAnotherTransactionSet: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await openInEach(canvasElement, 'an 837P');
    await showing(first, 'Transaction set 837 Version 5010 Segments 46 Bytes 1174');
    await expect(shown(first)).toContain(`Pieces 47 Diagnostics unavailable: Invalid Input Error: read_835: "fixed-1.x12"${NOT_THIS_SET}`);
  },
};

// The switch unmasks and the facts are read again; Close returns to the intake.
export const MaskAndClose: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    const seen = recorded(first);
    first.makePorts = new MemoryEngine().make;
    await first.open(AN_835.file, AN_835.name);
    await userEvent.click(first.shadowRoot?.querySelector('ox-switch') ?? first);
    await waitFor(() => expect(first.getAttribute('mask')).toBe('shown'));
    await showing(first, '0 diagnostics unmasked no segment selected');
    await expect(seen.loaded).toHaveLength(2);
    await userEvent.click(first.shadowRoot?.querySelector('ox-button') ?? first);
    await showing(first, 'Choose a file Try the sample');
  },
};

const tabsOf = (viewer: OxediViewer) => [...(viewer.shadowRoot?.querySelectorAll('ox-tab') ?? [])];
const selectedTab = (viewer: OxediViewer) => tabsOf(viewer).find((tab) => tab.getAttribute('aria-selected') === 'true')?.textContent?.trim();

// A tab changes by mouse and by keyboard; its panel says the view is not built yet.
export const TabsByMouseAndKeyboard: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    first.makePorts = new MemoryEngine().make;
    await first.open(AN_835.file, AN_835.name);
    await showing(first, 'Segments 62');
    await userEvent.click(tabsOf(first)[1] ?? first);
    await waitFor(() => expect(selectedTab(first)).toBe('Diagnostics'));
    await userEvent.keyboard('{ArrowRight}');
    await waitFor(() => expect(selectedTab(first)).toBe('Text'));
    const panel = first.shadowRoot?.querySelector('ox-tab-panel[name="text"]');
    await expect([panel?.hidden, panel?.textContent?.trim()]).toEqual([false, 'The text of the file is not shown here yet.']);
  },
};

// A file dragged over the element shows the veil; dropping it opens the file.
export const DropOpens: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    first.makePorts = new MemoryEngine().make;
    const data = new DataTransfer();
    data.items.add(new File([AN_835.file], AN_835.name));
    first.dispatchEvent(new DragEvent('dragenter', { dataTransfer: data, bubbles: true, cancelable: true }));
    await showing(first, 'Release to read it here');
    const veil = first.shadowRoot?.querySelector('[part="drop-veil"]') ?? first;
    veil.dispatchEvent(new DragEvent('drop', { dataTransfer: data, bubbles: true, cancelable: true }));
    await showing(first, 'balanced_5010_sample.txt 1.6 KB');
    await expect(first.shadowRoot?.querySelector('[part="drop-veil"]')).toBeNull();
  },
};

// The sample opens through open(), as any file does.
export const SampleOpens: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    const seen = recorded(first);
    first.makePorts = new MemoryEngine().make;
    await userEvent.click([...(first.shadowRoot?.querySelectorAll('ox-button') ?? [])][1] ?? first);
    await showing(first, 'balanced_5010_sample.txt 1.6 KB');
    await expect(seen.loaded.map(({ name, size }) => [name, size])).toEqual([['balanced_5010_sample.txt', 1597]]);
  },
};

export const MovedThenRemoved: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    const engine = new MemoryEngine();
    first.makePorts = engine.make;
    await first.open(AN_835.file, AN_835.name);
    const parent = first.parentElement ?? canvasElement;
    canvasElement.append(first);
    await showing(first, 'Segments 62');
    first.remove();
    await waitFor(() => expect(engine.states.at(-1)).toBe('stopped'));
    await expect(engine.files.map((files) => files.held())).toEqual([[]]);
    parent.append(first);
    await showing(first, 'Choose a file');
  },
};

export const AFailedStopIsReportedAndTheNextOpenLoads: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    const engine = new MemoryEngine();
    let failures = 1;
    first.makePorts = (urls, releaseFailed) => {
      const ports = engine.make(urls, releaseFailed);
      const { lifecycle } = ports;
      const stop = (): Promise<void> => (failures-- > 0 ? Promise.reject(new Error('the worker did not stop')) : lifecycle.stop());
      return { ...ports, lifecycle: { subscribe: (listener) => lifecycle.subscribe(listener), start: () => lifecycle.start(), stop } };
    };
    await first.open(AN_835.file, AN_835.name);
    const { errors } = recorded(first);
    first.setAttribute('engine-base', '/engine/other/');
    await waitFor(() => expect(errors).toEqual([{ where: 'engine', message: 'the worker did not stop' }]));
    await showing(first, 'Choose a file');
    await first.open(AN_835.file, AN_835.name);
    await showing(first, 'Segments 62');
    await expect(engine.files).toHaveLength(2);
  },
};

// Tokens adopted into a shadow root, as the element does: `:host` must not set a colour scheme.
async function surfaceIn(container: HTMLElement, hostTheme?: string): Promise<string> {
  const { default: tokens } = await import('../tokens.css?inline');
  const host = document.createElement('div');
  if (hostTheme) host.setAttribute('data-theme', hostTheme);
  const sheet = new CSSStyleSheet();
  sheet.replaceSync(tokens);
  const root = host.attachShadow({ mode: 'open' });
  root.adoptedStyleSheets = [sheet];
  const probe = document.createElement('div');
  probe.style.backgroundColor = 'var(--ox-surface)';
  root.append(probe);
  container.append(host);
  return getComputedStyle(probe).backgroundColor;
}

export const FollowsPageColorScheme: StoryObj = {
  parameters: { themes: 'os' },
  render: () => html`<div></div>`,
  play: async ({ canvasElement }) => {
    const page = (scheme: string): HTMLElement => {
      const box = document.createElement('div');
      box.style.colorScheme = scheme;
      canvasElement.append(box);
      return box;
    };
    const light = await surfaceIn(page('light'), 'light');
    const dark = await surfaceIn(page('light'), 'dark');
    await expect(light).not.toBe(dark);
    await expect(await surfaceIn(page('dark'))).toBe(dark);
    await expect(await surfaceIn(page('light'))).toBe(light);
    await expect(await surfaceIn(page('dark'), 'light')).toBe(light);
    await expect(await surfaceIn(page('light'), 'dark')).toBe(dark);
  },
};
