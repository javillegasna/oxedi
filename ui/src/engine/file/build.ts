// Builds the file's tables from a registered file under a mask, one statement each, and reads the
// facts from them; whoever builds drops them all when a build fails, so none is left half-built.
import type { FileHandle } from '../ports/files.ts';
import { FileError } from '../ports/files.ts';
import { QueryError } from '../ports/queries.ts';
import type { Queries } from '../ports/queries.ts';
import type { Mask, MaskKind } from './mask.ts';
import { FILE_SUMMARY, oneRow, readFile } from './reads.ts';
import type { Fact, FileFacts } from './reads.ts';
import { FILE_TABLES, tableOf } from './tables.ts';
import type { TableName } from './tables.ts';

type Entry = (typeof FILE_TABLES)[number];

/** The statement that builds `table` under `mask`: the handle binds the first `?` and a mask's key the second. */
export function buildSql({ name, from }: Entry, mask: MaskKind): string {
  const masking = mask === 'masked' ? ', mask_key := ?' : '';
  return `CREATE OR REPLACE TEMP TABLE ${name} AS SELECT * FROM read_835(?, table_name := '${from}'${masking})`;
}

export const dropSql = (name: TableName): string => `DROP TABLE IF EXISTS ${tableOf(name)}`;

/** Drops every table of the file; a table that is not there is no failure. */
export async function dropTables(queries: Queries): Promise<void> {
  for (const { name } of FILE_TABLES) await queries.run(dropSql(name), []);
}

// A build answers with the rows it wrote, which is the table's count.
async function build(queries: Queries, entry: Entry, handle: FileHandle, mask: Mask): Promise<Fact<number>> {
  const built = oneRow(`${entry.name} build`, buildSql(entry, mask.kind), (row) => row.count('Count'));
  try {
    return { kind: 'read', value: await readFile(queries, built, mask.kind === 'masked' ? [handle, mask.key.sqlValue()] : [handle]) };
  } catch (error) {
    if (!(error instanceof QueryError && error.failure === 'data-refused' && entry.refused === 'unavailable')) throw error;
    await queries.run(dropSql(entry.name), []);
    return { kind: 'unavailable', reason: error.reason };
  }
}

const countOf = (counts: ReadonlyMap<TableName, Fact<number>>, name: TableName): Fact<number> => {
  const count = counts.get(name);
  if (count !== undefined) return count;
  throw new FileError('the file was not loaded', `the table ${name} is not among the tables a load builds`, 'add it to FILE_TABLES');
};

/** Builds every table of the file registered as `handle` under `mask`, then reads its facts from them. */
export async function buildTables(queries: Queries, handle: FileHandle, mask: Mask): Promise<FileFacts> {
  const counts = new Map<TableName, Fact<number>>();
  for (const entry of FILE_TABLES) counts.set(entry.name, await build(queries, entry, handle, mask));
  const summary = await readFile(queries, FILE_SUMMARY);
  return { summary, segments: countOf(counts, 'oxedi_segments'), diagnostics: countOf(counts, 'oxedi_diagnostics') };
}
