// The `segments` table: every piece of the file in file order, read a range at a time with the first
// segment and the limit bound, and a decoder that reads every row or refuses its shape.
import type { Queries, Rows } from '../../ports/queries.ts';
import type { Fact, MaskKind, SegmentDetail, SegmentId, SegmentRange, SegmentRow, SegmentText } from '../../ports/repository.ts';
import { RowReader } from '../reads.ts';
import { tableOf } from './table.ts';
import type { Table } from './table.ts';

const NAME = 'segment rows';
const TABLE = 'oxedi_segments';
// Every column, as a masked table has no raw one: the decoder reads raw only when shown was asked.
export const SEGMENT_ROWS_SQL = `SELECT * FROM ${tableOf(TABLE)} WHERE segment >= ? ORDER BY segment LIMIT ?`;

const UTF8 = new TextDecoder('utf-8', { fatal: true });
const hex = (byte: number): string => `\\x${byte.toString(16).padStart(2, '0')}`;
const escapeControls = (text: string): string => text.replace(/[\x00-\x08\x0a-\x1f\x7f]/g, (char) => hex(char.charCodeAt(0)));

/**
 * A segment's bytes as one display line: the line break it may begin with dropped, other control
 * characters written as `\xNN`, and bytes that are not UTF-8 written that way too, every one.
 */
export function displayText(raw: Uint8Array): string {
  let start = 0;
  while (start < raw.length && (raw[start] === 0x0a || raw[start] === 0x0d)) start += 1;
  const bytes = raw.subarray(start);
  try {
    return escapeControls(UTF8.decode(bytes));
  } catch {
    return Array.from(bytes, (byte) => (byte >= 0x20 && byte < 0x7f ? String.fromCharCode(byte) : hex(byte))).join('');
  }
}

function idOf(row: RowReader): SegmentId {
  const id = row.textOrNull('id');
  return id === null ? { kind: 'unnamed' } : { kind: 'named', id };
}

const DECODE: Readonly<Record<MaskKind, (row: RowReader) => SegmentText>> = {
  shown: (row) => ({ kind: 'shown', text: displayText(row.bytes('raw')) }),
  masked: () => ({ kind: 'hidden' }),
};

/** Every row of `rows`, read as the `mask` it was asked with: a masked row's text is hidden whatever it holds. */
export function decodeSegmentRows({ columns, rows }: Rows, mask: MaskKind): readonly SegmentRow[] {
  return rows.map((cells) => {
    const row = new RowReader(NAME, columns, cells);
    return { segment: row.count('segment'), id: idOf(row), text: DECODE[mask](row) };
  });
}

/** The segments of `range` of the loaded file, read as `mask`; past the end there are none. */
export async function readSegmentRows(queries: Queries, mask: MaskKind, { first, limit }: SegmentRange): Promise<readonly SegmentRow[]> {
  const bounds = [first, limit].every((value) => Number.isSafeInteger(value) && value >= 0);
  if (!bounds) throw new RangeError(`${NAME}: the range from ${first}, ${limit} long, is not two whole numbers from 0 · ask for a range of whole numbers`);
  return decodeSegmentRows(await queries.run(SEGMENT_ROWS_SQL, [first, limit]), mask);
}

/** What the segments table gives the repository: its count, its rows a range at a time, and one segment's detail. */
export interface SegmentsTable {
  readonly count: Fact<number>;
  readonly rows: (range: SegmentRange) => Promise<readonly SegmentRow[]>;
  readonly detail: (segment: number) => Promise<SegmentDetail>;
}

// The engine gives no segment split into its elements, and the viewer does not split text itself.
const NOT_SPLIT = 'the engine does not give a segment split into its elements yet';

// The guard runs before the query and after its answer, so rows of a table built since are never returned.
export const SEGMENTS: Table<SegmentsTable> = {
  name: TABLE,
  from: 'segments',
  refused: 'unavailable',
  open: async ({ count, queries, mask, guard }) => ({
    count,
    rows: async (range) => {
      guard('the segments were not read');
      const rows = await readSegmentRows(queries, mask, range);
      guard('the segments were not read');
      return rows;
    },
    detail: async (segment) => {
      guard('the segment was not read');
      return { kind: 'unavailable', segment, reason: NOT_SPLIT };
    },
  }),
};
