// The in-memory adapters of Queries and FileRegistry, for tests and stories: fixed answers by SQL
// text, and registered bytes held in a map.
import { FileError, handleOf } from '../ports/files.ts';
import type { FileHandle, FileRegistry } from '../ports/files.ts';
import { QueryError } from '../ports/queries.ts';
import type { Queries, Rows, SqlValue } from '../ports/queries.ts';

/** The rows of one query, or a function of its bound values. */
export type Answer = Rows | ((params: readonly SqlValue[]) => Rows);

/** Answers each query whose text it was given, and refuses any other. */
export class FixedQueries implements Queries {
  readonly #answers: ReadonlyMap<string, Answer>;

  constructor(answers: Readonly<Record<string, Answer>>) {
    this.#answers = new Map(Object.entries(answers));
  }

  async run(sql: string, params: readonly SqlValue[]): Promise<Rows> {
    const answer = this.#answers.get(sql);
    if (answer === undefined) {
      const known = [...this.#answers.keys()].map((text) => JSON.stringify(text)).join(', ');
      throw new QueryError(sql, 'query-failed', `FixedQueries has no answer for this query; its answers are ${known}`);
    }
    return typeof answer === 'function' ? answer(params) : answer;
  }
}

/** Holds registered bytes by handle, `fixed-1.x12` and on, and refuses to release a handle it does not hold. */
export class FixedFiles implements FileRegistry {
  readonly #held = new Map<FileHandle, Uint8Array>();
  #made = 0;

  async register(bytes: Uint8Array): Promise<FileHandle> {
    const handle = handleOf(`fixed-${++this.#made}.x12`);
    this.#held.set(handle, bytes);
    return handle;
  }

  async release(handle: FileHandle): Promise<void> {
    if (!this.#held.delete(handle)) {
      throw new FileError('the file was not released', `no file is registered as ${handle}`, 'release each handle once');
    }
  }

  /** The handles registered and not released, in the order they were made. */
  held(): readonly FileHandle[] {
    return [...this.#held.keys()];
  }
}
