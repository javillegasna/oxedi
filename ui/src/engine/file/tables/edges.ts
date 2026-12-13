// The `edges` table: which loop holds which. Its read is the loops in file order, each with its
// parent, its depth and its segments, joined once from this table and the segments table.
import type { Rows } from '../../ports/queries.ts';
import type { Fact, LoopParent, LoopRow } from '../../ports/repository.ts';
import { RowReader, ShapeError } from '../reads.ts';
import { SEGMENTS } from './segments.ts';
import { tableOf } from './table.ts';
import type { Table } from './table.ts';

const TABLE = 'oxedi_edges';
const NAME = 'loops';

// An interchange has no edges row: the left join gives it a NULL parent. A piece outside every loop
// (a line break after the last segment) has no loop and is no loop's. Ties put the outer loop first.
export const LOOPS_SQL = `SELECT s.loop AS name, s.loop_ordinal AS ordinal, min(s.segment) AS first, max(s.segment) AS last,
  e.parent_loop, e.parent_ordinal
FROM ${tableOf(SEGMENTS.name)} s LEFT JOIN ${tableOf(TABLE)} e ON e.child_loop = s.loop AND e.child_ordinal = s.loop_ordinal
WHERE s.loop IS NOT NULL
GROUP BY s.loop, s.loop_ordinal, e.parent_loop, e.parent_ordinal
ORDER BY first, last DESC`;

const keyOf = (name: string, ordinal: number): string => `${name}#${ordinal}`;

// One pass in file order: a parent always comes before its child, so its depth is known. A loop's
// segments are only its own; a pass from the end widens each parent to its children's last segment.
export function decodeLoops({ columns, rows }: Rows): readonly LoopRow[] {
  const seen = new Map<string, number>();
  const loops: LoopRow[] = [];
  for (const cells of rows) {
    const row = new RowReader(NAME, columns, cells);
    const [name, ordinal, parentName, parentOrdinal] = [row.text('name'), row.count('ordinal'), row.textOrNull('parent_loop'), row.countOrNull('parent_ordinal')];
    const index = parentName === null || parentOrdinal === null ? undefined : seen.get(keyOf(parentName, parentOrdinal));
    if (parentName !== null && index === undefined) throw new ShapeError(NAME, `loop ${keyOf(name, ordinal)}`, `before its parent ${parentName}`, 'after it');
    const parent: LoopParent = index === undefined ? { kind: 'root' } : { kind: 'loop', index };
    const depth = index === undefined ? 0 : (loops[index]?.depth ?? 0) + 1;
    seen.set(keyOf(name, ordinal), loops.length);
    loops.push({ name, ordinal, depth, parent, first: row.count('first'), last: row.count('last') });
  }
  const last = loops.map((loop) => loop.last);
  for (let at = loops.length - 1; at >= 0; at -= 1) {
    const parent = loops[at]?.parent;
    if (parent?.kind === 'loop') last[parent.index] = Math.max(last[parent.index] ?? 0, last[at] ?? 0);
  }
  return loops.map((loop, at) => ({ ...loop, last: last[at] ?? loop.last }));
}

/** What the edges table gives the repository: the loops, or unavailable with the reason it was not built. */
export interface EdgesTable {
  readonly loops: () => Promise<Fact<readonly LoopRow[]>>;
}

export const EDGES: Table<EdgesTable> = {
  name: TABLE,
  from: 'edges',
  refused: 'unavailable',
  open: async ({ count, queries, guard }) => ({
    loops: async () => {
      if (count.kind === 'unavailable') return count;
      guard('the loops were not read');
      const rows = await queries.run(LOOPS_SQL, []);
      guard('the loops were not read');
      return { kind: 'read', value: decodeLoops(rows) };
    },
  }),
};
