import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import { repeat } from 'lit/directives/repeat.js';
import { styleMap } from 'lit/directives/style-map.js';
import styles from './ox-data-grid.css?inline';
import { MissingInput } from '../checks.ts';
import { renderedOf, revealOffset, windowOf } from '../ox-virtual-list/window.ts';
import { moved } from './moves.ts';
import type { GridCell } from './moves.ts';

/** One column: its name, a line under it (such as its type), which side its cells keep to, and how wide it may grow. */
export interface GridColumn {
  readonly name: string;
  readonly detail: string;
  readonly align: 'start' | 'end';
  /** `text` stops at 40 characters; `wide`, for cells that hold several values, at 160. */
  readonly fit: 'text' | 'wide';
}

const OVERSCAN = 8;
// A column's width in characters: as wide as its widest text among the rows measured, within these bounds.
const [NARROWEST, MEASURED] = [6, 200];
const WIDEST = { text: 40, wide: 160 } as const;

/**
 * A read-only APG data grid over many rows, drawn only while near the viewport; one cell takes the focus at a time.
 *
 * @csspart viewport - The scrolling box, which the host's height sizes.
 */
export class OxDataGrid extends LitElement {
  static override properties = {
    columns: { attribute: false },
    rowCount: { attribute: false },
    cell: { attribute: false },
    label: {},
    rowHeight: { type: Number, attribute: 'row-height' },
    offset: { state: true },
    viewport: { state: true },
    active: { state: true },
  };

  static override styles = unsafeCSS(styles);

  declare columns: readonly GridColumn[];
  /** Data rows, the header row apart; a value that is not a non-negative safe integer counts as 0. */
  declare rowCount: number;
  /** The text of the cell at a 0-based row and column. */
  declare cell: (row: number, column: number) => string;
  /** The grid's accessible name; required. */
  declare label: string;
  declare rowHeight: number;
  private declare offset: number;
  private declare viewport: number;
  private declare active: GridCell;

  private widths = '';
  private chars: readonly number[] = [];
  private focusing = false;
  private readonly resizes = new ResizeObserver(([entry]) => {
    this.viewport = entry?.contentRect.height ?? 0;
  });
  private readonly unnamed = new MissingInput('<ox-data-grid> has no label: name the grid, as label="Result"');

  constructor() {
    super();
    this.columns = [];
    this.rowCount = 0;
    this.cell = () => '';
    this.label = '';
    this.rowHeight = 26;
    this.offset = 0;
    this.viewport = 0;
    this.active = { row: -1, column: 0 };
  }

  override disconnectedCallback(): void {
    super.disconnectedCallback();
    this.resizes.disconnect();
  }

  protected override firstUpdated(): void {
    const box = this.box();
    if (box !== undefined) this.resizes.observe(box);
  }

  protected override willUpdate(changed: PropertyValues<this>): void {
    if (!(Number.isSafeInteger(this.rowCount) && this.rowCount >= 0)) this.rowCount = 0;
    if (changed.has('columns') || changed.has('rowCount') || changed.has('cell')) {
      this.chars = this.columns.map((_, column) => this.widthOf(column));
      this.widths = this.chars.map((width) => `${width}ch`).join(' ');
      this.active = { row: Math.min(this.active.row, this.rowCount - 1), column: Math.min(this.active.column, Math.max(this.columns.length - 1, 0)) };
    }
  }

  protected override updated(): void {
    this.unnamed.check(this.label === '');
    if (!this.focusing) return;
    this.focusing = false;
    this.shadowRoot?.querySelector<HTMLElement>('[tabindex="0"]')?.focus();
  }

