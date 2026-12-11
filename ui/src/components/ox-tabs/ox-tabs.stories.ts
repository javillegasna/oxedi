import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent } from 'storybook/test';
import { OxTab, OxTabPanel, OxTabs } from './ox-tabs.ts';

const meta: Meta = { title: 'ox-tabs', component: 'ox-tabs' };

export default meta;

/** Three views, the middle one disabled, each tab with its panel. */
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

/** The first `ox-tabs` of the canvas, rendered, with its tabs and panels. */
async function rendered(canvas: HTMLElement): Promise<[OxTabs, OxTab[], OxTabPanel[]]> {
  const host = canvas.querySelector('ox-tabs');
  if (!(host instanceof OxTabs)) {
    throw new Error('the story rendered no <ox-tabs> element in its canvas');
  }
  await host.updateComplete;
  return [host, [...host.querySelectorAll('ox-tab')], [...host.querySelectorAll('ox-tab-panel')]];
}

/** The names of the `oxedi-tab-change` events that bubble out of the canvas. */
function changes(canvas: HTMLElement): string[] {
  const seen: string[] = [];
  canvas.addEventListener('oxedi-tab-change', (event) => seen.push(event.detail.tab));
  return seen;
}

/** Only the tab `name` is selected and in the tab order, and only its panel is shown. */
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

/** The tabs in both themes, the first selected, each tab and panel wired to the other. */
export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: views,
  play: async ({ canvasElement }) => {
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

/** A click selects a tab and fires one event; the selected or a disabled tab fires none. */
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

/** Right and Left wrap, Home and End go to the ends, and every key skips the disabled tab. */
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

/** `selected` from script shows its tab and fires nothing; an unknown or disabled name does not. */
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
