// The `elements` read table: one segment's parts as the engine splits it, asked of read_x12 for that
// segment alone at each detail and never built into memory; the line is the segment's bytes cut at the engine's offsets.
import { QueryError } from '../../ports/queries.ts';
import type { Cell, Rows, SqlValue } from '../../ports/queries.ts';
import type { FileHandle } from '../../ports/files.ts';
import type { ComponentDetail, ElementDetail, ElementName, HiddenElement, LineDelimiters, SegmentDetail } from '../../ports/repository.ts';
import type { Mask } from '../../ports/tables.ts';
import { RowReader, ShapeError } from '../reads.ts';
import { SEGMENTS, bytesText } from './segments.ts';
import { tableOf } from './table.ts';
import type { ReadTable } from './table.ts';

const NAME = 'segment detail';
const KINDS = ['id', 'simple', 'composite', 'component'] as const;
type PartKind = (typeof KINDS)[number];

// The one statement details read, with its bound values: read_x12 builds the rows of the window from
// the first segment asked to the last alone, and the list keeps the segments asked. A JavaScript
// number binds as a DOUBLE, which the range refuses, so each is cast.
const FROM = (masking: string) => `FROM read_x12(?, table_name := 'elements'${masking}, segment_range := {'first': ?::BIGINT, 'count': ?::BIGINT}) e
JOIN ${tableOf(SEGMENTS.name)} s USING (segment) WHERE list_contains(CAST(string_split(?, ',') AS BIGINT[]), e.segment)
ORDER BY e.segment, e.element NULLS FIRST, e.repetition NULLS FIRST, e.component NULLS FIRST`;
export const SHOWN_DETAIL_SQL = `SELECT e.segment, e.kind, e.element, e.component, e.start, e."end", e.name, s.start AS segment_start, s.raw ${FROM('')}`;
export const MASKED_DETAIL_SQL = `SELECT e.segment, e.kind, e.element, e.component, e.name, s.id ${FROM(', mask_key := ?')}`;

/** The statement for `segments` (0-based, at least one): the window they span, and the list of them. */
export function detailStatement(handle: FileHandle, mask: Mask, segments: readonly number[]): { readonly sql: string; readonly params: readonly SqlValue[] } {
  const [first, last] = [Math.min(...segments), Math.max(...segments)];
  const window = [first, last - first + 1, segments.join(',')];
  return mask.kind === 'masked'
    ? { sql: MASKED_DETAIL_SQL, params: [handle, mask.key.sqlValue(), ...window] }
    : { sql: SHOWN_DETAIL_SQL, params: [handle, ...window] };
}

/** One row of the statement, its kind checked and its positions read. */
interface Part {
  readonly kind: PartKind;
  readonly element: number | null;
  readonly component: number | null;
  readonly name: ElementName;
  readonly row: RowReader;
}

function partOf(row: RowReader): Part {
  const word = row.text('kind');
  const kind = KINDS.find((each) => each === word);
  if (kind === undefined) throw new ShapeError(NAME, 'column "kind"', JSON.stringify(word), 'id, simple, composite or component');
  const name = row.textOrNull('name');
  return { kind, element: row.countOrNull('element'), component: row.countOrNull('component'), name: name === null ? { kind: 'not-given' } : { kind: 'named', name }, row };
}

/** The parts grouped: the id row, then each element with the component rows of a composite. */
interface Shape {
  readonly id: Part;
  readonly elements: readonly { readonly part: Part; readonly position: number; readonly components: readonly Part[] }[];
}

function shapeOf(parts: readonly Part[]): Shape {
  const [id, ...rest] = parts;
  if (id?.kind !== 'id') throw new ShapeError(NAME, 'the first row', id === undefined ? 'missing' : id.kind, 'the id row');
  const elements: { part: Part; position: number; components: Part[] }[] = [];
  for (const part of rest) {
    const last = elements.at(-1);
    if (part.kind === 'component' && last?.part.kind === 'composite' && part.element === last.position) last.components.push(part);
    else if ((part.kind === 'simple' || part.kind === 'composite') && part.element !== null) elements.push({ part, position: part.element, components: [] });
    else throw new ShapeError(NAME, `a ${part.kind} row at element ${String(part.element)}`, 'out of place', 'an element, or a component after its composite');
  }
  return { id, elements };
}

// Each piece of the line is the file's bytes from the engine's offsets, shown as text; a delimiter
// is the bytes between two pieces, so the line is the segment's text as written.
class Line {
  text = '';
  readonly #bytes: Uint8Array;
  readonly #base: number;

  constructor(bytes: Uint8Array, base: number) {
    this.#bytes = bytes;
    this.#base = base;
  }

