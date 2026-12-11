import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import styles from './ox-badge.css?inline';
import { toneStyles } from '../tone.ts';
import type { Tone } from '../tone.ts';

/**
 * A count beside a label, written with the reader's number format.
 *
 * @csspart badge - The rounded box around the number.
 */
export class OxBadge extends LitElement {
  static override properties = {
    count: { type: Number, reflect: true },
    tone: { reflect: true },
  };

  static override styles = [toneStyles, unsafeCSS(styles)];

  /** A value that is not a non-negative safe integer becomes 0. */
  declare count: number;
  declare tone: Tone;

  constructor() {
    super();
    this.count = 0;
    this.tone = 'neutral';
  }

  // Runs before render, so the reflected attribute carries the checked value.
  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has('count') && !(Number.isSafeInteger(this.count) && this.count >= 0)) {
      this.count = 0;
    }
  }

  override render(): TemplateResult {
    return html`<span part="badge">${new Intl.NumberFormat().format(this.count)}</span>`;
  }
}

if (!customElements.get('ox-badge')) {
  customElements.define('ox-badge', OxBadge);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-badge': OxBadge;
  }
}
