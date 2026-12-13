// The `diagnostics` table: what the engine found wrong in the file, one row per diagnostic, read
// whole in the order reported, each with its level, rule, place, path and datum.
import type { Rows } from '../../ports/queries.ts';
import type { DiagnosticPlace, DiagnosticRow, Fact, PathStep, SnipLevel } from '../../ports/repository.ts';
import { RowReader, ShapeError } from '../reads.ts';
import { tableOf } from './table.ts';
import type { Table } from './table.ts';

const TABLE = 'oxedi_diagnostics';
const NAME = 'diagnostics';
const LEVELS: readonly SnipLevel[] = [1, 2, 3];

// A temporary table keeps the engine's rows in the order they were written, which `rowid` follows.
export const DIAGNOSTICS_SQL = `SELECT level, kind, rule, segment, element, component, path, datum, origin, code FROM ${tableOf(TABLE)} ORDER BY rowid`;

function levelOf(row: RowReader): SnipLevel {
  const level = row.count('level');
  const known = LEVELS.find((each) => each === level);
  if (known === undefined) throw new ShapeError(NAME, 'column "level"', String(level), 'a SNIP level 1, 2 or 3');
  return known;
}

function placeOf(row: RowReader): DiagnosticPlace {
  const [segment, element, component] = [row.countOrNull('segment'), row.countOrNull('element'), row.countOrNull('component')];
  if (segment === null) return { kind: 'file' };
  if (element === null && component !== null) throw new ShapeError(NAME, 'column "component"', 'a position without an element', 'NULL when the element is');
  if (element === null) return { kind: 'segment', segment };
  return component === null ? { kind: 'element', segment, element } : { kind: 'component', segment, element, component };
}

/** The path the engine writes, `name#ordinal` steps joined by `/`, as data; empty at the root. */
export function pathOf(text: string): readonly PathStep[] {
  if (text === '') return [];
  return text.split('/').map((step) => {
    const at = step.lastIndexOf('#');
    const ordinal = Number(step.slice(at + 1));
    if (at <= 0 || !Number.isSafeInteger(ordinal) || ordinal < 1) throw new ShapeError(NAME, 'column "path"', JSON.stringify(text), 'loops written name#ordinal joined by /');
    return { name: step.slice(0, at), ordinal };
  });
}

export function decodeDiagnostics({ columns, rows }: Rows): readonly DiagnosticRow[] {
  return rows.map((cells) => {
    const row = new RowReader(NAME, columns, cells);
    const code = row.textOrNull('code');
    return {
      level: levelOf(row),
      kind: row.text('kind'),
      rule: row.text('rule'),
      place: placeOf(row),
      path: pathOf(row.text('path')),
      datum: row.text('datum'),
      origin: row.text('origin'),
      code: code === null ? { kind: 'none' } : { kind: 'code', code },
    };
  });
}

/** What the diagnostics table gives the repository: its count, and its rows or why it was not built. */
export interface DiagnosticsTable {
  readonly count: Fact<number>;
  readonly rows: () => Promise<Fact<readonly DiagnosticRow[]>>;
}

export const DIAGNOSTICS: Table<DiagnosticsTable> = {
  name: TABLE,
  from: 'diagnostics',
  refused: 'unavailable',
  open: async ({ count, queries, guard }) => ({
    count,
    rows: async () => {
      if (count.kind === 'unavailable') return count;
      guard('the diagnostics were not read');
      const rows = await queries.run(DIAGNOSTICS_SQL, []);
      guard('the diagnostics were not read');
      return { kind: 'read', value: decodeDiagnostics(rows) };
    },
  }),
};
