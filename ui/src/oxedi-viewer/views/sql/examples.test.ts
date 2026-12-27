import { expect, test } from 'vitest';
import { examplesOf } from './examples.ts';
import { sqlName } from './schema-list.ts';

const labels = (set: string) => examplesOf(set).map(({ label }) => label);

test('each set has its own examples, and every set the one over the tables all files have', () => {
  expect(labels('835')).toEqual(['Claims and their payment', 'Adjustments by reason', 'Segments with diagnostics']);
  expect(labels('837')).toEqual(['Claims and their charge', 'Service lines and their claim', 'Segments with diagnostics']);
  expect(labels('278')).toEqual(['Segments with diagnostics']);
});

test.each([
  ['claims', 'claims'],
  ['claim_information_clm01', 'claim_information_clm01'],
  ['2300', '"2300"'],
  ['2000A', '"2000A"'],
  ['group', '"group"'],
  ['end', '"end"'],
  ['group_code', 'group_code'],
  ['my "table"', '"my ""table"""'],
])('the name %s is written %s in a statement', (name, written) => {
  expect(sqlName(name)).toBe(written);
});
