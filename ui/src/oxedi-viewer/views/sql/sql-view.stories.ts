import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, spyOn, userEvent, waitFor } from 'storybook/test';
import { ROW_CAP, loadedFileOf } from '../../../engine/index.ts';
import type { FixedAnswer, LoadedFile, MaskKind, Schema } from '../../../engine/index.ts';
import { AN_835 } from '../../../../.storybook/files.ts';
import { rendered } from '../../../../.storybook/stories.ts';
import { ViewMemory } from '../../frame-data.ts';
import { defineSqlView } from './sql-view.ts';
import type { OxediSqlView } from './sql-view.ts';

defineSqlView();

function must<T>(value: T | null | undefined, what: string): T {
  if (value === null || value === undefined) throw new Error(`the story found ${what}`);
  return value;
}

const meta: Meta = { title: 'oxedi-viewer/views/sql', component: 'oxedi-sql-view', parameters: { themes: 'both' } };

export default meta;

const column = (name: string, type = 'VARCHAR') => ({ name, type });
const AMOUNT = 'DECIMAL(38,2)';
// A payment with claims, a table with a list and no rows in this file, and a table of the person's own.
const SCHEMA: Schema = {
  tables: [
    { name: 'claims', rows: { kind: 'count', rows: 2 }, references: [{ column: 'payment', table: 'payments' }], columns: [column('row', 'BIGINT'), column('payment', 'BIGINT'), column('claim_id'), column('claim_status'), column('charge_amount', AMOUNT), column('payment_amount', AMOUNT)] },
    { name: 'contexts', rows: { kind: 'count', rows: 0 }, references: [], columns: [column('ctx01', 'STRUCT(ctx01_01 VARCHAR, ctx01_02 VARCHAR)[]')] },
    { name: 'mine', rows: { kind: 'count', rows: 63 }, references: [], columns: [column('segment', 'BIGINT'), column('id')] },
    { name: 'payments', rows: { kind: 'count', rows: 1 }, references: [], columns: [column('row', 'BIGINT'), column('payer_name')] },
  ],
  unavailable: [{ name: 'provider_adjustments', reason: 'Invalid Input Error: read_x12: the file holds no PLB' }],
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
const MANY: FixedAnswer = {
  kind: 'rows',
  rowCount: ROW_CAP,
  extent: { kind: 'cut', cap: ROW_CAP },
  columns: [
    { name: 'segment', type: 'BIGINT', cells: { kind: 'read', value: Array.from({ length: ROW_CAP }, (_, at) => BigInt(at)) } },
    { name: 'span', type: 'Interval', cells: { kind: 'unavailable', reason: 'column or field "span" of Arrow type Interval has no cell type in the engine' } },
  ],
};
const ANSWERS: Readonly<Record<string, FixedAnswer>> = { 'SELECT * FROM claims': CLAIMS, 'SELECT * FROM elements': MANY, 'SELECT slow': { kind: 'never' } };
const answer = (statement: string): FixedAnswer => ANSWERS[statement] ?? { kind: 'refused', message: `Parser Error: syntax error at or near "${statement}"\n\nLINE 1: ${statement}\n        ^` };

const fileOf = (mask: MaskKind): LoadedFile => loadedFileOf({ ...AN_835, free: { schema: SCHEMA, answer } }, mask);
const view = (file: LoadedFile) => html`<oxedi-sql-view style="height: 30rem" .file=${file}></oxedi-sql-view>`;
// What most stories render: the view over the file, shown.
const SHOWN = { render: () => view(fileOf('shown')) };
const shadow = (element: OxediSqlView) => must(element.shadowRoot, 'no shadow root');
const text = (element: OxediSqlView, selector: string) => shadow(element).querySelector(selector)?.textContent?.replace(/\s+/g, ' ').trim();
const button = (element: OxediSqlView, label: RegExp) =>
  must([...shadow(element).querySelectorAll('ox-button')].find((each) => label.test(each.textContent ?? '')), `no button ${label}`);

// Writes `statement` in the editor, once the tables are listed and it holds its first text, and runs it with Control+Enter.
async function runIn(element: OxediSqlView, statement: string): Promise<void> {
  await waitFor(() => expect(shadow(element).querySelector('.tables')).not.toBeNull());
  const editor = must(shadow(element).querySelector('ox-sql-editor'), 'no editor');
  const input = must(editor.shadowRoot?.querySelector('textarea'), 'no text area');
  input.focus();
  input.select();
  await userEvent.keyboard(statement);
  await userEvent.keyboard('{Control>}{Enter}{/Control}');
}

// The tables beside the editor with the refused one's reason; a statement's rows come back in the grid, typed.
export const Answered: StoryObj = {
  ...SHOWN,
  play: async ({ canvasElement }) => {
    const element = await rendered(canvasElement, 'oxedi-sql-view');
    const items = (selector: string) => [...shadow(element).querySelectorAll(selector)].map((item) => item.textContent?.replace(/\s+/g, ' ').trim());
    await waitFor(() => expect(items('.tables summary')).toEqual(['claims 2', 'mine 63', 'payments 1', 'contexts 0']));
    await expect([items('.tables li:nth-child(2) .columns li'), items('.empty > summary, .empty .columns li')]).toEqual([['segment BIGINT', 'id VARCHAR'], ['1 table with no rows in this file', 'ctx01 STRUCT[]']]);
    await expect(shadow(element).querySelector('.empty .type')?.getAttribute('title')).toBe('STRUCT(ctx01_01 VARCHAR, ctx01_02 VARCHAR)[]');
    await expect([...shadow(element).querySelectorAll('.examples ox-button')].map((each) => each.textContent)).toEqual(['Claims and their payment', 'Rows of claims', 'claims joined to payments']);
    await expect(text(element, '.side > .note')).toBe('provider_adjustments cannot be read for this file: Invalid Input Error: read_x12: the file holds no PLB');
    await expect(text(element, '.result')).toBe('Write a statement over the tables beside it, then run it with Run or Control+Enter.');
    await userEvent.click(button(element, /claims joined to payments/));
    await waitFor(() => expect(shadow(element).querySelector('ox-sql-editor')?.value).toBe('SELECT parent.payer_name, child."row", child.claim_id, child.claim_status, child.charge_amount\nFROM claims AS child\nLEFT JOIN payments AS parent ON child.payment = parent."row"\nORDER BY child."row"'));
    await runIn(element, 'SELECT * FROM claims');
    await waitFor(() => expect(text(element, '.result .note')).toMatch(/^2 rows in \d+ ms$/));
    const grid = must(shadow(element).querySelector('ox-data-grid'), 'no grid');
    await waitFor(() => expect(grid.shadowRoot?.querySelector('[role="gridcell"]')?.textContent).toBe('CLM-0001'));
  },
};

// The engine's refusal keeps its own lines; an example fills the editor with its statement.
export const Refused: StoryObj = {
  ...SHOWN,
  play: async ({ canvasElement }) => {
    const element = await rendered(canvasElement, 'oxedi-sql-view');
    await runIn(element, 'SELEC');
    await waitFor(() => expect(shadow(element).querySelector('.refusal')?.textContent).toBe('Parser Error: syntax error at or near "SELEC"\n\nLINE 1: SELEC\n        ^'));
    await userEvent.click(button(element, /Rows of claims/));
    const editor = shadow(element).querySelector('ox-sql-editor');
    await waitFor(() => expect(editor?.value).toBe('SELECT "row", claim_id, claim_status, charge_amount, payment_amount\nFROM claims\nORDER BY "row"'));
  },
};

// A running statement offers Cancel, and a cancelled one says so.
export const RunningThenCancelled: StoryObj = {
  ...SHOWN,
  play: async ({ canvasElement }) => {
    const element = await rendered(canvasElement, 'oxedi-sql-view');
    await runIn(element, 'SELECT slow');
    await waitFor(() => expect(text(element, '.result')).toBe('Running the statement…'));
    await userEvent.click(button(element, /^Cancel$/));
    await waitFor(() => expect(text(element, '.result')).toBe('The statement was cancelled.'));
  },
};

// A result past the cap says it was cut, a column no cell reads says why, and Export CSV saves the rows held.
export const CutAndExported: StoryObj = {
  ...SHOWN,
  play: async ({ canvasElement }) => {
    const element = await rendered(canvasElement, 'oxedi-sql-view');
    await runIn(element, 'SELECT * FROM elements');
    await waitFor(() => expect(text(element, '.result .note')).toMatch(/^The first 10,000 rows in \d+ ms; the result has more and was cut there$/));
    await expect([...shadow(element).querySelectorAll('.result .note')].at(1)?.textContent).toMatch(/^A column is not shown: column or field "span"/);
    const saved: Blob[] = [];
    const made = spyOn(URL, 'createObjectURL').mockImplementation((blob) => (blob instanceof Blob && saved.push(blob), 'blob:result'));
    const clicked = spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => undefined);
    try {
      await userEvent.click(button(element, /Export CSV/));
      const csv = await must(saved[0], 'nothing saved').text();
      await expect([csv.split('\r\n').slice(0, 3), clicked]).toEqual([['segment,span', '0,', '1,'], expect.anything()]);
      await expect(clicked).toHaveBeenCalledTimes(1);
    } finally {
      made.mockRestore();
      clicked.mockRestore();
    }
  },
};

