import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { version } from 'oxedi-engine';
import { expect } from 'storybook/test';
import { OxediViewer } from './oxedi-viewer.ts';

const meta: Meta = {
  title: 'oxedi-viewer',
  component: 'oxedi-viewer',
};

export default meta;

export const EngineVersion: StoryObj = {
  render: () => html`<oxedi-viewer></oxedi-viewer>`,
  play: async ({ canvasElement }) => {
    const viewer = canvasElement.querySelector('oxedi-viewer');
    if (!(viewer instanceof OxediViewer)) {
      throw new Error('the story rendered no <oxedi-viewer> element in its canvas');
    }
    await viewer.updateComplete;
    const footer = viewer.shadowRoot?.querySelector('footer');
    await expect(footer?.textContent).toBe(`oxedi v${version()}`);
    await expect(version()).toMatch(/^\d+\.\d+\.\d+/);
  },
};

// Tokens adopted into a shadow root, as an embedding page would: `:host` must not set a colour scheme.
async function surfaceIn(container: HTMLElement, hostTheme?: string): Promise<string> {
  const { default: tokens } = await import('./tokens.css?inline');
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
