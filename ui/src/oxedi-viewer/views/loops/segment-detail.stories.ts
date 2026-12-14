import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import { loadedFileOf } from '../../../engine/index.ts';
import type { LoadedFile, MaskKind } from '../../../engine/index.ts';
import { AN_835 } from '../../../../.storybook/files.ts';
import { rendered } from '../../../../.storybook/stories.ts';
import type { ShowDetail } from '../../navigation.ts';
import type { Selection, SelectDetail } from '../../selection.ts';
import { defineSegmentDetail } from './segment-detail.ts';
import type { OxediSegmentDetail } from './segment-detail.ts';

defineSegmentDetail();

const meta: Meta = { title: 'oxedi-viewer/views/loops/segment detail', component: 'oxedi-segment-detail', parameters: { themes: 'both' } };

export default meta;

const segment = (at: number): Selection => ({ kind: 'segment', segment: at });
const detail = (file: LoadedFile, selection: Selection) =>
  html`<oxedi-segment-detail style="height: 30rem" .file=${file} .selection=${selection}></oxedi-segment-detail>`;
const of = (at: number, mask: MaskKind = 'shown') => detail(loadedFileOf(AN_835, mask), segment(at));
const shadow = (view: OxediSegmentDetail) => view.shadowRoot;
const ruler = (view: OxediSegmentDetail) => shadow(view)?.querySelector('ox-segment-ruler');
const rows = (view: OxediSegmentDetail) => [...(shadow(view)?.querySelectorAll('.els tbody tr') ?? [])];

export const NothingSelected: StoryObj = {
  render: () => detail(loadedFileOf(AN_835, 'shown'), { kind: 'none' }),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-segment-detail');
    await expect(shadow(view)?.textContent?.trim()).toBe('Choose a segment in the tree to see its elements.');
  },
};

// A segment whose answer has not come yet says it is being read.
export const Loading: StoryObj = {
  render: () => {
    const file = loadedFileOf(AN_835, 'shown');
    return detail({ ...file, repository: { ...file.repository, segmentDetail: () => new Promise(() => {}) } }, segment(17));
  },
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-segment-detail');
    await expect(shadow(view)?.querySelector('[role="status"]')?.textContent).toBe('Reading segment 17…');
  },
};

// The interchange header as the core splits it: sixteen elements, the last two empty components.
export const DecodedHeader: StoryObj = {
  render: () => of(0),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-segment-detail');
    await waitFor(() => expect(rows(view).length).toBe(18));
    await expect(rows(view).at(-3)?.textContent?.replace(/\s+/g, ' ').trim()).toBe('16 not given :');
    await waitFor(() => expect(shadow(view)?.querySelector('.ctx .cur .txt')?.textContent?.trim()).toMatch(/^ISA\*00\*/));
  },
};

// Pointing at a row marks its place in the line, pointing at the line marks its row, and choosing a row selects its element.
export const PointBothWays: StoryObj = {
  render: () => of(17),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-segment-detail');
    const chosen: SelectDetail[] = [];
    view.addEventListener('oxedi-select', (event) => chosen.push(event.detail));
    await waitFor(() => expect(rows(view).length).toBeGreaterThan(2));
    await userEvent.hover(rows(view)[1] ?? view);
    await waitFor(() => expect(ruler(view)?.shadowRoot?.querySelector('.cell.hl .p')?.textContent).toBe('02'));
    await userEvent.hover(ruler(view)?.shadowRoot?.querySelectorAll('[role="listitem"]')[2] ?? view);
    await waitFor(() => expect(shadow(view)?.querySelector('.els tr.hl .pos')?.textContent).toBe('03'));
    await userEvent.click(rows(view)[0]?.querySelector('button') ?? view);
    await expect(chosen).toEqual([{ selection: { kind: 'element', segment: 17, element: 1 } }]);
  },
};

// Show in Text, beside the lines around the segment, asks for the Text view at its line.
export const ShowInText: StoryObj = {
  render: () => of(17),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-segment-detail');
    const asked: ShowDetail[] = [];
    view.addEventListener('oxedi-show', (event) => asked.push(event.detail));
    const link = shadow(view)?.querySelector('h3 ox-button');
    await expect(link?.getAttribute('label')).toBe('Show in Text, segment 17');
    await userEvent.click(link ?? view);
    await expect(asked).toEqual([{ view: 'text', selection: { kind: 'segment', segment: 17 } }]);
  },
};

// Masked, the detail names the segment and says its text is hidden: no line, and elements by name with no value.
export const HiddenWhileMasked: StoryObj = {
  render: () => of(17, 'masked'),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-segment-detail');
    await waitFor(() => expect(shadow(view)?.querySelector('h2')?.textContent).toBe('CLPsegment 17'));
    await expect(ruler(view)).toBe(null);
    await waitFor(() => expect(rows(view).length).toBeGreaterThan(2));
    await expect(rows(view).every((row) => row.querySelector('.val')?.textContent?.trim() === 'hidden while masked')).toBe(true);
    await expect(shadow(view)?.textContent).not.toContain('ACMEPAYER');
  },
};

// A segment the engine does not split is said so, with its reason; the lines around still show.
export const Unavailable: StoryObj = {
  render: () => detail(loadedFileOf({ ...AN_835, details: (at) => ({ kind: 'unavailable', segment: at, reason: 'the engine does not give a segment split into its elements yet' }) }, 'shown'), segment(5)),
  play: async ({ canvasElement }) => {
    const view = await rendered(canvasElement, 'oxedi-segment-detail');
    await waitFor(() => expect(shadow(view)?.querySelector('.note')?.textContent).toBe('The elements of segment 5 are not shown: the engine does not give a segment split into its elements yet'));
    await expect(shadow(view)?.querySelectorAll('.ctx li:not(.gap)').length).toBe(9);
  },
};
