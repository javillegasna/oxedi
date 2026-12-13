import { expect, test } from 'vitest';
import { FileSession } from './session.ts';
import type { FileState } from './states.ts';
import { FileError } from '../ports/files.ts';
import type { FileHandle } from '../ports/files.ts';
import { FixedFiles, FixedQueries } from '../memory/fixed.ts';
import type { Rows, SqlValue } from '../ports/queries.ts';
import { DIAGNOSTIC_COUNT, FILE_SUMMARY, SEGMENT_COUNT } from './reads.ts';
import { SEGMENT_ROWS_SQL } from './segment-rows.ts';

const SUMMARY: Rows = {
  columns: ['spec_version', 'transaction_set', 'segments', 'bytes', 'element', 'component', 'segment', 'repetition'],
  rows: [['5010', '835', 62n, 1597n, '*', ':', '~', '^']],
};
const FILE = new Blob(['ISA']);
const settle = () => new Promise((done) => setTimeout(done));

// A registry whose every release fails, as one does after the engine stopped.
class StoppedFiles extends FixedFiles {
  override async release(handle: FileHandle): Promise<void> {
    throw new FileError('the file was not released from the engine', `the engine is stopped, holding ${handle}`, 'start it again');
  }
}

function session(files = new FixedFiles(), answered = true) {
  const bound: (readonly SqlValue[])[] = [];
  const answer = (rows: Rows) => (params: readonly SqlValue[]) => (bound.push(params), rows);
  const answers = Object.fromEntries(
    (['shown', 'masked'] as const).flatMap((mask) => [
      [FILE_SUMMARY.sql[mask], answer(SUMMARY)],
      [SEGMENT_COUNT.sql[mask], answer({ columns: ['count'], rows: [[63n]] })],
      [DIAGNOSTIC_COUNT.sql[mask], answer({ columns: ['count'], rows: [[0n]] })],
    ]),
  );
  answers[SEGMENT_ROWS_SQL.shown] = answer({ columns: ['segment', 'id', 'raw'], rows: [[0n, 'ISA', new TextEncoder().encode('ISA*00~')]] });
  answers[SEGMENT_ROWS_SQL.masked] = answer({ columns: ['segment', 'id'], rows: [[0n, 'ISA']] });
  const failures: Error[] = [];
  const file = new FileSession(files, new FixedQueries(answered ? answers : {}), (error) => failures.push(error));
  const states: FileState[] = [];
  file.subscribe((state) => states.push(state));
  return { file, files, bound, states, failures, kinds: () => states.map((state) => `${state.kind}:${state.mask}`) };
}

test('a file loads masked, reads again from its handle when the mask changes, and is released on close', async () => {
  const { file, files, bound, states, failures, kinds } = session();
  await file.open('a.835', FILE);
  const read = (value: number) => ({ kind: 'read', value });
  expect(states.at(-1)).toMatchObject({ kind: 'loaded', name: 'a.835', size: 3, facts: { segments: read(63), diagnostics: read(0) } });
  await file.unmask();
  expect(files.held()).toEqual(['fixed-1.x12']);
  expect(bound.map((params) => params.length)).toEqual([2, 2, 2, 1, 1, 1]);
  await file.close();
  expect([files.held(), failures]).toEqual([[], []]);
  expect(kinds()).toEqual(['empty:masked', 'loading:masked', 'loaded:masked', 'loading:shown', 'loaded:shown', 'empty:shown']);
});

test('opening another file releases the one loaded, and a load that fails releases its own', async () => {
  const { file, files, states } = session();
  await file.open('a.835', FILE);
  await file.open('b.835', FILE);
  expect(files.held()).toEqual(['fixed-2.x12']);
  const broken = session(files, false);
  await broken.file.open('c.835', FILE);
  expect(files.held()).toEqual(['fixed-2.x12']);
  expect(broken.states.at(-1)).toEqual({ kind: 'failed', mask: 'masked', message: expect.stringMatching(/^FixedQueries has no answer for this query/) });
  expect(states.at(-1)).toMatchObject({ kind: 'loaded', name: 'b.835' });
});

test('a close while loading leaves the load stale, and its handle is released when it lands', async () => {
  const { file, files, kinds } = session();
  const opened = file.open('a.835', FILE);
  await file.close();
  await opened;
  await settle();
  expect([files.held(), kinds()]).toEqual([[], ['empty:masked', 'loading:masked', 'empty:masked']]);
});

test('a release that fails ends in the sink: on close, on a stale landing and after a failed read', async () => {
  const { file, failures } = session(new StoppedFiles());
  await file.open('a.835', FILE);
  await file.close();
  const opened = file.open('b.835', FILE);
  await file.close();
  await opened;
  await settle();
  const broken = session(new StoppedFiles(), false);
  await broken.file.open('c.835', FILE);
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
  await file.open('a.835', FILE);
  await file.close();
  expect(failures.map(String)).toEqual([
    'ReleaseError: a file registered with the engine was not released: worker gone · reload the page, and report it when it persists',
  ]);
});

test('the segments are read from the loaded file with its mask, and refused while none is loaded', async () => {
  const { file } = session();
  const range = { first: 0, limit: 1 };
  await expect(file.segments(range)).rejects.toThrow('the segments were not read: the file is empty · open a file and wait for it to load');
  await file.open('a.835', FILE);
  expect((await file.segments(range)).map(({ text }) => text)).toEqual([{ kind: 'hidden' }]);
  await file.unmask();
  expect((await file.segments(range)).map(({ text }) => text)).toEqual([{ kind: 'shown', text: 'ISA*00~' }]);
});
