// The DuckDB adapter's reading of Arrow results into the port's cells, one cell at a time.
import { Type } from 'apache-arrow';
import type { Cell, Rows } from '../ports/queries.ts';

// The part of an Arrow table the reading uses; Arrow's builders run `new Function`, so the cells are
// read one by one through `get`.
export interface ArrowType {
  readonly typeId: number;
  readonly children: readonly ArrowField[] | null;
  readonly scale?: number;
  readonly precision?: number;
  readonly bitWidth?: number;
  readonly isSigned?: boolean;
  /** Arrow's TimeUnit of a time: 0 seconds, 1 milliseconds, 2 microseconds, 3 nanoseconds. */
  readonly unit?: number;
  readonly dictionary?: ArrowType;
}
export interface ArrowField {
  readonly name: string;
  readonly type: ArrowType;
}
export interface ArrowTable {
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

const checked =
  <T>(guard: (value: unknown) => value is T, expected: string) =>
  (value: unknown, field: ArrowField): T => {
    if (guard(value)) return value;
    throw new CellError(field.name, field.type, `holds a ${typeof value} where ${expected} was expected`);
  };

const isNumber = (value: unknown): value is number => typeof value === 'number';
const isInteger = (value: unknown): value is number | bigint => isNumber(value) || typeof value === 'bigint';
const isText = (value: unknown): value is string => typeof value === 'string';
const isBoolean = (value: unknown): value is boolean => typeof value === 'boolean';
const isBytes = (value: unknown): value is Uint8Array => value instanceof Uint8Array;
const isObject = (value: unknown): value is { readonly [key: string]: unknown } => typeof value === 'object' && value !== null;
const isIterable = (value: unknown): value is Iterable<unknown> => isObject(value) && Symbol.iterator in value;

// Arrow reads a decimal as its BigNum, marked with this symbol, whose text is the unscaled integer.
const ARROW_BIG_NUM = Symbol.for('isArrowBigNum');
const isBigNum = (value: unknown): value is object => isObject(value) && ARROW_BIG_NUM in value;

const asNumber = checked(isNumber, 'a number');
const asInteger = checked(isInteger, 'a number or a bigint');
const asBigNum = checked(isBigNum, "Arrow's decimal");
const asList = checked(isIterable, 'an iterable list');
const asStruct = checked(isObject, 'an object of fields');

// Arrow's decimal is its unscaled integer; the point goes `scale` digits from the right.
function decimalText(value: unknown, field: ArrowField): string {
  const scale = field.type.scale ?? 0;
  const digits = String(asBigNum(value, field));
  if (!/^-?\d+$/.test(digits)) throw new CellError(field.name, field.type, "holds a decimal whose text is not Arrow's unscaled integer");
  const sign = digits.startsWith('-') ? '-' : '';
  const whole = digits.slice(sign.length).padStart(scale + 1, '0');
  return scale === 0 ? `${sign}${whole}` : `${sign}${whole.slice(0, -scale)}.${whole.slice(-scale)}`;
}

const dateText = (value: unknown, field: ArrowField): string =>
  new Date(asNumber(value, field)).toISOString().slice(0, 10);

// How many of a time's unit one second holds, by Arrow's TimeUnit.
const PER_SECOND = [1n, 1_000n, 1_000_000n, 1_000_000_000n];
const two = (part: bigint): string => String(part).padStart(2, '0');

// A time's count of its unit since midnight, within one day.
function sinceMidnight(value: unknown, field: ArrowField, perSecond: bigint): bigint {
  const count = asInteger(value, field);
  if (typeof count === 'number' && !Number.isInteger(count)) throw new CellError(field.name, field.type, 'holds a time that is not a whole count of its unit');
  const since = BigInt(count);
  if (since < 0n || since >= 86_400n * perSecond) throw new CellError(field.name, field.type, 'holds a time outside one day');
  return since;
}

// A time of day as DuckDB writes it: HH:MM:SS, with the fraction of a second when it has one.
function timeText(value: unknown, field: ArrowField): string {
  const perSecond = PER_SECOND[field.type.unit ?? -1];
  if (perSecond === undefined) throw new CellError(field.name, field.type, 'holds a time in a unit the engine does not read');
  const since = sinceMidnight(value, field, perSecond);
  const seconds = since / perSecond;
  const clock = [seconds / 3600n, (seconds / 60n) % 60n, seconds % 60n].map(two).join(':');
  const fraction = String(since % perSecond).padStart(String(perSecond).length - 1, '0').replace(/0+$/, '');
  return fraction === '' ? clock : [clock, fraction].join('.');
}

function listCells(value: unknown, field: ArrowField): readonly Cell[] {
  const [item] = field.type.children ?? [];
  if (item === undefined) throw new CellError(field.name, field.type, 'is not a list of one item type');
  return Array.from(asList(value, field), (entry) => cellOf(entry, item));
}

function structCells(value: unknown, field: ArrowField): { readonly [field: string]: Cell } {
  const row = asStruct(value, field);
  return Object.fromEntries((field.type.children ?? []).map((child) => [child.name, cellOf(row[child.name], child)]));
}

function dictionaryCell(value: unknown, field: ArrowField): Cell {
  const { dictionary } = field.type;
  if (dictionary === undefined) throw new CellError(field.name, field.type, 'has no value type');
  return cellOf(value, { name: field.name, type: dictionary });
}

const READERS = new Map<number, (value: unknown, field: ArrowField) => Cell>([
  [Type.Null, () => null],
  [Type.Bool, checked(isBoolean, 'a boolean')],
  [Type.Int, asInteger],
  [Type.Float, asNumber],
  [Type.Utf8, checked(isText, 'a string')],
  [Type.Binary, checked(isBytes, 'a Uint8Array')],
  [Type.Decimal, decimalText],
  [Type.Date, dateText],
  [Type.Time, timeText],
  [Type.List, listCells],
  [Type.FixedSizeList, listCells],
  [Type.Struct, structCells],
  [Type.Dictionary, dictionaryCell],
]);

export function cellOf(value: unknown, field: ArrowField): Cell {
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
