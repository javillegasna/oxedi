import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import './ox-data-grid.ts';
import type { GridColumn, OxDataGrid } from './ox-data-grid.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { rendered } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-data-grid', component: 'ox-data-grid' };

export default meta;

const COLUMNS: readonly GridColumn[] = [
  { name: 'claim_id', detail: 'VARCHAR', align: 'start', fit: 'text' },
  { name: 'status', detail: 'VARCHAR', align: 'start', fit: 'text' },
  { name: 'charge', detail: 'DECIMAL(38,2)', align: 'end', fit: 'text' },
  { name: 'paid', detail: 'DECIMAL(38,2)', align: 'end', fit: 'text' },
];
const cell = (row: number, column: number): string => [`CLM-${String(row + 1).padStart(4, '0')}`, row % 3 === 0 ? '4' : '1', `${(row * 7.25).toFixed(2)}`, `${(row * 5).toFixed(2)}`][column] ?? '';
const grid = (rows: number) => html`<ox-data-grid style="height: 260px" label="Result" .columns=${COLUMNS} .rowCount=${rows} .cell=${cell}></ox-data-grid>`;

const cells = (host: OxDataGrid) => [...(host.shadowRoot?.querySelectorAll('[role="gridcell"]') ?? [])];
const active = (host: OxDataGrid) => host.shadowRoot?.activeElement?.textContent?.trim();
const rowIndexes = (host: OxDataGrid) => [...(host.shadowRoot?.querySelectorAll('.row') ?? [])].map((row) => Number(row.getAttribute('aria-rowindex')));

// A few rows: a grid with its typed headers, every row drawn, numbers to the end side, in both themes.
export const Small: StoryObj = {
  parameters: { themes: 'both' },
  render: () => grid(5),
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const host = await rendered(canvasElement, 'ox-data-grid');
    const box = host.shadowRoot?.querySelector('[role="grid"]');
    await expect([box?.getAttribute('aria-rowcount'), box?.getAttribute('aria-colcount'), box?.getAttribute('aria-label')]).toEqual(['6', '4', 'Result']);
    await waitFor(() => expect(rowIndexes(host)).toEqual([2, 3, 4, 5, 6]));
    const headers = [...(host.shadowRoot?.querySelectorAll('[role="columnheader"]') ?? [])].map((each) => each.textContent?.replace(/\s+/g, ' ').trim());
    await expect(headers).toEqual(['claim_id VARCHAR', 'status VARCHAR', 'charge DECIMAL(38,2)', 'paid DECIMAL(38,2)']);
    await expect(cells(host)[2]?.className).toBe('end');
  },
};

// A text column stops at 40 characters and gives its cut text whole in a title; a wide one holds the same text uncut.
export const LongCells: StoryObj = {
  render: () => {
    const columns: readonly GridColumn[] = [{ name: 'note', detail: 'VARCHAR', align: 'start', fit: 'text' }, { name: 'codes', detail: 'VARCHAR[]', align: 'start', fit: 'wide' }];
    return html`<ox-data-grid style="height: 120px" label="Result" .columns=${columns} .rowCount=${1} .cell=${() => 'A'.repeat(60)}></ox-data-grid>`;
  },
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-data-grid');
    await waitFor(() => expect(cells(host).map((each) => each.getAttribute('title'))).toEqual(['A'.repeat(60), null]));
    await expect(host.shadowRoot?.querySelector('[role="grid"]')?.getAttribute('style')).toContain('40ch 62ch');
  },
};

// Ten thousand rows draw only the window, and a row's index stays its place in the whole grid.
export const TenThousandRows: StoryObj = {
  render: () => grid(10_000),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-data-grid');
    await waitFor(() => expect(rowIndexes(host).length).toBeGreaterThan(5));
    await expect(rowIndexes(host).length).toBeLessThan(30);
    const viewport = host.shadowRoot?.querySelector('[role="grid"]');
    if (!(viewport instanceof HTMLElement)) throw new Error('no grid box');
    viewport.scrollTop = 26 * 5000;
    viewport.dispatchEvent(new Event('scroll'));
    await waitFor(() => expect(rowIndexes(host)).toContain(5002));
  },
};

// One cell holds the focus: the arrows move it from the headers into the rows, Home and End along a row,
// Control+End to the last cell, which scrolls into view, and a click takes it where it lands.
export const Keyboard: StoryObj = {
  render: () => grid(10_000),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-data-grid');
    const first = host.shadowRoot?.querySelector('[role="columnheader"]');
    if (!(first instanceof HTMLElement)) throw new Error('no column header');
    await expect(first.getAttribute('tabindex')).toBe('0');
    first.focus();
    await expect(active(host)).toBe('claim_id VARCHAR');
    await userEvent.keyboard('{ArrowDown}{ArrowRight}');
    await waitFor(() => expect(active(host)).toBe('4'));
    await userEvent.keyboard('{End}');
    await waitFor(() => expect(active(host)).toBe('0.00'));
    await userEvent.keyboard('{Control>}{End}{/Control}');
    await waitFor(() => expect(active(host)).toBe('49995.00'));
    await userEvent.keyboard('{Control>}{Home}{/Control}{ArrowDown}{ArrowDown}');
    await waitFor(() => expect(active(host)).toBe('CLM-0002'));
    const target = cells(host).find((each) => each.textContent === 'CLM-0004');
    if (target === undefined) throw new Error('no CLM-0004 cell');
    await userEvent.click(target);
    await waitFor(() => expect(active(host)).toBe('CLM-0004'));
  },
};
