import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import styles from './ox-alert.css?inline';
import { toneStyles } from '../tone.ts';
import type { Tone } from '../tone.ts';

/** The tones an alert has: a caution or a failure. */
export type AlertTone = Extract<Tone, 'warn' | 'error'>;

/**
 * A message that must be read now, such as a load or engine error. It is a live region: the host
 * carries `role="alert"` unless the author gave another role, so a screen reader announces the
 * text when the element is inserted and when its text changes.
 *
 * @slot - The message. Long text wraps anywhere, so an unbroken string stays inside the alert.
 * @csspart alert - The rounded box around the message.
 */
export class OxAlert extends LitElement {
  static override properties = {
    tone: { reflect: true },
  };

  static override styles = [toneStyles, unsafeCSS(styles)];

  /**
   * Reflects to `tone`. Only `'warn'` and `'error'` exist: any other value (`'ok'`, `'x'`) is
   * replaced by the default `'error'`, and the property and attribute then read `'error'`, so an
   * alert never looks like another tone.
   */
  declare tone: AlertTone;

  constructor() {
    super();
    this.tone = 'error';
  }

  // The role sits on the host: the message is the host's own light-DOM content, so the host is
  // the live region whose subtree changes, which every screen reader announces. A role inside the
  // shadow tree around the slot would depend on how each one maps slotted text into it.
  override connectedCallback(): void {
    super.connectedCallback();
    if (!this.hasAttribute('role')) {
      this.setAttribute('role', 'alert');
    }
  }

  // Set before rendering, so the reflected attribute carries the checked value too.
  protected override willUpdate(changed: PropertyValues<this>): void {
    if (changed.has('tone') && this.tone !== 'warn' && this.tone !== 'error') {
      this.tone = 'error';
    }
  }

  override render(): TemplateResult {
    return html`<div part="alert"><slot></slot></div>`;
  }
}

// A second load of the bundle must not throw on the already-registered name.
if (!customElements.get('ox-alert')) {
  customElements.define('ox-alert', OxAlert);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-alert': OxAlert;
  }
}
