import { expect, test } from 'vitest';
import { FileSession } from './session.ts';
import type { FileState } from './states.ts';
import { FileError } from '../ports/files.ts';
import type { FileHandle } from '../ports/files.ts';
import { FixedFiles, FixedQueries } from '../memory/fixed.ts';
import { freeOver } from '../memory/free.ts';
import type { Rows, SqlValue } from '../ports/queries.ts';
import { DIAGNOSTICS } from './tables/diagnostics.ts';
import { EDGES } from './tables/edges.ts';
import { FILE, FILE_SUMMARY } from './tables/file.ts';
import { SEGMENTS, SEGMENT_ROWS_SQL } from './tables/segments.ts';
import { NO_SET, buildSql, dropSql, setNamed } from './tables/table.ts';
import { SqlFileTables } from './sql-tables.ts';
import type { LoadedFile } from '../ports/repository.ts';

const SUMMARY: Rows = {
  columns: ['spec_version', 'transaction_set', 'segments', 'bytes', 'element', 'component', 'segment', 'repetition', 'guide'],
  rows: [['5010', '835', 62n, 1597n, '*', ':', '~', '^', 'X221A1']],
};
const BYTES = new Blob(['ISA']);
const settle = () => new Promise((done) => setTimeout(done));

// A registry whose every release fails, as one does after the engine stopped.
class StoppedFiles extends FixedFiles {
  override async release(handle: FileHandle): Promise<void> {
    throw new FileError('the file was not released from the engine', `the engine is stopped, holding ${handle}`, 'start it again');
  }
}

// Each statement as its kind, the table it names and how many values it bound.
const said = (sql: string, params: readonly SqlValue[]): string => `${sql.split(' ')[0]} ${/oxedi_\w+/.exec(sql)?.[0]} ${params.length}`;

// Answers every statement of an 835 under either mask, but no build unless `built` and no drop unless `dropped`.
function session(files = new FixedFiles(), built = true, dropped = true) {
  const ran: string[] = [];
  const none: Rows = { columns: [], rows: [] };
  const tables = [FILE, SEGMENTS, DIAGNOSTICS, EDGES].flatMap((table) => [
    ...(dropped ? [[dropSql(table.name), none]] : []),
    ...(built ? (['shown', 'masked'] as const).map((mask) => [buildSql(table, mask, table === FILE ? NO_SET : setNamed('835', 'X221A1')), { columns: ['Count'], rows: [[1n]] }]) : []),
  ]);
  const answers = Object.fromEntries([
    ...tables,
    [FILE_SUMMARY.sql, SUMMARY],
    [SEGMENT_ROWS_SQL, { columns: ['segment', 'id', 'raw'], rows: [[0n, 'ISA', new TextEncoder().encode('ISA*00~')]] }],
  ]);
  const fixed = new FixedQueries(answers);
  const queries = { run: (sql: string, params: readonly SqlValue[]) => (ran.push(said(sql, params)), fixed.run(sql, params)) };
  const failures: Error[] = [];
  const file = new FileSession(files, new SqlFileTables(queries, freeOver(queries)), (error) => failures.push(error));
  const states: FileState[] = [];
  file.subscribe((state) => states.push(state));
  const loaded = (): LoadedFile => {
    const last = states.at(-1);
    return last?.kind === 'loaded' ? last.file : expect.unreachable(`not loaded: ${JSON.stringify(last)}`);
  };
  return { file, files, ran, states, failures, loaded, kinds: () => states.map((state) => `${state.kind}:${state.mask}`) };
}

const DROPS = ['DROP oxedi_file 0', 'DROP oxedi_segments 0', 'DROP oxedi_diagnostics 0', 'DROP oxedi_edges 0'];
const builds = (bound: number) => [`CREATE oxedi_file ${bound}`, 'SELECT oxedi_file 0', `CREATE oxedi_segments ${bound}`, `CREATE oxedi_diagnostics ${bound}`, `CREATE oxedi_edges ${bound}`];

test('a file builds its tables masked, builds them again from its handle when the mask changes, and drops them on close', async () => {
  const { file, files, ran, states, failures, kinds } = session();
  await file.open('a.835', BYTES);
  const read = (value: number) => ({ kind: 'read', value });
  expect(states.at(-1)).toMatchObject({ kind: 'loaded', name: 'a.835', size: 3, file: { mask: 'masked', facts: { segments: read(1), diagnostics: read(1) } } });
  await file.unmask();
  expect(files.held()).toEqual(['fixed-1.x12']);
  await file.close();
  expect(ran).toEqual([...builds(2), ...builds(1), ...DROPS]);
  expect([files.held(), failures]).toEqual([[], []]);
  expect(kinds()).toEqual(['empty:masked', 'loading:masked', 'loaded:masked', 'loading:shown', 'loaded:shown', 'empty:shown']);
});

