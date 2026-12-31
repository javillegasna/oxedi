// The names a person's own SQL reads: every table read_x12 gives for the loaded file, as a temporary
// view of the free connection under its plain name, so nothing is built and each statement reads the
// file; the file's internal handle is never something a person types.
import { QueryError } from '../ports/queries.ts';
import type { Queries, Rows } from '../ports/queries.ts';
import { ROW_CAP } from '../ports/free-queries.ts';
import type { FreeQueries, QueryAnswer, Reference, RowCount, RunningQuery, Schema, SchemaTable, UnavailableTable } from '../ports/free-queries.ts';
import { SqlLiteral } from './literals.ts';
import { RowReader } from './reads.ts';
import { transactionArgument } from './tables/table.ts';
import type { Guard, NamedSet, Source } from './tables/table.ts';

// read_x12's tables for a version of the set `named`, a row per column in the order oxedi_schema lists
// them; `parent` names the table a reference column refers to.
const tablesSql = (named: NamedSet): string => `SELECT table_name, column_name, parent FROM (SELECT *, row_number() OVER () AS ordinal FROM oxedi_schema(version := ?${transactionArgument(named)})) AS listed ORDER BY ordinal`;
// Every temporary table and view of the free connection, the person's own included, with its columns
// in order; a view has no estimated size, so its count is NULL.
const SCHEMA_SQL = `SELECT c.table_name, c.column_name, c.data_type, t.estimated_size FROM duckdb_columns() AS c LEFT JOIN duckdb_tables() AS t USING (database_name, schema_name, table_name) WHERE c.database_name = 'temp' ORDER BY c.table_name, c.column_index`;
// A plain name: letters, digits and underscores.
const PLAIN = /^[A-Za-z0-9][A-Za-z0-9_]*$/;
// read_x12's table of every spec table at once, one field each.
const ALL = '*';

/** read_x12 over the table `name` (a plain name, or `*`) of `source`, with its values as literals. */
export function readOf(name: string, { handle, mask, named }: Source): string {
  const masking = mask.kind === 'masked' ? `, mask_key := ${SqlLiteral.key(mask.key).sql()}` : '';
  return `read_x12(${SqlLiteral.handle(handle).sql()}, table_name := '${name}'${transactionArgument(named)}${masking})`;
}

/** The statement that makes the view `name` over read_x12's table of that name for `source`. */
export const viewSql = (name: string, source: Source): string => `CREATE OR REPLACE TEMP VIEW "${name}" AS SELECT * FROM ${readOf(name, source)}`;

type Refusal = { readonly kind: 'refused'; readonly reason: string };
type Readable = { readonly kind: 'readable' } | Refusal;
type Counted = { readonly kind: 'counted'; readonly counts: ReadonlyMap<string, number> } | Refusal;

/** What making the views found: each table's references, its rows where one read of `*` counted them, and the tables refused. */
export interface Made {
  readonly references: ReadonlyMap<string, readonly Reference[]>;
  readonly counts: ReadonlyMap<string, number>;
  readonly unavailable: readonly UnavailableTable[];
}

/** No view made: a schema of the person's own tables alone. */
export const NONE_MADE: Made = { references: new Map(), counts: new Map(), unavailable: [] };

// The engine's refusal of the data is an answer; any other failure is thrown.
async function orRefusal<T>(read: () => Promise<T>): Promise<T | Refusal> {
  try {
    return await read();
  } catch (error) {
    if (error instanceof QueryError && error.failure === 'data-refused') return { kind: 'refused', reason: error.reason };
    throw error;
  }
}

const countOf = (size: number | null | undefined): RowCount => (size === null || size === undefined ? { kind: 'none' } : { kind: 'count', rows: size });

/** The schema of `rows` read from SCHEMA_SQL: one entry per name, its columns in order, with what `made` knows of it. */
export function schemaOf({ columns, rows }: Rows, { references, counts, unavailable }: Made): Schema {
  const tables = new Map<string, { rows: RowCount; columns: { name: string; type: string }[] }>();
  for (const cells of rows) {
    const row = new RowReader('the schema', columns, cells);
    const name = row.text('table_name');
    const table = tables.get(name) ?? { rows: countOf(counts.get(name) ?? row.countOrNull('estimated_size')), columns: [] };
    table.columns.push({ name: row.text('column_name'), type: row.text('data_type') });
    tables.set(name, table);
  }
  return { tables: [...tables].map(([name, table]): SchemaTable => ({ name, ...table, references: references.get(name) ?? [] })), unavailable };
}

