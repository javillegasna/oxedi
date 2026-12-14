// The slider's keys as one pure function: a key at a cursor picks a segment or changes the window.
import { nextStart, wholeOf, zoom } from './model.ts';
import type { OverviewPoint, OverviewWindow, Prepared } from './model.ts';

/** What a key does: pick a segment, show another window, or nothing. */
export type KeyAction =
  | { readonly kind: 'pick'; readonly segment: number }
  | { readonly kind: 'window'; readonly window: OverviewWindow }
  | { readonly kind: 'none' };

const NONE: KeyAction = { kind: 'none' };
const ZOOM_STEP = 2;

// The next boundary after `segment`, or before it with `step` -1: Page Up and Page Down move by them, once per key.
function nextTick({ ticks }: Prepared, segment: number, step: 1 | -1): number {
  const found = step === 1 ? ticks.find((tick) => tick.segment > segment) : [...ticks].reverse().find((tick) => tick.segment < segment);
  return found?.segment ?? segment;
}

/** What `key` (with Shift or not) does with the cursor at `cursor`, the window `window` and `least` segments at the deepest zoom. */
export function keyAction(key: string, shift: boolean, cursor: OverviewPoint, window: OverviewWindow, prepared: Prepared, least: number): KeyAction {
  const { total } = prepared;
  if (total === 0) return NONE;
  const at = cursor.kind === 'segment' ? cursor.segment : window.first;
  const pick = (segment: number): KeyAction => ({ kind: 'pick', segment: Math.min(Math.max(segment, 0), total - 1) });
  switch (key) {
    case 'ArrowRight':
    case 'ArrowUp':
      return pick(shift ? nextStart(prepared.starts, at, 1) : at + 1);
    case 'ArrowLeft':
    case 'ArrowDown':
      return pick(shift ? nextStart(prepared.starts, at, -1) : at - 1);
    case 'PageDown':
      return pick(nextTick(prepared, at, 1));
    case 'PageUp':
      return pick(nextTick(prepared, at, -1));
    case 'Home':
      return pick(0);
    case 'End':
      return pick(total - 1);
    case '+':
    case '=':
      return { kind: 'window', window: zoom(window, 1 / ZOOM_STEP, at, total, least) };
    case '-':
      return { kind: 'window', window: zoom(window, ZOOM_STEP, at, total, least) };
    case '0':
      return { kind: 'window', window: wholeOf(total) };
    default:
      return NONE;
  }
}
