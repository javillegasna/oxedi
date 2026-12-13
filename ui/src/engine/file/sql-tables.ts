// The file's tables over SQL: a facade over one module per table, each built by one statement; the
// facade names each table once, so adding one is a module and a line.
import type { FileHandle } from '../ports/files.ts';
import { QueryError } from '../ports/queries.ts';
import type { Queries } from '../ports/queries.ts';
import type { Mask } from './mask.ts';
import { oneRow, readFile } from './reads.ts';
import type { Fact, FileFacts } from './reads.ts';
import { DIAGNOSTICS } from './tables/diagnostics.ts';
import { FILE } from './tables/file.ts';
import { SEGMENTS } from './tables/segments.ts';
import { buildSql, dropSql } from './tables/table.ts';
import type { Table } from './tables/table.ts';

/** Builds a file's tables with `queries`, and drops the ones it holds. */
export class SqlFileTables {
  readonly #queries: Queries;
  // The tables built and not dropped since, by name.
  readonly #held = new Set<string>();

  constructor(queries: Queries) {
    this.#queries = queries;
  }

  /** Builds the tables of `handle` under `mask`, replacing any built before, and reads the facts from them. */
  async build(handle: FileHandle, mask: Mask): Promise<FileFacts> {
    const summary = await this.#open(FILE, handle, mask);
    const segments = await this.#open(SEGMENTS, handle, mask);
    const diagnostics = await this.#open(DIAGNOSTICS, handle, mask);
    return { summary, segments, diagnostics };
  }

  /** Drops every table it built; with none built it does nothing. */

  async drop(): Promise<void> {
    for (const name of this.#held) await this.#drop(name);
  }

  async #open<T>(table: Table<T>, handle: FileHandle, mask: Mask): Promise<T> {
    const count = await this.#build(table, handle, mask);
    return table.open({ count, queries: this.#queries });
  }

  // A build answers with the rows it wrote, which is the table's count; a refused table is dropped,
  // so that no table of a file read before is read as this one's.
  async #build(table: Table<unknown>, handle: FileHandle, mask: Mask): Promise<Fact<number>> {
    const built = oneRow(`${table.name} build`, buildSql(table, mask.kind), (row) => row.count('Count'));
    try {
      const value = await readFile(this.#queries, built, mask.kind === 'masked' ? [handle, mask.key.sqlValue()] : [handle]);
      this.#held.add(table.name);
      return { kind: 'read', value };
    } catch (error) {
      if (!(error instanceof QueryError && error.failure === 'data-refused' && table.refused === 'unavailable')) throw error;
      if (this.#held.has(table.name)) await this.#drop(table.name);
      return { kind: 'unavailable', reason: error.reason };
    }
  }

  async #drop(name: string): Promise<void> {
    await this.#queries.run(dropSql(name), []);
    this.#held.delete(name);
  }
}
