// What the viewer reads of the loaded file's tables, as data: each query's SQL, and the decoder that
// turns its one row into a typed value or refuses its shape.
import type { Cell, Queries, Rows, SqlValue } from '../ports/queries.ts';
import { tableOf } from './tables.ts';

/** A result without the shape its query promises: the query, where, what was found and what was expected. */
export class ShapeError extends Error {
  override readonly name = 'ShapeError';

  constructor(readonly query: string, at: string, found: string, expected: string) {
    super(`${query}: ${at} is ${found}, expected ${expected} · serve the oxedi extension built for this viewer`);
  }
}

const COUNT = 'a whole number from 0 to 2^53 - 1';

const isText = (cell: Cell): cell is string => typeof cell === 'string';
const isBytes = (cell: Cell): cell is Uint8Array => cell instanceof Uint8Array;
const isCount = (cell: Cell): cell is number | bigint =>
  (typeof cell === 'number' || typeof cell === 'bigint') && cell >= 0 && Number.isSafeInteger(Number(cell));

// The kind of a cell, never its value: a result may hold patient data.
const describe = (cell: Cell): string =>
  cell === null ? 'NULL' : cell instanceof Uint8Array ? 'bytes' : Array.isArray(cell) ? 'a list' : `a ${typeof cell}`;

/** One row of a result, read by column name: a missing column or a cell of another kind is refused. */
export class RowReader {
  readonly #query: string;
  readonly #columns: readonly string[];
  readonly #cells: readonly Cell[];

  constructor(query: string, columns: readonly string[], cells: readonly Cell[]) {
    this.#query = query;
    this.#columns = columns;
    this.#cells = cells;
  }

  text(column: string): string {
    const cell = this.#cell(column, 'text');
    return isText(cell) ? cell : this.#refuse(column, cell, 'text');
  }

  /** Text, or `null` where the column's SQL NULL means the file has none. */
  textOrNull(column: string): string | null {
    const cell = this.#cell(column, 'text or NULL');
    return cell === null || isText(cell) ? cell : this.#refuse(column, cell, 'text or NULL');
  }

  bytes(column: string): Uint8Array {
    const cell = this.#cell(column, 'bytes');
    return isBytes(cell) ? cell : this.#refuse(column, cell, 'bytes');
  }

  count(column: string): number {
    const cell = this.#cell(column, COUNT);
    return isCount(cell) ? Number(cell) : this.#refuse(column, cell, COUNT);
  }

  #cell(column: string, expected: string): Cell {
    const cell = this.#cells[this.#columns.indexOf(column)];
    if (cell !== undefined) return cell;
    throw new ShapeError(this.#query, `column ${JSON.stringify(column)}`, `not among the result's columns ${this.#columns.join(', ')}`, expected);
  }

  #refuse(column: string, cell: Cell, expected: string): never {
    throw new ShapeError(this.#query, `column ${JSON.stringify(column)}`, describe(cell), expected);
  }
}

/** One thing the viewer reads of the loaded file: its name, its SQL and its decoder. */
export interface FileQuery<T> {
  readonly name: string;
  readonly sql: string;
  readonly decode: (rows: Rows) => T;
}

/** A query whose result is exactly one row, read by `decode`. */
export function oneRow<T>(name: string, sql: string, decode: (row: RowReader) => T): FileQuery<T> {
  return {
    name,
    sql,
    decode: ({ columns, rows }) => {
      const [cells, ...more] = rows;
      if (cells === undefined || more.length > 0) throw new ShapeError(name, 'the result', `${rows.length} rows`, 'exactly 1 row');
      return decode(new RowReader(name, columns, cells));
    },
  };
}

/** The `file` table's row: the spec the file was read with, its size and its delimiters. */
export interface FileSummary {
  readonly specVersion: string;
  readonly transactionSet: string;
  /** Segments that have an identifier. */
  readonly segments: number;
  readonly bytes: number;
  readonly elementDelimiter: string;
  readonly componentDelimiter: string;
  readonly segmentTerminator: string;
  /** `null` when the file has none, as a 4010 file. */
  readonly repetitionDelimiter: string | null;
}

export const FILE_SUMMARY = oneRow<FileSummary>(
  'file summary',
  `SELECT spec_version, transaction_set, segments, bytes, element, component, segment, repetition FROM ${tableOf('oxedi_file')}`,
  (row) => ({
    specVersion: row.text('spec_version'),
    transactionSet: row.text('transaction_set'),
    segments: row.count('segments'),
    bytes: row.count('bytes'),
    elementDelimiter: row.text('element'),
    componentDelimiter: row.text('component'),
    segmentTerminator: row.text('segment'),
    repetitionDelimiter: row.textOrNull('repetition'),
  }),
);

/** `query`, with `params` bound to its `?` in order. */
export async function readFile<T>(queries: Queries, query: FileQuery<T>, params: readonly SqlValue[] = []): Promise<T> {
  return query.decode(await queries.run(query.sql, params));
}

/** A fact the engine may refuse for a file it reads: read, or unavailable with the engine's reason in full. */
export type Fact<T> = { readonly kind: 'read'; readonly value: T } | { readonly kind: 'unavailable'; readonly reason: string };

/** What the viewer shows of a loaded file: the summary every file has, and the counts the engine may refuse. */
export interface FileFacts {
  readonly summary: FileSummary;
  readonly segments: Fact<number>;
  readonly diagnostics: Fact<number>;
}