  override render(): TemplateResult {
    const range = windowOf({ count: this.rowCount, rowHeight: this.rowHeight, offset: this.offset, viewport: this.viewport - this.rowHeight, overscan: OVERSCAN });
    const rows = renderedOf(range, this.active.row, this.rowCount);
    return html`<div part="viewport" role="grid" aria-label=${this.label || nothing} aria-readonly="true" aria-rowcount=${this.rowCount + 1}
      aria-colcount=${this.columns.length} style=${styleMap({ '--ox-grid-columns': this.widths, '--ox-grid-row': `${this.rowHeight}px` })}
      @scroll=${this.scrolled} @keydown=${this.keyed} @click=${this.clicked}>
      <div role="row" class="head" aria-rowindex="1">${this.columns.map((column, index) => this.header(column, index))}</div>
      <div class="rows" role="rowgroup" style=${styleMap({ height: `${this.rowCount * this.rowHeight}px` })}>
        ${repeat(rows, (row) => row, (row) => this.row(row))}
      </div>
    </div>`;
  }

  private header({ name, detail, align }: GridColumn, column: number): TemplateResult {
    return html`<div role="columnheader" class=${align} data-row="-1" data-column=${column} aria-colindex=${column + 1} tabindex=${this.tabOf(-1, column)}>
      <span class="name">${name}</span> <span class="detail">${detail}</span>
    </div>`;
  }

  private row(row: number): TemplateResult {
    return html`<div role="row" class="row" aria-rowindex=${row + 2} style=${styleMap({ top: `${row * this.rowHeight}px` })}>
      ${this.columns.map((_, column) => this.gridCell(row, column, this.cell(row, column)))}
    </div>`;
  }

  // A text its column cuts is whole in the cell's title.
  private gridCell(row: number, column: number, text: string): TemplateResult {
    const cut = text.length + 2 > (this.chars[column] ?? 0);
    return html`<div role="gridcell" class=${this.columns[column]?.align ?? 'start'} data-row=${row} data-column=${column} aria-colindex=${column + 1} tabindex=${this.tabOf(row, column)} title=${cut ? text : nothing}>${text}</div>`;
  }

  private tabOf(row: number, column: number): number {
    return row === this.active.row && column === this.active.column ? 0 : -1;
  }

  private widthOf(column: number): number {
    const { name, detail, fit } = this.columns[column] ?? { name: '', detail: '', fit: 'text' as const };
    let widest = Math.max(name.length, detail.length);
    for (let row = 0; row < Math.min(this.rowCount, MEASURED); row += 1) widest = Math.max(widest, this.cell(row, column).length);
    return Math.min(Math.max(widest + 2, NARROWEST), WIDEST[fit]);
  }

  private box(): HTMLElement | undefined {
    const box = this.shadowRoot?.querySelector('[part="viewport"]');
    return box instanceof HTMLElement ? box : undefined;
  }

  private readonly scrolled = (): void => {
    this.offset = this.box()?.scrollTop ?? 0;
  };

  private readonly clicked = (event: Event): void => {
    const target = event.target instanceof Element ? event.target.closest('[data-row]') : null;
    const [row, column] = [Number(target?.getAttribute('data-row')), Number(target?.getAttribute('data-column'))];
    if (target !== null && Number.isSafeInteger(row) && Number.isSafeInteger(column)) this.activate({ row, column });
  };

  private readonly keyed = (event: KeyboardEvent): void => {
    const page = Math.max(Math.floor(this.viewport / this.rowHeight) - 2, 1);
    const { handled, to } = moved(event.key, event.ctrlKey || event.metaKey, this.active, { rows: this.rowCount, columns: this.columns.length, page });
    if (!handled) return;
    event.preventDefault();
    this.activate(to);
  };

  // The active cell's row is scrolled into view below the sticky header, and the cell takes the focus.
  private activate(cell: GridCell): void {
    this.active = cell;
    this.focusing = true;
    const box = this.box();
    if (box === undefined || cell.row < 0) return;
    box.scrollTop = revealOffset(cell.row, this.rowHeight, box.scrollTop, this.viewport - this.rowHeight);
    this.offset = box.scrollTop;
  }
}

if (!customElements.get('ox-data-grid')) {
  customElements.define('ox-data-grid', OxDataGrid);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-data-grid': OxDataGrid;
  }
}
