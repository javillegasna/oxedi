// Drawing the overview bar on a canvas from the prepared data: the axis, each row as bands or
// density, and the cursor. Colours come resolved from the element's tokens; nothing here is per segment.
import type { Level } from '../ox-level-mark/ox-level-mark.ts';
import { fillBins, modeOf, pinsOf, spansIn, xOf } from './model.ts';
import type { OverviewPoint, OverviewWindow, Prepared, PreparedRow } from './model.ts';

/** The colours a frame uses, resolved from the tokens of the element's theme. */
export interface Palette {
  readonly surface: string;
  readonly text: string;
  readonly faint: string;
  readonly line: string;
  readonly accent: string;
  readonly muted: string;
  readonly strong: string;
  readonly neutral: string;
  readonly levels: Readonly<Record<Level, string>>;
  /** Each level's band: its colour as a tint, under body text. */
  readonly bands: Readonly<Record<Level, string>>;
}

/** Where the lanes sit, in CSS pixels: the axis, the pins, the rows and the boundaries. */
export const LANES = { axis: 13, pins: 16, rows: 78, ticks: 15 } as const;
export const HEIGHT = LANES.axis + LANES.pins + LANES.rows + LANES.ticks;
const ROWS_TOP = LANES.axis + LANES.pins;
/** The width of a pin: marks closer than it share one. */
export const PIN_WIDTH = 14;

/** What a frame drew, for tests: its window, each row's mode, and how many marks each pin holds. */
export interface Drawn {
  readonly window: OverviewWindow;
  readonly modes: readonly ('bands' | 'density')[];
  readonly pins: readonly number[];
}

// Round steps of 1, 2 or 5 times a power of ten, about every 90 pixels.
function stepOf(count: number, width: number): number {
  const rough = (count * 90) / Math.max(width, 1);
  const power = 10 ** Math.floor(Math.log10(Math.max(rough, 1)));
  return ([1, 2, 5, 10].map((each) => each * power).find((each) => each >= rough) ?? power * 10);
}

function axis(context: CanvasRenderingContext2D, window: OverviewWindow, width: number, palette: Palette): void {
  context.fillStyle = palette.faint;
  context.font = '10px ui-monospace, monospace';
  context.textBaseline = 'middle';
  const step = stepOf(window.count, width);
  for (let segment = Math.ceil(window.first / step) * step; segment < window.first + window.count; segment += step) {
    context.fillText(String(segment + 1), xOf(segment, window, width) + 2, LANES.axis / 2);
  }
}

function bands(context: CanvasRenderingContext2D, prepared: PreparedRow, window: OverviewWindow, width: number, y: number, height: number, palette: Palette): void {
  const colour = palette.levels[prepared.row.level];
  const { from, to } = spansIn(prepared, window);
  context.font = '10px ui-monospace, monospace';
  for (let at = from; at < to; at += 1) {
    const span = prepared.row.spans[at];
    if (span === undefined) continue;
    const [left, right] = [Math.max(xOf(span.first, window, width), 0), Math.min(xOf(span.last + 1, window, width), width)];
    context.fillStyle = palette.bands[prepared.row.level];
    context.fillRect(left, y + 1, Math.max(right - left, 1), height - 2);
    context.fillStyle = colour;
    context.fillRect(left, y + 1, 2, height - 2);
    if (right - left > context.measureText(span.label).width + 8) {
      context.fillStyle = palette.text;
      context.fillText(span.label, left + 5, y + height / 2);
    }
  }
}

function density(context: CanvasRenderingContext2D, prepared: PreparedRow, window: OverviewWindow, bins: Float32Array, y: number, height: number, palette: Palette): void {
  fillBins(prepared, window, bins);
  context.fillStyle = palette.levels[prepared.row.level];
  bins.forEach((share, x) => {
    if (share <= 0) return;
    context.globalAlpha = 0.2 + 0.8 * share;
    context.fillRect(x, y + 1, 1, height - 2);
  });
  context.globalAlpha = 1;
}

