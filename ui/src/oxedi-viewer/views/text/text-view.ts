// The Text view: one segment per line in file order on a virtual list, the selected segment marked,
// its text read page by page from the loaded file into the view's own cache.
import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import '../../../components/ox-virtual-list/ox-virtual-list.ts';
import type { ListSelection, OxRangeChangeDetail } from '../../../components/ox-virtual-list/ox-virtual-list.ts';
import type { SegmentId } from '../../../engine/index.ts';
import { NO_COUNT, NO_FILE, byFact, isLoaded } from '../../frame-data.ts';
import type { ViewRow, ViewedFile } from '../../frame-data.ts';
import { NOTHING_SHOWN, NOT_ARRIVED, TEXT_ID, shownEvent } from '../../navigation.ts';
import type { Arrival } from '../../navigation.ts';
import { NOTHING, selectEvent } from '../../selection.ts';
import type { Selection } from '../../selection.ts';
import { rowAt } from '../../segment-pages/page-cache.ts';
import type { CachedRow } from '../../segment-pages/page-cache.ts';
import { PageCacheController } from '../../segment-pages/page-cache-controller.ts';
import styles from './text-view.css?inline';

/** One line of the view, whatever its page holds. */
type Line =
  | { readonly kind: 'pending' }
  | { readonly kind: 'failed'; readonly reason: string }
  | { readonly kind: 'shown'; readonly id: SegmentId; readonly text: string }
  | { readonly kind: 'hidden'; readonly id: SegmentId };

function lineOf(cached: CachedRow): Line {
  if (cached.kind !== 'row') return cached;
  const { id, text } = cached.row;
  return text.kind === 'shown' ? { kind: 'shown', id, text: text.text } : { kind: 'hidden', id };
}

const idText = (id: SegmentId): string => (id.kind === 'named' ? id.id : '');

function body(line: Line): TemplateResult {
  switch (line.kind) {
    case 'pending':
      return html`<span class="note">Reading this part of the file…</span>`;
    case 'failed':
      return html`<span class="note">This part of the file was not read: ${line.reason}</span>`;
    case 'shown':
      return html`<span class="text">${line.text}</span>`;
    case 'hidden':
      return html`<span class="id">${idText(line.id)}</span><span class="note">text hidden while masked</span>`;
  }
}

const selectedOf = (selection: Selection): ListSelection =>
  selection.kind === 'none' ? { kind: 'none' } : { kind: 'row', index: selection.segment };

/**
 * The Text view of a loaded file: its segments one per line, read a page at a time; a new file
 * object, a new file or mask, starts its pages again.
 *
 * @fires oxedi-select - The user chose a segment; `detail.selection` names it.
 * @fires oxedi-shown-range - The lines in view changed; `detail.range` holds their segments.
 * @csspart text-view - The list of the file's segments.
 */
export class OxediTextView extends LitElement {
  static override properties = { file: { attribute: false }, selection: { attribute: false }, arrival: { attribute: false } };

  static override styles = unsafeCSS(styles);

  declare file: ViewedFile;
  declare selection: Selection;
  /** Set when a show intent opened this view: the focus then moves to the selected line. */
  declare arrival: Arrival;
  readonly #pages = new PageCacheController(this);

  constructor() {
    super();
    this.file = NO_FILE;
    this.selection = NOTHING;
    this.arrival = NOT_ARRIVED;
  }

  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has('file')) this.#pages.fileChanged(this.file);
  }

  protected override updated(changed: PropertyValues<this>): void {
    if (!changed.has('arrival') || this.arrival.kind === 'none' || this.selection.kind === 'none') return;
    this.shadowRoot?.querySelector('ox-virtual-list')?.focusRow(this.selection.segment);
  }

  override render(): TemplateResult | typeof nothing {
    const { file } = this;
    if (!isLoaded(file)) return nothing;
    const refused = (reason: string): TemplateResult => html`<p class="empty">The segments of the file were not read: ${reason}</p>`;
    return byFact(file.facts.segments, (count) => this.#list(count), refused);
  }

  // A line is a segment, so the lines shown are the segments shown.
  #ranged({ first, last, shown }: OxRangeChangeDetail): void {
    this.#pages.shown(first, last);
    this.dispatchEvent(shownEvent(shown.kind === 'rows' ? { kind: 'range', first: shown.first, last: shown.last } : NOTHING_SHOWN));
  }

  #list(count: number): TemplateResult {
    const pages = this.#pages.cache;
    const row = (index: number): TemplateResult => html`<span class="num">${index}</span>${body(lineOf(rowAt(pages, index)))}`;
    return html`<ox-virtual-list
      part="text-view"
      label="Segments of the file"
      row-height="21"
      .count=${count}
      .selected=${selectedOf(this.selection)}
      .renderRow=${row}
      @oxedi-range-change=${(event: CustomEvent<OxRangeChangeDetail>) => this.#ranged(event.detail)}
      @oxedi-row-select=${(event: CustomEvent<{ readonly index: number }>) => this.dispatchEvent(selectEvent({ kind: 'segment', segment: event.detail.index }))}
    ></ox-virtual-list>`;
  }
}

/** The Text view's row in the views table. */
export const TEXT_VIEW: ViewRow = {
  id: TEXT_ID,
  label: 'Text',
  count: () => NO_COUNT,
  render: ({ file, selection, arrival }) => html`<oxedi-text-view .file=${file} .selection=${selection} .arrival=${arrival}></oxedi-text-view>`,
};

if (!customElements.get('oxedi-text-view')) {
  customElements.define('oxedi-text-view', OxediTextView);
}

declare global {
  interface HTMLElementTagNameMap {
    'oxedi-text-view': OxediTextView;
  }
}
