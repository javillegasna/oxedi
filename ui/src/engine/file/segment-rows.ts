// The file's segments in file order, a range at a time: the SQL for either mask with the handle, the
// key, the first segment and the limit bound, and a decoder that reads every row or refuses its shape.
import type { FileHandle } from '../ports/files.ts';
import type { Queries, Rows } from '../ports/queries.ts';
import type { Mask, MaskKind } from './mask.ts';
import { RowReader, paramsOf } from './reads.ts';

/** A segment's identifier, or none for a piece without one, such as a line break alone at the end. */
export type SegmentId = { readonly kind: 'named'; readonly id: string } | { readonly kind: 'unnamed' };

/** A segment's text for display, or hidden: a masked read never carries the original bytes. */
export type SegmentText = { readonly kind: 'shown'; readonly text: string } | { readonly kind: 'hidden' };

export interface SegmentRow {
  /** 0-based, as the engine's `segments.segment`. */
  readonly segment: number;
  readonly id: SegmentId;
  readonly text: SegmentText;
}

/** Segments from `first` (0-based), at most `limit` of them. */
export interface SegmentRange {
  readonly first: number;
  readonly limit: number;
}

const NAME = 'segment rows';
const WHERE = 'WHERE segment >= ? ORDER BY segment LIMIT ?';
const FROM = "FROM read_835(?, table_name := 'segments'";

// Masked, the engine returns no raw column, and the query does not ask for one.
export const SEGMENT_ROWS_SQL: Readonly<Record<MaskKind, string>> = {
  shown: `SELECT segment, id, raw ${FROM}) ${WHERE}`,
  masked: `SELECT segment, id ${FROM}, mask_key := ?) ${WHERE}`,
};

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

/** The segments of `range` of the file registered as `handle`, read with `mask`; past the end there are none. */
export async function readSegmentRows(queries: Queries, handle: FileHandle, mask: Mask, { first, limit }: SegmentRange): Promise<readonly SegmentRow[]> {
  const bounds = [first, limit].every((value) => Number.isSafeInteger(value) && value >= 0);
  if (!bounds) throw new RangeError(`${NAME}: the range from ${first}, ${limit} long, is not two whole numbers from 0 · ask for a range of whole numbers`);
  const rows = await queries.run(SEGMENT_ROWS_SQL[mask.kind], [...paramsOf(handle, mask), first, limit]);
  return decodeSegmentRows(rows, mask.kind);
}
