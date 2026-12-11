import { expect, test } from 'vitest';
import { FixedQueries } from './fixed.ts';

const ONE = { columns: ['n'], rows: [[1]] };

test('FixedQueries answers by SQL text, binds values through a function, and refuses the rest', async () => {
  const queries = new FixedQueries({ 'SELECT 1': ONE, 'SELECT ?': (params) => ({ columns: ['v'], rows: [params] }) });
  await expect(queries.run('SELECT 1', [])).resolves.toBe(ONE);
  await expect(queries.run('SELECT ?', ['x'])).resolves.toEqual({ columns: ['v'], rows: [['x']] });
  await expect(queries.run('SELECT 2', [])).rejects.toThrow(
    'FixedQueries has no answer for this query · query "SELECT 2" · add it to the answers, which hold "SELECT 1", "SELECT ?"',
  );
});
