// The mask: a key made per viewer, held only in memory, that no string form of it reveals.

const KEY_BYTES = 32;
const HIDDEN = '[mask key]';

/** 32 random bytes read_835 hides patient data with, a MaskSecret; only `random` makes one. */
export class MaskKey {
  readonly #bytes: Uint8Array;

  private constructor(bytes: Uint8Array) {
    this.#bytes = bytes;
  }

  static random(): MaskKey {
    return new MaskKey(crypto.getRandomValues(new Uint8Array(KEY_BYTES)));
  }

  /** The key as read_835's `mask_key` takes it, 64 hex digits, to bind to a `?` of the query. */
  sqlValue(): string {
    return Array.from(this.#bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
  }

  toString(): string {
    return HIDDEN;
  }

  toJSON(): string {
    return HIDDEN;
  }
}

export type { Mask } from '../ports/tables.ts';
export type { MaskKind } from '../ports/repository.ts';
