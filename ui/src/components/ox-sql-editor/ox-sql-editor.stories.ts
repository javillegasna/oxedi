import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent } from 'storybook/test';
import './ox-sql-editor.ts';
import type { OxSqlEditor } from './ox-sql-editor.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { part, rendered, withErrors } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-sql-editor', component: 'ox-sql-editor' };

export default meta;

const editor = (value: string) => html`<ox-sql-editor label="SQL statement" placeholder="SELECT * FROM claims" .value=${value}></ox-sql-editor>`;

// Every edit and every run request, as the texts their events carried.
function heard(host: OxSqlEditor): { readonly changes: string[]; readonly runs: string[] } {
  const [changes, runs]: [string[], string[]] = [[], []];
  host.addEventListener('oxedi-statement-change', (event) => changes.push(event.detail.statement));
  host.addEventListener('oxedi-run', (event) => runs.push(event.detail.statement));
  return { changes, runs };
}

// The text area keeps the code font and its name, in both themes.
export const Filled: StoryObj = {
  parameters: { themes: 'both' },
  render: () => editor('SELECT claim_id, charge\nFROM claims\nLIMIT 8'),
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const input = part(await rendered(canvasElement, 'ox-sql-editor'), 'input', HTMLTextAreaElement);
    await expect([input.value, input.getAttribute('aria-label'), input.spellcheck]).toEqual(['SELECT claim_id, charge\nFROM claims\nLIMIT 8', 'SQL statement', false]);
  },
};

// Typing announces the whole text; Control+Enter and Command+Enter ask to run it, and Enter alone writes a line.
export const TypeAndRun: StoryObj = {
  render: () => editor(''),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-sql-editor');
    const { changes, runs } = heard(host);
    host.focus();
    await userEvent.keyboard('SELECT 1{Enter}');
    await userEvent.keyboard('{Control>}{Enter}{/Control}');
    await userEvent.keyboard('{Meta>}{Enter}{/Meta}');
    await expect([changes.at(-1), runs]).toEqual(['SELECT 1\n', ['SELECT 1\n', 'SELECT 1\n']]);
  },
};

// No key typed in the editor reaches the page, whose shortcuts would take it.
export const KeysStayInside: StoryObj = {
  render: () => editor(''),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-sql-editor');
    const seen: string[] = [];
    const listen = (event: KeyboardEvent): number => seen.push(event.key);
    window.addEventListener('keydown', listen);
    host.focus();
    await userEvent.keyboard('s/{Control>}{Enter}{/Control}');
    window.removeEventListener('keydown', listen);
    await expect([seen, part(host, 'input', HTMLTextAreaElement).value]).toEqual([[], 's/']);
  },
};

// An editor without a name says so once on the console, until it is given one.
export const Unnamed: StoryObj = {
  render: () => html``,
  play: async ({ canvasElement }) =>
    withErrors(async (errors) => {
      const host = document.createElement('ox-sql-editor');
      canvasElement.append(host);
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledWith('<ox-sql-editor> has no label: name the editor, as label="SQL statement"');
      host.label = 'SQL statement';
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledTimes(1);
    }),
};