// A mask change rebuilds the view over a new file object: the answer goes, and the person's text comes
// back from the memory the host keeps for the file; a new memory, a new file, starts from the first example.
export const TextSurvivesAMaskChange: StoryObj = {
  render: () => html`<div class="holder"></div>`,
  play: async ({ canvasElement }) => {
    const memory = new ViewMemory();
    const mount = async (mask: MaskKind, kept: ViewMemory): Promise<OxediSqlView> => {
      const element = Object.assign(document.createElement('oxedi-sql-view'), { file: fileOf(mask), memory: kept });
      element.style.height = '30rem';
      must(canvasElement.querySelector('.holder'), 'no holder').replaceChildren(element);
      await element.updateComplete;
      return element;
    };
    const shown = await mount('shown', memory);
    await runIn(shown, 'SELECT * FROM claims');
    await waitFor(() => expect(text(shown, '.result .note')).toMatch(/^2 rows/));
    const masked = await mount('masked', memory);
    await expect([text(masked, '.result'), shadow(masked).querySelector('ox-sql-editor')?.value]).toEqual([
      'Write a statement over the tables beside it, then run it with Run or Control+Enter.',
      'SELECT * FROM claims',
    ]);
    const another = await mount('shown', new ViewMemory());
    await waitFor(() => expect(shadow(another).querySelector('ox-sql-editor')?.value).toMatch(/^SELECT claim_id, claim_status/));
  },
};
