import { describe, expect, test } from 'vitest';
import type { FileFacts } from '../engine/index.ts';
import { TABS, metadataOf, statusOf, tabIdOf } from './frame-data.ts';
import { NOTHING } from './selection.ts';

// What the engine reports for the fixture balanced_5010_sample.txt, and an 837P whose diagnostics it refuses.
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
  },
  segments: { kind: 'read', value: 63 },
  diagnostics: { kind: 'read', value: 0 },
};
const REFUSED = 'Invalid Input Error: read_835: "fixed-1.x12": segment #2 ST01 holds "837"';
const AN_837P: FileFacts = {
  summary: { ...AN_835.summary, transactionSet: '837', segments: 46, bytes: 1174 },
  segments: { kind: 'read', value: 47 },
  diagnostics: { kind: 'unavailable', reason: REFUSED },
};

describe('the tabs', () => {
  test('are Loops, Diagnostics, Text and SQL, Text holding its view and each other an empty state, and only Loops the side panel', () => {
    expect(TABS.map(({ id, label, side }) => [id, label, side])).toEqual([
      ['loops', 'Loops', true],
      ['diagnostics', 'Diagnostics', false],
      ['text', 'Text', false],
      ['sql', 'SQL', false],
    ]);
    expect(TABS.map(({ body }) => (body.kind === 'empty' ? body.text.endsWith('.') : body.kind))).toEqual([true, true, 'text', true]);
  });

  test('count the diagnostics the engine read, and nothing when it refused them', () => {
    expect(TABS.map(({ count }) => count(AN_835))).toEqual([
      { kind: 'none' },
      { kind: 'count', count: 0, unit: 'diagnostics' },
      { kind: 'none' },
      { kind: 'none' },
    ]);
    expect(TABS.map(({ count }) => count(AN_837P).kind)).toEqual(['none', 'none', 'none', 'none']);
  });

  test('take a name only when a tab has it', () => {
    expect([tabIdOf('sql', 'loops'), tabIdOf('outline', 'text')]).toEqual(['sql', 'text']);
  });
});

test('the side panel shows every fact, a refused one with the engine reason', () => {
  expect(metadataOf(AN_837P)).toEqual([
    { label: 'Transaction set', shown: { kind: 'read', text: '837' } },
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
  expect(statusOf(AN_837P, 'shown', { kind: 'segment', segment: 3 }).slice(2)).toEqual([
    { text: 'diagnostics unavailable', title: REFUSED },
    { text: 'unmasked', title: 'Patient data is shown' },
    { text: 'segment 3', title: 'The selected place in the file' },
  ]);
});
