import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import { LARGE_FILE_BYTES } from '../engine/host.ts';
import { DIAGNOSTIC_COUNT, FILE_SUMMARY, FixedFiles, FixedLifecycle, FixedQueries, QueryError, SEGMENT_COUNT } from '../engine/index.ts';
import type { Answer, BootOutcome, EngineState, Queries, Rows } from '../engine/index.ts';
import { OxediViewer } from './oxedi-viewer.ts';
import type { ErrorDetail, LoadedDetail, MakePorts } from './oxedi-viewer.ts';
import { MISSING_BASE } from './view.ts';

const meta: Meta = {
  title: 'oxedi-viewer',
  component: 'oxedi-viewer',
  parameters: { themes: 'both' },
};

export default meta;

// What the in-memory engine is given: a 5010 835, an 837P whose diagnostics it refuses, bytes that
// are not X12, or a file whose queries never answer.
type Memory = 'an 835' | 'an 837' | 'not X12' | 'slow';
const READY: Promise<BootOutcome> = Promise.resolve({ kind: 'ready', version: 'memory' });
const COLUMNS = ['spec_version', 'transaction_set', 'segments', 'bytes', 'element', 'component', 'segment', 'repetition'];
const summary = (set: string): Rows => ({ columns: COLUMNS, rows: [['5010', set, 62n, 1597n, '*', ':', '~', '^']] });
const count = (n: bigint): Rows => ({ columns: ['count'], rows: [[n]] });
const NOT_X12 = 'is not an X12 interchange: input does not start with an ISA segment';
const NOT_835 = 'declares transaction set 837, which this spec does not read';
const refused =
  (sql: string, what: string): Answer =>
  () => {
    throw new QueryError(sql, 'data-refused', `Invalid Input Error: read_835: "fixed-1.x12" ${what}`);
  };

function answers(memory: Memory): Record<string, Answer> {
  return Object.fromEntries(
    (['shown', 'masked'] as const).flatMap((mask) => [
      [FILE_SUMMARY.sql[mask], memory === 'not X12' ? refused(FILE_SUMMARY.sql[mask], NOT_X12) : summary(memory === 'an 837' ? '837' : '835')],
      [SEGMENT_COUNT.sql[mask], count(63n)],
      [DIAGNOSTIC_COUNT.sql[mask], memory === 'an 837' ? refused(DIAGNOSTIC_COUNT.sql[mask], NOT_835) : count(0n)],
    ]),
  );
}

const silent: Queries = { run: () => new Promise(() => {}) };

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
    return { queries: this.memory === 'slow' ? silent : new FixedQueries(answers(this.memory)), files, lifecycle };
  };
}

const FILE = new Blob(['ISA*00*~']);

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
async function openInEach(canvas: HTMLElement, memory: Memory, boot = READY, file = FILE): Promise<OxediViewer[]> {
  const all = await viewers(canvas);
  for (const each of all) {
    each.makePorts = new MemoryEngine(memory, boot).make;
    void each.open(file, 'a.835');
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
    await expect(first.open(FILE, 'a.835')).rejects.toThrow(MISSING_BASE);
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
    await expect(shown(first)).toContain('Open an X12 file or drop one here Mask patient data');
  },
};

export const TooLarge: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const large = new Blob([new Uint8Array(LARGE_FILE_BYTES + 1)]);
    const [first] = await openInEach(canvasElement, 'an 835', READY, large);
    await showing(first, 'a.835 is 20.0 MB. Reading a file this large can take a while');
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
    await showing(first, 'Starting the engine to read a.835…');
  },
};

export const Loading: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await openInEach(canvasElement, 'slow');
    await showing(first, 'Reading a.835…');
  },
};

export const Failed: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await openInEach(canvasElement, 'not X12');
    await showing(first, `The file was not read Invalid Input Error: read_835: "fixed-1.x12" ${NOT_X12}`);
    await expect(shown(first)).toContain('Open an X12 file');
  },
};

export const Loaded: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const all = await viewers(canvasElement);
    const seen = recorded(all[0]);
    for (const each of all) each.makePorts = new MemoryEngine('an 837').make;
    await Promise.all(all.map((each) => each.open(FILE, 'claims.837')));
    await showing(all[0], 'Specification 837 5010 Segments 62');
    await expect(shown(all[0])).toContain(`Diagnostics unavailable: Invalid Input Error: read_835: "fixed-1.x12" ${NOT_835}`);
    await expect(seen.loaded.map(({ name, size }) => [name, size])).toEqual([['claims.837', FILE.size]]);
  },
};

export const MaskAndClose: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    first.makePorts = new MemoryEngine().make;
    await first.open(FILE, 'a.835');
    await userEvent.click(first.shadowRoot?.querySelector('ox-button[toggle]') ?? first);
    await waitFor(() => expect(first.getAttribute('mask')).toBe('shown'));
    await showing(first, 'Segments 62');
    await userEvent.click([...(first.shadowRoot?.querySelectorAll('ox-button') ?? [])].at(-1) ?? first);
    await showing(first, 'Open an X12 file');
  },
};

export const MovedThenRemoved: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    const engine = new MemoryEngine();
    first.makePorts = engine.make;
    await first.open(FILE, 'a.835');
    const parent = first.parentElement ?? canvasElement;
    canvasElement.append(first);
    await showing(first, 'Segments 62');
    first.remove();
    await waitFor(() => expect(engine.states.at(-1)).toBe('stopped'));
    await expect(engine.files.map((files) => files.held())).toEqual([[]]);
    parent.append(first);
    await showing(first, 'Open an X12 file');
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
    await first.open(FILE, 'a.835');
    const { errors } = recorded(first);
    first.setAttribute('engine-base', '/engine/other/');
    await waitFor(() => expect(errors).toEqual([{ where: 'engine', message: 'the worker did not stop' }]));
    await first.open(FILE, 'b.835');
    await showing(first, 'File b.835');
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
