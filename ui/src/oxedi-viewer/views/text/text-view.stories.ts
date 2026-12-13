import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import { loadedFileOf } from '../../../engine/index.ts';
import type { LoadedFile, MaskKind } from '../../../engine/index.ts';
import { AN_835, THIRTY_THOUSAND, failing, read, refused } from '../../../../.storybook/files.ts';
import type { StoryFile } from '../../../../.storybook/files.ts';
import { rendered } from '../../../../.storybook/stories.ts';
import type { SelectDetail } from '../../selection.ts';
import './text-view.ts';
import type { OxediTextView } from './text-view.ts';

const meta: Meta = {
  title: 'oxedi-viewer/views/text',
  component: 'oxedi-text-view',
  parameters: { themes: 'both' },
};

export default meta;

const view = (file: LoadedFile) => html`<oxedi-text-view style="height: 20rem" .file=${file}></oxedi-text-view>`;
const of = (file: StoryFile, mask: MaskKind = 'shown') => view(loadedFileOf(file, mask));
const list = (element: OxediTextView) => element.shadowRoot?.querySelector('[part="text-view"]');
const rows = (element: OxediTextView) => [...(list(element)?.querySelectorAll(':scope > [role="option"]') ?? [])];
const lineText = (row: Element | undefined) => [...(row?.children ?? [])].map((part) => part.textContent ?? '').join(' ').replace(/\s+/g, ' ').trim();

// Hands each choice back as the selection, as the viewer does, and keeps what was chosen.
async function viewIn(canvas: HTMLElement): Promise<{ readonly element: OxediTextView; readonly chosen: SelectDetail[] }> {
  const element = await rendered(canvas, 'oxedi-text-view');
  const chosen: SelectDetail[] = [];
  element.addEventListener('oxedi-select', (event) => {
    chosen.push(event.detail);
    element.selection = event.detail.selection;
  });
  return { element, chosen };
}

// One segment per line with its number; choosing a line announces its segment, which comes back selected.
export const SmallFile: StoryObj = {
  render: () => of(AN_835),
  play: async ({ canvasElement }) => {
    const { element, chosen } = await viewIn(canvasElement);
    await waitFor(() => expect(lineText(rows(element)[0])).toMatch(/^0 ISA\*00\*/));
    await expect(lineText(rows(element)[1])).toMatch(/^1 GS\*/);
    await userEvent.click(rows(element)[3] ?? element);
    await expect(chosen).toEqual([{ selection: { kind: 'segment', segment: 3 } }]);
    await waitFor(() => expect(rows(element)[3]?.getAttribute('aria-selected')).toBe('true'));
  },
};

// Masked, a line keeps its number and identifier, says its text is hidden, and stays selectable.
export const Masked: StoryObj = {
  render: () => of(AN_835, 'masked'),
  play: async ({ canvasElement }) => {
    const { element, chosen } = await viewIn(canvasElement);
    await waitFor(() => expect(lineText(rows(element)[0])).toBe('0 ISA text hidden while masked'));
    await expect(list(element)?.textContent).not.toContain('ACMEPAYER');
    await userEvent.click(rows(element)[2] ?? element);
    await expect(chosen).toEqual([{ selection: { kind: 'segment', segment: 2 } }]);
  },
};

// 30,000 segments draw only the lines near the viewport, and read the page that holds the end.
export const ThirtyThousandSegments: StoryObj = {
  render: () => of(THIRTY_THOUSAND),
  play: async ({ canvasElement }) => {
    const { element } = await viewIn(canvasElement);
    await waitFor(() => expect(lineText(rows(element)[0])).toBe('0 ROW*0~'));
    await expect(rows(element).length).toBeLessThan(80);
    list(element)?.shadowRoot?.querySelector('[part="viewport"]')?.scrollTo({ top: 21 * 30_000 });
    await waitFor(() => expect(lineText(rows(element).at(-1))).toBe('29999 ROW*29999~'));
  },
};

// A page the engine does not read shows its lines as not read, with the reason.
export const PageFails: StoryObj = {
  render: () => of({ ...AN_835, segments: failing(' could not be read again') }),
  play: async ({ canvasElement }) => {
    const { element } = await viewIn(canvasElement);
    await waitFor(() => expect(lineText(rows(element)[0])).toBe(`0 This part of the file was not read: ${refused(' could not be read again')}`));
  },
};

// Segments the engine refused for the file: the view says so, with the reason, and draws no list.
export const SegmentsRefused: StoryObj = {
  render: () => of({ ...AN_835, facts: { ...AN_835.facts, segments: { kind: 'unavailable', reason: refused(' holds no segments table') } } }),
  play: async ({ canvasElement }) => {
    const { element } = await viewIn(canvasElement);
    await expect(element.shadowRoot?.textContent?.trim()).toBe(`The segments of the file were not read: ${refused(' holds no segments table')}`);
    await expect(list(element)).toBeNull();
  },
};

// Another loaded file, a new file or mask, starts the view's pages again from it.
export const AnotherFileStartsAgain: StoryObj = {
  render: () => of(AN_835),
  play: async ({ canvasElement }) => {
    const { element } = await viewIn(canvasElement);
    await waitFor(() => expect(lineText(rows(element)[0])).toMatch(/^0 ISA\*00\*/));
    element.file = loadedFileOf({ ...THIRTY_THOUSAND, facts: { ...THIRTY_THOUSAND.facts, segments: read(30_000) } }, 'masked');
    await waitFor(() => expect(lineText(rows(element)[0])).toBe('0 ROW text hidden while masked'));
  },
};
