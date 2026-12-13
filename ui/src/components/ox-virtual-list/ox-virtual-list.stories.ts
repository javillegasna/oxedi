import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import './ox-virtual-list.ts';
import type { ListSelection, OxRangeChangeDetail, OxVirtualList } from './ox-virtual-list.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { part, rendered, withErrors } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-virtual-list', component: 'ox-virtual-list' };

export default meta;

const row = (index: number) => html`<span style="padding: 0 var(--ox-space-2)">Row ${index}</span>`;
const list = (count: number, selected: ListSelection = { kind: 'none' }) =>
  html`<ox-virtual-list style="height: 210px" label="Rows" .count=${count} row-height="21" .selected=${selected} .renderRow=${row}></ox-virtual-list>`;

const rows = (host: OxVirtualList) => [...host.querySelectorAll(':scope > [role="option"]')];
const indexes = (host: OxVirtualList) => rows(host).map((each) => Number(each.getAttribute('data-index')));

// Each row the user chooses, as the indexes its events carried.
function chosen(host: OxVirtualList): number[] {
  const seen: number[] = [];
  host.addEventListener('oxedi-row-select', (event) => seen.push(event.detail.index));
  return seen;
}

// A short list draws every row, with its place in the set for assistive technology, in both themes.
export const Small: StoryObj = {
  parameters: { themes: 'both' },
  render: () => list(5, { kind: 'row', index: 2 }),
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const host = await rendered(canvasElement, 'ox-virtual-list');
    await waitFor(() => expect(indexes(host)).toEqual([0, 1, 2, 3, 4]));
    const third = rows(host)[2];
    await expect([third?.getAttribute('aria-posinset'), third?.getAttribute('aria-setsize'), third?.getAttribute('aria-selected')]).toEqual(['3', '5', 'true']);
    await expect(part(host, 'viewport', HTMLElement).getAttribute('role')).toBe('listbox');
  },
};

// 30,000 rows draw only the window and its overscan, and the drawn range is announced as it moves.
export const ThirtyThousandRows: StoryObj = {
  render: () => list(30_000),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-virtual-list');
    const ranges: OxRangeChangeDetail[] = [];
    host.addEventListener('oxedi-range-change', (event) => ranges.push(event.detail));
    await waitFor(() => expect(rows(host).length).toBeGreaterThan(5));
    await expect(rows(host).length).toBeLessThan(40);
    const viewport = part(host, 'viewport', HTMLElement);
    viewport.scrollTop = 21 * 15_000;
    viewport.dispatchEvent(new Event('scroll'));
    await waitFor(() => expect(indexes(host)).toContain(15_005));
    await expect(ranges.at(-1)).toEqual({ first: 14_994, last: 15_015 });
  },
};

// Arrows, Page keys, Home and End move the focus and choose the row they land on.
export const Keyboard: StoryObj = {
  render: () => list(30_000),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-virtual-list');
    const seen = chosen(host);
    await waitFor(() => expect(rows(host).length).toBeGreaterThan(5));
    await userEvent.click(rows(host)[0] ?? host);
    for (const key of ['{ArrowDown}', '{ArrowDown}', '{ArrowUp}', '{PageDown}', '{End}', '{Home}']) await userEvent.keyboard(key);
    await expect(seen).toEqual([0, 1, 2, 1, 10, 29_999, 0]);
    await waitFor(() => expect(document.activeElement?.getAttribute('data-index')).toBe('0'));
  },
};

// The focused row stays drawn while the list scrolls far away from it, so focus is not lost.
export const FocusKeptWhileScrolledAway: StoryObj = {
  render: () => list(30_000),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-virtual-list');
    await waitFor(() => expect(rows(host).length).toBeGreaterThan(5));
    await userEvent.click(rows(host)[3] ?? host);
    const viewport = part(host, 'viewport', HTMLElement);
    viewport.scrollTop = 21 * 20_000;
    viewport.dispatchEvent(new Event('scroll'));
    await waitFor(() => expect(indexes(host)).toContain(20_000));
    await expect(indexes(host)[0]).toBe(3);
    await expect(document.activeElement?.getAttribute('data-index')).toBe('3');
  },
};

// A list selected from outside scrolls the row into view.
export const SelectedFromOutside: StoryObj = {
  render: () => list(30_000),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-virtual-list');
    host.selected = { kind: 'row', index: 12_345 };
    await waitFor(() => expect(rows(host).find((each) => each.getAttribute('aria-selected') === 'true')?.getAttribute('data-index')).toBe('12345'));
  },
};

// A list without a label names nothing to a screen reader: the component says so once.
export const MissingLabel: StoryObj = {
  render: () => html``,
  play: ({ canvasElement }) =>
    withErrors(async (errors) => {
      const host = Object.assign(document.createElement('ox-virtual-list'), { count: 3, renderRow: row });
      canvasElement.append(host);
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledWith(expect.stringContaining('<ox-virtual-list> has no label'));
      host.label = 'Rows';
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledTimes(1);
    }),
};
