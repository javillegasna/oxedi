import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import styles from './ox-badge.css?inline';
import { toneStyles } from '../tone.ts';
import type { Tone } from '../tone.ts';

/**
 * A count beside a label, written with the reader's number format. It sits inside the accessible
 * name of what holds it ("Diagnostics 3").
 *
 * @csspart badge - The rounded box around the number.
 */
export class OxBadge extends LitElement {
  static override properties = {
    count: { type: Number, reflect: true },
    tone: { reflect: true },
  };

  static override styles = [toneStyles, unsafeCSS(styles)];

  /**
   * Reflects to `count`. A count is a non-negative whole number the engine can add exactly (a
   * safe integer); anything else (`NaN`, a negative, a fraction, a number too large) is replaced
   * by `0`, and the property and attribute then read `0`, so the badge never shows a rounded or
   * meaningless number.
   */
  declare count: number;
  /** Reflects to `tone`; an unknown value looks like `'neutral'`. */
  declare tone: Tone;

  constructor() {
    super();
    this.count = 0;
    this.tone = 'neutral';
  }

  // Set before rendering, so the reflected attribute carries the checked value too.
  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has('count') && !(Number.isSafeInteger(this.count) && this.count >= 0)) {
      this.count = 0;
    }
  }

  override render(): TemplateResult {
    return html`<span part="badge">${new Intl.NumberFormat().format(this.count)}</span>`;
  }
}

// A second load of the bundle must not throw on the already-registered name.
if (!customElements.get('ox-badge')) {
  customElements.define('ox-badge', OxBadge);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-badge': OxBadge;
  }
}
