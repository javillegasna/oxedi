// The overview bar's data from a loaded file's loops and diagnostics, once per file object: a row
// per level present (the deepest levels as one), a mark per diagnostic, a boundary per group and
// transaction, and the slider's spoken value for a segment.
import { levelOf } from '../../components/ox-level-mark/ox-level-mark.ts';
import type { Level } from '../../components/ox-level-mark/ox-level-mark.ts';
import type { OverviewMark, OverviewRow, OverviewSpan, OverviewTick } from '../../components/ox-overview-bar/ox-overview-bar.ts';
import type { DiagnosticRow, LoopRow } from '../../engine/index.ts';

/** What the bar draws of a file. */
export interface OverviewData {
  readonly rows: readonly OverviewRow[];
  readonly marks: readonly OverviewMark[];
  readonly ticks: readonly OverviewTick[];
  /** The loops of each depth in file order, disjoint within a depth, for the spoken value. */
  readonly byDepth: readonly (readonly LoopRow[])[];
}

// Past loop depth 3 every level shares one row, as the marks do; its loops nest in those of depth 6.
const DEEPEST = 6;
const nameOf = (loop: LoopRow): string => `${loop.name}#${loop.ordinal}`;

function rowLabel(loops: readonly LoopRow[]): string {
  const names = [...new Set(loops.map((loop) => loop.name))];
  return `${names.slice(0, 3).join(', ')}${names.length > 3 ? ', …' : ''} · ${loops.length} loop${loops.length === 1 ? '' : 's'}`;
}

/** The bar's data: O(loops + diagnostics). */
export function overviewOf(loops: readonly LoopRow[], diagnostics: readonly DiagnosticRow[]): OverviewData {
  const byDepth: LoopRow[][] = [];
  const byRow: LoopRow[][] = [];
  for (const loop of loops) {
    (byDepth[loop.depth] ??= []).push(loop);
    (byRow[Math.min(loop.depth, DEEPEST)] ??= []).push(loop);
  }
  const rows = byRow.flatMap((inRow, depth): OverviewRow[] => {
    if (inRow === undefined || inRow.length === 0) return [];
    const level: Level = levelOf(depth);
    const spans = inRow.filter((loop) => loop.depth === depth).map((loop): OverviewSpan => ({ first: loop.first, last: loop.last, label: nameOf(loop) }));
    return [{ level, label: rowLabel(inRow), spans }];
  });
  const marks = diagnostics.flatMap(({ place, level, kind }): OverviewMark[] => (place.kind === 'file' ? [] : [{ segment: place.segment, label: `SNIP ${level} · ${kind}` }]));
  const ticks = loops.flatMap((loop): OverviewTick[] => (loop.depth === 1 || loop.depth === 2 ? [{ segment: loop.first, kind: loop.depth === 1 ? 'major' : 'minor', label: nameOf(loop) }] : []));
  return { rows, marks, ticks, byDepth: byDepth.map((inRow) => inRow ?? []) };
}

// The loop of a depth that holds `segment`: the last starting at or before it, if it reaches it.
function holderOf(loops: readonly LoopRow[], segment: number): { readonly loop: LoopRow; readonly index: number } | undefined {
  let [low, high] = [0, loops.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if ((loops[middle]?.first ?? 0) <= segment) low = middle + 1;
    else high = middle;
  }
  const loop = loops[low - 1];
  return loop !== undefined && loop.last >= segment ? { loop, index: low - 1 } : undefined;
}

/** The slider's spoken value: the segment's number of the total, its identifier, its innermost loop and its transaction. */
export function describeOf({ byDepth }: OverviewData, segment: number, total: number, id: string): string {
  const holders = byDepth.map((loops) => holderOf(loops, segment));
  const innermost = [...holders].reverse().find((holder) => holder !== undefined);
  const transaction = holders[2];
  return [
    `Segment ${segment + 1} of ${total}`,
    ...(id === '' ? [] : [id]),
    ...(innermost === undefined ? [] : [`loop ${nameOf(innermost.loop)}`]),
    ...(transaction === undefined ? [] : [`transaction ${transaction.index + 1} of ${byDepth[2]?.length ?? 0}`]),
  ].join(', ');
}
