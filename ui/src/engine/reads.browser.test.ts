import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import type { DiagnosticRow, FileState, LoadedFile, LoopRow } from './index.ts';

// Every fixture and payer sample but the one with no interchange, by its path under the core's tests.
const FILES = Object.entries(
  import.meta.glob<string>(['../../../crates/oxedi_core/tests/fixtures/**/*.{txt,835,837,rmt}', '../../../crates/oxedi_core/tests/samples/*.{RMT,rmt}'], {
    query: '?url',
    import: 'default',
    eager: true,
  }),
)
  .map(([path, url]): [string, string] => [path.slice(path.indexOf('tests/') + 'tests/'.length), url])
  .filter(([path]) => path !== 'fixtures/blue_cross_nc_sample.txt');
// read_835 reads the structure of an 835 only; an 837's loops and diagnostics are refused with its reason.
const isClaim = (path: string): boolean => path.endsWith('.837');

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

async function loaded(file: FileSession): Promise<LoadedFile> {
  const states: FileState[] = [];
  const unsubscribe = file.subscribe((state) => states.push(state));
  unsubscribe();
  const last = states.at(-1);
  return last?.kind === 'loaded' ? last.file : expect.unreachable(`not loaded: ${JSON.stringify(last)}`);
}

// The loop instances read_835 reports apart from the viewer's tables, as name#ordinal.
async function instances(blob: Blob): Promise<number> {
  const handle = await engine.register(new Uint8Array(await blob.arrayBuffer()));
  try {
    const sql = "SELECT count(DISTINCT (loop, loop_ordinal)) FROM read_835(?, table_name := 'segments') WHERE loop IS NOT NULL";
    return Number((await engine.run(sql, [handle])).rows[0]?.[0]);
  } finally {
    await engine.release(handle);
  }
}

// Every loop sits inside its parent, one level below it, and the roots come first in file order.
function nested(loops: readonly LoopRow[]): string[] {
  return loops.flatMap((loop, at) => {
    if (loop.parent.kind === 'root') return loop.depth === 0 && loop.first <= loop.last ? [] : [`root ${at}`];
    const parent = loops[loop.parent.index];
    const inside = parent !== undefined && loop.parent.index < at && parent.first <= loop.first && loop.last <= parent.last;
    return inside && parent.depth + 1 === loop.depth ? [] : [`loop ${at}`];
  });
}

test.each(FILES)('%s gives its loops nested in file order, the same masked and shown, or an 837 its refusal', async (path, url) => {
  const blob = await (await fetch(url)).blob();
  const file = new FileSession(engine, new SqlFileTables(engine, engine), failed);
  await file.open(path, blob);
  const masked = await (await loaded(file)).repository.loops();
  await file.unmask();
  const shown = await (await loaded(file)).repository.loops();
  await file.close();
  if (isClaim(path)) {
    expect(shown).toEqual({ kind: 'unavailable', reason: expect.stringMatching(/^Invalid Input Error: read_835: .*ST01 holds "837"/) });
    return;
  }
  const loops = shown.kind === 'read' ? shown.value : expect.unreachable(shown.reason);
  expect([nested(loops), loops[0]?.depth, loops.length, masked]).toEqual([[], 0, await instances(blob), shown]);
});

// The diagnostics read_835 reports apart from the viewer's tables: each one's path and datum, in order.
async function reported(blob: Blob): Promise<readonly string[]> {
  const handle = await engine.register(new Uint8Array(await blob.arrayBuffer()));
  try {
    const { rows } = await engine.run("SELECT path || ' ' || datum FROM read_835(?, table_name := 'diagnostics')", [handle]);
    return rows.map(([cell]) => String(cell));
  } finally {
    await engine.release(handle);
  }
}

const said = (row: DiagnosticRow): string => `${row.path.map(({ name, ordinal }) => `${name}#${ordinal}`).join('/')} ${row.datum}`;

test.each(FILES)('%s gives its diagnostics with their paths as the engine writes them, at the same places masked, or an 837 its refusal', async (path, url) => {
  const blob = await (await fetch(url)).blob();
  const file = new FileSession(engine, new SqlFileTables(engine, engine), failed);
  await file.open(path, blob);
  const masked = await (await loaded(file)).repository.diagnostics();
  await file.unmask();
  const shown = await (await loaded(file)).repository.diagnostics();
  await file.close();
  if (isClaim(path)) {
    expect(shown).toEqual({ kind: 'unavailable', reason: expect.stringMatching(/^Invalid Input Error: read_835: .*ST01 holds "837"/) });
    return;
  }
  const rows = shown.kind === 'read' ? shown.value : expect.unreachable(shown.reason);
  const places = (fact: typeof shown) => (fact.kind === 'read' ? fact.value.map(({ level, kind, place }) => ({ level, kind, place })) : fact.reason);
  expect([rows.map(said), places(masked)]).toEqual([await reported(blob), places(shown)]);
});

// The values read_835 gives the parts of `segment`, apart from the viewer: the component and simple rows, in order.
async function values(blob: Blob, segment: number): Promise<readonly string[]> {
  const handle = await engine.register(new Uint8Array(await blob.arrayBuffer()));
  try {
    const sql = "SELECT value FROM read_835(?, table_name := 'elements') WHERE segment = ? AND kind IN ('simple', 'component') ORDER BY start";
    return (await engine.run(sql, [handle, segment])).rows.map(([cell]) => String(cell));
  } finally {
    await engine.release(handle);
  }
}

test.each(FILES)('%s decodes its first, middle and last segments with the values the engine gives, and the same structure masked', async (path, url) => {
  const blob = await (await fetch(url)).blob();
  const file = new FileSession(engine, new SqlFileTables(engine, engine), failed);
  await file.open(path, blob);
  const masked = await loaded(file);
  const total = masked.facts.segments.kind === 'read' ? masked.facts.segments.value : 0;
  const places = [0, Math.floor(total / 2), total - 1];
  const hiddens = await Promise.all(places.map((segment) => masked.repository.segmentDetail(segment)));
  await file.unmask();
  const shown = await loaded(file);
  for (const [at, segment] of places.entries()) {
    const [hidden, decoded] = [hiddens[at] ?? expect.unreachable('no masked detail'), await shown.repository.segmentDetail(segment)];
    if (decoded.kind === 'unavailable') {
      expect([hidden.kind, decoded.reason]).toEqual(['unavailable', `segment ${segment} has no text, so the engine gives it no element`]);
      continue;
    }
    if (decoded.kind !== 'shown' || hidden.kind !== 'hidden') return expect.unreachable(`${decoded.kind} and ${hidden.kind}`);
    expect(decoded.elements.flatMap(({ components }) => components.map(({ value }) => value))).toEqual(await values(blob, segment));
    const structure = decoded.elements.map(({ position, name, components }) => ({ position, name, components: components.map((part) => ({ position: part.position, name: part.name })) }));
    expect([hidden.id, hidden.elements]).toEqual([decoded.id, structure]);
  }
  expect(await shown.repository.segmentDetails(places)).toEqual(await Promise.all(places.map((segment) => shown.repository.segmentDetail(segment))));
  await file.close();
});
