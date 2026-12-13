// The Diagnostics view's filter as data: all, or one SNIP level, its labels and the counts that go
// with them, taken from the rows in one pass.
import type { Choice } from '../../../components/ox-choice-group/ox-choice-group.ts';
import type { DiagnosticRow, SnipLevel } from '../../../engine/index.ts';

/** Which diagnostics show: all, or those of one level. */
export type Filter = { readonly kind: 'all' } | { readonly kind: 'level'; readonly level: SnipLevel };

export const ALL: Filter = { kind: 'all' };

const LEVELS: readonly { readonly level: SnipLevel; readonly label: string }[] = [
  { level: 1, label: 'Level 1 integrity' },
  { level: 2, label: 'Level 2 requirements' },
  { level: 3, label: 'Level 3 balancing' },
];

/** How many rows there are in all and at each level. */
export interface Counts {
  readonly all: number;
  readonly levels: Readonly<Record<SnipLevel, number>>;
}

export function countsOf(rows: readonly DiagnosticRow[]): Counts {
  const levels = { 1: 0, 2: 0, 3: 0 };
  for (const row of rows) levels[row.level] += 1;
  return { all: rows.length, levels };
}

export const valueOf = (filter: Filter): string => (filter.kind === 'all' ? 'all' : String(filter.level));

/** The filter a choice's value names; one that names none is all. */
export const filterOf = (value: string): Filter => {
  const level = LEVELS.find((each) => String(each.level) === value)?.level;
  return level === undefined ? ALL : { kind: 'level', level };
};

/** The choices with their counts, for the choice group. */
export const choicesOf = ({ all, levels }: Counts): readonly Choice[] => [
  { value: 'all', label: `All ${all}` },
  ...LEVELS.map(({ level, label }) => ({ value: String(level), label: `${label} ${levels[level]}` })),
];

export const passes = (filter: Filter, row: DiagnosticRow): boolean => filter.kind === 'all' || row.level === filter.level;
