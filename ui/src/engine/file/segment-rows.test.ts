import { describe, expect, test } from 'vitest';
import { FixedQueries } from '../memory/fixed.ts';
import { handleOf } from '../ports/files.ts';
import type { Cell, Rows, SqlValue } from '../ports/queries.ts';
import { MaskKey } from './mask.ts';
import { ShapeError } from './reads.ts';
import { SEGMENT_ROWS_SQL, decodeSegmentRows, displayText, readSegmentRows } from './segment-rows.ts';

const bytes = (text: string): Uint8Array => new TextEncoder().encode(text);
const HANDLE = handleOf('fixed-1.x12');
const SHOWN = { kind: 'shown' } as const;

// The segments a 30,000-piece file would hold in [first, first + limit), built only when asked.
const thirtyThousand = (params: readonly SqlValue[]): Rows => {
  const [first = 0, limit = 0] = params.slice(-2).map(Number);
  const length = Math.max(Math.min(limit, 30_000 - first), 0);
  return { columns: ['segment', 'id', 'raw'], rows: Array.from({ length }, (_, at) => [BigInt(first + at), 'LX', bytes(`LX*${first + at}~`)]) };
};

describe('displayText', () => {
  test.each([
    ['plain text', 'CLP*CLM-0001*1~', 'CLP*CLM-0001*1~'],
    ['the line break a segment begins with is dropped', '\r\nSE*2*1~', 'SE*2*1~'],
    ['a piece that is a line break alone is empty', '\n', ''],
    ['another control character is written as \\xNN', 'NM1*\u0007~', 'NM1*\\x07~'],
    ['UTF-8 text is kept', 'N1*PR*CAFÉ~', 'N1*PR*CAFÉ~'],
  ])('%s', (_, raw, text) => {
    expect(displayText(bytes(raw))).toBe(text);
  });

  test('bytes that are not UTF-8 are each written as \\xNN', () => {
    expect(displayText(Uint8Array.from([0x4e, 0x31, 0xff, 0xe9, 0x7e]))).toBe('N1\\xff\\xe9~');
  });
});

describe('decodeSegmentRows', () => {
  const rows = (...cells: (readonly Cell[])[]): Rows => ({ columns: ['segment', 'id', 'raw'], rows: cells });

  test('reads every row, a piece without an identifier as unnamed', () => {
    expect(decodeSegmentRows(rows([0n, 'ISA', bytes('ISA*00~')], [62n, null, bytes('\n')]), 'shown')).toEqual([
      { segment: 0, id: { kind: 'named', id: 'ISA' }, text: { kind: 'shown', text: 'ISA*00~' } },
      { segment: 62, id: { kind: 'unnamed' }, text: { kind: 'shown', text: '' } },
    ]);
  });

  test('hides the text of a masked read, even if a raw column came back', () => {
    expect(decodeSegmentRows(rows([3n, 'CLP', bytes('CLP*secret~')]), 'masked')).toEqual([
      { segment: 3, id: { kind: 'named', id: 'CLP' }, text: { kind: 'hidden' } },
    ]);
  });

  test.each([
    ['a missing raw column when shown', { columns: ['segment', 'id'], rows: [[0n, 'ISA']] }, /column "raw" is not among the result's columns segment, id/],
    ['raw as text', rows([0n, 'ISA', 'ISA*00~']), /column "raw" is a string, expected bytes/],
    ['a negative segment', rows([-1n, 'ISA', bytes('ISA~')]), /column "segment" is a bigint, expected a whole number/],
  ])('refuses %s', (_, result, message) => {
    expect(() => decodeSegmentRows(result, 'shown')).toThrow(ShapeError);
    expect(() => decodeSegmentRows(result, 'shown')).toThrow(message);
  });
});

describe('readSegmentRows', () => {
  test('binds the handle, a mask key, the first segment and the limit, and asks no raw when masked', async () => {
    const key = MaskKey.random();
    const bound: (readonly SqlValue[])[] = [];
    const queries = new FixedQueries({
      [SEGMENT_ROWS_SQL.masked]: (params) => (bound.push(params), { columns: ['segment', 'id'], rows: [[5n, 'CLP']] }),
    });
    const rows = await readSegmentRows(queries, HANDLE, { kind: 'masked', key }, { first: 5, limit: 1 });
    expect([rows, bound]).toEqual([[{ segment: 5, id: { kind: 'named', id: 'CLP' }, text: { kind: 'hidden' } }], [[HANDLE, key.sqlValue(), 5, 1]]]);
    expect(SEGMENT_ROWS_SQL.masked).not.toContain('raw');
  });

  test('reads any range of 30,000 segments, and none past the end', async () => {
    const queries = new FixedQueries({ [SEGMENT_ROWS_SQL.shown]: thirtyThousand });
    const last = await readSegmentRows(queries, HANDLE, SHOWN, { first: 29_990, limit: 50 });
    expect([last.length, last[0]?.segment, last.at(-1)?.text]).toEqual([10, 29_990, { kind: 'shown', text: 'LX*29999~' }]);
    expect(await readSegmentRows(queries, HANDLE, SHOWN, { first: 30_000, limit: 50 })).toEqual([]);
  });

  test('refuses a range that is not two whole numbers from 0', async () => {
    await expect(readSegmentRows(new FixedQueries({}), HANDLE, SHOWN, { first: -1, limit: 10 })).rejects.toThrow(
      'segment rows: the range from -1, 10 long, is not two whole numbers from 0 · ask for a range of whole numbers',
    );
  });
});
