// The Diagnostics view: the file's diagnostics as cards in the order reported, filtered by SNIP
// level, read once per file object; at most MAX_CARDS cards are drawn.
import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import '../../../components/ox-button/ox-button.ts';
import '../../../components/ox-choice-group/ox-choice-group.ts';
import type { DiagnosticRow, SegmentDetail } from '../../../engine/index.ts';
import { NO_FILE, counted, isLoaded, readFailed } from '../../frame-data.ts';
import type { ViewRow, ViewedFile } from '../../frame-data.ts';
import { LOOPS_ID, showEvent } from '../../navigation.ts';
import { NOTHING } from '../../selection.ts';
import type { Selection } from '../../selection.ts';
import { rowAt } from '../../segment-pages/page-cache.ts';
import { PageCacheController } from '../../segment-pages/page-cache-controller.ts';
import { diagnosticCard, diagnosticCardStyles } from './diagnostic-card.ts';
import type { CardLine } from './diagnostic-card.ts';
import { ALL, choicesOf, countsOf, filterOf, passes, valueOf } from './filter.ts';
import type { Counts, Filter } from './filter.ts';
import styles from './diagnostics-view.css?inline';

// What the person does to move the view themselves, which ends an owed reveal.
const MOVES = ['wheel', 'keydown', 'pointerdown', 'touchstart'] as const;

/** The most cards drawn at once: each is a full alert, and a file broken in thousands of places must not stall the page. */
export const MAX_CARDS = 200;

/** The diagnostics the view shows: being read, unavailable or failed with the reason, or read with the filter. */
type Diagnostics =
  | { readonly kind: 'loading' }
  | { readonly kind: 'unavailable' | 'failed'; readonly reason: string }
  | { readonly kind: 'loaded'; readonly rows: readonly DiagnosticRow[]; readonly counts: Counts; readonly filter: Filter };

const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

type Decoded = Extract<SegmentDetail, { readonly kind: 'shown' }>;

// The selection names a card's place: the same segment, and the same element when it names one.
function names(selection: Selection, { place }: DiagnosticRow): boolean {
  if (selection.kind === 'none' || place.kind === 'file' || place.segment !== selection.segment) return false;
  return selection.kind === 'segment' || (place.kind !== 'segment' && place.element === selection.element);
}

/**
 * The Diagnostics view of a loaded file: its diagnostics as cards, filtered by SNIP level.
 *
 * @fires oxedi-show - The user asked to show a diagnostic's place in the Loops view; `detail` names the view and the place.
 */
export class OxediDiagnosticsView extends LitElement {
  static override properties = { file: { attribute: false }, selection: { attribute: false }, diagnostics: { state: true }, decoded: { state: true } };

  static override styles = [diagnosticCardStyles, unsafeCSS(styles)];

