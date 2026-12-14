// Where each key of an APG data grid moves the active cell, as data: rows and columns are 0-based and
// the header row is -1, so the arrows reach the column headers too.

/** The active cell: its row (-1 for the header row) and its column. */
export interface GridCell {
  readonly row: number;
  readonly column: number;
}

/** The grid's size: its data rows, its columns and the rows a page holds. */
export interface GridSize {
  readonly rows: number;
  readonly columns: number;
  readonly page: number;
}

type Move = (at: GridCell, size: GridSize) => GridCell;

const MOVES: ReadonlyMap<string, Move> = new Map<string, Move>([
  ['ArrowDown', (at) => ({ ...at, row: at.row + 1 })],
  ['ArrowUp', (at) => ({ ...at, row: at.row - 1 })],
  ['ArrowRight', (at) => ({ ...at, column: at.column + 1 })],
  ['ArrowLeft', (at) => ({ ...at, column: at.column - 1 })],
  ['PageDown', (at, { page }) => ({ ...at, row: at.row + page })],
  ['PageUp', (at, { page }) => ({ ...at, row: at.row - page })],
  ['Home', (at) => ({ ...at, column: 0 })],
  ['End', (at, { columns }) => ({ ...at, column: columns - 1 })],
]);

// With Control (or Command), Home and End go to the grid's first and last cell.
const CORNERS: ReadonlyMap<string, Move> = new Map<string, Move>([
  ['Home', () => ({ row: -1, column: 0 })],
  ['End', (_at, { rows, columns }) => ({ row: rows - 1, column: columns - 1 })],
]);

const clamp = (value: number, low: number, high: number): number => Math.min(Math.max(value, low), high);

/** The cell `key` moves to from `at`, kept inside the grid, or `at` itself for a key that moves nothing. */
export function moved(key: string, corner: boolean, at: GridCell, size: GridSize): { readonly handled: boolean; readonly to: GridCell } {
  const move = (corner ? CORNERS.get(key) : undefined) ?? MOVES.get(key);
  if (move === undefined || size.columns === 0) return { handled: false, to: at };
  const to = move(at, size);
  return { handled: true, to: { row: clamp(to.row, -1, size.rows - 1), column: clamp(to.column, 0, size.columns - 1) } };
}
