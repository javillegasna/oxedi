import { describe, expect, test } from 'vitest';
import { EngineBaseError, engineUrls } from './base.ts';

const PAGE = 'https://viewer.test/app/index.html';

describe('engineUrls', () => {
  test('lays the engine out under a same-origin folder', () => {
    expect(engineUrls('/engine/', PAGE)).toEqual({
      worker: 'https://viewer.test/engine/duckdb/duckdb-browser-base.worker.js',
      wasm: 'https://viewer.test/engine/duckdb/duckdb-base.wasm',
      extensions: 'https://viewer.test/engine/extensions',
    });
    expect(engineUrls('vendor/', PAGE).wasm).toBe('https://viewer.test/app/vendor/duckdb/duckdb-base.wasm');
  });

  test.each([
    ['', 'empty', 'engine-base "" is empty · give it a value: the same-origin path that serves the engine, such as /engine/'],
    ['http://[::1', 'malformed', 'engine-base "http://[::1" is not a URL · write the same-origin path that serves the engine, such as /engine/'],
    [
      'https://cdn.test/engine/',
      'cross-origin',
      'engine-base "https://cdn.test/engine/" is on https://cdn.test, not on this page\'s https://viewer.test · write the same-origin path that serves the engine, such as /engine/',
    ],
    ['/engine', 'not-a-folder', 'engine-base "/engine" is not a folder: it must end with / and hold no query or fragment · write /engine/'],
    ['/engine/?v=1', 'not-a-folder', 'engine-base "/engine/?v=1" is not a folder: it must end with / and hold no query or fragment · write /engine/'],
  ])('refuses %j as %s', (value, problem, message) => {
    expect(() => engineUrls(value, PAGE)).toThrow(EngineBaseError);
    expect(() => engineUrls(value, PAGE)).toThrow(expect.objectContaining({ problem, value, message }));
  });
});
