import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import { loadedFileOf } from '../../../engine/index.ts';
import type { FixedAnswer, LoadedFile, MaskKind, Schema } from '../../../engine/index.ts';
import { AN_835 } from '../../../../.storybook/files.ts';
import { rendered } from '../../../../.storybook/stories.ts';
import { defineSqlView } from './sql-view.ts';
import type { OxediSqlView } from './sql-view.ts';

defineSqlView();

function must<T>(value: T | null | undefined, what: string): T {
  if (value === null || value === undefined) throw new Error(`the story found ${what}`);
  return value;
}

const meta: Meta = { title: 'oxedi-viewer/views/sql', component: 'oxedi-sql-view', parameters: { themes: 'both' } };

export default meta;

const SCHEMA: Schema = {
  tables: [
    { name: 'claims', rows: 2, columns: [{ name: 'claim_id', type: 'VARCHAR' }, { name: 'payment_amount', type: 'DECIMAL(38,2)' }] },
    { name: 'segments', rows: 63, columns: [{ name: 'segment', type: 'BIGINT' }, { name: 'id', type: 'VARCHAR' }] },
  ],
  unavailable: [{ name: 'provider_adjustments', reason: 'Invalid Input Error: read_835: the file holds no PLB' }],
};
const CLAIMS: FixedAnswer = {
  kind: 'rows',
  rowCount: 2,
  extent: { kind: 'whole' },
  columns: [
    { name: 'claim_id', type: 'VARCHAR', cells: { kind: 'read', value: ['CLM-0001', 'CLM-0002'] } },
    { name: 'payment_amount', type: 'DECIMAL(38,2)', cells: { kind: 'read', value: ['120.00', '80.50'] } },
  ],
};
const ANSWERS: Readonly<Record<string, FixedAnswer>> = { 'SELECT * FROM claims': CLAIMS };
const answer = (statement: string): FixedAnswer => ANSWERS[statement] ?? { kind: 'refused', message: `Parser Error: syntax error at or near "${statement}"\n\nLINE 1: ${statement}\n        ^` };

const fileOf = (mask: MaskKind): LoadedFile => loadedFileOf({ ...AN_835, free: { schema: SCHEMA, answer } }, mask);
const view = (file: LoadedFile) => html`<oxedi-sql-view style="height: 30rem" .file=${file}></oxedi-sql-view>`;
const shadow = (element: OxediSqlView) => must(element.shadowRoot, 'no shadow root');
const text = (element: OxediSqlView, selector: string) => shadow(element).querySelector(selector)?.textContent?.replace(/\s+/g, ' ').trim();
const button = (element: OxediSqlView, label: RegExp) =>
  must([...shadow(element).querySelectorAll('ox-button')].find((each) => label.test(each.textContent ?? '')), `no button ${label}`);

// Writes `statement` in the editor and runs it with Control+Enter.
async function runIn(element: OxediSqlView, statement: string): Promise<void> {
  const editor = must(shadow(element).querySelector('ox-sql-editor'), 'no editor');
  const input = must(editor.shadowRoot?.querySelector('textarea'), 'no text area');
  input.focus();
  input.select();
  await userEvent.keyboard(statement);
  await userEvent.keyboard('{Control>}{Enter}{/Control}');
}

// The tables beside the editor with the refused one's reason; a statement's rows come back in the grid, typed.
export const Answered: StoryObj = {
  render: () => view(fileOf('shown')),
  play: async ({ canvasElement }) => {
    const element = await rendered(canvasElement, 'oxedi-sql-view');
    const items = () => [...shadow(element).querySelectorAll('.tables summary, .columns li')].map((item) => item.textContent?.replace(/\s+/g, ' ').trim());
    await waitFor(() => expect(items()).toEqual(['claims 2', 'claim_id VARCHAR', 'payment_amount DECIMAL(38,2)', 'segments 63', 'segment BIGINT', 'id VARCHAR']));
    await expect(text(element, '.side > .note')).toBe('provider_adjustments is not built for this file: Invalid Input Error: read_835: the file holds no PLB');
    await expect(text(element, '.result')).toBe('Write a statement over the tables beside it, then run it with Run or Control+Enter.');
    await runIn(element, 'SELECT * FROM claims');
    await waitFor(() => expect(text(element, '.result .note')).toMatch(/^2 rows in \d+ ms$/));
    const grid = must(shadow(element).querySelector('ox-data-grid'), 'no grid');
    await waitFor(() => expect(grid.shadowRoot?.querySelector('[role="gridcell"]')?.textContent).toBe('CLM-0001'));
  },
};

// The engine's refusal keeps its own lines; an example fills the editor with its statement.
export const Refused: StoryObj = {
  render: () => view(fileOf('shown')),
  play: async ({ canvasElement }) => {
    const element = await rendered(canvasElement, 'oxedi-sql-view');
    await runIn(element, 'SELEC');
    await waitFor(() => expect(shadow(element).querySelector('.refusal')?.textContent).toBe('Parser Error: syntax error at or near "SELEC"\n\nLINE 1: SELEC\n        ^'));
    await userEvent.click(button(element, /Adjustments by reason/));
    const editor = shadow(element).querySelector('ox-sql-editor');
    await waitFor(() => expect(editor?.value).toMatch(/^SELECT group_code, reason_code/));
  },
};
