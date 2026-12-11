import { LitElement, html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-status-pill.css?inline';
import { toneStyles } from '../tone.ts';
import type { Tone } from '../tone.ts';

/**
 * A short state with a tone; plain text, not a live region.
 *
 * @slot - One short line of text.
 * @csspart pill - The rounded box around the text.
 */
export class OxStatusPill extends LitElement {
  static override properties = {
    tone: { reflect: true },
  };

  static override styles = [toneStyles, unsafeCSS(styles)];

  declare tone: Tone;

  constructor() {
    super();
    this.tone = 'neutral';
  }

  override render(): TemplateResult {
    return html`<span part="pill"><slot></slot></span>`;
  }
}

if (!customElements.get('ox-status-pill')) {
  customElements.define('ox-status-pill', OxStatusPill);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-status-pill': OxStatusPill;
  }
}
