// What the SQL view shows of an answer, as data: each cell's text, the grid's columns, the line that
// says what came back, and the CSV of the rows held.
import type { GridColumn } from '../../../components/ox-data-grid/ox-data-grid.ts';
import type { Cell, QueryAnswer, ResultColumn } from '../../../engine/index.ts';
import { shortType } from './schema-list.ts';

export type Rows = Extract<QueryAnswer, { readonly kind: 'rows' }>;

// A list or a struct holds several values in one cell.
const fitOf = (type: string): GridColumn['fit'] => (type.endsWith('[]') || type.startsWith('STRUCT') ? 'wide' : 'text');

const NUMERIC = /^(TINYINT|SMALLINT|INTEGER|BIGINT|HUGEINT|UTINYINT|USMALLINT|UINTEGER|UBIGINT|FLOAT|DOUBLE|DECIMAL)/;
const hex = (byte: number): string => `\\x${byte.toString(16).padStart(2, '0').toUpperCase()}`;
const byteText = (byte: number): string => (byte >= 0x20 && byte < 0x7f ? String.fromCharCode(byte) : hex(byte));
const fieldText = ([field, value]: [string, Cell]): string => `'${field}': ${cellText(value)}`;

/** A cell as text, as DuckDB's shell writes it: NULL, numbers and text as they are, bytes with `\xNN` outside printable ASCII, lists and structs in brackets. */
export function cellText(cell: Cell): string {
  if (cell === null) return 'NULL';
  if (typeof cell !== 'object') return String(cell);
  if (cell instanceof Uint8Array) return Array.from(cell, byteText).join('');
  if (Array.isArray(cell)) return `[${cell.map(cellText).join(', ')}]`;
  return `{${Object.entries(cell).map(fieldText).join(', ')}}`;
}

/** A column as the grid heads it: its name, its type in short, "not shown" when its cells could not be read, and room for a list or struct. */
export const gridColumnOf = ({ name, type, cells }: ResultColumn): GridColumn => ({
  name,
  detail: cells.kind === 'read' ? shortType(type) : `${shortType(type)} · not shown`,
  align: NUMERIC.test(type) ? 'end' : 'start',
  fit: fitOf(type),
});

/** The text of the cell at `row` and `column`; a column that could not be read shows nothing. */
export function textAt({ columns }: Rows, row: number, column: number): string {
  const cells = columns[column]?.cells;
  const cell = cells?.kind === 'read' ? cells.value[row] : undefined;
  return cell === undefined ? '' : cellText(cell);
}

/** The line under the editor: how many rows came back, whether the result was cut, and in how long. */
export function rowsLine({ rowCount, extent }: Rows, milliseconds: number): string {
  const rows = `${rowCount.toLocaleString('en-US')} ${rowCount === 1 ? 'row' : 'rows'}`;
  const took = `in ${Math.round(milliseconds).toLocaleString('en-US')} ms`;
  return extent.kind === 'cut' ? `The first ${rows} ${took}; the result has more and was cut there` : `${rows} ${took}`;
}

/** Why each column that is not shown is not, one line each. */
export const refusalsOf = ({ columns }: Rows): readonly string[] =>
  columns.flatMap(({ cells }) => (cells.kind === 'unavailable' ? [cells.reason] : []));

// RFC 4180: a field holding a comma, a quote or a line break is quoted, its quotes doubled.
const field = (text: string): string => (/[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text);

// In CSV a NULL, like a column not shown, is an empty field.
function csvText({ columns }: Rows, row: number, column: number): string {
  const cells = columns[column]?.cells;
  const cell = cells?.kind === 'read' ? cells.value[row] : undefined;
  return cell === undefined || cell === null ? '' : field(cellText(cell));
}

/** The rows held as CSV, a header line of the column names first and CRLF between lines; a NULL and a column not shown are empty. */
export function csvOf(rows: Rows): string {
  const lines = [rows.columns.map(({ name }) => field(name)).join(',')];
  for (let row = 0; row < rows.rowCount; row += 1) lines.push(rows.columns.map((_, column) => csvText(rows, row, column)).join(','));
  return `${lines.join('\r\n')}\r\n`;
}
