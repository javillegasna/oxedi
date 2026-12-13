import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from './host.ts';
import type { FileState, LoadedFile, LoopRow } from './index.ts';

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
// read_835 reads the structure of an 835 only; an 837's loops are refused with its reason.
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
  const file = new FileSession(engine, new SqlFileTables(engine), failed);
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
