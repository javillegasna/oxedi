import { LitElement, html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-status-pill.css?inline';
import { toneStyles } from '../tone.ts';
import type { Tone } from '../tone.ts';

/**
 * A short state with a tone. It is plain text, not a live region: the text says the state, the
 * tone only colours it, and a container that wants it announced holds it in its own `role="status"`.
 *
 * @slot - One short line of text.
 * @csspart pill - The rounded box around the text.
 */
export class OxStatusPill extends LitElement {
  static override properties = {
    tone: { reflect: true },
  };

  static override styles = [toneStyles, unsafeCSS(styles)];

  /** Reflects to `tone`; an unknown value looks like `'neutral'`. */
  declare tone: Tone;

  constructor() {
    super();
    this.tone = 'neutral';
  }

  override render(): TemplateResult {
    return html`<span part="pill"><slot></slot></span>`;
  }
}

// A second load of the bundle must not throw on the already-registered name.
if (!customElements.get('ox-status-pill')) {
  customElements.define('ox-status-pill', OxStatusPill);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-status-pill': OxStatusPill;
  }
}