  declare file: ViewedFile;
  declare selection: Selection;
  private declare diagnostics: Diagnostics;
  // The drawn cards' segments decoded, by segment; empty until their one read lands, and while masked.
  private declare decoded: ReadonlyMap<number, Decoded>;
  readonly #pages = new PageCacheController(this);
  // A selection's card is owed a reveal until the person moves the view themselves: the cards are
  // elements that lay out after this one, and the view may be hidden, so each resize of the cards'
  // list (drawn, laid out, shown) reveals the card again while it is owed.
  #owed = false;
  readonly #resizes = new ResizeObserver(() => this.#reveal());
  readonly #moved = (): void => {
    this.#owed = false;
  };

  constructor() {
    super();
    this.file = NO_FILE;
    this.selection = NOTHING;
    this.diagnostics = { kind: 'loading' };
    this.decoded = new Map();
  }

  override connectedCallback(): void {
    super.connectedCallback();
    for (const type of MOVES) this.addEventListener(type, this.#moved, { passive: true });
  }

  override disconnectedCallback(): void {
    super.disconnectedCallback();
    this.#resizes.disconnect();
    for (const type of MOVES) this.removeEventListener(type, this.#moved);
  }

  protected override updated(changed: PropertyValues): void {
    const list = this.shadowRoot?.querySelector('.cards');
    if (list instanceof Element) this.#resizes.observe(list);
    if (changed.has('selection')) this.#owed = this.selection.kind !== 'none';
    if (changed.has('selection') || changed.has('diagnostics')) this.#reveal();
  }

  // The card the selection names, among at most MAX_CARDS drawn, is scrolled into view.
  #reveal(): void {
    if (this.#owed && this.checkVisibility()) this.shadowRoot?.querySelector('ox-alert[aria-current="true"]')?.scrollIntoView({ block: 'nearest' });
  }

  // Untyped keys: `diagnostics` is private; a change of it asks for the lines of the cards drawn.
  protected override willUpdate(changed: PropertyValues): void {
    if (changed.has('file')) this.#read(this.file);
    if (changed.has('diagnostics')) this.#readLines();
  }

  override render(): TemplateResult {
    const { diagnostics } = this;
    switch (diagnostics.kind) {
      case 'loading':
        return html`<p class="note" role="status">Reading the diagnostics of the file…</p>`;
      case 'unavailable':
        return html`<p class="note">The engine does not give the diagnostics of this file: ${diagnostics.reason}</p>`;
      case 'failed':
        return readFailed(`The diagnostics of the file were not read: ${diagnostics.reason}`);
      case 'loaded':
        return this.#loaded(diagnostics.rows, diagnostics.counts, diagnostics.filter);
    }
  }

  #read(file: ViewedFile): void {
    this.diagnostics = { kind: 'loading' };
    this.#pages.fileChanged(file);
    if (!isLoaded(file)) return;
    const landed = (diagnostics: Diagnostics): void => {
      if (this.file === file) this.diagnostics = diagnostics;
    };
    file.repository.diagnostics().then(
      (fact) => landed(fact.kind === 'read' ? { kind: 'loaded', rows: fact.value, counts: countsOf(fact.value), filter: ALL } : fact),
      (error: unknown) => landed({ kind: 'failed', reason: reasonOf(error) }),
    );
  }

  #shown(): readonly DiagnosticRow[] {
    const { diagnostics } = this;
    return diagnostics.kind === 'loaded' ? diagnostics.rows.filter((row) => passes(diagnostics.filter, row)) : [];
  }

  // One statement decodes every drawn card's segment, over the window they span, so the lines can mark
  // the element at fault; masked there is no line to mark.
  #readLines(): void {
    this.decoded = new Map();
    const segments = [...new Set(this.#shown().slice(0, MAX_CARDS).flatMap(({ place }) => (place.kind === 'file' ? [] : [place.segment])))];
    for (const segment of segments) this.#pages.shown(segment, segment);
    const { file, diagnostics } = this;
    if (!isLoaded(file) || file.mask === 'masked' || segments.length === 0) return;
    file.repository.segmentDetails(segments).then(
      (details) => {
        if (this.file !== file || this.diagnostics !== diagnostics) return;
        this.decoded = new Map(details.flatMap((detail): [number, Decoded][] => (detail.kind === 'shown' ? [[detail.segment, detail]] : [])));
      },
      // A read that fails leaves each card its plain line, without the mark.
      () => undefined,
    );
  }

  #loaded(rows: readonly DiagnosticRow[], counts: Counts, filter: Filter): TemplateResult {
    const shown = this.#shown();
    const more = shown.length - MAX_CARDS;
    const lineOf = ({ place }: DiagnosticRow): CardLine => {
      if (place.kind === 'file') return { kind: 'none' };
      const detail = this.decoded.get(place.segment);
      return detail === undefined ? { kind: 'segment', cached: rowAt(this.#pages.cache, place.segment) } : { kind: 'decoded', detail };
    };
    return html`<div class="head">
        <h2>Diagnostics</h2>
        <p>${rows.length === 0 ? 'The engine reported no diagnostic for this file.' : `${rows.length} diagnostics, by the SNIP level of their rule.`}</p>
        ${rows.length === 0 ? nothing : html`<ox-choice-group label="Show" value=${valueOf(filter)} .choices=${choicesOf(counts)} @oxedi-choice=${this.#filtered}></ox-choice-group>`}
      </div>
      <ul class="cards">
        ${shown.slice(0, MAX_CARDS).map(
          (row) => html`<li>${diagnosticCard({ row, line: lineOf(row), selected: names(this.selection, row), onShow: (selection) => this.dispatchEvent(showEvent(LOOPS_ID, selection)) })}</li>`,
        )}
      </ul>
      ${more > 0 ? html`<p class="note">${more} more diagnostics are not drawn: the view draws the first ${MAX_CARDS}.</p>` : nothing}`;
  }

  readonly #filtered = (event: CustomEvent<{ readonly value: string }>): void => {
    if (this.diagnostics.kind === 'loaded') this.diagnostics = { ...this.diagnostics, filter: filterOf(event.detail.value) };
  };
}

if (!customElements.get('oxedi-diagnostics-view')) {
  customElements.define('oxedi-diagnostics-view', OxediDiagnosticsView);
}

/** The Diagnostics view's row in the views table: its tab counts the diagnostics, and it leaves the facts out. */
export const DIAGNOSTICS_VIEW: ViewRow = {
  id: 'diagnostics',
  label: 'Diagnostics',
  count: (facts) => counted(facts.diagnostics, 'diagnostics'),
  render: ({ file, selection }) => html`<oxedi-diagnostics-view .file=${file} .selection=${selection}></oxedi-diagnostics-view>`,
};

declare global {
  interface HTMLElementTagNameMap {
    'oxedi-diagnostics-view': OxediDiagnosticsView;
  }
}
