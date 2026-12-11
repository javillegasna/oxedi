import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent } from 'storybook/test';
import { OxTab, OxTabPanel, OxTabs } from './ox-tabs.ts';
import { expectThemes } from '../../../.storybook/themes.ts';

const meta: Meta = { title: 'ox-tabs', component: 'ox-tabs' };

export default meta;

const views = () => html`
  <ox-tabs>
    <ox-tab slot="tab" name="file">File</ox-tab>
    <ox-tab slot="tab" name="loops" disabled>Loops</ox-tab>
    <ox-tab slot="tab" name="text">Text</ox-tab>
    <ox-tab-panel name="file">The file metadata.</ox-tab-panel>
    <ox-tab-panel name="loops">The loop tree.</ox-tab-panel>
    <ox-tab-panel name="text">The segment text.</ox-tab-panel>
  </ox-tabs>
`;

async function rendered(canvas: HTMLElement): Promise<[OxTabs, OxTab[], OxTabPanel[]]> {
  const host = canvas.querySelector('ox-tabs');
  if (!(host instanceof OxTabs)) {
    throw new Error('the story rendered no <ox-tabs> element in its canvas');
  }
  await host.updateComplete;
  return [host, [...host.querySelectorAll('ox-tab')], [...host.querySelectorAll('ox-tab-panel')]];
}

function changes(canvas: HTMLElement): string[] {
  const seen: string[] = [];
  canvas.addEventListener('oxedi-tab-change', (event) => seen.push(event.detail.tab));
  return seen;
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

async function expectShown(host: OxTabs, name: string): Promise<void> {
  await expect(host.selected).toBe(name);
  for (const tab of host.querySelectorAll('ox-tab')) {
    await expect(tab.getAttribute('aria-selected')).toBe(String(tab.name === name));
    await expect(tab.tabIndex).toBe(tab.name === name ? 0 : -1);
  }
  for (const panel of host.querySelectorAll('ox-tab-panel')) {
    await expect(panel.hidden).toBe(panel.name !== name);
  }
}

export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: views,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    await expect(canvasElement.querySelectorAll('[data-theme] ox-tabs')).toHaveLength(2);
    const [host, tabs, panels] = await rendered(canvasElement);
    const tablist = host.shadowRoot?.querySelector('[role="tablist"]');
    await expect(tablist?.getAttribute('aria-label')).toBe('Views');
    await expect(host.getAttribute('selected')).toBe('file');
    await expectShown(host, 'file');
    for (const [at, tab] of tabs.entries()) {
      await expect(tab.getAttribute('role')).toBe('tab');
      await expect(panels[at]?.getAttribute('role')).toBe('tabpanel');
      await expect(tab.getAttribute('aria-controls')).toBe(panels[at]?.id);
      await expect(panels[at]?.getAttribute('aria-labelledby')).toBe(tab.id);
      await expect(panels[at]?.tabIndex).toBe(0);
    }
    await expect(tabs[1]?.getAttribute('aria-disabled')).toBe('true');
    await expect(tabs[0]?.hasAttribute('aria-disabled')).toBe(false);
  },
};

export const Click: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host, tabs] = await rendered(canvasElement);
    const seen = changes(canvasElement);
    for (const at of [2, 2, 1]) await userEvent.click(tabs[at] ?? host);
    await expect(seen).toEqual(['text']);
    await expectShown(host, 'text');
  },
};

export const Keyboard: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host, tabs] = await rendered(canvasElement);
    const seen = changes(canvasElement);
    tabs[0]?.focus();
    const moves = [
      ['{ArrowRight}', 'text'],
      ['{ArrowRight}', 'file'],
      ['{ArrowLeft}', 'text'],
      ['{Home}', 'file'],
      ['{End}', 'text'],
    ] as const;
    for (const [key, name] of moves) {
      await userEvent.keyboard(key);
      await expectShown(host, name);
      await expect(document.activeElement).toBe(tabs.find((tab) => tab.name === name));
    }
    await expect(seen).toEqual(['text', 'file', 'text', 'file', 'text']);
  },
};

export const Script: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host] = await rendered(canvasElement);
    const seen = changes(canvasElement);
    for (const name of ['text', 'nope', 'loops']) host.selected = name;
    await expectShown(host, 'text');
    await host.updateComplete;
    await expect(host.getAttribute('selected')).toBe('text');
    await expect(seen).toEqual([]);
  },
};

export const Children: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host, tabs, panels] = await rendered(canvasElement);
    const seen = changes(canvasElement);
    host.selected = 'text';
    tabs[2]?.remove();
    await settle();
    await expectShown(host, 'file');
    await expect(panels[2]?.hasAttribute('aria-labelledby')).toBe(false);

    const tab = Object.assign(new OxTab(), { name: 'sql', slot: 'tab', textContent: 'SQL' });
    const panel = Object.assign(new OxTabPanel(), { name: 'sql' });
    host.append(tab, panel);
    await settle();
    await expect(tab.getAttribute('aria-controls')).toBe(panel.id);
    await expect(panel.getAttribute('aria-labelledby')).toBe(tab.id);

    if (tabs[0]) tabs[0].disabled = true;
    await settle();
    await expectShown(host, 'sql');
    tab.disabled = true;
    await settle();
    await expectShown(host, '');
    await expect(seen).toEqual([]);
  },
};
