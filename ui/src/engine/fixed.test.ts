import { expect, test } from 'vitest';
import { FixedFiles, FixedQueries } from './fixed.ts';

const ONE = { columns: ['n'], rows: [[1]] };

test('FixedQueries answers by SQL text, binds values through a function, and refuses the rest', async () => {
  const queries = new FixedQueries({ 'SELECT 1': ONE, 'SELECT ?': (params) => ({ columns: ['v'], rows: [params] }) });
  await expect(queries.run('SELECT 1', [])).resolves.toBe(ONE);
  await expect(queries.run('SELECT ?', ['x'])).resolves.toEqual({ columns: ['v'], rows: [['x']] });
  await expect(queries.run('SELECT 2', [])).rejects.toThrow(
    'FixedQueries has no answer for this query; its answers are "SELECT 1", "SELECT ?" · query "SELECT 2" · correct the query',
  );
});

test('FixedFiles hands out a handle per file, holds it until it is released, and refuses a second release', async () => {
  const files = new FixedFiles();
  const first = await files.register(new Uint8Array([1]));
  const second = await files.register(new Uint8Array([2]));
  expect([first, second]).toEqual(['fixed-1.x12', 'fixed-2.x12']);
  await files.release(first);
  expect(files.held()).toEqual([second]);
  await expect(files.release(first)).rejects.toThrow(
    'the file was not released: no file is registered as fixed-1.x12 · release each handle once',
  );
});
