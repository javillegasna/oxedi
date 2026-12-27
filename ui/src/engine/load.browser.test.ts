import { afterAll, beforeAll, expect, test } from 'vitest';
import findingsUrl from '../../../crates/oxedi_core/tests/fixtures/masked_findings_5010_sample.txt?url';
import balancedUrl from '../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?url';
import claimsUrl from '../../../crates/oxedi_core/tests/fixtures/837p/patient_claims.837?url';
import statusUrl from '../../../crates/oxedi_core/tests/fixtures/guides/status_4010.277?url';
import { MaskKey } from './file/mask.ts';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import type { FileHandle, FileRegistry, FileState, LoadedFile } from './index.ts';
import { otherSetOf } from '../../tests/core-files.ts';
import { FILE, NO_SET, buildSql } from './file/index.ts';

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

const blobOf = async (url: string): Promise<Blob> => (await fetch(url)).blob();
const bytesOf = async (url: string): Promise<Uint8Array> => new Uint8Array(await (await blobOf(url)).arrayBuffer());
const registered = async (handle: FileHandle): Promise<boolean> =>
  (await engine.run('SELECT count(*) AS n FROM glob(?)', [handle])).rows[0]?.[0] === 1n;

// A session over the engine, with every handle it registered, and the states it went through.
function session() {
  const made: FileHandle[] = [];
  const files: FileRegistry = {
    register: async (bytes) => {
      const handle = await engine.register(bytes);
      made.push(handle);
      return handle;
    },
    release: (handle) => engine.release(handle),
  };
  const file = new FileSession(files, new SqlFileTables(engine, engine), failed);
  const states: FileState[] = [];
  file.subscribe((state) => states.push(state));
  return { file, made, last: () => states.at(-1) };
}

