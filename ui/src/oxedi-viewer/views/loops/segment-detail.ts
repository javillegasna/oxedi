// The segment detail: the selected segment as a decoded line over its elements table and the lines
// around it, read through the repository once per segment and file.
import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import '../../../components/ox-button/ox-button.ts';
import '../../../components/ox-segment-ruler/ox-segment-ruler.ts';
import type { SegmentDetail, SegmentId } from '../../../engine/index.ts';
import { NO_FILE, isLoaded } from '../../frame-data.ts';
import type { ViewedFile } from '../../frame-data.ts';
import { NOTHING, selectEvent } from '../../selection.ts';
import type { Selection } from '../../selection.ts';
import { PageCacheController } from '../../segment-pages/page-cache-controller.ts';
import { NOT_POINTED, componentKey, elementKey, piecesOf, rowsOf } from './detail-data.ts';
import type { HiddenDetail, Pointed, ShownDetail } from './detail-data.ts';
import { elementsTable, elementsTableStyles } from './elements-table.ts';
import { aroundOf, linesAround, linesAroundStyles } from './lines-around.ts';
import { TEXT_ID, showEvent } from '../../navigation.ts';
import styles from './segment-detail.css?inline';

/** What the detail shows: nothing selected, being read, decoded, hidden by the mask, or failed with the reason. */
type Detail =
  | { readonly kind: 'none' }
  | { readonly kind: 'loading'; readonly segment: number }
  | { readonly kind: 'loaded'; readonly detail: ShownDetail }
  | { readonly kind: 'hidden'; readonly detail: HiddenDetail }
  | { readonly kind: 'failed'; readonly segment: number; readonly reason: string };

const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));
const idText = (id: SegmentId): string => (id.kind === 'named' ? id.id : 'a piece without an identifier');

function detailOf(answer: SegmentDetail): Detail {
  switch (answer.kind) {
    case 'shown':
      return { kind: 'loaded', detail: answer };
    case 'hidden':
      return { kind: 'hidden', detail: answer };
    case 'unavailable':
      return { kind: 'failed', segment: answer.segment, reason: answer.reason };
  }
}

// The place the selection names inside its segment, marked when nothing is pointed at.
const selectedKey = (selection: Selection): Pointed =>
  selection.kind === 'element'
    ? { kind: 'piece', key: elementKey(selection.element) }
    : selection.kind === 'component'
      ? { kind: 'piece', key: componentKey(selection.element, selection.component) }
      : NOT_POINTED;

/**
 * The selected segment decoded: its line, its elements and the lines around it; while masked, its
 * number and identifier only.
 *
 * @fires oxedi-select - The user chose an element or a component; `detail.selection` names it.
 * @fires oxedi-show - The user asked to read the segment in the Text view; `detail` names the view and the segment.
 */
export class OxediSegmentDetail extends LitElement {
  static override properties = { file: { attribute: false }, selection: { attribute: false }, detail: { state: true }, pointed: { state: true } };

  // A getter, not a field: the module then has no work at load, so a build can leave it out.
  static override get styles() {
    return [elementsTableStyles, linesAroundStyles, unsafeCSS(styles)];
  }

  declare file: ViewedFile;
  declare selection: Selection;
  private declare detail: Detail;
  private declare pointed: Pointed;
  readonly #pages = new PageCacheController(this);

