import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, waitFor } from 'storybook/test';
import { loadedFileOf } from '../../engine/index.ts';
import type { MaskKind } from '../../engine/index.ts';
import { AN_835, DIAGNOSED, THIRTY_THOUSAND, refused } from '../../../.storybook/files.ts';
import type { StoryFile } from '../../../.storybook/files.ts';
import { rendered } from '../../../.storybook/stories.ts';
import type { SelectDetail } from '../selection.ts';
import './file-overview.ts';
import type { OxediFileOverview } from './file-overview.ts';

const meta: Meta = { title: 'oxedi-viewer/overview', component: 'oxedi-file-overview', parameters: { themes: 'both' } };

export default meta;

const of = (file: StoryFile, mask: MaskKind = 'shown', segment = 17) =>
  html`<oxedi-file-overview style="width: 1000px" .file=${loadedFileOf(file, mask)} .selection=${{ kind: 'segment', segment }}></oxedi-file-overview>`;
const bar = (view: OxediFileOverview) => view.shadowRoot?.querySelector('ox-overview-bar');
const strip = (view: OxediFileOverview) => bar(view)?.shadowRoot?.querySelector('[part="strip"]');

// The 835: a row per level, its diagnostics as pins, and the slider saying the selected segment.
export const AnEightThirtyFive: StoryObj = {
  render: () => of(DIAGNOSED),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-file-overview');
    await waitFor(() => expect(bar(view)?.rows.map(({ level }) => level)).toEqual(['interchange', 'group', 'transaction', 'loop-1', 'loop-2', 'loop-3']));
    await expect(bar(view)?.marks).toHaveLength(3);
    await waitFor(() => expect(strip(view)?.getAttribute('aria-valuetext')).toBe('Segment 18 of 63, CLP, loop 2100#1, transaction 1 of 1'));
  },
};

// A pick on the bar selects its segment through oxedi-select.
export const PickSelects: StoryObj = {
  render: () => of(AN_835),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-file-overview');
    const chosen: SelectDetail[] = [];
    view.addEventListener('oxedi-select', (event) => chosen.push(event.detail));
    await waitFor(() => expect(bar(view)?.rows.length).toBeGreaterThan(0));
    bar(view)?.dispatchEvent(new CustomEvent('oxedi-segment-pick', { detail: { segment: 40 }, bubbles: true }));
    await expect(chosen).toEqual([{ selection: { kind: 'segment', segment: 40 } }]);
  },
};

// 30,000 segments: the crowded rows as density; the zoom window is kept here, per file.
export const ThirtyThousandSegments: StoryObj = {
  render: () => of(THIRTY_THOUSAND, 'shown', 15_000),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-file-overview');
    await waitFor(() => expect(bar(view)?.drawn.modes).toContain('density'));
    bar(view)?.dispatchEvent(new CustomEvent('oxedi-window-change', { detail: { window: { first: 14_000, count: 2000 } }, bubbles: true }));
    await waitFor(() => expect(bar(view)?.drawn.window).toEqual({ first: 14_000, count: 2000 }));
  },
};

// Masked, the loops and the diagnostics' places are not patient data: the bar is the same.
export const Masked: StoryObj = {
  render: () => of(DIAGNOSED, 'masked'),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-file-overview');
    await waitFor(() => expect([bar(view)?.rows.length, bar(view)?.marks.length]).toEqual([6, 3]));
  },
};

// A file whose loops the engine does not give, as an 837: its segments on the axis, and the reason.
export const LoopsUnavailable: StoryObj = {
  render: () => of({ ...AN_835, loops: () => ({ kind: 'unavailable', reason: refused(': segment #2 ST01 holds "837"') }) }),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-file-overview');
    await waitFor(() => expect(view.shadowRoot?.querySelector('.note')?.textContent).toBe(`The engine does not give the loops of this file: ${refused(': segment #2 ST01 holds "837"')}`));
    await expect([bar(view)?.total, bar(view)?.rows.length]).toEqual([63, 0]);
  },
};
