import { describe, expect, test } from 'vitest';
import type { FileFacts } from '../engine/index.ts';
import { metadataOf, statusOf } from './frame-data.ts';
import { NOTHING } from './selection.ts';

// What the engine reports for the fixture balanced_5010_sample.txt, and a 270 whose diagnostics it refuses:
// it reads the 270 with the default built-in, so the set it reports is that one's.
const AN_835: FileFacts = {
  summary: {
    specVersion: '5010',
    transactionSet: '835',
    segments: 62,
    bytes: 1597,
    elementDelimiter: '*',
    componentDelimiter: ':',
    segmentTerminator: '~',
    repetitionDelimiter: '^',
    guide: 'X221A1',
  },
  segments: { kind: 'read', value: 63 },
  diagnostics: { kind: 'read', value: 0 },
};
const REFUSED = 'Invalid Input Error: read_x12: "fixed-1.x12": segment #2 ST01 holds "270"';
const A_270: FileFacts = {
  summary: { ...AN_835.summary, segments: 46, bytes: 1174 },
  segments: { kind: 'read', value: 47 },
  diagnostics: { kind: 'unavailable', reason: REFUSED },
};

test('the side panel shows every fact, a refused one with the engine reason', () => {
  expect(metadataOf(A_270)).toEqual([
    { label: 'Transaction set', shown: { kind: 'read', text: '835' } },
    { label: 'Version', shown: { kind: 'read', text: '5010' } },
    { label: 'Segments', shown: { kind: 'read', text: '46' } },
    { label: 'Bytes', shown: { kind: 'read', text: '1174' } },
    { label: 'Delimiters', shown: { kind: 'read', text: '* : ~ ^' } },
    { label: 'Pieces', shown: { kind: 'read', text: '47' } },
    { label: 'Diagnostics', shown: { kind: 'unavailable', reason: REFUSED } },
  ]);
  expect(metadataOf({ ...AN_835, summary: { ...AN_835.summary, repetitionDelimiter: null } })[4]).toEqual({
    label: 'Delimiters',
    shown: { kind: 'read', text: '* : ~ none' },
  });
});

test('the status bar says the facts in short, the mask and the selection', () => {
  expect(statusOf(AN_835, 'masked', NOTHING).map(({ text }) => text)).toEqual([
    '835 5010',
    '62 segments',
    '0 diagnostics',
    'masked',
    'no segment selected',
  ]);
  expect(statusOf(A_270, 'shown', { kind: 'segment', segment: 3 }).slice(2)).toEqual([
    { text: 'diagnostics unavailable', title: REFUSED },
    { text: 'unmasked', title: 'Patient data is shown' },
    { text: 'segment 3', title: 'The selected place in the file' },
  ]);
});
