import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-button.css?inline';

export type OxButtonVariant = 'primary' | 'secondary' | 'inline';

/**
 * An action, or a toggle when `toggle` is set.
 *
 * @slot - The label: text, or an `ox-badge` beside it.
 * @csspart button - The native button that carries the label.
 */
export class OxButton extends LitElement {
  static override properties = {
    variant: { reflect: true },
    disabled: { type: Boolean, reflect: true },
    toggle: { type: Boolean, reflect: true },
    pressed: { type: Boolean, reflect: true },
  };

  static override shadowRootOptions: ShadowRootInit = {
    ...LitElement.shadowRootOptions,
    delegatesFocus: true,
  };

  static override styles = unsafeCSS(styles);

  declare variant: OxButtonVariant;
  /** While set, no `click` reaches a listener. */
  declare disabled: boolean;
  declare toggle: boolean;
  /** Read only while `toggle` is set; the host sets it, the component never flips it. */
  declare pressed: boolean;

  constructor() {
    super();
    this.variant = 'secondary';
    this.disabled = false;
    this.toggle = false;
    this.pressed = false;
    // A click aimed at the host itself skips the disabled inner button; this capture stops it.
    this.addEventListener('click', (event) => this.blockWhileDisabled(event), { capture: true });
  }

  private blockWhileDisabled(event: Event): void {
    if (this.disabled) {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
  }

  override render(): TemplateResult {
    return html`<button
      part="button"
      type="button"
      ?disabled=${this.disabled}
      aria-pressed=${this.toggle ? String(this.pressed) : nothing}
    >
      <slot></slot>
    </button>`;
  }
}

if (!customElements.get('ox-button')) {
  customElements.define('ox-button', OxButton);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-button': OxButton;
  }
}
