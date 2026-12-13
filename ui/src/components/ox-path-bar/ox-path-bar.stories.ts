import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, spyOn, userEvent, waitFor } from 'storybook/test';
import './ox-path-bar.ts';
import type { OxPathBar, PathStep } from './ox-path-bar.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { part, rendered } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-path-bar', component: 'ox-path-bar' };

export default meta;

const STEPS: readonly PathStep[] = [
  { level: 'interchange', label: 'interchange#1' },
  { level: 'group', label: 'group#1' },
  { level: 'transaction', label: 'transaction#1' },
  { level: 'loop-1', label: '2000#1' },
  { level: 'loop-2', label: '2100#2' },
  { level: 'loop-3', label: '2110#3' },
  { level: 'deeper', label: 'segment 44' },
];
const bar = (steps: readonly PathStep[]) => html`<ox-path-bar .steps=${steps}></ox-path-bar>`;
const steps = (host: OxPathBar) => [...(host.shadowRoot?.querySelectorAll('[part="step"]') ?? [])];

// Every level's mark on its step, the place itself last and current, in both themes.
export const Path: StoryObj = {
  parameters: { themes: 'both' },
  render: () => bar(STEPS),
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const host = await rendered(canvasElement, 'ox-path-bar');
    await expect(steps(host)).toHaveLength(STEPS.length - 1);
    await expect(part(host, 'here', HTMLElement).getAttribute('aria-current')).toBe('location');
    await expect(host.text).toBe('interchange#1 / group#1 / transaction#1 / 2000#1 / 2100#2 / 2110#3 / segment 44');
  },
};

// Choosing a step announces its index; Copy path writes the path and says so.
export const ChooseAndCopy: StoryObj = {
  render: () => bar(STEPS),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-path-bar');
    const chosen: number[] = [];
    host.addEventListener('oxedi-path-step', (event) => chosen.push(event.detail.index));
    await userEvent.click(steps(host)[3] ?? host);
    await expect(chosen).toEqual([3]);
    const written = spyOn(navigator.clipboard, 'writeText').mockResolvedValue(undefined);
    try {
      await userEvent.click(host.shadowRoot?.querySelector('ox-button') ?? host);
      await waitFor(() => expect(part(host, 'status', HTMLElement).textContent).toBe('Path copied'));
      await expect(written).toHaveBeenCalledWith(host.text);
    } finally {
      written.mockRestore();
    }
  },
};

// A clipboard that refuses is told with its reason, not silently.
export const CopyRefused: StoryObj = {
  render: () => bar(STEPS.slice(0, 3)),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-path-bar');
    const refused = spyOn(navigator.clipboard, 'writeText').mockRejectedValue(new Error('the page may not write to the clipboard'));
    try {
      await userEvent.click(host.shadowRoot?.querySelector('ox-button') ?? host);
      await waitFor(() => expect(part(host, 'status', HTMLElement).textContent).toBe('The path was not copied: the page may not write to the clipboard'));
    } finally {
      refused.mockRestore();
    }
  },
};

export const NothingSelected: StoryObj = {
  render: () => bar([]),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-path-bar');
    await expect(host.shadowRoot?.textContent?.trim()).toBe('No place selected');
  },
};

// Static, as a card shows where it points: the same steps and marks as text, no button and no Copy path.
export const Static: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<ox-path-bar mode="static" .steps=${STEPS}></ox-path-bar>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const host = await rendered(canvasElement, 'ox-path-bar');
    await expect([steps(host).length, host.shadowRoot?.querySelectorAll('button, ox-button').length]).toEqual([STEPS.length - 1, 0]);
    await expect(host.shadowRoot?.querySelectorAll('ox-level-mark').length).toBe(STEPS.length);
  },
};