test('a fixture loads with its summary and counts, the same masked and shown, from one registration', async () => {
  const { file, made, last } = session();
  await file.open('balanced.835', await blobOf(balancedUrl));
  const facts = {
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
  expect(last()).toMatchObject({ kind: 'loaded', name: 'balanced.835', size: 1597, mask: 'masked', file: { facts, mask: 'masked' } });
  await file.unmask();
  expect(last()).toMatchObject({ kind: 'loaded', name: 'balanced.835', size: 1597, mask: 'shown', file: { facts, mask: 'shown' } });
  expect(made).toHaveLength(1);
});

test("a mask key hides the diagnostics' data and the raw bytes, and leaves the counts", async () => {
  const handle = await engine.register(await bytesOf(findingsUrl));
  const key = MaskKey.random().sqlValue();
  const datums = "SELECT list(datum ORDER BY segment, element) AS datums FROM read_x12(?, table_name := 'diagnostics'";
  const [shown] = (await engine.run(`${datums})`, [handle])).rows[0] ?? [];
  const [masked] = (await engine.run(`${datums}, mask_key := ?)`, [handle, key])).rows[0] ?? [];
  expect(masked).toHaveLength(5);
  expect(masked).toEqual(Array(5).fill(expect.stringMatching(/^[0-9a-f]{16}$/)));
  expect(shown).not.toEqual(masked);
  const segments = "SELECT * FROM read_x12(?, table_name := 'segments'";
  expect((await engine.run(`${segments}) LIMIT 0`, [handle])).columns).toContain('raw');
  expect((await engine.run(`${segments}, mask_key := ?) LIMIT 0`, [handle, key])).columns).not.toContain('raw');
  await engine.release(handle);

  const { file, last } = session();
  await file.open('findings.835', await blobOf(findingsUrl));
  const factsOf = (state = last()) => (state?.kind === 'loaded' ? state.file.facts : expect.unreachable(`not loaded: ${JSON.stringify(state)}`));
  const maskedFacts = factsOf();
  await file.unmask();
  expect([last()?.mask, factsOf()]).toEqual(['shown', maskedFacts]);
  expect(maskedFacts).toMatchObject({ diagnostics: { kind: 'read', value: 5 }, summary: { bytes: 1855 } });
});

test("bytes that are not X12 fail with the engine's own message, and their handle is released", async () => {
  const { file, made, last } = session();
  await file.open('notes.txt', new Blob(['hello, this is not an X12 file']));
  expect(last()).toEqual({
    kind: 'failed',
    mask: 'masked',
    message:
      `Invalid Input Error: read_x12: "${made[0]}" is not an X12 interchange: input does not start with an ISA segment ` +
      `(found bytes [68 65 6c 6c 6f 2c 20 74]) · query ${JSON.stringify(buildSql(FILE, 'masked', NO_SET))} · give the query data the engine reads; the reason is the engine's`,
  });
  expect(await registered(made[0] as FileHandle)).toBe(false);
});

test('replacing a file and closing it take its bytes out of the engine', async () => {
  const { file, made } = session();
  await file.open('a.835', await blobOf(balancedUrl));
  expect(await registered(made[0] as FileHandle)).toBe(true);
  await file.open('b.835', await blobOf(findingsUrl));
  expect([await registered(made[0] as FileHandle), await registered(made[1] as FileHandle)]).toEqual([false, true]);
  await file.close();
  expect(await registered(made[1] as FileHandle)).toBe(false);
});

const loadedOf = (state: FileState | undefined): LoadedFile => (state?.kind === 'loaded' ? state.file : expect.unreachable(`not loaded: ${JSON.stringify(state)}`));

// The loops as the engine nests them, `name#ordinal` and the first and last segment of each.
const CLAIMS_LOOPS =
  'interchange#1 0-45, group#1 1-44, transaction#1 2-43, 1000A#1 4-5, 1000B#1 6-6, 2000A#1 7-42, 2010AA#1 8-11, 2000B#1 12-42, 2010BA#1 14-16, 2010BB#1 17-17, ' +
  '2000C#1 18-28, 2010CA#1 20-23, 2300#1 24-28, 2400#1 26-28, 2000C#2 29-42, 2010CA#2 31-34, 2300#2 35-42, 2400#2 37-39, 2400#3 40-42';

test('an 837P loads with its summary, its counts and its own loops, the same masked and shown', async () => {
  const { file, last } = session();
  await file.open('claims.837', await blobOf(claimsUrl));
  for (const mask of ['masked', 'shown'] as const) {
    if (mask === 'shown') await file.unmask();
    const { facts, repository } = loadedOf(last());
    expect([last()?.mask, facts]).toMatchObject([
      mask,
      { summary: { specVersion: '5010', transactionSet: '837', segments: 46, bytes: 1174 }, segments: { kind: 'read', value: 47 }, diagnostics: { kind: 'read', value: 0 } },
    ]);
    const loops = await repository.loops();
    expect(loops.kind === 'read' ? loops.value.map(({ name, ordinal, first, last: end }) => `${name}#${ordinal} ${first}-${end}`).join(', ') : loops.reason).toBe(CLAIMS_LOOPS);
  }
  await file.close();
});

test('a 4010 file of a set whose first guide is a 5010 one reads into the tables of its own guide', async () => {
  const { file, last } = session();
  await file.open('status.277', await blobOf(statusUrl));
  const { facts, repository } = loadedOf(last());
  expect(facts.summary).toMatchObject({ specVersion: '4010', transactionSet: '277', guide: 'X093A1' });
  expect((await repository.schema()).unavailable).toEqual([]);
  expect((await repository.freeQuery('SELECT payer_name_nm103 FROM "2100A"').answer).kind).toBe('rows');
  await file.close();
});

test("a file of a set no built-in reads loads with its segments, and its loops and diagnostics unavailable with the engine's reason", async () => {
  const { file, last } = session();
  await file.open('eligibility.270', otherSetOf(await (await blobOf(claimsUrl)).text()));
  const { facts, repository } = loadedOf(last());
  const refusal = { kind: 'unavailable', reason: expect.stringMatching(/^Invalid Input Error: read_x12: .*ST01 holds "270"/) };
  expect([facts.segments, facts.diagnostics, await repository.loops()]).toEqual([{ kind: 'read', value: 47 }, refusal, refusal]);
  await file.close();
});
