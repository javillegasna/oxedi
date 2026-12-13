import { LitElement, html, nothing, render, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import { repeat } from 'lit/directives/repeat.js';
import { styleMap } from 'lit/directives/style-map.js';
import styles from './ox-virtual-list.css?inline';
import { MissingInput } from '../checks.ts';
import { renderedOf, revealOffset, windowOf } from './window.ts';
import type { Range } from './window.ts';

/** Which row is selected: none, or the row at a 0-based index. */
export type ListSelection = { readonly kind: 'none' } | { readonly kind: 'row'; readonly index: number };

export interface OxRangeChangeDetail {
  /** 0-based, included. */
  readonly first: number;
  /** 0-based, included. */
  readonly last: number;
}

export interface OxRowSelectDetail {
  /** 0-based. */
  readonly index: number;
}

const OVERSCAN = 6;

/**
 * A long single-select list whose rows are drawn only while near the viewport, as an APG listbox.
 *
 * @slot - The drawn rows, which the list writes as its own children (each a `role="option"` element), so the owner's styles reach their content.
 * @csspart viewport - The scrolling box, which the host's height sizes.
 * @fires oxedi-range-change - The rows drawn changed; `detail` holds the first and last index, so the owner can load them.
 * @fires oxedi-row-select - The user chose a row by pointer or keyboard; `detail.index` is its index.
 */
export class OxVirtualList extends LitElement {
  static override properties = {
    count: { type: Number },
    rowHeight: { type: Number, attribute: 'row-height' },
    label: {},
    selected: { attribute: false },
    renderRow: { attribute: false },
    offset: { state: true },
    viewport: { state: true },
    focused: { state: true },
  };

  static override styles = unsafeCSS(styles);

  /** Rows in the list; a value that is not a non-negative safe integer counts as 0. */
  declare count: number;
  /** Every row's height in pixels. */
  declare rowHeight: number;
  /** The list's accessible name; required. */
  declare label: string;
  /** The selected row, kept in view whenever it changes. */
  declare selected: ListSelection;
  /** The content of the row at an index. */
  declare renderRow: (index: number) => TemplateResult;
  private declare offset: number;
  private declare viewport: number;
  private declare focused: number;

  private shown: Range = { kind: 'empty' };
  private readonly resizes = new ResizeObserver(([entry]) => {
    this.viewport = entry?.contentRect.height ?? 0;
  });
  private readonly unnamed = new MissingInput('<ox-virtual-list> has no label: name the list, as label="Segments"');

  constructor() {
    super();
    this.count = 0;
    this.rowHeight = 24;
    this.label = '';
    this.selected = { kind: 'none' };
    this.renderRow = () => html``;
    this.offset = 0;
    this.viewport = 0;
    this.focused = 0;
  }

  override disconnectedCallback(): void {
    super.disconnectedCallback();
    this.resizes.disconnect();
  }

  protected override firstUpdated(): void {
    const box = this.box();
    if (box !== undefined) this.resizes.observe(box);
    if (this.selected.kind === 'row') this.reveal(this.selected.index, false);
  }

  protected override willUpdate(changed: PropertyValues<this>): void {
    if (!(Number.isSafeInteger(this.count) && this.count >= 0)) this.count = 0;
    this.focused = Math.min(this.focused, Math.max(this.count - 1, 0));
    if (changed.has('selected') && this.selected.kind === 'row') this.reveal(this.selected.index, false);
  }

  protected override updated(): void {
    this.unnamed.check(this.label === '');
    const range = windowOf({ count: this.count, rowHeight: this.rowHeight, offset: this.offset, viewport: this.viewport, overscan: OVERSCAN });
    render(repeat(renderedOf(range, this.focused, this.count), (index) => index, (index) => this.row(index)), this);
    if (sameRange(range, this.shown)) return;
    this.shown = range;
    if (range.kind === 'rows') this.announce('oxedi-range-change', { first: range.first, last: range.last });
  }

  // The rows are the host's children, slotted here, so the owner styles their content.
  override render(): TemplateResult {
    return html`<div part="viewport" role="listbox" aria-label=${this.label || nothing} @scroll=${this.scrolled} @keydown=${this.keyed} @click=${this.clicked}>
      <div class="rows" style=${styleMap({ height: `${this.count * this.rowHeight}px` })}><slot></slot></div>
    </div>`;
  }

  private row(index: number): TemplateResult {
    const selected = this.selected.kind === 'row' && this.selected.index === index;
    const place = styleMap({ top: `${index * this.rowHeight}px`, height: `${this.rowHeight}px` });
    return html`<div role="option" data-index=${index} style=${place} aria-setsize=${this.count} aria-posinset=${index + 1}
      aria-selected=${String(selected)} tabindex=${index === this.focused ? 0 : -1}>${this.renderRow(index)}</div>`;
  }

  private box(): HTMLElement | undefined {
    const box = this.shadowRoot?.querySelector('[part="viewport"]');
    return box instanceof HTMLElement ? box : undefined;
  }

  private readonly scrolled = (): void => {
    this.offset = this.box()?.scrollTop ?? 0;
  };

  private readonly clicked = (event: Event): void => {
    const row = event.target instanceof Element ? event.target.closest('[role="option"]') : null;
    const index = Number(row?.getAttribute('data-index'));
    if (row !== null && Number.isSafeInteger(index)) this.choose(index);
  };

  private readonly keyed = (event: KeyboardEvent): void => {
    const page = Math.max(Math.floor(this.viewport / this.rowHeight) - 1, 1);
    const step = STEPS.get(event.key);
    if (step === undefined || this.count === 0) return;
    event.preventDefault();
    this.choose(Math.min(Math.max(step(this.focused, page, this.count), 0), this.count - 1));
    void this.updateComplete.then(() => this.querySelector<HTMLElement>(`:scope > [data-index="${this.focused}"]`)?.focus());
  };

  private choose(index: number): void {
    this.focused = index;
    this.reveal(index, true);
    this.announce('oxedi-row-select', { index });
  }

  // A row chosen here is in view already; one selected elsewhere may need the list to scroll.
  private reveal(index: number, chosen: boolean): void {
    const box = this.box();
    if (!chosen) this.focused = index;
    if (box === undefined) return;
    box.scrollTop = revealOffset(index, this.rowHeight, box.scrollTop, this.viewport);
    this.offset = box.scrollTop;
  }

  private announce(type: string, detail: OxRangeChangeDetail | OxRowSelectDetail): void {
    this.dispatchEvent(new CustomEvent(type, { detail, bubbles: true, composed: true }));
  }
}

const sameRange = (a: Range, b: Range): boolean =>
  a.kind === b.kind && (a.kind === 'empty' || (b.kind === 'rows' && a.first === b.first && a.last === b.last));

// Each key's next index from the focused one, the rows in a page and the count; out of range is clamped.
const STEPS = new Map<string, (at: number, page: number, count: number) => number>([
  ['ArrowDown', (at) => at + 1],
  ['ArrowUp', (at) => at - 1],
  ['PageDown', (at, page) => at + page],
  ['PageUp', (at, page) => at - page],
  ['Home', () => 0],
  ['End', (_at, _page, count) => count - 1],
]);

if (!customElements.get('ox-virtual-list')) {
  customElements.define('ox-virtual-list', OxVirtualList);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-virtual-list': OxVirtualList;
  }
  interface HTMLElementEventMap {
    'oxedi-range-change': CustomEvent<OxRangeChangeDetail>;
    'oxedi-row-select': CustomEvent<OxRowSelectDetail>;
  }
}