  constructor() {
    super();
    this.file = NO_FILE;
    this.selection = NOTHING;
    this.detail = { kind: 'none' };
    this.pointed = NOT_POINTED;
  }

  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has('file')) this.#pages.fileChanged(this.file);
    const before = changed.get('selection');
    const moved = before === undefined || before.kind === 'none' || this.selection.kind === 'none' || before.segment !== this.selection.segment;
    if (changed.has('file') || (changed.has('selection') && moved)) this.#read();
  }

  // The pane scrolls when the region is short, so it takes the focus to be scrolled by keys.
  override render(): TemplateResult {
    return html`<div class="pane" role="group" aria-label="Segment detail" tabindex="0">${this.#state()}</div>`;
  }

  #state(): TemplateResult {
    const { detail } = this;
    switch (detail.kind) {
      case 'none':
        return html`<p class="note">Choose a segment in the tree to see its elements.</p>`;
      case 'loading':
        return html`<p class="note" role="status">Reading segment ${detail.segment}…</p>`;
      case 'failed':
        return html`<p class="note">The elements of segment ${detail.segment} are not shown: ${detail.reason}</p>${this.#around(detail.segment)}`;
      case 'hidden':
        return html`<h2>${idText(detail.detail.id)}<span class="where">segment ${detail.detail.segment}</span></h2>
          <p class="note">Its text is hidden while masked: the elements show their names, not their values.</p>${this.#split(detail.detail)}`;
      case 'loaded':
        return this.#loaded(detail.detail);
    }
  }

  #read(): void {
    const { file, selection } = this;
    this.pointed = NOT_POINTED;
    if (!isLoaded(file) || selection.kind === 'none') {
      this.detail = { kind: 'none' };
      return;
    }
    const segment = selection.segment;
    this.detail = { kind: 'loading', segment };
    const around = aroundOf(segment, this.#total());
    this.#pages.shown(around.first, around.last);
    // An answer for a segment or a file no longer shown is dropped.
    const landed = (detail: Detail): void => {
      if (this.file === file && this.selection.kind !== 'none' && this.selection.segment === segment) this.detail = detail;
    };
    file.repository.segmentDetail(segment).then(
      (answer) => landed(detailOf(answer)),
      (error: unknown) => landed({ kind: 'failed', segment, reason: reasonOf(error) }),
    );
  }

  #total(): number {
    const { file } = this;
    return isLoaded(file) && file.facts.segments.kind === 'read' ? file.facts.segments.value : 0;
  }

  #loaded(detail: ShownDetail): TemplateResult {
    const marked = this.pointed.kind === 'none' ? selectedKey(this.selection) : this.pointed;
    return html`<h2>${idText(detail.id)}<span class="where">segment ${detail.segment} of ${this.#total()}</span></h2>
      <ox-segment-ruler
        label="Segment ${detail.segment}, decoded"
        gutter=${String(detail.segment)}
        .pieces=${piecesOf(detail)}
        .marked=${marked}
        @oxedi-piece-point=${(event: CustomEvent<{ readonly mark: Pointed }>) => (this.pointed = event.detail.mark)}
      ></ox-segment-ruler>
      ${this.#split(detail)}`;
  }

  #split(detail: ShownDetail | HiddenDetail): TemplateResult {
    return html`<div class="split">
      <div>
        <h3>Elements<span class="aside">${detail.elements.length} positions</span></h3>
        ${elementsTable({
          rows: rowsOf(detail),
          pointed: this.pointed.kind === 'none' ? selectedKey(this.selection) : this.pointed,
          onPoint: (pointed) => (this.pointed = pointed),
          onChoose: (choice) => this.dispatchEvent(selectEvent(choice)),
        })}
      </div>
      <div>${this.#around(detail.segment)}</div>
    </div>`;
  }

  // The lines around it link to the Text view at its line, the whole file read on from there.
  #around(segment: number): TemplateResult {
    return html`<h3>
        Around it in the file
        <ox-button variant="inline" label="Show in Text, segment ${segment}" @click=${() => this.dispatchEvent(showEvent(TEXT_ID, { kind: 'segment', segment }))}>Show in Text</ox-button>
      </h3>
      ${linesAround(this.#pages.cache, segment, this.#total())}`;
  }
}

/** Defines `<oxedi-segment-detail>` on first use, so a build that never renders it leaves it out. */
export function defineSegmentDetail(): void {
  if (!customElements.get('oxedi-segment-detail')) customElements.define('oxedi-segment-detail', OxediSegmentDetail);
}

declare global {
  interface HTMLElementTagNameMap {
    'oxedi-segment-detail': OxediSegmentDetail;
  }
}
