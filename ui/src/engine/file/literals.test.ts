import { expect, test } from 'vitest';
import { handleOf } from '../ports/files.ts';
import { SqlLiteral } from './literals.ts';
import { MaskKey } from './mask.ts';

test("a handle a registry makes and the key's hex are written as quoted literals, and no string form reveals them", () => {
  const key = MaskKey.random();
  expect(SqlLiteral.handle(handleOf('3f2a9c1e-0b7d-4e2a-9c1d-7a8b9c0d1e2f.x12')).sql()).toBe("'3f2a9c1e-0b7d-4e2a-9c1d-7a8b9c0d1e2f.x12'");
  expect(SqlLiteral.key(key).sql()).toBe(`'${key.sqlValue()}'`);
  expect(String(SqlLiteral.key(key))).toBe('[SQL literal]');
});

test.each(["a.x12' OR 1=1 --", 'A B.x12', 'file.835'])('a handle of another shape, %s, is refused with what to do', (handle) => {
  expect(() => SqlLiteral.handle(handleOf(handle))).toThrow(/is not one a registry makes \(letters, digits and dashes, then \.x12\) · register the file/);
});

test('a transaction set of three digits is written quoted, and any other text is refused with what to do', () => {
  expect(SqlLiteral.transactionSet('837').sql()).toBe("'837'");
  for (const set of ['', '83', "837'", "837', mask_key := 'x"]) {
    expect(() => SqlLiteral.transactionSet(set)).toThrow(`the transaction set ${JSON.stringify(set)} is not three digits · give the set the file table names`);
  }
});

test('a guide is written quoted, and any other text is refused with what to do', () => {
  expect(SqlLiteral.guide('X222A1').sql()).toBe("'X222A1'");
  for (const guide of ['', 'x222a1', '222', "X222A1'"]) {
    expect(() => SqlLiteral.guide(guide)).toThrow('uppercase · give the guide the file table names');
  }
});

test('a key that is not lowercase hex is refused', () => {
  expect(() => SqlLiteral.key({ sqlValue: () => "ab'cd" })).toThrow('the mask key is not 16 or more bytes of lowercase hex · make the key with MaskKey.random()');
});
