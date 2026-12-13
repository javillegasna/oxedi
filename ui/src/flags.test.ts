import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from 'vitest';
import { flagDefines } from '../build-flags.ts';
import file from './flags.json';

const SRC = new URL('.', import.meta.url).pathname;
const sources = (dir: string): string[] =>
  readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return sources(path);
    return /\.ts$/.test(entry.name) && !/\.(test|stories)\.ts$/.test(entry.name) && entry.name !== 'flags.ts' ? [readFileSync(path, 'utf8')] : [];
  });

test('every flag is true or false, and the build defines each as a constant in camel case', () => {
  expect(Object.values(file).every((value) => typeof value === 'boolean')).toBe(true);
  expect(Object.keys(flagDefines())).toEqual(Object.keys(file).map((name) => `__OXEDI_FLAG__.${name.replace(/-([a-z0-9])/g, (_, letter: string) => letter.toUpperCase())}`));
});

test('every flag is read by a cut point; a flag nobody reads is removed with the feature it gated', () => {
  const code = sources(SRC).join('\n');
  expect(Object.keys(flagDefines()).filter((constant) => !code.includes(constant))).toEqual([]);
});
