import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect } from 'storybook/test';
import { OxediViewer } from './oxedi-viewer.ts';

const meta: Meta = {
  title: 'oxedi-viewer',
  component: 'oxedi-viewer',
  parameters: { themes: 'both' },
};

export default meta;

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

const viewer = (base = '/engine/') => html`<oxedi-viewer engine-base=${base}></oxedi-viewer>`;

export const MissingEngineBase: StoryObj = {
  render: () => html`<oxedi-viewer></oxedi-viewer>`,
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    await expect(shown(first)).toContain(
      'The viewer cannot reach its engine engine-base "" is empty · write the same-origin path that serves the engine, such as /engine/',
    );
    await expect(first.open(new Blob(['ISA~']), 'a.835')).rejects.toThrow('engine-base "" is empty');
  },
};

export const Empty: StoryObj = {
  render: () => viewer(),
  play: async ({ canvasElement }) => {
    const [first] = await viewers(canvasElement);
    await expect(shown(first)).toContain('Open an X12 file or drop one here Mask patient data');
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
