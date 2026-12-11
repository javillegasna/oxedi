import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import styles from './ox-alert.css?inline';
import { toneStyles } from '../tone.ts';
import type { Tone } from '../tone.ts';

export type AlertTone = Extract<Tone, 'warn' | 'error'>;

/**
 * A message that must be read now: a live region with `role="alert"` unless the author sets another.
 *
 * @slot - The message.
 * @csspart alert - The rounded box around the message.
 */
export class OxAlert extends LitElement {
  static override properties = {
    tone: { reflect: true },
  };

  static override styles = [toneStyles, unsafeCSS(styles)];

  /** Any value other than `'warn'` or `'error'` becomes `'error'`. */
  declare tone: AlertTone;

  constructor() {
    super();
    this.tone = 'error';
  }

  // The role sits on the host, whose light-DOM content is the message; a role inside the shadow
  // tree would depend on how each screen reader maps slotted text.
  override connectedCallback(): void {
    super.connectedCallback();
    if (!this.hasAttribute('role')) {
      this.setAttribute('role', 'alert');
    }
  }

  // Runs before render, so the reflected attribute carries the checked value.
  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has('tone') && this.tone !== 'warn' && this.tone !== 'error') {
      this.tone = 'error';
    }
  }

  override render(): TemplateResult {
    return html`<div part="alert"><slot></slot></div>`;
  }
}

if (!customElements.get('ox-alert')) {
  customElements.define('ox-alert', OxAlert);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-alert': OxAlert;
  }
}
