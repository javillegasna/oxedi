// What the viewer reads of a registered file, as data: each query's SQL for either mask, and the
// decoder that turns its one row into a typed value or refuses its shape.
import type { FileHandle } from '../ports/files.ts';
import type { Mask, MaskKind } from './mask.ts';
import { QueryError } from '../ports/queries.ts';
import type { Cell, Queries, Rows, SqlValue } from '../ports/queries.ts';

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

/** One thing the viewer reads of a registered file: its name, its SQL for either mask, and its decoder. */
export interface FileQuery<T> {
  readonly name: string;
  readonly sql: Readonly<Record<MaskKind, string>>;
  readonly decode: (rows: Rows) => T;
}

type Table = 'file' | 'segments' | 'diagnostics';

// The handle binds the first `?` and a mask's key the second; neither is ever written into the text.
function fileQuery<T>(name: string, select: string, table: Table, decode: (row: RowReader) => T): FileQuery<T> {
  const from = `FROM read_835(?, table_name := '${table}'`;
  return {
    name,
    sql: { shown: `${select} ${from})`, masked: `${select} ${from}, mask_key := ?)` },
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

export const FILE_SUMMARY = fileQuery<FileSummary>(
  'file summary',
  'SELECT spec_version, transaction_set, segments, bytes, element, component, segment, repetition',
  'file',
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

const counted = (name: string, table: Table): FileQuery<number> =>
  fileQuery(name, 'SELECT count(*) AS count', table, (row) => row.count('count'));

/** Rows of the `segments` table: every piece of the file, those without an identifier too. */
export const SEGMENT_COUNT = counted('segment count', 'segments');
export const DIAGNOSTIC_COUNT = counted('diagnostic count', 'diagnostics');

export const paramsOf = (handle: FileHandle, mask: Mask): readonly SqlValue[] =>
  mask.kind === 'masked' ? [handle, mask.key.sqlValue()] : [handle];

/** `query` of the file registered as `handle`, read with `mask`. */
export async function readFile<T>(queries: Queries, query: FileQuery<T>, handle: FileHandle, mask: Mask): Promise<T> {
  return query.decode(await queries.run(query.sql[mask.kind], paramsOf(handle, mask)));
}

/** A fact the engine may refuse for a file it reads: read, or unavailable with the engine's reason in full. */
export type Fact<T> = { readonly kind: 'read'; readonly value: T } | { readonly kind: 'unavailable'; readonly reason: string };

// Only the engine refusing the file's data makes a fact unavailable; any other failure fails the read.
async function factOf<T>(read: Promise<T>): Promise<Fact<T>> {
  try {
    return { kind: 'read', value: await read };
  } catch (error) {
    if (error instanceof QueryError && error.failure === 'data-refused') return { kind: 'unavailable', reason: error.reason };
    throw error;
  }
}

/** What the viewer shows of a loaded file: the summary every file has, and the counts the engine may refuse. */
export interface FileFacts {
  readonly summary: FileSummary;
  readonly segments: Fact<number>;
  readonly diagnostics: Fact<number>;
}

export async function readFacts(queries: Queries, handle: FileHandle, mask: Mask): Promise<FileFacts> {
  const read = <T>(query: FileQuery<T>): Promise<T> => readFile(queries, query, handle, mask);
  const [summary, segments, diagnostics] = await Promise.all([read(FILE_SUMMARY), factOf(read(SEGMENT_COUNT)), factOf(read(DIAGNOSTIC_COUNT))]);
  return { summary, segments, diagnostics };
}
