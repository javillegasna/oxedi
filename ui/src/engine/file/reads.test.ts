import { describe, expect, test } from 'vitest';
import { FixedQueries } from '../memory/fixed.ts';
import { handleOf } from '../ports/files.ts';
import { MaskKey } from './mask.ts';
import { QueryError } from '../ports/queries.ts';
import type { Cell, Rows } from '../ports/queries.ts';
import { DIAGNOSTIC_COUNT, FILE_SUMMARY, SEGMENT_COUNT, ShapeError, readFacts } from './reads.ts';

const COLUMNS = ['spec_version', 'transaction_set', 'segments', 'bytes', 'element', 'component', 'segment', 'repetition'];
const BALANCED: readonly Cell[] = ['5010', '835', 62n, 1597n, '*', ':', '~', '^'];
const summaryRows = (...rows: (readonly Cell[])[]): Rows => ({ columns: COLUMNS, rows });
const count = (n: Cell): Rows => ({ columns: ['count'], rows: [[n]] });
const HANDLE = handleOf('fixed-1.x12');
const SHOWN = { kind: 'shown' } as const;

describe('the file queries', () => {
  test('read the handle from the first ? and a mask key from the second', () => {
    expect(FILE_SUMMARY.sql).toEqual({
      shown: "SELECT spec_version, transaction_set, segments, bytes, element, component, segment, repetition FROM read_835(?, table_name := 'file')",
      masked:
        "SELECT spec_version, transaction_set, segments, bytes, element, component, segment, repetition FROM read_835(?, table_name := 'file', mask_key := ?)",
    });
    expect(DIAGNOSTIC_COUNT.sql.masked).toBe("SELECT count(*) AS count FROM read_835(?, table_name := 'diagnostics', mask_key := ?)");
  });

  test('decode the file row into a summary, a 4010 file with no repetition delimiter', () => {
    expect(FILE_SUMMARY.decode(summaryRows([...BALANCED.slice(0, 7), null]))).toEqual({
      specVersion: '5010',
      transactionSet: '835',
      segments: 62,
      bytes: 1597,
      elementDelimiter: '*',
      componentDelimiter: ':',
      segmentTerminator: '~',
      repetitionDelimiter: null,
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

describe('readFacts', () => {
  test('binds the handle, and the hex of the key when masked', async () => {
    const key = MaskKey.random();
    const bound: unknown[] = [];
    const answer = (rows: Rows) => (params: readonly unknown[]) => (bound.push(params), rows);
    const queries = new FixedQueries({
      [FILE_SUMMARY.sql.masked]: answer(summaryRows(BALANCED)),
      [SEGMENT_COUNT.sql.masked]: answer(count(63n)),
      [DIAGNOSTIC_COUNT.sql.masked]: answer(count(0n)),
    });
    const facts = await readFacts(queries, HANDLE, { kind: 'masked', key });
    expect([facts.summary.bytes, facts.segments, facts.diagnostics]).toEqual([1597, { kind: 'read', value: 63 }, { kind: 'read', value: 0 }]);
    expect(bound).toEqual(Array(3).fill([HANDLE, key.sqlValue()]));
  });

  // Answers every query of a 5010 835, except `refused`, which fails as `failure`.
  const refusing = (refused: string, failure: 'data-refused' | 'query-failed') =>
    new FixedQueries({
      [FILE_SUMMARY.sql.shown]: summaryRows(BALANCED),
      [SEGMENT_COUNT.sql.shown]: count(63n),
      [DIAGNOSTIC_COUNT.sql.shown]: count(0n),
      [refused]: () => {
        throw new QueryError(refused, failure, 'Invalid Input Error: read_835: not this set');
      },
    });

  test("a count the engine refuses for this file is unavailable, with the engine's reason in full", async () => {
    const facts = await readFacts(refusing(DIAGNOSTIC_COUNT.sql.shown, 'data-refused'), HANDLE, SHOWN);
    expect([facts.segments, facts.diagnostics]).toEqual([
      { kind: 'read', value: 63 },
      { kind: 'unavailable', reason: 'Invalid Input Error: read_835: not this set' },
    ]);
  });

  test('a count whose query fails, a refused summary and a broken shape fail the read', async () => {
    await expect(readFacts(refusing(SEGMENT_COUNT.sql.shown, 'query-failed'), HANDLE, SHOWN)).rejects.toThrow('· correct the query');
    await expect(readFacts(refusing(FILE_SUMMARY.sql.shown, 'data-refused'), HANDLE, SHOWN)).rejects.toThrow(QueryError);
    await expect(readFacts(refusing(FILE_SUMMARY.sql.shown, 'data-refused'), HANDLE, SHOWN)).rejects.toThrow(
      "Invalid Input Error: read_835: not this set · query \"SELECT spec_version",
    );
    const broken = new FixedQueries({ [FILE_SUMMARY.sql.shown]: count(1n), [SEGMENT_COUNT.sql.shown]: count(1n), [DIAGNOSTIC_COUNT.sql.shown]: count(1n) });
    await expect(readFacts(broken, HANDLE, SHOWN)).rejects.toThrow(ShapeError);
  });
});
