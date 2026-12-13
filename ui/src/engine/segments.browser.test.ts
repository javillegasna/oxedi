import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, engineUrls } from './host.ts';
import { MaskKey, SEGMENT_COUNT, readFile, readSegmentRows } from './file/index.ts';
import type { Mask, SegmentRow } from './file/index.ts';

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
const MASKED: Mask = { kind: 'masked', key: MaskKey.random() };
const SHOWN: Mask = { kind: 'shown' };
const numbers = (rows: readonly SegmentRow[]): number[] => rows.map(({ segment }) => segment);
const span = (first: number, length: number): number[] => Array.from({ length }, (_, at) => first + at);

test('the fixtures and samples are found', () => {
  expect(FILES.length).toBeGreaterThan(10);
});

test.each(READ)('%s reads its first and last segments shown and masked, and none past the end', async (_, url) => {
  const handle = await engine.register(new Uint8Array(await (await fetch(url)).arrayBuffer()));
  try {
    const count = await readFile(engine, SEGMENT_COUNT, handle, SHOWN);
    const last = Math.max(count - PAGE, 0);
    const first = await readSegmentRows(engine, handle, SHOWN, { first: 0, limit: PAGE });
    expect(numbers(first)).toEqual(span(0, Math.min(PAGE, count)));
    expect(first[0]).toMatchObject({ id: { kind: 'named', id: 'ISA' }, text: { kind: 'shown', text: expect.stringMatching(/^ISA/) } });
    const end = await readSegmentRows(engine, handle, SHOWN, { first: last, limit: PAGE });
    expect(numbers(end)).toEqual(span(last, count - last));
    const masked = await readSegmentRows(engine, handle, MASKED, { first: last, limit: PAGE });
    expect(masked).toEqual(end.map((row) => ({ ...row, text: { kind: 'hidden' } })));
    expect(await readSegmentRows(engine, handle, MASKED, { first: count, limit: PAGE })).toEqual([]);
  } finally {
    await engine.release(handle);
  }
});

test('a file that is not an interchange has its segments refused with the engine reason', async () => {
  const url = FILES.find(([path]) => path === NOT_AN_INTERCHANGE)?.[1] ?? expect.unreachable(`no ${NOT_AN_INTERCHANGE}`);
  const handle = await engine.register(new Uint8Array(await (await fetch(url)).arrayBuffer()));
  try {
    await expect(readSegmentRows(engine, handle, SHOWN, { first: 0, limit: PAGE })).rejects.toThrow('is not an X12 interchange');
  } finally {
    await engine.release(handle);
  }
});