// Each table of `listed`, in its order, with its reference columns; a name is written into a statement,
// so only a plain one is kept.
function referencesOf({ columns, rows }: Rows): ReadonlyMap<string, readonly Reference[]> {
  const references = new Map<string, Reference[]>();
  for (const cells of rows) {
    const row = new RowReader('the tables of read_x12', columns, cells);
    const [name, parent] = [row.text('table_name'), row.textOrNull('parent')];
    if (!PLAIN.test(name)) continue;
    const held = references.get(name) ?? [];
    if (parent !== null) held.push({ column: row.text('column_name'), table: parent });
    references.set(name, held);
  }
  return references;
}

/** The views of one loaded file, under its mask; `guard` refuses every call once the file is not current. */
export class QueryViews {
  readonly #free: FreeQueries;
  readonly #runner: Queries;
  readonly #source: Source;
  readonly #version: string;
  readonly #guard: Guard;
  readonly #made = new Set<string>();
  #making: Promise<Made> | 'not yet' = 'not yet';

  constructor(free: FreeQueries, source: Source, version: string, guard: Guard) {
    this.#free = free;
    this.#runner = { run: (sql, params) => free.runFree(sql, params) };
    this.#source = source;
    this.#version = version;
    this.#guard = guard;
  }

  async schema(): Promise<Schema> {
    this.#guard('the tables were not listed');
    const made = await this.#ready();
    const schema = schemaOf(await this.#runner.run(SCHEMA_SQL, []), made);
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
    if (this.#making !== 'not yet') await this.#making.catch(() => NONE_MADE);
    for (const name of this.#made) await this.#runner.run(`DROP VIEW IF EXISTS temp."${name}"`, []);
    this.#made.clear();
  }

  #ready(): Promise<Made> {
    if (this.#making === 'not yet') this.#making = this.#make();
    return this.#making;
  }

  // Making a view reads nothing, so a table the engine refuses for this file (of a set no built-in
  // reads) surfaces only when read: one read of `*` counts every spec table, one read each for the rest.
  async #make(): Promise<Made> {
    const references = referencesOf(await this.#runner.run(tablesSql(this.#source.named), [this.#version]));
    for (const name of references.keys()) {
      this.#guard('the views were not made');
      await this.#runner.run(viewSql(name, this.#source), []);
      this.#made.add(name);
    }
    const inAll = (await this.#namesInAll()).filter((name) => references.has(name));
    const all = await this.#counted(inAll);
    const unavailable: UnavailableTable[] = [];
    for (const name of references.keys()) {
      this.#guard('the views were not made');
      const readable = inAll.includes(name) ? all : await this.#readable(name);
      if (readable.kind === 'refused') unavailable.push({ name, reason: readable.reason });
    }
    return { references, counts: all.kind === 'counted' ? all.counts : new Map(), unavailable };
  }

  // Unnesting `*`'s one STRUCT column names its fields; describing a query binds it and reads no file.
  async #namesInAll(): Promise<readonly string[]> {
    const { columns, rows } = await this.#runner.run(`DESCRIBE SELECT unnest(tables) FROM ${readOf(ALL, this.#source)}`, []);
    return rows.map((cells) => new RowReader('the tables in *', columns, cells).text('column_name'));
  }

  // `*` gives one row whose field per table lists that table's rows.
  async #counted(names: readonly string[]): Promise<Counted> {
    if (names.length === 0) return { kind: 'counted', counts: new Map() };
    const lengths = names.map((name) => `len(tables."${name}") AS "${name}"`).join(', ');
    return orRefusal(async () => {
      const { columns, rows } = await this.#runner.run(`SELECT ${lengths} FROM ${readOf(ALL, this.#source)}`, []);
      const row = new RowReader('the rows of each table', columns, rows[0] ?? []);
      return { kind: 'counted', counts: new Map(rows.length === 0 ? [] : names.map((name) => [name, row.count(name)])) };
    });
  }

  #readable(name: string): Promise<Readable> {
    return orRefusal(async () => {
      await this.#runner.run(`SELECT 1 FROM ${readOf(name, this.#source)} LIMIT 1`, []);
      return { kind: 'readable' };
    });
  }
}
