// The example statements the SQL view offers, from the tables the engine lists for the file: the ones
// written here are offered when the file has every column they read, and the rest are made from the
// tables that hold rows and the references between them. An engine test runs each over a file.
import type { Schema, SchemaTable } from '../../../engine/index.ts';
import { sqlName } from './schema-list.ts';

/** One example: its label on the button, and the statement it puts in the editor. */
export interface Example {
  readonly label: string;
  readonly statement: string;
}

/** An example written by hand, with the columns it reads of each table. */
interface Written extends Example {
  readonly reads: Readonly<Record<string, readonly string[]>>;
}

const WRITTEN: readonly Written[] = [
  {
    label: 'Claims and their payment',
    reads: { claims: ['claim_id', 'claim_status', 'charge_amount', 'payment_amount'] },
    statement: 'SELECT claim_id, claim_status, charge_amount, payment_amount,\n       charge_amount - payment_amount AS unpaid\nFROM claims\nORDER BY unpaid DESC',
  },
  {
    label: 'Adjustments by reason',
    reads: { adjustments: ['group_code', 'reason_code', 'amount'] },
    statement: 'SELECT group_code, reason_code, count(*) AS adjustments, sum(amount) AS total\nFROM adjustments\nGROUP BY ALL\nORDER BY total DESC',
  },
  {
    label: 'Claims and their charge',
    reads: { '2300': ['segment', 'claim_information_clm01', 'claim_information_clm02'] },
    statement: 'SELECT segment, claim_information_clm01 AS claim_id,\n       claim_information_clm02 AS charge_amount\nFROM "2300"\nORDER BY charge_amount DESC',
  },
  {
    label: 'Service lines and their claim',
    reads: { '2300': ['row', 'claim_information_clm01'], '2400': ['segment', '2300', 'professional_service_sv101_02', 'professional_service_sv102'] },
    statement:
      'SELECT s.segment, c.claim_information_clm01 AS claim_id,\n       s.professional_service_sv101_02 AS procedure_code,\n       s.professional_service_sv102 AS charge_amount\nFROM "2400" AS s\nJOIN "2300" AS c ON s."2300" = c."row"\nORDER BY s.segment',
  },
];

// It reads only tables the engine gives for every set.
const DIAGNOSED: Written = {
  label: 'Segments with diagnostics',
  reads: { diagnostics: ['segment', 'level', 'rule', 'datum'], segments: ['segment', 'id'] },
  statement: 'SELECT d.segment, s.id, d.level, d.rule, d.datum\nFROM diagnostics AS d\nJOIN segments AS s USING (segment)\nORDER BY d.segment',
};

const offered = ({ tables }: Schema, { reads }: Written): boolean =>
  Object.entries(reads).every(([name, columns]) => {
    const held = tables.find((table) => table.name === name)?.columns.map((column) => column.name) ?? [];
    return columns.every((column) => held.includes(column));
  });

const rowsOf = ({ rows }: SchemaTable): number => (rows.kind === 'count' ? rows.rows : 0);

// The first `most` columns of `table` after its row, its segment and its references, written after `alias`.
function dataColumns(table: SchemaTable, most: number, alias = ''): readonly string[] {
  const skipped = new Set(['row', 'segment', ...table.references.map(({ column }) => column)]);
  return table.columns.filter(({ name }) => !skipped.has(name)).slice(0, most).map(({ name }) => `${alias}${sqlName(name)}`);
}

// The first of `tables` with the highest `key`; none of none.
const best = (tables: readonly SchemaTable[], key: (table: SchemaTable) => number): readonly SchemaTable[] =>
  tables.reduce<readonly SchemaTable[]>((found, table) => (found[0] === undefined || key(table) > key(found[0]) ? [table] : found), []);

const rowsExample = (table: SchemaTable): Example => ({
  label: `Rows of ${table.name}`,
  statement: `SELECT ${['"row"', ...dataColumns(table, 6)].join(', ')}\nFROM ${sqlName(table.name)}\nORDER BY "row"`,
});

// `child` beside the table its nearest reference names, each child once, with or without one.
function joinExamples(child: SchemaTable, tables: readonly SchemaTable[]): readonly Example[] {
  const reference = child.references.at(-1);
  const parent = tables.find(({ name }) => name === reference?.table);
  if (reference === undefined || parent === undefined) return [];
  const columns = [...dataColumns(parent, 2, 'parent.'), 'child."row"', ...dataColumns(child, 3, 'child.')].join(', ');
  const join = `LEFT JOIN ${sqlName(parent.name)} AS parent ON child.${sqlName(reference.column)} = parent."row"`;
  return [{ label: `${child.name} joined to ${parent.name}`, statement: `SELECT ${columns}\nFROM ${sqlName(child.name)} AS child\n${join}\nORDER BY child."row"` }];
}

// One row per repetition of the first column of `table` that is a list, a struct's fields as columns.
function listExamples(table: SchemaTable): readonly Example[] {
  const list = table.columns.find(({ type }) => type.endsWith('[]'));
  if (list === undefined) return [];
  return [{ label: `Repetitions of ${list.name}`, statement: `SELECT "row", unnest(${sqlName(list.name)}, recursive := true)\nFROM ${sqlName(table.name)}` }];
}

// From the tables with rows that a reference links: the one with the most rows, the deepest that others
// refer to and the largest that none refers to, each beside its parent, and a list column unnested.
function made({ tables }: Schema): readonly Example[] {
  const referred = new Set(tables.flatMap(({ references }) => references.map(({ table }) => table)));
  const linked = tables.filter((table) => rowsOf(table) > 0 && (table.references.length > 0 || referred.has(table.name)));
  const under = linked.filter(({ references }) => references.length > 0);
  return [
    ...best(linked, rowsOf).map(rowsExample),
    ...best(under.filter(({ name }) => referred.has(name)), ({ references }) => references.length).flatMap((table) => joinExamples(table, tables)),
    ...best(under.filter(({ name }) => !referred.has(name)), rowsOf).flatMap((table) => joinExamples(table, tables)),
    ...linked.flatMap(listExamples).slice(0, 1),
  ];
}

/** The examples for a file whose tables are `schema`; the first is the statement the editor starts with. */
export const examplesOf = (schema: Schema): readonly Example[] =>
  [...WRITTEN.filter((example) => offered(schema, example)), ...made(schema), ...[DIAGNOSED].filter((example) => offered(schema, example))].map(({ label, statement }) => ({ label, statement }));
