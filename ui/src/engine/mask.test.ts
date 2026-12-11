import { expect, test } from 'vitest';
import { MaskKey } from './mask.ts';

test('a mask key is 32 random bytes that SQL gets as hex and no string form reveals', () => {
  const key = MaskKey.random();
  const hex = key.sqlValue();
  expect(hex).toMatch(/^[0-9a-f]{64}$/);
  expect(MaskKey.random().sqlValue()).not.toBe(hex);
  for (const shown of [String(key), `${key}`, JSON.stringify(key), JSON.stringify({ key })]) {
    expect(shown).not.toContain(hex);
    expect(shown).toContain('[mask key]');
  }
  expect(Object.keys(key)).toEqual([]);
});
