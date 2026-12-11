import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-button.css?inline';

/** How much weight a button carries: the main action, an ordinary one, or one inside text. */
export type OxButtonVariant = 'primary' | 'secondary' | 'inline';

/**
 * An action, or a toggle when `toggle` is set. It fires no event of its own: the native `click`
 * of its inner button leaves the shadow root, and none reaches a listener while `disabled`.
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

  // Focusing the host, by script or by a click on its padding, focuses the inner button.
  static override shadowRootOptions: ShadowRootInit = {
    ...LitElement.shadowRootOptions,
    delegatesFocus: true,
  };

  static override styles = unsafeCSS(styles);

  /** Reflects to `variant`; `'primary'` is the main action of its area, `'inline'` sits in text. */
  declare variant: OxButtonVariant;
  /** Reflects to `disabled`; while set, no `click` reaches a listener. */
  declare disabled: boolean;
  /** Reflects to `toggle`; makes the button a toggle, announced with `aria-pressed`. */
  declare toggle: boolean;
  /**
   * Reflects to `pressed`; read only while `toggle` is set. The host owns it: the button never
   * flips it, so a host listens to `click` and sets it, and setting it fires no event.
   */
  declare pressed: boolean;

  constructor() {
    super();
    this.variant = 'secondary';
    this.disabled = false;
    this.toggle = false;
    this.pressed = false;
    // A click dispatched on the host itself (`host.click()`, or one aimed at its edge) would not
    // pass through the disabled inner button; registered first, this stops it before any other.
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

// A second load of the bundle must not throw on the already-registered name.
if (!customElements.get('ox-button')) {
  customElements.define('ox-button', OxButton);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-button': OxButton;
  }
}
