// The values a statement's text holds as SQL string literals, where a bound parameter cannot go: a
// view holds no parameter, so the file's handle and the mask's key are written into its definition.
import type { FileHandle } from '../ports/files.ts';
import type { MaskSecret } from '../ports/tables.ts';

// A literal is safe here because each value is checked to hold only letters, digits, dashes
// and dots, so no quote or backslash can end it or change what follows.
const HANDLE = /^[a-z0-9-]+\.x12$/;
const KEY = /^[0-9a-f]{32,}$/;
const TRANSACTION_SET = /^[0-9]{3}$/;
const GUIDE = /^[A-Z][A-Z0-9]{0,15}$/;

/** A value checked to be writable as a SQL string literal; only its static functions make one. */
export class SqlLiteral {
  readonly #text: string;

  private constructor(text: string) {
    this.#text = text;
  }

  /** The handle a FileRegistry made (a name of letters, digits and dashes, then `.x12`). */
  static handle(handle: FileHandle): SqlLiteral {
    if (!HANDLE.test(handle)) throw new RangeError(`the file's handle ${JSON.stringify(handle)} is not one a registry makes (letters, digits and dashes, then .x12) · register the file and use the handle it gives`);
    return new SqlLiteral(handle);
  }

  /** The mask's key as the engine takes it, its bytes in lowercase hex. */
  static key(secret: MaskSecret): SqlLiteral {
    if (!KEY.test(secret.sqlValue())) throw new RangeError('the mask key is not 16 or more bytes of lowercase hex · make the key with MaskKey.random()');
    return new SqlLiteral(secret.sqlValue());
  }

  /** A transaction set as the `file` table names it, such as 835. */
  static transactionSet(set: string): SqlLiteral {
    if (!TRANSACTION_SET.test(set)) throw new RangeError(`the transaction set ${JSON.stringify(set)} is not three digits · give the set the file table names`);
    return new SqlLiteral(set);
  }

  /** A guide as the `file` table names it, such as X221A1. */
  static guide(guide: string): SqlLiteral {
    if (!GUIDE.test(guide)) throw new RangeError(`the guide ${JSON.stringify(guide)} is not a letter and up to 15 letters and digits, uppercase · give the guide the file table names`);
    return new SqlLiteral(guide);
  }

  /** The value as a SQL string literal, quoted. */
  sql(): string {
    return `'${this.#text}'`;
  }

  toString(): string {
    return '[SQL literal]';
  }
}
