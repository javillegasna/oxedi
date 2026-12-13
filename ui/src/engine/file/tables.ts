// The engine tables a loaded file is read into, as data: one row per table the views read, with
// the read_835 table it is built from and what the engine refusing it means.

/** What a refusal of a table's build means: the load fails, or the table's fact is unavailable. */
export type Refused = 'fails-the-load' | 'unavailable';

/** One engine table of the loaded file: its fixed name, the read_835 table it is built from, and its refusal. */
export interface FileTable {
  readonly name: string;
  readonly from: string;
  readonly refused: Refused;
}

// Temporary tables live in the connection's own `temp` catalog, and one file is open at a time.
export const FILE_TABLES = [
  { name: 'oxedi_file', from: 'file', refused: 'fails-the-load' },
  { name: 'oxedi_segments', from: 'segments', refused: 'unavailable' },
  { name: 'oxedi_diagnostics', from: 'diagnostics', refused: 'unavailable' },
] as const satisfies readonly FileTable[];

export type TableName = (typeof FILE_TABLES)[number]['name'];

/** `name` qualified with its catalog, so that no table of the same name elsewhere is read instead. */
export const tableOf = (name: TableName): string => `temp.${name}`;
