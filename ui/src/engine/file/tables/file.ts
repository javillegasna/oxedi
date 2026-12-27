// The `file` table: its one row, the summary every file has; a refusal of it fails the load.
import type { FileSummary } from '../../ports/repository.ts';
import { oneRow, readFile } from '../reads.ts';
import { tableOf } from './table.ts';
import type { Table } from './table.ts';

const TABLE = 'oxedi_file';

export const FILE_SUMMARY = oneRow<FileSummary>(
  'file summary',
  `SELECT spec_version, transaction_set, segments, bytes, element, component, segment, repetition, guide FROM ${tableOf(TABLE)}`,
  (row) => ({
    specVersion: row.text('spec_version'),
    transactionSet: row.text('transaction_set'),
    segments: row.count('segments'),
    bytes: row.count('bytes'),
    elementDelimiter: row.text('element'),
    componentDelimiter: row.text('component'),
    segmentTerminator: row.text('segment'),
    repetitionDelimiter: row.textOrNull('repetition'),
    guide: row.text('guide'),
  }),
);

export const FILE: Table<FileSummary> = {
  name: TABLE,
  from: 'file',
  refused: 'fails-the-load',
  open: ({ queries }) => readFile(queries, FILE_SUMMARY),
};
