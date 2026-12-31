// The names beside the editor: each table or view a statement can read, its row count where it has one
// and its columns' types, and the file's tables the engine refuses, with the reason.
import { html } from 'lit';
import type { TemplateResult } from 'lit';
import type { RowCount, Schema, SchemaTable } from '../../../engine/index.ts';
import { readFailed } from '../../frame-data.ts';

/** The names as the view holds them: being listed, read, or failed with the reason. */
export type Tables = { readonly kind: 'loading' } | { readonly kind: 'read'; readonly schema: Schema } | { readonly kind: 'failed'; readonly reason: string };

// A name of letters, digits and underscores needs no quotes in SQL when it starts with no digit;
// `group` and `end`, which read_x12 gives as names, are reserved words.
const UNQUOTED = /^(?!(?:group|end)$)[a-z_][a-z0-9_]*$/i;

/** A table's or column's name as a statement writes it, in double quotes where SQL needs them. */
export const sqlName = (name: string): string => (UNQUOTED.test(name) ? name : `"${name.replaceAll('"', '""')}"`);

/** A type as a narrow place shows it: a struct without its fields, which the whole text keeps. */
export const shortType = (type: string): string => type.replace(/^STRUCT\(.*\)/, 'STRUCT');

// A name the engine counts no rows of shows no count.
const count = (rows: RowCount) => (rows.kind === 'count' ? html` <span class="rows">${rows.rows.toLocaleString('en-US')}</span>` : '');

const column = ({ name, type }: SchemaTable['columns'][number]) => html`<li><span>${sqlName(name)}</span> <span class="type" title=${type}>${shortType(type)}</span></li>`;

const tableList = (tables: readonly SchemaTable[]) => html`<ul class="tables">
  ${tables.map(
    ({ name, rows, columns }) => html`<li>
      <details>
        <summary><span class="table">${sqlName(name)}</span>${count(rows)}</summary>
        <ul class="columns">${columns.map(column)}</ul>
      </details>
    </li>`,
  )}
</ul>`;

const isEmpty = ({ rows }: SchemaTable): boolean => rows.kind === 'count' && rows.rows === 0;

// The tables with no row in this file go under one line, closed, so those with rows are not lost among them.
function emptyTables(tables: readonly SchemaTable[]) {
  if (tables.length === 0) return '';
  return html`<details class="empty">
    <summary>${tables.length} ${tables.length === 1 ? 'table' : 'tables'} with no rows in this file</summary>
    ${tableList(tables)}
  </details>`;
}

/** The list of tables, or the note that says why there is none yet. */
export function schemaList(tables: Tables): TemplateResult {
  switch (tables.kind) {
    case 'loading':
      return html`<p class="note" role="status">Reading which tables the file has…</p>`;
    case 'failed':
      return readFailed(`The tables of the file were not listed: ${tables.reason}`);
    case 'read':
      return html`${tableList(tables.schema.tables.filter((table) => !isEmpty(table)))} ${emptyTables(tables.schema.tables.filter(isEmpty))}
        ${tables.schema.unavailable.map(({ name, reason }) => html`<p class="note">${name} cannot be read for this file: ${reason}</p>`)}`;
  }
}