// Zoomed, the top lane is the whole file in miniature with the window boxed.
function miniature(context: CanvasRenderingContext2D, total: number, window: OverviewWindow, width: number, palette: Palette): void {
  const whole = { first: 0, count: Math.max(total, 1) };
  context.fillStyle = palette.line;
  context.fillRect(0, LANES.axis / 2, width, 1);
  context.strokeStyle = palette.accent;
  context.lineWidth = 1.5;
  const left = xOf(window.first, whole, width);
  context.strokeRect(left + 0.75, 1.75, Math.max(xOf(window.first + window.count, whole, width) - left, 3) - 1.5, LANES.axis - 3.5);
}

// A pin per mark or group of marks: a dot, with the count beside it when it holds more than one.
function pins(context: CanvasRenderingContext2D, prepared: Prepared, window: OverviewWindow, width: number, palette: Palette): readonly number[] {
  const y = LANES.axis + LANES.pins / 2;
  context.font = '10px ui-monospace, monospace';
  return pinsOf(prepared.marks, window, width, PIN_WIDTH).map((pin) => {
    context.fillStyle = palette.neutral;
    context.beginPath();
    context.arc(pin.x, y, 4, 0, 2 * Math.PI);
    context.fill();
    if (pin.marks.length > 1) {
      context.fillStyle = palette.muted;
      context.fillText(String(pin.marks.length), pin.x + 6, y);
    }
    return pin.marks.length;
  });
}

// The boundaries: a major one as a 2 px line, a minor one as a 1 px tick, each labelled where it fits.
function ticks(context: CanvasRenderingContext2D, prepared: Prepared, window: OverviewWindow, width: number, palette: Palette): void {
  const top = HEIGHT - LANES.ticks;
  let free = 0;
  for (const tick of prepared.ticks) {
    if (tick.segment < window.first || tick.segment >= window.first + window.count) continue;
    const x = xOf(tick.segment, window, width);
    const major = tick.kind === 'major';
    context.fillStyle = major ? palette.muted : palette.strong;
    context.fillRect(x, major ? top : top + 4, major ? 2 : 1, major ? LANES.ticks : LANES.ticks - 8);
    const room = context.measureText(tick.label).width + 8;
    if (x >= free && x + room < width) {
      context.fillText(tick.label, x + 4, top + LANES.ticks / 2);
      free = x + room;
    }
  }
}

/** One frame: the background, the axis (or the miniature when zoomed), every row, and the cursor when there is one. */
export function drawFrame(
  context: CanvasRenderingContext2D,
  prepared: Prepared,
  window: OverviewWindow,
  cursor: OverviewPoint,
  bins: Float32Array,
  palette: Palette,
): Drawn {
  const width = bins.length;
  context.fillStyle = palette.surface;
  context.fillRect(0, 0, width, HEIGHT);
  if (window.count < prepared.total) miniature(context, prepared.total, window, width, palette);
  else axis(context, window, width, palette);
  const height = LANES.rows / Math.max(prepared.rows.length, 1);
  context.textBaseline = 'middle';
  const modes = prepared.rows.map((row, at) => {
    const mode = modeOf(row, window, width);
    if (mode === 'bands') bands(context, row, window, width, ROWS_TOP + at * height, height, palette);
    else density(context, row, window, bins, ROWS_TOP + at * height, height, palette);
    return mode;
  });
  context.fillStyle = palette.line;
  context.fillRect(0, ROWS_TOP + LANES.rows, width, 1);
  ticks(context, prepared, window, width, palette);
  const marks = pins(context, prepared, window, width, palette);
  if (cursor.kind === 'segment' && cursor.segment >= window.first && cursor.segment < window.first + window.count) {
    context.fillStyle = palette.accent;
    context.fillRect(Math.round(xOf(cursor.segment + 0.5, window, width)) - 1, 0, 2, HEIGHT);
  }
  return { window, modes, pins: marks };
}
