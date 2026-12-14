import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import type { FileState } from './index.ts';

// Every payer sample, by its file name, as a URL the test server serves.
const SAMPLES = Object.entries(
  import.meta.glob<string>('../../../crates/oxedi_core/tests/samples/*.{RMT,rmt}', { query: '?url', import: 'default', eager: true }),
).map(([path, url]): [string, string] => [path.slice(path.lastIndexOf('/') + 1), url]);

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

// What the engine itself reports of `bytes` through plain SQL, apart from the viewer's queries.
async function reported(bytes: Uint8Array) {
  const handle = await engine.register(bytes);
  try {
    const one = async (sql: string) => (await engine.run(sql, [handle])).rows[0] ?? [];
    const [specVersion, transactionSet, segments, size, element, component, segment, repetition] = await one(
      "SELECT * FROM read_835(?, table_name := 'file')",
    );
    const [pieces] = await one("SELECT count(*) FROM read_835(?, table_name := 'segments')");
    const [diagnostics] = await one("SELECT count(*) FROM read_835(?, table_name := 'diagnostics')");
    return {
      summary: {
        specVersion,
        transactionSet,
        segments: Number(segments),
        bytes: Number(size),
        elementDelimiter: element,
        componentDelimiter: component,
        segmentTerminator: segment,
        repetitionDelimiter: repetition,
      },
      segments: { kind: 'read', value: Number(pieces) },
      diagnostics: { kind: 'read', value: Number(diagnostics) },
    };
  } finally {
    await engine.release(handle);
  }
}

test('the samples folder holds payer samples', () => {
  expect(SAMPLES.length).toBeGreaterThan(0);
});

test.each(SAMPLES)('%s loads, with the facts the engine reports for it', async (name, url) => {
  const blob = await (await fetch(url)).blob();
  const file = new FileSession(engine, new SqlFileTables(engine, engine), failed);
  const states: FileState[] = [];
  file.subscribe((state) => states.push(state));
  await file.open(name, blob);
  const facts = await reported(new Uint8Array(await blob.arrayBuffer()));
  expect(states.at(-1)).toMatchObject({ kind: 'loaded', name, size: blob.size, mask: 'masked', file: { facts } });
});
