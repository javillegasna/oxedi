// What one engine table of the loaded file is, as data: its fixed name, the read_x12 table it is
// built from, what a refusal of it means, and what it gives the file's repository once built.
import type { Queries } from '../../ports/queries.ts';
import type { FileHandle } from '../../ports/files.ts';
import type { Fact, LineDelimiters, MaskKind } from '../../ports/repository.ts';
import type { Mask } from '../../ports/tables.ts';

/** What a refusal of a table's build means: the load fails, or the table's count is unavailable. */
export type Refused = 'fails-the-load' | 'unavailable';

/** Throws a StaleError, saying `what` failed, once the repository's file closed or its mask changed. */
export type Guard = (what: string) => void;

/** What a built table is opened with: its count from the build, the queries, the mask and the guard. */
export interface Opened {
  readonly count: Fact<number>;
  readonly queries: Queries;
  readonly mask: MaskKind;
  readonly guard: Guard;
}

/** One engine table: one module owns its name, its build, its count and its reads, as `T`. */
export interface Table<T> {
  readonly name: string;
  readonly from: string;
  readonly refused: Refused;
  readonly open: (opened: Opened) => Promise<T>;
}

/** What a read table is opened with: the registered file and its mask, the queries, the guard and the file's delimiters. */
export interface ReadOpened {
  readonly handle: FileHandle;
  readonly mask: Mask;
  readonly queries: Queries;
  readonly guard: Guard;
  readonly delimiters: LineDelimiters;
}

/**
 * A read table: a read_x12 table that is never built into the viewer's memory; each of its reads
 * asks read_x12 again for the rows it needs.
 */
export interface ReadTable<T> {
  readonly from: string;
  readonly open: (opened: ReadOpened) => T;
}

// Temporary tables live in the connection's own `temp` catalog, and one file is open at a time.
/** `name` qualified with its catalog, so that no table of the same name elsewhere is read instead. */
export const tableOf = (name: string): string => `temp.${name}`;

/** The statement that builds `table` under `mask`: the handle binds the first `?` and a mask's key the second. */
export function buildSql({ name, from }: Pick<Table<unknown>, 'name' | 'from'>, mask: MaskKind): string {
  const masking = mask === 'masked' ? ', mask_key := ?' : '';
  return `CREATE OR REPLACE TEMP TABLE ${name} AS SELECT * FROM read_x12(?, table_name := '${from}'${masking})`;
}

export const dropSql = (name: string): string => `DROP TABLE IF EXISTS ${tableOf(name)}`;
