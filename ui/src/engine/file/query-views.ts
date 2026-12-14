// The names a person's own SQL reads: every table read_835 gives for the loaded file, as a temporary
// view of the free connection under its plain name, so nothing is built and each statement reads the
// file; the file's internal handle is never something a person types.
import { QueryError } from '../ports/queries.ts';
import type { Queries, Rows } from '../ports/queries.ts';
import { ROW_CAP } from '../ports/free-queries.ts';
import type { FreeQueries, QueryAnswer, RowCount, RunningQuery, Schema, SchemaTable, UnavailableTable } from '../ports/free-queries.ts';
import type { FileHandle } from '../ports/files.ts';
import type { Mask } from '../ports/tables.ts';
import { SqlLiteral } from './literals.ts';
import { RowReader } from './reads.ts';
import type { Guard } from './tables/table.ts';

// read_835's tables for a version, in the order oxedi_schema lists them.
const TABLES_SQL = `SELECT table_name FROM (SELECT table_name, row_number() OVER () AS ordinal FROM oxedi_schema(version := ?)) AS listed GROUP BY table_name ORDER BY min(ordinal)`;
// Every temporary table and view of the free connection, the person's own included, with its columns
// in order; a view has no estimated size, so its count is NULL.
const SCHEMA_SQL = `SELECT c.table_name, c.column_name, c.data_type, t.estimated_size FROM duckdb_columns() AS c LEFT JOIN duckdb_tables() AS t USING (database_name, schema_name, table_name) WHERE c.database_name = 'temp' ORDER BY c.table_name, c.column_index`;
// A name the engine gives is written into the statement, so only a plain lowercase name is.
const PLAIN = /^[a-z][a-z0-9_]*$/;
// read_835's table of every spec table at once, one field each.
const ALL = '*';

/** read_835 over the file's table `name` (a plain name, or `*`), under the mask, with its values as literals. */
export function readOf(name: string, handle: FileHandle, mask: Mask): string {
  const masking = mask.kind === 'masked' ? `, mask_key := ${SqlLiteral.key(mask.key).sql()}` : '';
  return `read_835(${SqlLiteral.handle(handle).sql()}, table_name := '${name}'${masking})`;
}

/** The statement that makes the view `name` over read_835's table of that name for the file, under the mask. */
export const viewSql = (name: string, handle: FileHandle, mask: Mask): string => `CREATE OR REPLACE TEMP VIEW "${name}" AS SELECT * FROM ${readOf(name, handle, mask)}`;

type Readable = { readonly kind: 'readable' } | { readonly kind: 'refused'; readonly reason: string };

const countOf = (size: number | null): RowCount => (size === null ? { kind: 'none' } : { kind: 'count', rows: size });

/** The schema of `rows` read from SCHEMA_SQL: one entry per name, its columns in order. */
export function schemaOf({ columns, rows }: Rows, unavailable: readonly UnavailableTable[]): Schema {
  const tables = new Map<string, { rows: RowCount; columns: { name: string; type: string }[] }>();
  for (const cells of rows) {
    const row = new RowReader('the schema', columns, cells);
    const name = row.text('table_name');
    const table = tables.get(name) ?? { rows: countOf(row.countOrNull('estimated_size')), columns: [] };
    table.columns.push({ name: row.text('column_name'), type: row.text('data_type') });
    tables.set(name, table);
  }
  return { tables: [...tables].map(([name, table]): SchemaTable => ({ name, ...table })), unavailable };
}

/** The views of one loaded file, under its mask; `guard` refuses every call once the file is not current. */
export class QueryViews {
  readonly #free: FreeQueries;
  readonly #runner: Queries;
  readonly #handle: FileHandle;
  readonly #mask: Mask;
  readonly #version: string;
  readonly #guard: Guard;
  readonly #made = new Set<string>();
  #making: Promise<readonly UnavailableTable[]> | 'not yet' = 'not yet';

  constructor(free: FreeQueries, handle: FileHandle, mask: Mask, version: string, guard: Guard) {
    this.#free = free;
    this.#runner = { run: (sql, params) => free.runFree(sql, params) };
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

  /** Drops the views made, once making them ends. */
  async drop(): Promise<void> {
    if (this.#making !== 'not yet') await this.#making.catch(() => []);
    for (const name of this.#made) await this.#runner.run(`DROP VIEW IF EXISTS temp."${name}"`, []);
    this.#made.clear();
  }

  #ready(): Promise<readonly UnavailableTable[]> {
    if (this.#making === 'not yet') this.#making = this.#make();
    return this.#making;
  }

  // Making a view reads nothing, so a table the engine refuses for this file (another transaction
  // set's) surfaces only when read: one read of `*` answers for every spec table, one each for the rest.
  async #make(): Promise<readonly UnavailableTable[]> {
    const listed = await this.#runner.run(TABLES_SQL, [this.#version]);
    const names = listed.rows.map((cells) => new RowReader('the tables of read_835', listed.columns, cells).text('table_name')).filter((name) => PLAIN.test(name));
    for (const name of names) {
      this.#guard('the views were not made');
      await this.#runner.run(viewSql(name, this.#handle, this.#mask), []);
      this.#made.add(name);
    }
    const inAll = await this.#namesInAll();
    const all = await this.#readable(ALL);
    const unavailable: UnavailableTable[] = [];
    for (const name of names) {
      this.#guard('the views were not made');
      const readable = inAll.has(name) ? all : await this.#readable(name);
      if (readable.kind === 'refused') unavailable.push({ name, reason: readable.reason });
    }
    return unavailable;
  }

  // Unnesting `*`'s one STRUCT column names its fields; describing a query binds it and reads no file.
  async #namesInAll(): Promise<ReadonlySet<string>> {
    const { columns, rows } = await this.#runner.run(`DESCRIBE SELECT unnest(tables) FROM ${readOf(ALL, this.#handle, this.#mask)}`, []);
    return new Set(rows.map((cells) => new RowReader('the tables in *', columns, cells).text('column_name')));
  }

  async #readable(name: string): Promise<Readable> {
    try {
      await this.#runner.run(`SELECT 1 FROM ${readOf(name, this.#handle, this.#mask)} LIMIT 1`, []);
      return { kind: 'readable' };
    } catch (error) {
      if (error instanceof QueryError && error.failure === 'data-refused') return { kind: 'refused', reason: error.reason };
      throw error;
    }
  }
}
