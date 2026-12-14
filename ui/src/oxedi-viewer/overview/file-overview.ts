// The file's overview: the loaded file's loops and diagnostics on ox-overview-bar, read once per
// file object; the zoom window lives here, and a pick selects its segment.
import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import '../../components/ox-overview-bar/ox-overview-bar.ts';
import type { OverviewPoint, OverviewWindow } from '../../components/ox-overview-bar/ox-overview-bar.ts';
import { NO_FILE, isLoaded } from '../frame-data.ts';
import type { ViewedFile } from '../frame-data.ts';
import { NOTHING_SHOWN } from '../navigation.ts';
import type { ShownRange } from '../navigation.ts';
import { NOTHING, selectEvent } from '../selection.ts';
import type { Selection } from '../selection.ts';
import { rowAt } from '../segment-pages/page-cache.ts';
import { PageCacheController } from '../segment-pages/page-cache-controller.ts';
import { describeOf, overviewOf } from './overview-data.ts';
import type { OverviewData } from './overview-data.ts';
import styles from './file-overview.css?inline';

/** The overview of the file shown: being read, unavailable with the engine's reason, or read. */
type Overview =
  | { readonly kind: 'loading' }
  | { readonly kind: 'unavailable'; readonly reason: string }
  | { readonly kind: 'loaded'; readonly data: OverviewData };

const EMPTY: OverviewData = { rows: [], marks: [], ticks: [], byDepth: [] };
const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/**
 * The overview of a loaded file: its loops by level, its diagnostics and its boundaries over its
 * segments, with zoom; a file whose loops the engine does not give shows its segments and the reason.
 *
 * @fires oxedi-select - The user picked a segment on the bar; `detail.selection` names it.
 */
export class OxediFileOverview extends LitElement {
  static override properties = { file: { attribute: false }, selection: { attribute: false }, bracket: { attribute: false }, overview: { state: true }, window: { state: true } };

  static override styles = unsafeCSS(styles);

  declare file: ViewedFile;
  declare selection: Selection;
  /** The segments the active view shows, bracketed on the bar. */
  declare bracket: ShownRange;
  private declare overview: Overview;
  private declare window: OverviewWindow;
  readonly #pages = new PageCacheController(this);

  constructor() {
    super();
    this.file = NO_FILE;
    this.selection = NOTHING;
    this.bracket = NOTHING_SHOWN;
    this.overview = { kind: 'loading' };
    this.window = { first: 0, count: 1 };
  }

  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has('file')) this.#read(this.file);
    if (this.selection.kind !== 'none') this.#pages.shown(this.selection.segment, this.selection.segment);
  }

  override render(): TemplateResult {
    const { file, overview } = this;
    const total = isLoaded(file) && file.facts.segments.kind === 'read' ? file.facts.segments.value : 0;
    const data = overview.kind === 'loaded' ? overview.data : EMPTY;
    const cursor: OverviewPoint = this.selection.kind === 'none' ? { kind: 'none' } : { kind: 'segment', segment: this.selection.segment };
    return html`<ox-overview-bar
        .total=${total}
        .rows=${data.rows}
        .marks=${data.marks}
        .ticks=${data.ticks}
        .window=${this.window}
        .cursor=${cursor}
        .bracket=${this.bracket}
        .describe=${(segment: number) => describeOf(data, segment, total, this.#idAt(segment))}
        @oxedi-window-change=${(event: CustomEvent<{ readonly window: OverviewWindow }>) => (this.window = event.detail.window)}
        @oxedi-segment-pick=${(event: CustomEvent<{ readonly segment: number }>) => this.dispatchEvent(selectEvent({ kind: 'segment', segment: event.detail.segment }))}
      ></ox-overview-bar>
      ${overview.kind === 'unavailable' ? html`<p class="note">The engine does not give the loops of this file: ${overview.reason}</p>` : ''}`;
  }

  #idAt(segment: number): string {
    const cached = rowAt(this.#pages.cache, segment);
    return cached.kind === 'row' && cached.row.id.kind === 'named' ? cached.row.id.id : '';
  }

  #read(file: ViewedFile): void {
    this.overview = { kind: 'loading' };
    this.window = { first: 0, count: isLoaded(file) && file.facts.segments.kind === 'read' ? Math.max(file.facts.segments.value, 1) : 1 };
    this.#pages.fileChanged(file);
    if (!isLoaded(file)) return;
    const landed = (overview: Overview): void => {
      if (this.file === file) this.overview = overview;
    };
    Promise.all([file.repository.loops(), file.repository.diagnostics()]).then(
      ([loops, diagnostics]) =>
        landed(loops.kind === 'read' ? { kind: 'loaded', data: overviewOf(loops.value, diagnostics.kind === 'read' ? diagnostics.value : []) } : loops),
      (error: unknown) => landed({ kind: 'unavailable', reason: reasonOf(error) }),
    );
  }
}

if (!customElements.get('oxedi-file-overview')) {
  customElements.define('oxedi-file-overview', OxediFileOverview);
}

declare global {
  interface HTMLElementTagNameMap {
    'oxedi-file-overview': OxediFileOverview;
  }
}
