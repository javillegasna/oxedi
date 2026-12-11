// The DuckDB adapter's reading of Arrow results into the port's cells, one cell at a time.
import { Type } from 'apache-arrow';
import type { Cell, Rows } from './port.ts';

// The part of an Arrow table the reading uses; Arrow's builders run `new Function`, so the cells are
// read one by one through `get`.
interface ArrowType {
  readonly typeId: number;
  readonly children: readonly ArrowField[] | null;
  readonly scale?: number;
  readonly dictionary?: ArrowType;
}
interface ArrowField {
  readonly name: string;
  readonly type: ArrowType;
}
interface ArrowTable {
  readonly numRows: number;
  readonly schema: { readonly fields: readonly ArrowField[] };
  getChildAt(index: number): { get(index: number): unknown } | null;
}

/** A value the reading has no exact cell for: the column or field, its Arrow type, what to do. */
export class CellError extends Error {
  override readonly name = 'CellError';

  constructor(field: string, type: ArrowType, what: string) {
    const kind = Type[type.typeId] ?? `type id ${type.typeId}`;
    super(`column or field ${JSON.stringify(field)} of Arrow type ${kind} ${what} · CAST it in the query to VARCHAR, BIGINT, DOUBLE or BLOB`);
  }
}

const typed =
  <T extends Cell>(guard: (value: unknown) => value is T) =>
  (value: unknown, field: ArrowField): T => {
    if (guard(value)) return value;
    throw new CellError(field.name, field.type, `holds a ${typeof value} the engine did not expect`);
  };

const isNumber = (value: unknown): value is number => typeof value === 'number';
const isInteger = (value: unknown): value is number | bigint => isNumber(value) || typeof value === 'bigint';
const isText = (value: unknown): value is string => typeof value === 'string';
const isBoolean = (value: unknown): value is boolean => typeof value === 'boolean';
const isBytes = (value: unknown): value is Uint8Array => value instanceof Uint8Array;

// Arrow's decimal is its unscaled integer; the point goes `scale` digits from the right.
function decimalText(value: unknown, field: ArrowField): string {
  const scale = field.type.scale ?? 0;
  const digits = String(value);
  const sign = digits.startsWith('-') ? '-' : '';
  const whole = digits.slice(sign.length).padStart(scale + 1, '0');
  return scale === 0 ? `${sign}${whole}` : `${sign}${whole.slice(0, -scale)}.${whole.slice(-scale)}`;
}

const dateText = (value: unknown, field: ArrowField): string =>
  new Date(typed(isNumber)(value, field)).toISOString().slice(0, 10);

function listCells(value: unknown, field: ArrowField): readonly Cell[] {
  const [item] = field.type.children ?? [];
  if (item === undefined || typeof value !== 'object' || value === null || !(Symbol.iterator in value)) {
    throw new CellError(field.name, field.type, 'is not a list of one item type');
  }
  return Array.from(value as Iterable<unknown>, (entry) => cellOf(entry, item));
}

function structCells(value: unknown, field: ArrowField): { readonly [field: string]: Cell } {
  const row = Object(value) as Record<string, unknown>;
  return Object.fromEntries((field.type.children ?? []).map((child) => [child.name, cellOf(row[child.name], child)]));
}

function dictionaryCell(value: unknown, field: ArrowField): Cell {
  const { dictionary } = field.type;
  if (dictionary === undefined) throw new CellError(field.name, field.type, 'has no value type');
  return cellOf(value, { name: field.name, type: dictionary });
}

const READERS = new Map<number, (value: unknown, field: ArrowField) => Cell>([
  [Type.Null, () => null],
  [Type.Bool, typed(isBoolean)],
  [Type.Int, typed(isInteger)],
  [Type.Float, typed(isNumber)],
  [Type.Utf8, typed(isText)],
  [Type.Binary, typed(isBytes)],
  [Type.Decimal, decimalText],
  [Type.Date, dateText],
  [Type.List, listCells],
  [Type.FixedSizeList, listCells],
  [Type.Struct, structCells],
  [Type.Dictionary, dictionaryCell],
]);

function cellOf(value: unknown, field: ArrowField): Cell {
  if (value === null || value === undefined) return null;
  const read = READERS.get(field.type.typeId);
  if (read === undefined) throw new CellError(field.name, field.type, 'has no cell type in the engine');
  return read(value, field);
}

/** Every row of `table`, read cell by cell. */
export function readRows(table: ArrowTable): Rows {
  const columns = table.schema.fields.map((field, index) => {
    const vector = table.getChildAt(index);
    if (vector === null) throw new CellError(field.name, field.type, 'has no values in the result');
    return { field, vector };
  });
  const rows = Array.from({ length: table.numRows }, (_, row) =>
    columns.map(({ field, vector }) => cellOf(vector.get(row), field)),
  );
  return { columns: columns.map(({ field }) => field.name), rows };
}
