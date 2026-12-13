import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import styles from './ox-segment-ruler.css?inline';

/** A value of an element, markable by its key, with the position label shown under it. */
export interface RulerValue {
  readonly kind: 'value';
  readonly key: string;
  readonly text: string;
  readonly label: string;
}

/** What an element's cell holds: its values with the delimiters between them. */
export type RulerPart = RulerValue | { readonly kind: 'delimiter'; readonly text: string };

/** One piece of the line: its identifier, a delimiter, or an element, markable by its key. */
export type RulerPiece =
  | { readonly kind: 'id'; readonly text: string }
  | { readonly kind: 'delimiter'; readonly text: string }
  | { readonly kind: 'element'; readonly key: string; readonly label: string; readonly parts: readonly RulerPart[] };

/** Which piece is pointed at: none, or the element or value with this key. */
export type RulerMark = { readonly kind: 'none' } | { readonly kind: 'piece'; readonly key: string };

export interface OxPiecePointDetail {
  readonly mark: RulerMark;
}

const NONE: RulerMark = { kind: 'none' };
const textOf = (parts: readonly RulerPart[]): string => parts.map((part) => part.text).join('');

/**
 * One decoded line: its identifier, delimiters and elements, each element with its position under
 * it; a piece can be marked from outside, and the one pointed at is announced.
 *
 * @csspart line - The line, a list of its elements.
 * @fires oxedi-piece-point - The pointer or the focus came to a piece or left it; `detail.mark` says which, or none.
 */
export class OxSegmentRuler extends LitElement {
  static override properties = {
    pieces: { attribute: false },
    marked: { attribute: false },
    label: {},
    gutter: {},
    focused: { state: true },
  };

  static override styles = unsafeCSS(styles);

  declare pieces: readonly RulerPiece[];
  /** The piece marked from outside. */
  declare marked: RulerMark;
  /** The line's accessible name. */
  declare label: string;
  /** What the gutter before the line shows, such as the segment's number; empty shows none. */
  declare gutter: string;
  private declare focused: number;

  constructor() {
    super();
    this.pieces = [];
    this.marked = NONE;
    this.label = 'Segment';
    this.gutter = '';
    this.focused = 0;
  }

  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has('pieces')) this.focused = 0;
  }

  override render(): TemplateResult {
    let element = 0;
    return html`${this.gutter === '' ? nothing : html`<span class="gutter">${this.gutter}</span>`}
      <div part="line" role="list" aria-label=${this.label} @keydown=${this.keyed} @focusout=${this.left} @pointerleave=${this.left}>
        ${this.pieces.map((piece) => this.piece(piece, piece.kind === 'element' ? element++ : -1))}
      </div>`;
  }

  private piece(piece: RulerPiece, index: number): TemplateResult {
    switch (piece.kind) {
      case 'id':
        return html`<span class="cell id" aria-hidden="true"><span class="v">${piece.text}</span><span class="p">id</span></span>`;
      case 'delimiter':
        return html`<span class="d" aria-hidden="true">${piece.text}</span>`;
      case 'element':
        return this.element(piece, index);
    }
  }

  private element(piece: Extract<RulerPiece, { kind: 'element' }>, index: number): TemplateResult {
    const text = textOf(piece.parts);
    const marked = this.isMarked(piece.key);
    return html`<span
      class="cell ${text === '' ? 'empty' : ''} ${marked ? 'hl' : ''}"
      role="listitem"
      tabindex=${index === this.focused ? 0 : -1}
      data-index=${index}
      aria-label="${piece.label}: ${text === '' ? 'empty' : text}"
      @pointerenter=${() => this.point(piece.key)}
      @focus=${() => this.point(piece.key)}
      ><span class="v">${piece.parts.map((part) => this.partOf(part))}</span><span class="p">${piece.label}</span></span
    >`;
  }

  private partOf(part: RulerPart): TemplateResult {
    if (part.kind === 'delimiter') return html`<span class="sub">${part.text}</span>`;
    const marked = this.isMarked(part.key);
    return html`<span class="value ${marked ? 'hl' : ''}" @pointerenter=${(event: Event) => (event.stopPropagation(), this.point(part.key))}
      >${part.text === '' ? ' ' : part.text}</span
    >`;
  }

  private isMarked(key: string): boolean {
    return this.marked.kind === 'piece' && this.marked.key === key;
  }

  private point(key: string): void {
    this.announce({ kind: 'piece', key });
  }

  private readonly left = (event: Event): void => {
    const next = event instanceof FocusEvent ? event.relatedTarget : null;
    if (next instanceof Node && this.shadowRoot?.contains(next)) return;
    this.announce(NONE);
  };

  // Left and Right move the focus between the elements, Home and End to the first and last.
  private readonly keyed = (event: KeyboardEvent): void => {
    const count = this.pieces.filter((piece) => piece.kind === 'element').length;
    const next = new Map([['ArrowRight', this.focused + 1], ['ArrowLeft', this.focused - 1], ['Home', 0], ['End', count - 1]]).get(event.key);
    if (next === undefined || count === 0) return;
    event.preventDefault();
    this.focused = Math.min(Math.max(next, 0), count - 1);
    void this.updateComplete.then(() => this.shadowRoot?.querySelector<HTMLElement>(`[data-index="${this.focused}"]`)?.focus());
  };

  private announce(mark: RulerMark): void {
    this.dispatchEvent(new CustomEvent<OxPiecePointDetail>('oxedi-piece-point', { detail: { mark }, bubbles: true, composed: true }));
  }
}

if (!customElements.get('ox-segment-ruler')) {
  customElements.define('ox-segment-ruler', OxSegmentRuler);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-segment-ruler': OxSegmentRuler;
  }
  interface HTMLElementEventMap {
    'oxedi-piece-point': CustomEvent<OxPiecePointDetail>;
  }
}
