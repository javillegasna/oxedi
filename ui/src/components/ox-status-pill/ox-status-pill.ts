import { LitElement, css, html } from 'lit';
import type { TemplateResult } from 'lit';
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

  // Only --ox-* tokens give colour, type, radius and space, so both themes come from the sheet.
  static override styles = [
    toneStyles,
    css`
      :host {
        display: inline-block;
      }
      :host([hidden]) {
        display: none;
      }
      span {
        display: inline-block;
        box-sizing: border-box;
        padding: var(--ox-space-1) var(--ox-space-2);
        border: 1px solid var(--ox-tone-edge);
        border-radius: var(--ox-radius-full);
        background: var(--ox-tone-bg);
        color: var(--ox-tone-fg);
        font-family: var(--ox-font-sans);
        font-size: var(--ox-text-xs);
      }
    `,
  ];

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
