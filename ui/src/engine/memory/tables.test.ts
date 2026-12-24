import { expect, test } from 'vitest';
import { handleOf } from '../ports/files.ts';
import { StaleError } from '../ports/repository.ts';
import type { FileFacts, SegmentRow } from '../ports/repository.ts';
import { NO_TABLES } from './free.ts';
import { FixedTables } from './tables.ts';

const HANDLE = handleOf('fixed-1.x12');
const FACTS = { segments: { kind: 'read', value: 1 } } as FileFacts;
const ROW: SegmentRow = { segment: 0, id: { kind: 'named', id: 'ISA' }, text: { kind: 'shown', text: 'ISA*00~' } };
const SECRET = { sqlValue: () => '00' };
const LOOPS = { kind: 'read', value: [] } as const;
const DETAIL = {
  kind: 'shown',
  segment: 0,
  id: { kind: 'named', id: 'ISA' },
  line: 'ISA*00',
  delimiters: { element: '*', component: ':', terminator: '~' },
  elements: [{ position: 1, name: { kind: 'not-given' }, components: [{ position: 1, name: { kind: 'not-given' }, value: '00', start: 4, end: 6 }], start: 4, end: 6 }],
} as const;
const range = { first: 0, limit: 1 };

test('a build answers the facts given, its repository hides the text when masked, and every build and drop is kept', async () => {
  const tables = new FixedTables({ kind: 'file', facts: FACTS, segments: () => [ROW], loops: () => LOOPS, details: () => DETAIL, diagnostics: () => LOOPS, free: NO_TABLES });
  const shown = await tables.build(HANDLE, { kind: 'shown' }, () => true);
  const masked = await tables.build(HANDLE, { kind: 'masked', key: SECRET }, () => true);
  await tables.drop();
  expect([shown.facts, await shown.repository.segments(range), await masked.repository.segments(range)]).toEqual([FACTS, [ROW], [{ ...ROW, text: { kind: 'hidden' } }]]);
  expect(tables.calls).toEqual(['build fixed-1.x12 shown', 'build fixed-1.x12 masked', 'drop']);
  expect([await masked.repository.loops(), await masked.repository.diagnostics()]).toEqual([LOOPS, LOOPS]);
  expect([await shown.repository.segmentDetail(0), await masked.repository.segmentDetail(0)]).toEqual([DETAIL, { kind: 'hidden', segment: 0, id: DETAIL.id, elements: [{ position: 1, name: { kind: 'not-given' }, components: [{ position: 1, name: { kind: 'not-given' } }] }] }]);
});

test('a refusal fails the build with its reason, and the reply is read again at each build', async () => {
  let reply: 'refused' | 'never' = 'refused';
  const tables = new FixedTables(() => (reply === 'refused' ? { kind: 'refused', reason: 'read_x12: not X12' } : { kind: 'never' }));
  await expect(tables.build(HANDLE, { kind: 'shown' }, () => true)).rejects.toThrow('read_x12: not X12');
  reply = 'never';
  const settled = await Promise.race([tables.build(HANDLE, { kind: 'shown' }, () => true).then(() => 'built'), Promise.resolve('waiting')]);
  expect(settled).toBe('waiting');
});

test('the repository refuses before reading and after its answer once its file is not current', async () => {
  let live = true;
  const { repository } = await new FixedTables({ kind: 'file', facts: FACTS, segments: () => [ROW], loops: () => LOOPS, details: () => DETAIL, diagnostics: () => LOOPS, free: NO_TABLES }).build(HANDLE, { kind: 'shown' }, () => live);
  const asked = repository.segments(range);
  live = false;
  await expect(asked).rejects.toThrow(StaleError);
  await expect(repository.segments(range)).rejects.toThrow('the segments were not read: the file was closed or its mask changed');
});