  take(from: number, to: number): { readonly start: number; readonly end: number } {
    if (from < this.#base || to < from || to - this.#base > this.#bytes.length) throw new ShapeError(NAME, `bytes ${from} to ${to}`, 'outside the segment', 'offsets inside its raw bytes');
    const start = this.text.length;
    this.text += bytesText(this.#bytes.subarray(from - this.#base, to - this.#base));
    return { start, end: this.text.length };
  }
}

function shown(segment: number, parts: readonly Part[], delimiters: LineDelimiters): SegmentDetail {
  const { id, elements } = shapeOf(parts);
  const line = new Line(id.row.bytes('raw'), id.row.count('segment_start'));
  const idSpan = line.take(id.row.count('start'), id.row.count('end'));
  let cursor = id.row.count('end');
  const decoded = elements.map(({ part, position, components }): ElementDetail => {
    line.take(cursor, part.row.count('start'));
    const start = line.text.length;
    const pieces = part.kind === 'simple' ? [part] : components;
    let inner = part.row.count('start');
    const values = pieces.map((piece, at): ComponentDetail => {
      line.take(inner, piece.row.count('start'));
      const span = line.take(piece.row.count('start'), piece.row.count('end'));
      inner = piece.row.count('end');
      return { position: at + 1, name: piece.name, value: line.text.slice(span.start, span.end), ...span };
    });
    cursor = part.row.count('end');
    line.take(inner, cursor);
    return { position, name: part.name, components: values, start, end: line.text.length };
  });
  const text = line.text.slice(idSpan.start, idSpan.end);
  return { kind: 'shown', segment, id: text === '' ? { kind: 'unnamed' } : { kind: 'named', id: text }, line: line.text, delimiters, elements: decoded };
}

function hidden(segment: number, parts: readonly Part[]): SegmentDetail {
  const { id, elements } = shapeOf(parts);
  const text = id.row.textOrNull('id');
  const structure = elements.map(({ part, position, components }): HiddenElement => ({
    position,
    name: part.name,
    components: (part.kind === 'simple' ? [part] : components).map((piece, at) => ({ position: at + 1, name: piece.name })),
  }));
  return { kind: 'hidden', segment, id: text === null ? { kind: 'unnamed' } : { kind: 'named', id: text }, elements: structure };
}

/** The detail of `segment` from the statement's rows, under the mask it was read with. */
export function decodeDetail(segment: number, { columns, rows }: Rows, mask: Mask['kind'], delimiters: LineDelimiters): SegmentDetail {
  if (rows.length === 0) return { kind: 'unavailable', segment, reason: `segment ${segment} has no text, so the engine gives it no element` };
  const parts = rows.map((cells) => partOf(new RowReader(NAME, columns, cells)));
  return mask === 'masked' ? hidden(segment, parts) : shown(segment, parts, delimiters);
}

// The rows of each segment, in the statement's order: by segment, then by element, repetition and component.
function bySegment({ columns, rows }: Rows): ReadonlyMap<number, Rows> {
  const groups = new Map<number, (readonly Cell[])[]>();
  for (const cells of rows) {
    const segment = new RowReader(NAME, columns, cells).count('segment');
    const group = groups.get(segment);
    if (group === undefined) groups.set(segment, [cells]);
    else group.push(cells);
  }
  return new Map([...groups].map(([segment, cells]) => [segment, { columns, rows: cells }]));
}

/** What the elements read table gives the repository: the details of several segments, read by one statement, or of one. */
export interface ElementsTable {
  readonly details: (segments: readonly number[]) => Promise<readonly SegmentDetail[]>;
  readonly detail: (segment: number) => Promise<SegmentDetail>;
}

export const ELEMENTS: ReadTable<ElementsTable> = {
  from: 'elements',
  open: ({ handle, mask, queries, guard, delimiters }) => {
    const details = async (segments: readonly number[]): Promise<readonly SegmentDetail[]> => {
      if (segments.length === 0) return [];
      guard('the segments were not read');
      const { sql, params } = detailStatement(handle, mask, segments);
      try {
        const groups = bySegment(await queries.run(sql, params));
        guard('the segments were not read');
        return segments.map((segment) => decodeDetail(segment, groups.get(segment) ?? { columns: [], rows: [] }, mask.kind, delimiters));
      } catch (error) {
        if (!(error instanceof QueryError && error.failure === 'data-refused')) throw error;
        return segments.map((segment) => ({ kind: 'unavailable', segment, reason: error.reason }));
      }
    };
    return {
      details,
      detail: async (segment) => (await details([segment]))[0] ?? { kind: 'unavailable', segment, reason: `segment ${segment} was not read` },
    };
  },
};
