// The Loops view: a left column with the file's facts and the loops as a virtual tree, and a right
// side with the path of the selected segment over the place of the segment's detail.
import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import { levelOf } from '../../../components/ox-level-mark/ox-level-mark.ts';
import '../../../components/ox-button/ox-button.ts';
import '../../../components/ox-path-bar/ox-path-bar.ts';
import type { PathStep } from '../../../components/ox-path-bar/ox-path-bar.ts';
import '../../../components/ox-virtual-list/ox-virtual-list.ts';
import type { ListSelection, OxRangeChangeDetail, OxVirtualList, TreeItem } from '../../../components/ox-virtual-list/ox-virtual-list.ts';
import type { LoadedFile, LoopRow } from '../../../engine/index.ts';
import { NO_COUNT, NO_FILE, isLoaded, readFailed } from '../../frame-data.ts';
import type { ViewRow, ViewedFile } from '../../frame-data.ts';
import { LOOPS_ID, NOTHING_SHOWN, NOT_ARRIVED, showEvent, shownEvent } from '../../navigation.ts';
import type { Arrival, ShowDetail } from '../../navigation.ts';
import { NOTHING, selectEvent } from '../../selection.ts';
import type { Selection } from '../../selection.ts';
import { rowAt } from '../../segment-pages/page-cache.ts';
import { PageCacheController } from '../../segment-pages/page-cache-controller.ts';
import { belowTransactions, move, reveal, rowOf, segmentsOf, treeOf, typeAhead, visibleRows } from './tree.ts';
import type { Tree, TreeRow } from './tree.ts';
import { nameOf, rowStyles, rowView, treeItemOf } from './rows.ts';
import { defineSegmentDetail } from './segment-detail.ts';
import styles from './loops-view.css?inline';

/** A file over this many segments opens with its loops below the transactions collapsed: past it an open tree is too long to read. */
export const COLLAPSE_ABOVE = 1_500;
const ROW_HEIGHT = 24;
const TYPE_AHEAD_MS = 600;

/** The loops of the file the view shows: being read, read with the tree's state, unavailable or failed, with the reason. */
type Loops =
  | { readonly kind: 'loading' }
  | { readonly kind: 'loaded'; readonly tree: Tree; readonly closed: ReadonlySet<number>; readonly rows: readonly TreeRow[] }
  | { readonly kind: 'unavailable' | 'failed'; readonly reason: string };

const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

// The loops that hold a row, outermost first, from its loop or its parent row.
function chainOf(tree: Tree, rows: readonly TreeRow[], at: number): readonly number[] {
  const chain: number[] = [];
  for (let row = rows[at]; row !== undefined; ) {
    if (row.kind === 'loop') chain.unshift(row.loop);
    row = row.place.parent.kind === 'row' ? rows[row.place.parent.index] : undefined;
  }
  return chain.filter((loop) => tree.loops[loop] !== undefined);
}

/**
 * The Loops view of a loaded file: its facts, its loops as a tree with level marks, and the path
 * of the selected segment; a new file object, a new file or mask, reads its loops again.
 *
 * @slot - The file's facts, placed at the top of the left column.
 * @fires oxedi-select - The user chose a segment, or an element or component in its detail; `detail.selection` names it.
 * @fires oxedi-shown-range - The rows in view changed; `detail.range` holds the segments they stand for.
 * @fires oxedi-show - The user asked, in the detail, to read the segment in another view; `detail` names the view and the segment.
 * @csspart tree - The tree of loops and segments.
 * @csspart detail - The selected segment's detail.
 */
export class OxediLoopsView extends LitElement {
  static override properties = { file: { attribute: false }, selection: { attribute: false }, arrival: { attribute: false }, loops: { state: true } };

  // A getter, not a field: the element's module then has no work at load, so a build can leave it out.
  static override get styles() {
    return [rowStyles, unsafeCSS(styles)];
  }

  declare file: ViewedFile;
  declare selection: Selection;
  /** Set when a show intent opened this view: the focus then moves to the selected segment's row. */
  declare arrival: Arrival;
  private declare loops: Loops;
  readonly #pages = new PageCacheController(this);
  #typed = { text: '', at: 0 };
  // The arrival whose row took the focus already.
  #focusedTurn = 0;

  constructor() {
    super();
    this.file = NO_FILE;
    this.selection = NOTHING;
    this.arrival = NOT_ARRIVED;
    this.loops = { kind: 'loading' };
  }

  // Untyped keys: `loops` is private, and a change of it reveals the selection too.
  protected override willUpdate(changed: PropertyValues): void {
    if (changed.has('file')) this.#read(this.file);
    if (changed.has('selection') || changed.has('loops')) this.#revealSelection();
  }

