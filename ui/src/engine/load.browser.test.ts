import { afterAll, beforeAll, expect, test } from 'vitest';
import findingsUrl from '../../../crates/oxedi_core/tests/fixtures/masked_findings_5010_sample.txt?url';
import balancedUrl from '../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?url';
import claimsUrl from '../../../crates/oxedi_core/tests/fixtures/837p/patient_claims.837?url';
import { MaskKey } from './file/mask.ts';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import type { FileHandle, FileRegistry, FileState } from './index.ts';
import { FILE, buildSql } from './file/index.ts';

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
  const datums = "SELECT list(datum ORDER BY segment, element) AS datums FROM read_835(?, table_name := 'diagnostics'";
  const [shown] = (await engine.run(`${datums})`, [handle])).rows[0] ?? [];
  const [masked] = (await engine.run(`${datums}, mask_key := ?)`, [handle, key])).rows[0] ?? [];
  expect(masked).toHaveLength(5);
  expect(masked).toEqual(Array(5).fill(expect.stringMatching(/^[0-9a-f]{16}$/)));
  expect(shown).not.toEqual(masked);
  const segments = "SELECT * FROM read_835(?, table_name := 'segments'";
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
      `Invalid Input Error: read_835: "${made[0]}" is not an X12 interchange: input does not start with an ISA segment ` +
      `(found bytes [68 65 6c 6c 6f 2c 20 74]) · query ${JSON.stringify(buildSql(FILE, 'masked'))} · give the query data the engine reads; the reason is the engine's`,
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

test('an 837P loads with its summary and segment count, and its diagnostics unavailable with the engine\'s reason', async () => {
  const { file, made, last } = session();
  await file.open('claims.837', await blobOf(claimsUrl));
  const loaded = last();
  expect(loaded).toMatchObject({ kind: 'loaded', file: { facts: { summary: { specVersion: '5010', transactionSet: '837', bytes: 1174 } } } });
  const facts = loaded?.kind === 'loaded' ? loaded.file.facts : expect.unreachable(`not loaded: ${JSON.stringify(loaded)}`);
  expect(facts.segments).toEqual({ kind: 'read', value: expect.any(Number) });
  expect(facts.diagnostics).toEqual({ kind: 'unavailable', reason: expect.stringMatching(/^Invalid Input Error: read_835: /) });
  expect(facts.diagnostics).toHaveProperty('reason', expect.stringContaining(String(made[0])));
});
