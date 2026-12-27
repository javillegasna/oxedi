import { describe, expect, test } from 'vitest';
import type { Cell, Rows } from '../ports/queries.ts';
import { ShapeError, oneRow } from './reads.ts';
import { FILE_SUMMARY } from './tables/file.ts';

const COLUMNS = ['spec_version', 'transaction_set', 'segments', 'bytes', 'element', 'component', 'segment', 'repetition', 'guide'];
const BALANCED: readonly Cell[] = ['5010', '835', 62n, 1597n, '*', ':', '~', '^', 'X221A1'];
const summaryRows = (...rows: (readonly Cell[])[]): Rows => ({ columns: COLUMNS, rows });
const count = (n: Cell): Rows => ({ columns: ['count'], rows: [[n]] });
const SEGMENT_COUNT = oneRow('segment count', 'SELECT count(*) AS count FROM temp.oxedi_segments', (row) => row.count('count'));

describe('the file queries', () => {
  test("read the file table in the connection's temp catalog, with nothing to bind", () => {
    expect(FILE_SUMMARY.sql).toBe('SELECT spec_version, transaction_set, segments, bytes, element, component, segment, repetition, guide FROM temp.oxedi_file');
  });

  test('decode the file row into a summary, a 4010 file with no repetition delimiter', () => {
    expect(FILE_SUMMARY.decode(summaryRows([...BALANCED.slice(0, 7), null, 'X221A1']))).toEqual({
      specVersion: '5010',
      transactionSet: '835',
      segments: 62,
      bytes: 1597,
      elementDelimiter: '*',
      componentDelimiter: ':',
      segmentTerminator: '~',
      repetitionDelimiter: null,
      guide: 'X221A1',
    });
    expect(SEGMENT_COUNT.decode(count(63))).toBe(63);
  });

  test.each([
    ['no row', summaryRows(), 'file summary: the result is 0 rows, expected exactly 1 row'],
    ['two rows', summaryRows(BALANCED, BALANCED), 'file summary: the result is 2 rows, expected exactly 1 row'],
    [
      'a missing column',
      { columns: COLUMNS.slice(1), rows: [BALANCED.slice(1)] },
      `file summary: column "spec_version" is not among the result's columns ${COLUMNS.slice(1).join(', ')}, expected text`,
    ],
    ['a NULL spec version', summaryRows([null, ...BALANCED.slice(1)]), 'file summary: column "spec_version" is NULL, expected text'],
    ['a count as text', summaryRows(['5010', '835', '62', ...BALANCED.slice(3)]), 'file summary: column "segments" is a string, expected a whole number from 0 to 2^53 - 1'],
  ])('refuse %s, naming the query, the column, the kind found and the kind expected', (_, rows, message) => {
    expect(() => FILE_SUMMARY.decode(rows)).toThrow(ShapeError);
    expect(() => FILE_SUMMARY.decode(rows)).toThrow(`${message} · serve the oxedi extension built for this viewer`);
  });

  test.each([[-1], [1.5], [2n ** 53n], [[1]]])('refuse the count %s', (cell) => {
    expect(() => SEGMENT_COUNT.decode(count(cell))).toThrow(/^segment count: column "count" is a (number|bigint|list), expected a whole number/);
  });
});