test('opening another file releases the one loaded, and a load that fails releases its own', async () => {
  const { file, files, states } = session();
  await file.open('a.835', BYTES);
  await file.open('b.835', BYTES);
  expect(files.held()).toEqual(['fixed-2.x12']);
  const broken = session(files, false);
  await broken.file.open('c.835', BYTES);
  expect(files.held()).toEqual(['fixed-2.x12']);
  expect(broken.states.at(-1)).toEqual({ kind: 'failed', mask: 'masked', message: expect.stringMatching(/^FixedQueries has no answer for this query/) });
  expect(states.at(-1)).toMatchObject({ kind: 'loaded', name: 'b.835' });
});

test('a close while loading leaves the load stale, its tables dropped after it built them and its handle released when it lands', async () => {
  const { file, files, ran, kinds } = session();
  const opened = file.open('a.835', BYTES);
  await file.close();
  await opened;
  await settle();
  expect([files.held(), kinds()]).toEqual([[], ['empty:masked', 'loading:masked', 'empty:masked']]);
  expect(ran).toEqual([...builds(2), ...DROPS]);
});

test('a second file opened over a load that runs builds after it, so its tables are the ones left', async () => {
  const { file, ran, states } = session();
  const first = file.open('a.835', BYTES);
  await file.open('b.835', BYTES);
  await first;
  expect(states.at(-1)).toMatchObject({ kind: 'loaded', name: 'b.835' });
  expect(ran).toEqual([...builds(2), ...DROPS, ...builds(2)]);
});

test('a build that fails drops the tables it built, none when it built none, and a drop that fails ends in the sink', async () => {
  const { file, ran, states } = session(new FixedFiles(), false);
  await file.open('a.835', BYTES);
  expect(states.at(-1)).toMatchObject({ kind: 'failed', message: expect.stringMatching(/^FixedQueries has no answer/) });
  expect(ran).toEqual(['CREATE oxedi_file 2']);
  const undropped = session(new FixedFiles(), true, false);
  await undropped.file.close();
  await undropped.file.open('b.835', BYTES);
  await undropped.file.close();
  expect(undropped.failures.map(String)).toEqual([expect.stringMatching(/^QueryError: FixedQueries has no answer for this query/)]);
});

test('a release that fails ends in the sink: on close, on a stale landing and after a failed read', async () => {
  const { file, failures } = session(new StoppedFiles());
  await file.open('a.835', BYTES);
  await file.close();
  const opened = file.open('b.835', BYTES);
  await file.close();
  await opened;
  await settle();
  const broken = session(new StoppedFiles(), false);
  await broken.file.open('c.835', BYTES);
  expect(broken.states.at(-1)).toMatchObject({ kind: 'failed', message: expect.stringMatching(/^FixedQueries has no answer/) });
  const released = (handle: string) => `the file was not released from the engine: the engine is stopped, holding ${handle} · start it again`;
  expect([...failures, ...broken.failures].map(String)).toEqual(
    ['fixed-1.x12', 'fixed-2.x12', 'fixed-1.x12'].map((handle) => `FileError: ${released(handle)}`),
  );
});

test('a release that rejects with something other than an Error reaches the sink as one, naming what was released', async () => {
  class Rejecting extends FixedFiles {
    override release(): Promise<void> {
      return Promise.reject('worker gone');
    }
  }
  const { file, failures } = session(new Rejecting());
  await file.open('a.835', BYTES);
  await file.close();
  expect(failures.map(String)).toEqual([
    'ReleaseError: a file registered with the engine was not released: worker gone · reload the page, and report it when it persists',
  ]);
});

test('the loaded file reads under its mask, and its repository refuses once the mask changed or the file closed', async () => {
  const { file, loaded } = session();
  const range = { first: 0, limit: 1 };
  await file.open('a.835', BYTES);
  const masked = loaded();
  expect((await masked.repository.segments(range)).map(({ text }) => text)).toEqual([{ kind: 'hidden' }]);
  await file.unmask();
  const shown = loaded();
  expect((await shown.repository.segments(range)).map(({ text }) => text)).toEqual([{ kind: 'shown', text: 'ISA*00~' }]);
  const stale = 'the segments were not read: the file was closed or its mask changed since this repository was handed out';
  await expect(masked.repository.segments(range)).rejects.toThrow(stale);
  const asked = shown.repository.segments(range);
  await file.close();
  await expect(asked).rejects.toThrow(stale);
});

test('the loaded file is one object for its load: a stale landing, a no-op event or a new subscriber gets the same one', async () => {
  const { file, loaded, kinds } = session();
  const first = file.open('a.835', BYTES);
  await file.open('b.835', BYTES);
  await first;
  await settle();
  const held = loaded();
  await file.cancel();
  await file.confirm();
  const later: FileState[] = [];
  file.subscribe((state) => later.push(state));
  expect(kinds()).toEqual(['empty:masked', 'loading:masked', 'loading:masked', 'loaded:masked']);
  expect(later.map((state) => state.kind === 'loaded' && state.file === held)).toEqual([true]);
});
