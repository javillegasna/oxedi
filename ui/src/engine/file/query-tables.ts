// The tables a person's own SQL reads: every table read_835 gives for the loaded file, built under the
// mask as temporary tables of the free connection under their plain names, on the first call that needs
// them, so the file's internal handle is never something a person types.
import { QueryError } from '../ports/queries.ts';
import type { Queries, Rows } from '../ports/queries.ts';
import { ROW_CAP } from '../ports/free-queries.ts';
import type { FreeQueries, QueryAnswer, RunningQuery, Schema, SchemaTable, UnavailableTable } from '../ports/free-queries.ts';
import type { FileHandle } from '../ports/files.ts';
import type { Mask } from '../ports/tables.ts';
import { RowReader } from './reads.ts';
import { buildSql } from './tables/table.ts';
import type { Guard } from './tables/table.ts';

// read_835's tables for a version, in the order oxedi_schema lists them.
const TABLES_SQL = `SELECT table_name FROM (SELECT table_name, row_number() OVER () AS ordinal FROM oxedi_schema(version := ?)) AS listed GROUP BY table_name ORDER BY min(ordinal)`;
// Every temporary table of the free connection, the person's own included, with its columns in order.
const SCHEMA_SQL = `SELECT t.table_name, t.estimated_size, c.column_name, c.data_type FROM duckdb_tables() AS t JOIN duckdb_columns() AS c USING (database_name, schema_name, table_name) WHERE t.temporary ORDER BY t.table_name, c.column_index`;
// A name the engine gives is written into the statement, so only a plain lowercase name is.
const PLAIN = /^[a-z][a-z0-9_]*$/;

/** The free connection's view of `queries` for the engine's own statements. */
const freeRunner = (free: FreeQueries): Queries => ({ run: (sql, params) => free.runFree(sql, params) });

/** The schema of `rows` read from SCHEMA_SQL: one table per name, its columns in order. */
export function schemaOf({ columns, rows }: Rows, unavailable: readonly UnavailableTable[]): Schema {
  const tables = new Map<string, { rows: number; columns: { name: string; type: string }[] }>();
  for (const cells of rows) {
    const row = new RowReader('the schema', columns, cells);
    const name = row.text('table_name');
    const table = tables.get(name) ?? { rows: row.count('estimated_size'), columns: [] };
    table.columns.push({ name: row.text('column_name'), type: row.text('data_type') });
    tables.set(name, table);
  }
  return { tables: [...tables].map(([name, table]): SchemaTable => ({ name, ...table })), unavailable };
}

/** The query tables of one built file, under its mask; `guard` refuses every call once the file is not current. */
export class QueryTables {
  readonly #free: FreeQueries;
  readonly #runner: Queries;
  readonly #handle: FileHandle;
  readonly #mask: Mask;
  readonly #version: string;
  readonly #guard: Guard;
  readonly #built = new Set<string>();
  #building: Promise<readonly UnavailableTable[]> | undefined;

  constructor(free: FreeQueries, handle: FileHandle, mask: Mask, version: string, guard: Guard) {
    this.#free = free;
    this.#runner = freeRunner(free);
    this.#handle = handle;
    this.#mask = mask;
    this.#version = version;
    this.#guard = guard;
  }

  async schema(): Promise<Schema> {
    this.#guard('the tables were not listed');
    const unavailable = await this.#ready();
    const schema = schemaOf(await this.#runner.run(SCHEMA_SQL, []), unavailable);
    this.#guard('the tables were not listed');
    return schema;
  }

  freeQuery(statement: string): RunningQuery {
    this.#guard('the statement was not run');
    let cancelled = false;
    let running: RunningQuery = { answer: Promise.resolve<QueryAnswer>({ kind: 'cancelled' }), cancel: () => undefined };
    const answer = this.#ready().then(async (): Promise<QueryAnswer> => {
      if (cancelled) return { kind: 'cancelled' };
      running = this.#free.send(statement, ROW_CAP);
      return running.answer;
    });
    return {
      answer,
      cancel: () => {
        cancelled = true;
        running.cancel();
      },
    };
  }

  /** Drops the tables built, once a build in progress ends. */
  async drop(): Promise<void> {
    await this.#building?.catch(() => []);
    for (const name of this.#built) await this.#runner.run(`DROP TABLE IF EXISTS temp."${name}"`, []);
    this.#built.clear();
  }

  #ready(): Promise<readonly UnavailableTable[]> {
    this.#building ??= this.#build();
    return this.#building;
  }

  async #build(): Promise<readonly UnavailableTable[]> {
    const listed = await this.#runner.run(TABLES_SQL, [this.#version]);
    const names = listed.rows.map((cells) => new RowReader('the tables of read_835', listed.columns, cells).text('table_name'));
    const unavailable: UnavailableTable[] = [];
    for (const name of names) {
      const refusal = await this.#buildOne(name);
      if (refusal.kind === 'refused') unavailable.push({ name, reason: refusal.reason });
    }
    return unavailable;
  }

  // A table the engine refuses for this file (another transaction set's) is listed with the reason.
  async #buildOne(name: string): Promise<{ readonly kind: 'built' } | { readonly kind: 'refused'; readonly reason: string }> {
    if (!PLAIN.test(name)) return { kind: 'refused', reason: `the engine names it ${JSON.stringify(name)}, which is not a plain lowercase name` };
    const params = this.#mask.kind === 'masked' ? [this.#handle, this.#mask.key.sqlValue()] : [this.#handle];
    try {
      await this.#runner.run(buildSql({ name: `"${name}"`, from: name }, this.#mask.kind), params);
      this.#built.add(name);
      return { kind: 'built' };
    } catch (error) {
      if (error instanceof QueryError && error.failure === 'data-refused') return { kind: 'refused', reason: error.reason };
      throw error;
    }
  }
}
