import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import styles from './ox-overview-bar.css?inline';
import '../ox-level-mark/ox-level-mark.ts';
import type { Level } from '../ox-level-mark/ox-level-mark.ts';
import { HEIGHT, drawFrame } from './draw.ts';
import type { Drawn, Palette } from './draw.ts';
import { clampWindow, prepare, wholeOf } from './model.ts';
import type { OverviewMark, OverviewPoint, OverviewRange, OverviewRow, OverviewTick, OverviewWindow, Prepared } from './model.ts';

export type { OverviewMark, OverviewPoint, OverviewRange, OverviewRow, OverviewSpan, OverviewTick, OverviewWindow } from './model.ts';

/** The least number of pixels a segment takes at the deepest zoom. */
export const DEEPEST = 14;

// Each level's colour token, read through `colour` into this theme's colour.
const levelColours = (colour: (token: string) => string): Record<Level, string> => ({
  interchange: colour('--ox-lv-interchange'),
  group: colour('--ox-lv-group'),
  transaction: colour('--ox-lv-transaction'),
  'loop-1': colour('--ox-lv-1'),
  'loop-2': colour('--ox-lv-2'),
  'loop-3': colour('--ox-lv-3'),
  deeper: colour('--ox-lv-deep'),
});
const NONE: OverviewPoint = { kind: 'none' };

/**
 * A whole file in a fixed strip: rows of spans by level, marks and boundaries over its segments,
 * drawn on one canvas for any size, with a window that zooms into part of it.
 *
 * @csspart legend - The rows' marks and labels beside the strip.
 * @csspart strip - The box around the canvas.
 */
export class OxOverviewBar extends LitElement {
  static override properties = {
    total: { type: Number },
    rows: { attribute: false },
    marks: { attribute: false },
    ticks: { attribute: false },
    window: { attribute: false },
    cursor: { attribute: false },
    bracket: { attribute: false },
    width: { state: true },
  };

  static override styles = unsafeCSS(styles);

  /** Segments in the file; a value that is not a whole number from 0 counts as 0. */
  declare total: number;
  declare rows: readonly OverviewRow[];
  declare marks: readonly OverviewMark[];
  declare ticks: readonly OverviewTick[];
  /** The segments shown; kept inside the file and at least as wide as the deepest zoom allows. */
  declare window: OverviewWindow;
  declare cursor: OverviewPoint;
  /** A stretch to bracket, such as the part of the file a view shows. */
  declare bracket: OverviewRange;
  private declare width: number;

  #prepared: Prepared = prepare(0, [], [], []);
  #bins = new Float32Array(0);
  #drawn: Drawn = { window: wholeOf(0), modes: [] };
  readonly #resizes = new ResizeObserver(([entry]) => {
    this.width = Math.floor(entry?.contentRect.width ?? 0);
  });
  readonly #scheme = globalThis.matchMedia('(prefers-color-scheme: dark)');
  readonly #redraw = (): void => this.requestUpdate();

  constructor() {
    super();
    this.total = 0;
    this.rows = [];
    this.marks = [];
    this.ticks = [];
    this.window = wholeOf(0);
    this.cursor = NONE;
    this.bracket = { kind: 'none' };
    this.width = 0;
  }

  /** What the last frame drew: its window and each row's mode, bands or density. */
  get drawn(): Drawn {
    return this.#drawn;
  }

  /** The least number of segments the window may show at this width. */
  get least(): number {
    return Math.max(Math.ceil(this.width / DEEPEST), 1);
  }

  override connectedCallback(): void {
    super.connectedCallback();
    this.#scheme.addEventListener('change', this.#redraw);
  }

  override disconnectedCallback(): void {
    super.disconnectedCallback();
    this.#resizes.disconnect();
    this.#scheme.removeEventListener('change', this.#redraw);
  }

  protected override firstUpdated(): void {
    const strip = this.shadowRoot?.querySelector('[part="strip"]');
    if (strip instanceof HTMLElement) this.#resizes.observe(strip);
  }

  // Untyped keys: `width` is private, and its change sizes the bins.
  protected override willUpdate(changed: PropertyValues): void {
    if (!(Number.isSafeInteger(this.total) && this.total >= 0)) this.total = 0;
    if (changed.has('total') || changed.has('rows') || changed.has('marks') || changed.has('ticks')) this.#prepared = prepare(this.total, this.rows, this.marks, this.ticks);
    if (changed.has('width') && this.#bins.length !== this.width) this.#bins = new Float32Array(this.width);
    this.window = clampWindow(this.window, this.total, this.least);
  }

  override render(): TemplateResult {
    return html`<ul part="legend" aria-hidden="true">
        ${this.rows.map((row) => html`<li><ox-level-mark level=${row.level}></ox-level-mark><span>${row.label}</span></li>`)}
      </ul>
      <div part="strip"><canvas aria-hidden="true"></canvas><span class="probe" hidden></span></div>`;
  }

  protected override updated(): void {
    const canvas = this.shadowRoot?.querySelector('canvas');
    const context = canvas?.getContext('2d');
    if (canvas === undefined || canvas === null || context === null || context === undefined || this.width === 0) return;
    const ratio = globalThis.devicePixelRatio || 1;
    canvas.width = Math.round(this.width * ratio);
    canvas.height = Math.round(HEIGHT * ratio);
    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    this.#drawn = drawFrame(context, this.#prepared, this.window, this.cursor, this.#bins, this.#palette());
  }

  // A custom property holds light-dark() unresolved; a probe's `color` gives the colour of this theme.
  #palette(): Palette {
    const probe = this.shadowRoot?.querySelector<HTMLElement>('.probe');
    const colour = (token: string): string => {
      if (probe === null || probe === undefined) return 'transparent';
      probe.style.color = `var(${token})`;
      return getComputedStyle(probe).color;
    };
    return { surface: colour('--ox-surface-1'), text: colour('--ox-text'), faint: colour('--ox-text-faint'), line: colour('--ox-line'), accent: colour('--ox-accent'), levels: levelColours(colour) };
  }
}

if (!customElements.get('ox-overview-bar')) {
  customElements.define('ox-overview-bar', OxOverviewBar);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-overview-bar': OxOverviewBar;
  }
}
