import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, waitFor } from 'storybook/test';
import './ox-overview-bar.ts';
import type { OverviewRow, OverviewWindow } from './ox-overview-bar.ts';
import { LEVELS } from '../ox-level-mark/ox-level-mark.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { rendered } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-overview-bar', component: 'ox-overview-bar' };

export default meta;

// A made-up file of `total` segments: the envelope as one span each, then rows of loops `width` wide.
function rowsOf(total: number, width: number): readonly OverviewRow[] {
  const envelope = (['interchange', 'group', 'transaction'] as const).map((level, depth) => ({
    level,
    label: level,
    spans: [{ first: depth, last: total - 1 - depth, label: `${level}#1` }],
  }));
  const loops = LEVELS.slice(3).map((level, depth) => ({
    level,
    label: `depth ${depth + 1}`,
    spans: Array.from({ length: Math.floor((total - 6) / width) }, (_, at) => ({ first: 3 + at * width + depth, last: 3 + at * width + width - 2, label: `L${depth + 1}#${at + 1}` })),
  }));
  return [...envelope, ...loops];
}
const bar = (total: number, width: number, window: OverviewWindow = { first: 0, count: total }) =>
  html`<ox-overview-bar style="width: 900px" .total=${total} .rows=${rowsOf(total, width)} .window=${window} .cursor=${{ kind: 'segment', segment: Math.floor(total / 3) }}></ox-overview-bar>`;

// A small file draws every row as bands, in both themes.
export const SmallFile: StoryObj = {
  parameters: { themes: 'both' },
  render: () => bar(40, 12),
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const host = await rendered(canvasElement, 'ox-overview-bar');
    await waitFor(() => expect(host.drawn.modes).toEqual(Array(7).fill('bands')));
    await expect(host.shadowRoot?.querySelectorAll('[part="legend"] li')).toHaveLength(7);
  },
};

// 30,000 segments: the envelope as bands, the crowded rows as their density; zoomed in, they turn to bands.
export const ThirtyThousandSegments: StoryObj = {
  parameters: { themes: 'both' },
  render: () => bar(30_000, 10),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-overview-bar');
    await waitFor(() => expect(host.drawn.modes).toEqual([...Array(3).fill('bands'), ...Array(4).fill('density')]));
    host.window = { first: 12_000, count: 200 };
    await waitFor(() => expect(host.drawn.modes).toEqual(Array(7).fill('bands')));
  },
};

// A window narrower than the deepest zoom allows is widened to it, and kept inside the file.
export const WindowClamped: StoryObj = {
  render: () => bar(30_000, 10, { first: 29_999, count: 1 }),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-overview-bar');
    await waitFor(() => expect(host.drawn.window).toEqual({ first: 30_000 - host.least, count: host.least }));
  },
};
