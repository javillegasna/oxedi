import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import { loadedFileOf } from '../../../engine/index.ts';
import type { MaskKind } from '../../../engine/index.ts';
import { AN_835, DEEP, THIRTY_THOUSAND, refused } from '../../../../.storybook/files.ts';
import type { StoryFile } from '../../../../.storybook/files.ts';
import { rendered } from '../../../../.storybook/stories.ts';
import type { SelectDetail } from '../../selection.ts';
import { defineLoopsView } from './loops-view.ts';
import type { OxediLoopsView } from './loops-view.ts';

defineLoopsView();

const meta: Meta = {
  title: 'oxedi-viewer/views/loops',
  component: 'oxedi-loops-view',
  parameters: { themes: 'both' },
};

export default meta;

const of = (file: StoryFile, mask: MaskKind = 'shown', height = '26rem') =>
  html`<oxedi-loops-view style="height: ${height}" .file=${loadedFileOf(file, mask)}><p style="margin: 0; padding: var(--ox-space-3)">The file's facts</p></oxedi-loops-view>`;
const tree = (view: OxediLoopsView) => view.shadowRoot?.querySelector('[part="tree"]');
const items = (view: OxediLoopsView) => [...(tree(view)?.querySelectorAll(':scope > [role="treeitem"]') ?? [])];
const text = (item: Element | undefined) => [...(item?.children ?? [])].map((part) => part.textContent ?? '').join(' ').replace(/\s+/g, ' ').trim();
const path = (view: OxediLoopsView) => view.shadowRoot?.querySelector('ox-path-bar')?.text ?? '';

// Hands each choice back as the selection, as the viewer does, and keeps what was chosen.
async function viewIn(canvas: HTMLElement): Promise<{ readonly view: OxediLoopsView; readonly chosen: SelectDetail[] }> {
  const view = await rendered(canvas, 'oxedi-loops-view');
  const chosen: SelectDetail[] = [];
  view.addEventListener('oxedi-select', (event) => {
    chosen.push(event.detail);
    view.selection = event.detail.selection;
  });
  return { view, chosen };
}

// A small file opens fully: every loop with its level mark and ordinal, every segment with its text.
export const ShallowTree: StoryObj = {
  render: () => of(AN_835),
  play: async ({ canvasElement }) => {
    const { view, chosen } = await viewIn(canvasElement);
    await waitFor(() => expect(text(items(view)[0])).toBe('▾ interchange#1'));
    await waitFor(() => expect(text(items(view)[1])).toMatch(/^0 ISA ISA\*00\*/));
    const attributes = (item: Element | undefined) => ['aria-level', 'aria-expanded'].map((name) => item?.getAttribute(name) ?? null);
    await expect([attributes(items(view)[0]), attributes(items(view)[2])]).toEqual([['1', 'true'], ['2', 'true']]);
    await userEvent.click(items(view)[3] ?? view);
    await expect(chosen).toEqual([{ selection: { kind: 'segment', segment: 1 } }]);
    await waitFor(() => expect(path(view)).toBe('interchange#1 / group#1 / segment 1'));
  },
};

// Ten levels: past loop depth 3 every level shares the deepest mark, and the tree keeps them apart by indent and aria-level.
export const DeepTree: StoryObj = {
  render: () => of(DEEP, 'shown', '48rem'),
  play: async ({ canvasElement }) => {
    const { view } = await viewIn(canvasElement);
    await waitFor(() => expect(items(view).length).toBeGreaterThan(12));
    const marks = [...(tree(view)?.querySelectorAll('ox-level-mark') ?? [])].map((mark) => mark.getAttribute('level'));
    await expect(new Set(marks)).toEqual(new Set(['interchange', 'group', 'transaction', 'loop-1', 'loop-2', 'loop-3', 'deeper']));
    await expect(items(view).some((item) => item.getAttribute('aria-level') === '10')).toBe(true);
  },
};

// 30,000 segments open collapsed below the transaction; a collapsed loop shows how many children it holds.
export const ThirtyThousandSegments: StoryObj = {
  render: () => of(THIRTY_THOUSAND),
  play: async ({ canvasElement }) => {
    const { view } = await viewIn(canvasElement);
    await waitFor(() => expect(text(items(view)[6])).toBe('▸ L1#1 3'));
    await expect(items(view).length).toBeLessThan(40);
    await expect(items(view)[6]?.getAttribute('aria-expanded')).toBe('false');
  },
};

// The keys of a tree: Down moves, Right opens and enters, Left goes up and closes, letters find a loop.
export const Keyboard: StoryObj = {
  render: () => of(THIRTY_THOUSAND),
  play: async ({ canvasElement }) => {
    const { view } = await viewIn(canvasElement);
    await waitFor(() => expect(items(view).length).toBeGreaterThan(6));
    const focused = () => view.shadowRoot?.activeElement?.getAttribute('data-index');
    (items(view)[6] as HTMLElement | undefined)?.focus();
    await userEvent.keyboard('{ArrowRight}');
    await waitFor(() => expect(items(view)[6]?.getAttribute('aria-expanded')).toBe('true'));
    await userEvent.keyboard('{ArrowRight}');
    await waitFor(() => expect(focused()).toBe('7'));
    await userEvent.keyboard('{ArrowLeft}');
    await waitFor(() => expect(focused()).toBe('6'));
    await userEvent.keyboard('{ArrowLeft}');
    await waitFor(() => expect(items(view)[6]?.getAttribute('aria-expanded')).toBe('false'));
    await userEvent.keyboard('gr');
    await waitFor(() => expect(focused()).toBe('2'));
  },
};

// A segment selected elsewhere opens the loops that hold it, and the path bar names them.
export const RevealFromOutside: StoryObj = {
  render: () => of(THIRTY_THOUSAND),
  play: async ({ canvasElement }) => {
    const { view } = await viewIn(canvasElement);
    await waitFor(() => expect(items(view).length).toBeGreaterThan(6));
    view.selection = { kind: 'segment', segment: 20_008 };
    await waitFor(() => expect(path(view)).toBe('interchange#1 / group#1 / transaction#1 / L1#2001 / L2#2001 / segment 20008'));
    await waitFor(() => expect(tree(view)?.querySelector('[aria-selected="true"]')?.textContent).toContain('20008'));
  },
};

// Loops the engine does not read for this file are said so, with its reason; a read that fails too.
export const LoopsUnavailable: StoryObj = {
  render: () => of({ ...AN_835, loops: () => ({ kind: 'unavailable', reason: refused(': segment #2 ST01 holds "837"') }) }),
  play: async ({ canvasElement }) => {
    const { view } = await viewIn(canvasElement);
    await waitFor(() => expect(view.shadowRoot?.querySelector('.note')?.textContent).toBe(`The engine does not read the loops of this file: ${refused(': segment #2 ST01 holds "837"')}`));
  },
};

export const ReadFails: StoryObj = {
  render: () =>
    of({
      ...AN_835,
      loops: () => {
        throw new Error('the engine stopped');
      },
    }),
  play: async ({ canvasElement }) => {
    const { view } = await viewIn(canvasElement);
    await waitFor(() => expect(view.shadowRoot?.querySelector('.note')?.textContent).toBe('The loops of the file were not read: the engine stopped'));
  },
};
