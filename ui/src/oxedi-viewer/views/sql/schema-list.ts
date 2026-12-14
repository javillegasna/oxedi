// The tables beside the editor: each one a statement can read, with its rows and its columns' types,
// and the file's tables the engine would not build, with the reason.
import { html } from 'lit';
import type { TemplateResult } from 'lit';
import type { Schema } from '../../../engine/index.ts';
import { readFailed } from '../../frame-data.ts';

/** The tables as the view holds them: being built, read, or failed with the reason. */
export type Tables = { readonly kind: 'loading' } | { readonly kind: 'read'; readonly schema: Schema } | { readonly kind: 'failed'; readonly reason: string };

const count = (rows: number): string => rows.toLocaleString('en-US');

/** The list of tables, or the note that says why there is none yet. */
export function schemaList(tables: Tables): TemplateResult {
  switch (tables.kind) {
    case 'loading':
      return html`<p class="note" role="status">Building the file's tables…</p>`;
    case 'failed':
      return readFailed(`The tables were not built: ${tables.reason}`);
    case 'read':
      return html`<ul class="tables">
          ${tables.schema.tables.map(
            ({ name, rows, columns }) => html`<li>
              <details>
                <summary><span class="table">${name}</span> <span class="rows">${count(rows)}</span></summary>
                <ul class="columns">${columns.map((column) => html`<li><span>${column.name}</span> <span class="type">${column.type}</span></li>`)}</ul>
              </details>
            </li>`,
          )}
        </ul>
        ${tables.schema.unavailable.map(({ name, reason }) => html`<p class="note">${name} is not built for this file: ${reason}</p>`)}`;
  }
}
