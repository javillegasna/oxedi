import { LitElement, html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-status-pill.css?inline';
import { TONES, toneStyles } from '../tone.ts';
import type { Tone } from '../tone.ts';

/**
 * A one-word state, such as Error or Warning, tinted by its tone; plain text, not a live region.
 *
 * @slot - The word: one short line of text, cut with an ellipsis when it does not fit.
 * @csspart pill - The rounded box around the text.
 */
export class OxStatusPill extends LitElement {
  static override properties = {
    tone: { reflect: true },
  };

  static override styles = [toneStyles, unsafeCSS(styles)];

  /** Any value other than these becomes `'neutral'`. */
  declare tone: Tone;

  private reportedEmpty = false;

  constructor() {
    super();
    this.tone = 'neutral';
  }

  // Runs before render, so the reflected attribute carries the checked value.
  protected override willUpdate(): void {
    this.tone = TONES.find((tone) => tone === this.tone) ?? 'neutral';
  }

  protected override updated(): void {
    const empty = (this.textContent ?? '').trim() === '';
    if (empty && !this.reportedEmpty) {
      console.error('<ox-status-pill> has no text: put the state in it, as <ox-status-pill tone="error">Error</ox-status-pill>');
    }
    this.reportedEmpty = empty;
  }

  override render(): TemplateResult {
    return html`<span part="pill"><slot @slotchange=${() => this.requestUpdate()}></slot></span>`;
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
