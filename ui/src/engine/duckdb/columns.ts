// A person's result read by column, a batch at a time up to the row cap: a column whose cells the
// reading cannot give is refused on its own, with the reason, and the other columns are still read.
import { Type } from 'apache-arrow';
import { CellError, cellOf } from './cells.ts';
import type { ArrowField, ArrowTable, ArrowType } from './cells.ts';
import type { Cell } from '../ports/queries.ts';
import type { Extent, QueryAnswer, ResultColumn } from '../ports/free-queries.ts';

const INTEGERS: Readonly<Record<number, string>> = { 8: 'TINYINT', 16: 'SMALLINT', 32: 'INTEGER', 64: 'BIGINT' };

// The type as DuckDB writes it, from the Arrow type it travels as; a type with no DuckDB name keeps Arrow's.
const NAMES = new Map<number, (type: ArrowType) => string>([
  [Type.Null, () => 'NULL'],
  [Type.Bool, () => 'BOOLEAN'],
  [Type.Int, ({ bitWidth = 64, isSigned = true }) => `${isSigned ? '' : 'U'}${INTEGERS[bitWidth] ?? `INT${bitWidth}`}`],
  [Type.Float, ({ precision }) => (precision === 2 ? 'DOUBLE' : 'FLOAT')],
  [Type.Utf8, () => 'VARCHAR'],
  [Type.LargeUtf8, () => 'VARCHAR'],
  [Type.Binary, () => 'BLOB'],
  [Type.Decimal, ({ precision = 0, scale = 0 }) => `DECIMAL(${precision},${scale})`],
  [Type.Date, () => 'DATE'],
  [Type.Timestamp, () => 'TIMESTAMP'],
  [Type.Time, () => 'TIME'],
  [Type.List, ({ children }) => `${typeText(children?.[0]?.type)}[]`],
  [Type.Struct, ({ children }) => `STRUCT(${(children ?? []).map((child) => `${child.name} ${typeText(child.type)}`).join(', ')})`],
  [Type.Dictionary, ({ dictionary }) => typeText(dictionary)],
]);

/** `type`'s name as DuckDB writes it, or Arrow's name for a type DuckDB has no name for here. */
export function typeText(type: ArrowType | undefined): string {
  if (type === undefined) return 'UNKNOWN';
  return NAMES.get(type.typeId)?.(type) ?? Type[type.typeId] ?? `type id ${type.typeId}`;
}

type Column = { readonly field: ArrowField; readonly cells: Cell[]; refusal: { readonly kind: 'none' } | { readonly kind: 'refused'; readonly reason: string } };

/** Gathers a result's batches, column by column, until `cap` rows are held. */
export class ResultReader {
  readonly #cap: number;
  readonly #columns: Column[];
  #rows = 0;

  constructor(fields: readonly ArrowField[], cap: number) {
    this.#cap = cap;
    this.#columns = fields.map((field) => ({ field, cells: [], refusal: { kind: 'none' } }));
  }

  /** Whether the cap is reached. */
  get full(): boolean {
    return this.#rows >= this.#cap;
  }

  /** Reads `batch`'s rows, up to the room left under the cap; false when rows were left out. */
  add(batch: ArrowTable): boolean {
    const taken = Math.min(batch.numRows, this.#cap - this.#rows);
    this.#columns.forEach((column, index) => readInto(column, batch, index, taken));
    this.#rows += taken;
    return taken === batch.numRows;
  }

  answer(extent: Extent): QueryAnswer {
    const columns = this.#columns.map(({ field, cells, refusal }): ResultColumn => ({
      name: field.name,
      type: typeText(field.type),
      cells: refusal.kind === 'none' ? { kind: 'read', value: cells } : { kind: 'unavailable', reason: refusal.reason },
    }));
    return { kind: 'rows', rowCount: this.#rows, columns, extent };
  }
}

function readInto(column: Column, batch: ArrowTable, index: number, taken: number): void {
  if (column.refusal.kind === 'refused') return;
  const vector = batch.getChildAt(index);
  try {
    if (vector === null) throw new CellError(column.field.name, column.field.type, 'has no values in the result');
    for (let row = 0; row < taken; row += 1) column.cells.push(cellOf(vector.get(row), column.field));
  } catch (error) {
    if (!(error instanceof CellError)) throw error;
    column.refusal = { kind: 'refused', reason: error.message };
    column.cells.length = 0;
  }
}
