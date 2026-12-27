// The FileTables port over SQL: the file's repository is a facade over one module per table, each
// built by one statement or, for a read table, read again at each call; adding one is a module and a line.
import type { FileHandle } from '../ports/files.ts';
import { QueryError } from '../ports/queries.ts';
import type { Queries } from '../ports/queries.ts';
import type { FreeQueries } from '../ports/free-queries.ts';
import { guardOf } from '../ports/repository.ts';
import type { Fact } from '../ports/repository.ts';
import type { Built, FileTables, Mask } from '../ports/tables.ts';
import { QueryViews } from './query-views.ts';
import { oneRow, readFile } from './reads.ts';
import { DIAGNOSTICS } from './tables/diagnostics.ts';
import { EDGES } from './tables/edges.ts';
import { ELEMENTS } from './tables/elements.ts';
import { FILE } from './tables/file.ts';
import { SEGMENTS } from './tables/segments.ts';
import { NO_SET, buildSql, dropSql, setNamed } from './tables/table.ts';
import type { Guard, Source, Table } from './tables/table.ts';

/** Builds a file's tables with `queries`, and drops the ones it holds. */
export class SqlFileTables implements FileTables {
  readonly #queries: Queries;
  readonly #free: FreeQueries;
  // The tables built and not dropped since, by name.
  readonly #held = new Set<string>();
  // The views a person's own SQL reads, of the file built last.
  #views: readonly QueryViews[] = [];

  constructor(queries: Queries, free: FreeQueries) {
    this.#queries = queries;
    this.#free = free;
  }

  async build(handle: FileHandle, mask: Mask, live: () => boolean): Promise<Built> {
    const guard = guardOf(live);
    const summary = await this.#open(FILE, { handle, mask, named: NO_SET }, guard);
    // The `file` table names the set and guide of the built-in the file is read with, the default one for a file
    // no built-in reads: so they always name one, and such a file keeps the engine's refusal.
    const source: Source = { handle, mask, named: setNamed(summary.transactionSet, summary.guide) };
    const segments = await this.#open(SEGMENTS, source, guard);
    const diagnostics = await this.#open(DIAGNOSTICS, source, guard);
    const edges = await this.#open(EDGES, source, guard);
    const delimiters = { element: summary.elementDelimiter, component: summary.componentDelimiter, terminator: summary.segmentTerminator };
    const elements = ELEMENTS.open({ handle, mask, queries: this.#queries, guard, delimiters });
    // A new build (another file, or the mask changed) drops the views of the one before.
    await this.#dropViews();
    const free = new QueryViews(this.#free, source, summary.specVersion, guard);
    this.#views = [free];
    return {
      facts: { summary, segments: segments.count, diagnostics: diagnostics.count },
      repository: {
        segments: segments.rows,
        loops: edges.loops,
        segmentDetail: elements.detail,
        segmentDetails: elements.details,
        diagnostics: diagnostics.rows,
        freeQuery: (statement) => free.freeQuery(statement),
        schema: () => free.schema(),
      },
    };
  }

  async drop(): Promise<void> {
    for (const name of this.#held) await this.#drop(name);
    await this.#dropViews();
  }

  async #dropViews(): Promise<void> {
    for (const views of this.#views) await views.drop();
    this.#views = [];
  }

  async #open<T>(table: Table<T>, source: Source, guard: Guard): Promise<T> {
    const count = await this.#build(table, source);
    return table.open({ count, queries: this.#queries, mask: source.mask.kind, guard });
  }

  // A build answers with the rows it wrote, which is the table's count; a refused table is dropped,
  // so that no table of a file read before is read as this one's.
  async #build(table: Table<unknown>, { handle, mask, named }: Source): Promise<Fact<number>> {
    const built = oneRow(`${table.name} build`, buildSql(table, mask.kind, named), (row) => row.count('Count'));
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