  // An arrival before the loops are read waits for them: the row exists only once they are.
  protected override updated(changed: PropertyValues): void {
    const { loops, selection, arrival } = this;
    if (!(changed.has('arrival') || changed.has('loops')) || arrival.kind === 'none' || loops.kind !== 'loaded' || selection.kind === 'none') return;
    if (this.#focusedTurn === arrival.turn) return;
    this.#focusedTurn = arrival.turn;
    this.#listElement()?.focusRow(rowOf(loops.tree, loops.rows, selection.segment));
  }

  override render(): TemplateResult {
    const { file } = this;
    if (!isLoaded(file)) return html``;
    const { summary } = file.facts;
    return html`<div class="left">
        <details open><summary>File facts <span class="version">${summary.transactionSet} ${summary.specVersion}</span></summary><slot></slot></details>
        <h2 id="outline">Outline</h2>
        ${this.#tree()}
      </div>
      <div class="right">
        <ox-path-bar .steps=${this.#path()} @oxedi-path-step=${this.#stepped}></ox-path-bar>
        <oxedi-segment-detail part="detail" .file=${file} .selection=${this.selection} @oxedi-select=${this.#passOn} @oxedi-show=${this.#passOnShow}></oxedi-segment-detail>
      </div>`;
  }

  #read(file: ViewedFile): void {
    this.loops = { kind: 'loading' };
    this.#pages.fileChanged(file);
    if (!isLoaded(file)) return;
    const landed = (loops: Loops): void => {
      if (this.file === file) this.loops = loops;
    };
    file.repository.loops().then(
      (fact) => landed(fact.kind === 'read' ? this.#opened(file, fact.value) : fact),
      (error: unknown) => landed({ kind: 'failed', reason: reasonOf(error) }),
    );
  }

  #opened(file: LoadedFile, loops: readonly LoopRow[]): Loops {
    const total = file.facts.segments.kind === 'read' ? file.facts.segments.value : (loops[0]?.last ?? -1) + 1;
    const tree = treeOf(loops, total);
    const closed = total > COLLAPSE_ABOVE ? belowTransactions(tree) : new Set<number>();
    return { kind: 'loaded', tree, closed, rows: visibleRows(tree, closed) };
  }

