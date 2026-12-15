import { LitElement, html, svg, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import styles from './ox-overview-bar.css?inline';
import '../ox-button/ox-button.ts';
import '../ox-level-mark/ox-level-mark.ts';
import type { Level } from '../ox-level-mark/ox-level-mark.ts';
import { HEIGHT, LANES, drawFrame } from './draw.ts';
import { keyAction } from './keys.ts';
import { tipOf } from './tip.ts';
import type { Tip } from './tip.ts';
import type { Drawn, Palette } from './draw.ts';
import { clampWindow, pan, prepare, segmentAt, wholeOf, zoom } from './model.ts';
import type { OverviewMark, OverviewPoint, OverviewRange, OverviewRow, OverviewTick, OverviewWindow, Prepared } from './model.ts';

export type { OverviewMark, OverviewPoint, OverviewRange, OverviewRow, OverviewSpan, OverviewTick, OverviewWindow } from './model.ts';

/** The least number of pixels a segment takes at the deepest zoom. */
export const DEEPEST = 14;

// Each level's colour token, read through `colour` into this theme's colour.
const levelColours = (colour: (token: string) => string, suffix = ''): Record<Level, string> => ({
  interchange: colour(`--ox-lv-interchange${suffix}`),
  group: colour(`--ox-lv-group${suffix}`),
  transaction: colour(`--ox-lv-transaction${suffix}`),
  'loop-1': colour(`--ox-lv-1${suffix}`),
  'loop-2': colour(`--ox-lv-2${suffix}`),
  'loop-3': colour(`--ox-lv-3${suffix}`),
  deeper: colour(`--ox-lv-deep${suffix}`),
});
// The canvas's colours, each token read through `colour` into this theme's colour.
const paletteOf = (colour: (token: string) => string): Palette => ({
  surface: colour('--ox-surface-1'),
  text: colour('--ox-text'),
  faint: colour('--ox-text-faint'),
  line: colour('--ox-line'),
  accent: colour('--ox-accent'),
  muted: colour('--ox-text-muted'),
  strong: colour('--ox-line-strong'),
  neutral: colour('--ox-neutral'),
  levels: levelColours(colour),
  bands: levelColours(colour, '-band'),
});
// Every token the canvas paints with: the palette read with each token standing for its own colour.
const { levels: LEVEL_TOKENS, bands: BAND_TOKENS, ...FLAT_TOKENS } = paletteOf((token) => token);
const TOKENS: readonly string[] = [FLAT_TOKENS, LEVEL_TOKENS, BAND_TOKENS].flatMap((tokens) => Object.values(tokens));
const NONE: OverviewPoint = { kind: 'none' };
const ZOOM_STEP = 2;
const ZOOM_OUT = svg`<path d="M2.5 6h7" />`;
const ZOOM_IN = svg`<path d="M2.5 6h7M6 2.5v7" />`;
const FIT = svg`<path d="M1.5 4V1.5H4M8 1.5h2.5V4M10.5 8v2.5H8M4 10.5H1.5V8" />`;
const icon = (shape: ReturnType<typeof svg>) =>
  html`<svg slot="icon" width="12" height="12" viewBox="0 0 12 12" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">${shape}</svg>`;

export interface OxWindowChangeDetail {
  readonly window: OverviewWindow;
}

export interface OxSegmentPickDetail {
  /** 0-based. */
  readonly segment: number;
}

/**
 * A whole file in a fixed strip: rows of spans by level, marks and boundaries over its segments,
 * drawn on one canvas for any size, with a window that zooms into part of it.
 *
 * @csspart legend - The zoom buttons and the rows' marks and labels beside the strip.
 * @csspart strip - The canvas, a slider over the file's segments whose value is the cursor.
 * @csspart tip - The pointer's tooltip: the segments under it, each row's spans there, the marks of its pin.
 * @fires oxedi-window-change - The user zoomed or moved the window; `detail.window` is the new one, already shown.
 * @fires oxedi-segment-pick - The user picked a segment by pointer or keyboard; `detail.segment` is it.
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
    describe: { attribute: false },
    width: { state: true },
    hover: { state: true },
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
  /** The slider's spoken value for a segment (0-based); the owner may say more of it than its number. */
  declare describe: (segment: number) => string;
  private declare width: number;
  // The tooltip under the pointer: none, or its text at a pixel of the strip.
  private declare hover: { readonly kind: 'none' } | { readonly kind: 'tip'; readonly x: number; readonly tip: Tip };
  #dragging = false;

  #prepared: Prepared = prepare(0, [], [], []);
  #bins = new Float32Array(0);
  #drawn: Drawn = { window: wholeOf(0), modes: [], pins: [] };
  readonly #resizes = new ResizeObserver(([entry]) => {
    this.width = Math.floor(entry?.contentRect.width ?? 0);
  });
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
    this.describe = (segment) => `Segment ${segment + 1} of ${this.total}`;
    this.width = 0;
    this.hover = { kind: 'none' };
  }

  /** What the last frame drew: its window and each row's mode, bands or density. */
  get drawn(): Drawn {
    return this.#drawn;
  }

  /** The least number of segments the window may show at this width. */
  get least(): number {
    return Math.max(Math.ceil(this.width / DEEPEST), 1);
  }

  override disconnectedCallback(): void {
    super.disconnectedCallback();
    this.#resizes.disconnect();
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
    const { cursor, total } = this;
    const value = cursor.kind === 'segment' ? cursor.segment : this.window.first;
    return html`<div part="legend">
        <div class="tools">
          <ox-button variant="quiet" size="xs" label="Zoom out" @click=${() => this.#zoomBy(ZOOM_STEP)}>${icon(ZOOM_OUT)}</ox-button>
          <ox-button variant="quiet" size="xs" label="Zoom in" @click=${() => this.#zoomBy(1 / ZOOM_STEP)}>${icon(ZOOM_IN)}</ox-button>
          <ox-button variant="quiet" size="xs" label="Show the whole file" @click=${() => this.#show(wholeOf(total))}>${icon(FIT)}</ox-button>
          <span class="zoom">${Math.max(Math.round(total / Math.max(this.window.count, 1)), 1)}×</span>
        </div>
        <ul aria-hidden="true">
          ${this.rows.map((row) => html`<li><ox-level-mark level=${row.level}></ox-level-mark><span>${row.label}</span></li>`)}
        </ul>
      </div>
      <div
        part="strip"
        role="slider"
        tabindex="0"
        aria-label="File overview: the selected segment"
        aria-valuemin="1"
        aria-valuemax=${Math.max(total, 1)}
        aria-valuenow=${value + 1}
        aria-valuetext=${total === 0 ? 'No segment' : this.describe(value)}
        @keydown=${this.#keyed}
        @pointerdown=${this.#pressed}
        @pointermove=${this.#moved}
        @pointerup=${this.#released}
        @pointerleave=${() => (this.hover = { kind: 'none' })}
        @wheel=${this.#wheeled}
      >
        <canvas aria-hidden="true"></canvas><span class="probe" hidden></span>${this.#tip()}
        <span class="watch" aria-hidden="true" @transitionrun=${this.#redraw}>${TOKENS.map((token) => html`<i style="color: var(${token})"></i>`)}</span>
      </div>`;
  }

  // Pointer-only: the slider's spoken value and the views carry what the tooltip says.
  #tip(): TemplateResult {
    const { hover } = this;
    if (hover.kind === 'none') return html``;
    const { first, last, rows, marks } = hover.tip;
    return html`<div part="tip" aria-hidden="true" style="left: ${Math.min(Math.max(hover.x + 12, 0), Math.max(this.width - 220, 0))}px">
      <div class="range">Segments ${first + 1}${last > first ? `–${last + 1}` : ''}</div>
      <ul>${rows.map(({ level, label, text }) => html`<li><ox-level-mark level=${level}></ox-level-mark><b>${label}</b> ${text}</li>`)}</ul>
      ${marks.length === 0 ? '' : html`<ul class="marks">${marks.map((mark) => html`<li>${mark}</li>`)}</ul>`}
    </div>`;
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

  #show(window: OverviewWindow): void {
    this.window = clampWindow(window, this.total, this.least);
    this.dispatchEvent(new CustomEvent<OxWindowChangeDetail>('oxedi-window-change', { detail: { window: this.window }, bubbles: true, composed: true }));
  }

  #pick(segment: number): void {
    this.dispatchEvent(new CustomEvent<OxSegmentPickDetail>('oxedi-segment-pick', { detail: { segment }, bubbles: true, composed: true }));
  }

  #zoomBy(factor: number): void {
    const anchor = this.cursor.kind === 'segment' ? this.cursor.segment : this.window.first + this.window.count / 2;
    this.#show(zoom(this.window, factor, anchor, this.total, this.least));
  }

  readonly #keyed = (event: KeyboardEvent): void => {
    const action = keyAction(event.key, event.shiftKey, this.cursor, this.window, this.#prepared, this.least);
    if (action.kind === 'none') return;
    event.preventDefault();
    if (action.kind === 'pick') this.#pick(action.segment);
    else this.#show(action.window);
  };

  // The pointer's place on the strip: its segment in the window, and whether it is in the top lane.
  #at(event: PointerEvent | WheelEvent): { readonly segment: number; readonly top: boolean; readonly x: number } {
    const canvas = this.shadowRoot?.querySelector('canvas');
    const box = canvas?.getBoundingClientRect();
    const x = event.clientX - (box?.left ?? 0);
    return { segment: segmentAt(x, this.window, this.width), top: event.clientY - (box?.top ?? 0) < LANES.axis, x };
  }

  // Zoomed, the top lane is the whole file: pressing or dragging there centres the window on that place.
  #centre(x: number): void {
    const segment = Math.floor((Math.min(Math.max(x, 0), this.width) * this.total) / Math.max(this.width, 1));
    this.#show({ first: segment - this.window.count / 2, count: this.window.count });
  }

  readonly #pressed = (event: PointerEvent): void => {
    const { segment, top, x } = this.#at(event);
    if (top && this.window.count < this.total) {
      this.#dragging = true;
      if (event.currentTarget instanceof Element) event.currentTarget.setPointerCapture(event.pointerId);
      this.#centre(x);
    } else this.#pick(segment);
  };

  readonly #moved = (event: PointerEvent): void => {
    const { x } = this.#at(event);
    if (this.#dragging) this.#centre(x);
    else if (this.width > 0) this.hover = { kind: 'tip', x, tip: tipOf(this.#prepared, this.window, this.width, Math.min(Math.max(Math.floor(x), 0), this.width - 1)) };
  };

  readonly #released = (): void => {
    this.#dragging = false;
  };

  // The wheel zooms around the pointer; Shift or a sideways wheel pans.
  readonly #wheeled = (event: WheelEvent): void => {
    event.preventDefault();
    const sideways = event.shiftKey || Math.abs(event.deltaX) > Math.abs(event.deltaY);
    if (sideways) this.#show(pan(this.window, (Math.sign(event.deltaX || event.deltaY) * this.window.count) / 10, this.total, this.least));
    else this.#show(zoom(this.window, event.deltaY < 0 ? 1 / ZOOM_STEP : ZOOM_STEP, this.#at(event).segment, this.total, this.least));
  };

  // A custom property holds light-dark() unresolved; a probe's `color` gives the colour of this theme.
  #palette(): Palette {
    const probe = this.shadowRoot?.querySelector<HTMLElement>('.probe');
    const colour = (token: string): string => {
      if (probe === null || probe === undefined) return 'transparent';
      probe.style.color = `var(${token})`;
      return getComputedStyle(probe).color;
    };
    return paletteOf(colour);
  }
}

if (!customElements.get('ox-overview-bar')) {
  customElements.define('ox-overview-bar', OxOverviewBar);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-overview-bar': OxOverviewBar;
  }
  interface HTMLElementEventMap {
    'oxedi-window-change': CustomEvent<OxWindowChangeDetail>;
    'oxedi-segment-pick': CustomEvent<OxSegmentPickDetail>;
  }
}
