import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import type { DiagnosticRow, FileState, LoadedFile, LoopRow } from './index.ts';
import { CORE_FILES, NOT_AN_INTERCHANGE } from '../../tests/core-files.ts';
import contexts from '../../../crates/oxedi_core/tests/repetitions/context_5010.999?url';

// Every fixture and payer sample but the one with no interchange.
const FILES = CORE_FILES.filter(([path]) => path !== NOT_AN_INTERCHANGE);
// The set a fixture is of, named to read_x12 apart from the viewer.
const setOf = (path: string): string => /\.(\d{3})$/.exec(path)?.[1] ?? '835';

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

// The file at `url` opened as `path` in a session over the viewer's tables, and what it loaded, masked.
async function opened(path: string, url: string): Promise<{ readonly blob: Blob; readonly file: FileSession; readonly masked: LoadedFile }> {
  const blob = await (await fetch(url)).blob();
  const file = new FileSession(engine, new SqlFileTables(engine, engine), failed);
  await file.open(path, blob);
  return { blob, file, masked: await loaded(file) };
}

// The loop instances read_x12 reports apart from the viewer's tables, as name#ordinal.
async function instances(blob: Blob): Promise<number> {
  const handle = await engine.register(new Uint8Array(await blob.arrayBuffer()));
  try {
    const sql = "SELECT count(DISTINCT (loop, loop_ordinal)) FROM read_x12(?, table_name := 'segments') WHERE loop IS NOT NULL";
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

test.each(FILES)('%s gives its loops nested in file order, the same masked and shown', async (path, url) => {
  const { blob, file, masked: maskedFile } = await opened(path, url);
  const masked = await maskedFile.repository.loops();
  await file.unmask();
  const shown = await (await loaded(file)).repository.loops();
  await file.close();
  const loops = shown.kind === 'read' ? shown.value : expect.unreachable(shown.reason);
  expect([nested(loops), loops[0]?.depth, loops.length, masked]).toEqual([[], 0, await instances(blob), shown]);
});

// The diagnostics read_x12 reports apart from the viewer's tables: each one's path and datum, in order.
async function reported(blob: Blob, set: string): Promise<readonly string[]> {
  const handle = await engine.register(new Uint8Array(await blob.arrayBuffer()));
  try {
    const { rows } = await engine.run("SELECT path || ' ' || datum FROM read_x12(?, table_name := 'diagnostics', transaction := ?)", [handle, set]);
    return rows.map(([cell]) => String(cell));
  } finally {
    await engine.release(handle);
  }
}

const said = (row: DiagnosticRow): string => `${row.path.map(({ name, ordinal }) => `${name}#${ordinal}`).join('/')} ${row.datum}`;

test.each(FILES)('%s gives its diagnostics with their paths as the engine writes them, at the same places masked', async (path, url) => {
  const { blob, file, masked: maskedFile } = await opened(path, url);
  const masked = await maskedFile.repository.diagnostics();
  await file.unmask();
  const shown = await (await loaded(file)).repository.diagnostics();
  await file.close();
  const rows = shown.kind === 'read' ? shown.value : expect.unreachable(shown.reason);
  const places = (fact: typeof shown) => (fact.kind === 'read' ? fact.value.map(({ level, kind, place }) => ({ level, kind, place })) : fact.reason);
  expect([rows.map(said), places(masked)]).toEqual([await reported(blob, setOf(path)), places(shown)]);
});

// The values read_x12 gives the parts of `segment`, apart from the viewer: the component and simple rows, in order.
async function values(blob: Blob, segment: number): Promise<readonly string[]> {
  const handle = await engine.register(new Uint8Array(await blob.arrayBuffer()));
  try {
    const sql = "SELECT value FROM read_x12(?, table_name := 'elements') WHERE segment = ? AND kind IN ('simple', 'component') ORDER BY start";
    return (await engine.run(sql, [handle, segment])).rows.map(([cell]) => String(cell));
  } finally {
    await engine.release(handle);
  }
}

test.each(FILES)('%s decodes its first, middle and last segments with the values the engine gives, and the same structure masked', async (path, url) => {
  const { blob, file, masked } = await opened(path, url);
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

test("a 999's repeated CTX01 decodes once per repetition, and is one list in its table", async () => {
  const { file, masked } = await opened('contexts.999', contexts);
  expect(await masked.repository.segmentDetail(6)).toMatchObject({ kind: 'hidden', elements: [{ position: 1 }, { position: 1 }] });
  await file.unmask();
  const { repository } = await loaded(file);
  const detail = await repository.segmentDetail(6);
  if (detail.kind !== 'shown') return expect.unreachable(JSON.stringify(detail));
  expect([detail.line, detail.elements.map(({ position, components }) => [position, ...components.map(({ value }) => value)])]).toEqual([
    'CTX*CLM01:TESTCLAIM01^SVC02:TESTLINE02',
    [[1, 'CLM01', 'TESTCLAIM01'], [1, 'SVC02', 'TESTLINE02']],
  ]);
  const answer = await repository.freeQuery('SELECT business_unit_identifier_ctx01 AS contexts FROM "2100"').answer;
  if (answer.kind !== 'rows') return expect.unreachable(JSON.stringify(answer));
  expect(answer.columns[0]?.cells).toEqual({
    kind: 'read',
    value: [[{ ctx01_01: 'CLM01', ctx01_02: 'TESTCLAIM01' }, { ctx01_01: 'SVC02', ctx01_02: 'TESTLINE02' }]],
  });
  await file.close();
});
