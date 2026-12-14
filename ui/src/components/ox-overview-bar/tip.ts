// What the pointer's tooltip says at a pixel: the segments of that pixel, the spans of each row
// there, and the marks of the pin under it; pure, O(rows log spans + marks in the pin).
import type { Level } from '../ox-level-mark/ox-level-mark.ts';
import { PIN_WIDTH } from './draw.ts';
import { pinsOf, spansIn } from './model.ts';
import type { OverviewWindow, Prepared } from './model.ts';

/** The tooltip at a pixel: its segments (0-based, both included), each row's spans there, the pin's marks. */
export interface Tip {
  readonly first: number;
  readonly last: number;
  readonly rows: readonly { readonly level: Level; readonly label: string; readonly text: string }[];
  readonly marks: readonly string[];
}

export function tipOf(prepared: Prepared, window: OverviewWindow, width: number, x: number): Tip {
  const first = window.first + Math.floor((x * window.count) / width);
  const last = Math.max(window.first + Math.floor(((x + 1) * window.count) / width), first + 1) - 1;
  const bin = { first, count: last - first + 1 };
  const rows = prepared.rows.flatMap((row) => {
    const { from, to } = spansIn(row, bin);
    const [one, end] = [row.row.spans[from], row.row.spans[to - 1]];
    if (one === undefined || end === undefined) return [];
    const text = to - from === 1 ? one.label : `${to - from} spans, ${one.label} to ${end.label}`;
    return [{ level: row.row.level, label: row.row.label, text }];
  });
  const pin = pinsOf(prepared.marks, window, width, PIN_WIDTH).find((each) => Math.abs(each.x - x) <= PIN_WIDTH / 2);
  return { first, last, rows, marks: pin?.marks.map((mark) => mark.label) ?? [] };
}
