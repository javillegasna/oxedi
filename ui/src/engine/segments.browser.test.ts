import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import { displayText } from './file/index.ts';
import type { FileState, LoadedFile, SegmentRow } from './file/index.ts';

// Every fixture and payer sample, by its path under the core's tests, as a URL the test server serves.
const FILES = Object.entries(
  import.meta.glob<string>(['../../../crates/oxedi_core/tests/fixtures/**/*.{txt,835,837,rmt}', '../../../crates/oxedi_core/tests/samples/*.{RMT,rmt}'], {
    query: '?url',
    import: 'default',
    eager: true,
  }),
).map(([path, url]): [string, string] => [path.slice(path.indexOf('tests/') + 'tests/'.length), url]);
// A fixture that starts at ST, with no interchange around it, which read_835 refuses.
const NOT_AN_INTERCHANGE = 'fixtures/blue_cross_nc_sample.txt';
const READ = FILES.filter(([path]) => path !== NOT_AN_INTERCHANGE);

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

const PAGE = 50;
const numbers = (rows: readonly SegmentRow[]): number[] => rows.map(({ segment }) => segment);
const texts = (rows: readonly SegmentRow[]): string[] => rows.map(({ text }) => (text.kind === 'shown' ? text.text : text.kind));
const span = (first: number, length: number): number[] => Array.from({ length }, (_, at) => first + at);
const blobOf = async (url: string): Promise<Blob> => (await fetch(url)).blob();
const viewerTables = async (): Promise<number> =>
  Number((await engine.run("SELECT count(*) FROM duckdb_tables() WHERE table_name LIKE 'oxedi_%'", [])).rows[0]?.[0]);

function session() {
  const file = new FileSession(engine, new SqlFileTables(engine, engine), failed);
  const states: FileState[] = [];
  file.subscribe((state) => states.push(state));
  const loaded = (): LoadedFile => {
    const last = states.at(-1);
    return last?.kind === 'loaded' ? last.file : expect.unreachable(JSON.stringify(last));
  };
  const count = (): number => {
    const { segments } = loaded().facts;
    return segments.kind === 'read' ? segments.value : expect.unreachable(segments.reason);
  };
  const segments = (first: number) => loaded().repository.segments({ first, limit: PAGE });
  return { file, count, segments, last: () => states.at(-1) };
}

// The text of segments [first, first + PAGE) from the bytes read_835 itself returns, apart from the viewer's tables.
async function engineText(blob: Blob, first: number): Promise<string[]> {
  const handle = await engine.register(new Uint8Array(await blob.arrayBuffer()));
  try {
    const sql = "SELECT raw FROM read_835(?, table_name := 'segments') WHERE segment >= ? ORDER BY segment LIMIT ?";
    const { rows } = await engine.run(sql, [handle, first, PAGE]);
    return rows.map(([raw]) => (raw instanceof Uint8Array ? displayText(raw) : expect.unreachable('raw is not bytes')));
  } finally {
    await engine.release(handle);
  }
}

test('the fixtures and samples are found', () => {
  expect(FILES.length).toBeGreaterThan(10);
});

test.each(READ)('%s reads its first and last segments through its repository, masked then shown, and none past the end', async (_, url) => {
  const blob = await blobOf(url);
  const { file, count, segments } = session();
  await file.open('file', blob);
  const total = count();
  const last = Math.max(total - PAGE, 0);
  const masked = await segments(last);
  expect([numbers(masked), texts(masked)]).toEqual([span(last, total - last), Array(total - last).fill('hidden')]);
  await file.unmask();
  const first = await segments(0);
  expect([numbers(first), first[0]?.id]).toEqual([span(0, Math.min(PAGE, total)), { kind: 'named', id: 'ISA' }]);
  const end = await segments(last);
  expect(end.map(({ segment, id }) => ({ segment, id }))).toEqual(masked.map(({ segment, id }) => ({ segment, id })));
  expect(texts(end)).toEqual(await engineText(blob, last));
  expect(await segments(total)).toEqual([]);
  await file.close();
  expect(await viewerTables()).toBe(0);
});

test('a second file over a loaded one leaves its own tables, and a mask flip rebuilds them', async () => {
  const [a, b] = READ.map(([, url]) => url);
  const { file, count, segments, last } = session();
  await file.open('a', await blobOf(a ?? expect.unreachable('no file')));
  const second = await blobOf(b ?? expect.unreachable('no second file'));
  await file.open('b', second);
  await file.unmask();
  expect(last()).toMatchObject({ kind: 'loaded', name: 'b', mask: 'shown' });
  expect(texts(await segments(0))).toEqual(await engineText(second, 0));
  await file.mask();
  expect(texts(await segments(0))).toEqual(Array(Math.min(PAGE, count())).fill('hidden'));
  await file.close();
  expect(await viewerTables()).toBe(0);
});

test('a file that is not an interchange fails to load with the engine reason, and leaves no table', async () => {
  const url = FILES.find(([path]) => path === NOT_AN_INTERCHANGE)?.[1] ?? expect.unreachable(`no ${NOT_AN_INTERCHANGE}`);
  const { file, last } = session();
  await file.open('st.txt', await blobOf(url));
  expect(last()).toMatchObject({ kind: 'failed', message: expect.stringContaining('is not an X12 interchange') });
  expect(await viewerTables()).toBe(0);
});