  #set(closed: ReadonlySet<number>): void {
    if (this.loops.kind === 'loaded') this.loops = { ...this.loops, closed, rows: visibleRows(this.loops.tree, closed) };
  }

  #revealSelection(): void {
    const { loops, selection } = this;
    if (loops.kind !== 'loaded' || selection.kind === 'none') return;
    const closed = reveal(loops.tree, loops.closed, selection.segment);
    if (closed.size !== loops.closed.size) this.#set(closed);
  }

  #tree(): TemplateResult {
    const { loops } = this;
    switch (loops.kind) {
      case 'loading':
        return html`<p class="note" role="status">Reading the loops of the file…</p>`;
      case 'unavailable':
        return html`<p class="note">The engine does not read the loops of this file: ${loops.reason}</p>`;
      case 'failed':
        return readFailed(`The loops of the file were not read: ${loops.reason}`);
      case 'loaded':
        return this.#list(loops.tree, loops.rows);
    }
  }

  #list(tree: Tree, rows: readonly TreeRow[]): TemplateResult {
    return html`<ox-virtual-list
      part="tree"
      label="Loops of the file"
      semantics="tree"
      row-height=${ROW_HEIGHT}
      .count=${rows.length}
      .selected=${this.#selectedRow(tree, rows)}
      .treeItem=${(index: number) => this.#item(rows, index)}
      .renderRow=${(index: number) => this.#row(tree, rows, index)}
      @oxedi-range-change=${(event: CustomEvent<OxRangeChangeDetail>) => this.#ranged(tree, rows, event.detail)}
      @oxedi-row-select=${(event: CustomEvent<{ readonly index: number }>) => this.#chosen(rows, event.detail.index)}
      @keydown=${(event: KeyboardEvent) => this.#keyed(tree, rows, event)}
      @click=${(event: MouseEvent) => this.#clicked(rows, event)}
    ></ox-virtual-list>`;
  }

  #selectedRow(tree: Tree, rows: readonly TreeRow[]): ListSelection {
    const { selection } = this;
    if (selection.kind === 'none') return { kind: 'none' };
    const at = rowOf(tree, rows, selection.segment);
    return rows[at]?.kind === 'segment' ? { kind: 'row', index: at } : { kind: 'none' };
  }

  // The list asks only for indexes below its count, the rows' length.
  #item(rows: readonly TreeRow[], index: number): TreeItem {
    const row = rows[index];
    return row === undefined ? { level: 1, position: 1, siblings: 1, expanded: 'leaf' } : treeItemOf(row);
  }

  #row(tree: Tree, rows: readonly TreeRow[], index: number): TemplateResult {
    const row = rows[index];
    return row === undefined ? html`` : rowView(tree, row, (segment) => rowAt(this.#pages.cache, segment));
  }

  #ranged(tree: Tree, rows: readonly TreeRow[], { first, last, shown }: OxRangeChangeDetail): void {
    this.#shown(rows, first, last);
    this.dispatchEvent(shownEvent(shown.kind === 'rows' ? { kind: 'range', ...segmentsOf(tree, rows, shown.first, shown.last) } : NOTHING_SHOWN));
  }

  // The pages of each run of segment rows in view, so a collapsed loop between runs reads nothing.
  #shown(rows: readonly TreeRow[], first: number, last: number): void {
    const segments = rows.slice(first, last + 1).flatMap((row) => (row.kind === 'segment' ? [row.segment] : []));
    let start = 0;
    segments.forEach((segment, at) => {
      if (segments[at + 1] === segment + 1) return;
      this.#pages.shown(segments[start] ?? segment, segment);
      start = at + 1;
    });
  }

  #chosen(rows: readonly TreeRow[], index: number): void {
    const row = rows[index];
    if (row?.kind === 'segment') this.dispatchEvent(selectEvent({ kind: 'segment', segment: row.segment }));
  }

  #clicked(rows: readonly TreeRow[], event: MouseEvent): void {
    const target = event.target instanceof Element ? event.target.closest('[data-index]') : null;
    const row = rows[Number(target?.getAttribute('data-index'))];
    if (row?.kind === 'loop') this.#toggle(row.loop, row.open);
  }

  #toggle(loop: number, open: boolean): void {
    if (this.loops.kind !== 'loaded') return;
    const closed = new Set(this.loops.closed);
    if (open) closed.add(loop);
    else closed.delete(loop);
    this.#set(closed);
  }

  #keyed(tree: Tree, rows: readonly TreeRow[], event: KeyboardEvent): void {
    const target = event.target instanceof Element ? event.target.closest('[data-index]') : null;
    const at = Number(target?.getAttribute('data-index'));
    const row = rows[at];
    if (row === undefined || event.altKey || event.ctrlKey || event.metaKey) return;
    if ((event.key === 'Enter' || event.key === ' ') && row.kind === 'loop') return this.#act(event, { kind: row.open ? 'close' : 'open', loop: row.loop });
    if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') return this.#act(event, move(rows, at, event.key, 1));
    if (event.key.length === 1 && event.key !== ' ') {
      const now = event.timeStamp;
      this.#typed = { text: now - this.#typed.at < TYPE_AHEAD_MS ? this.#typed.text + event.key : event.key, at: now };
      this.#act(event, typeAhead(tree, rows, at, this.#typed.text));
    }
  }

  #act(event: KeyboardEvent, step: ReturnType<typeof move>): void {
    event.preventDefault();
    if (step.kind === 'focus') this.#listElement()?.focusRow(step.index);
    if (step.kind === 'open' || step.kind === 'close') this.#toggle(step.loop, step.kind === 'close');
  }

  #listElement(): OxVirtualList | undefined {
    return this.shadowRoot?.querySelector('ox-virtual-list') ?? undefined;
  }

  #path(): readonly PathStep[] {
    const { loops, selection } = this;
    if (loops.kind !== 'loaded' || selection.kind === 'none') return [];
    const at = rowOf(loops.tree, loops.rows, selection.segment);
    const steps = chainOf(loops.tree, loops.rows, at).map((loop): PathStep => ({ level: levelOf(loops.tree.loops[loop]?.depth ?? 0), label: nameOf(loops.tree.loops[loop]) }));
    return [...steps, { level: levelOf(steps.length), label: `segment ${selection.segment}` }];
  }

  // The detail's choice stops at this view's shadow root; the view announces it as its own.
  readonly #passOn = (event: CustomEvent<{ readonly selection: Selection }>): void => {
    event.stopPropagation();
    this.dispatchEvent(selectEvent(event.detail.selection));
  };

  readonly #passOnShow = (event: CustomEvent<ShowDetail>): void => {
    event.stopPropagation();
    this.dispatchEvent(showEvent(event.detail.view, event.detail.selection));
  };

  readonly #stepped = (event: CustomEvent<{ readonly index: number }>): void => {
    const { loops, selection } = this;
    if (loops.kind !== 'loaded' || selection.kind === 'none') return;
    const loop = chainOf(loops.tree, loops.rows, rowOf(loops.tree, loops.rows, selection.segment))[event.detail.index];
    const at = loops.rows.findIndex((row) => row.kind === 'loop' && row.loop === loop);
    if (at >= 0) this.#listElement()?.focusRow(at);
  };
}

/** Defines `<oxedi-loops-view>` on first use, so a build that never renders it leaves it out. */
export function defineLoopsView(): void {
  defineSegmentDetail();
  if (!customElements.get('oxedi-loops-view')) customElements.define('oxedi-loops-view', OxediLoopsView);
}

/** The Loops view's row in the views table: the facts it is handed go to the top of its left column. */
export const LOOPS_VIEW: ViewRow = {
  id: LOOPS_ID,
  label: 'Loops',
  count: () => NO_COUNT,
  render: ({ file, selection, facts, arrival }) => {
    defineLoopsView();
    return html`<oxedi-loops-view .file=${file} .selection=${selection} .arrival=${arrival}>${facts}</oxedi-loops-view>`;
  },
};

declare global {
  interface HTMLElementTagNameMap {
    'oxedi-loops-view': OxediLoopsView;
  }
}
