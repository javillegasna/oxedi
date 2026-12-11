import { LitElement, css, html, nothing } from 'lit';
import type { TemplateResult } from 'lit';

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

  // Only --ox-* tokens give colour, type, radius and space, so both themes come from the sheet.
  // The border is --ox-line-strong, the sheet's line for controls, which keeps 3:1.
  static override styles = css`
    :host {
      display: inline-block;
    }
    :host([hidden]) {
      display: none;
    }
    button {
      box-sizing: border-box;
      margin: 0;
      padding: var(--ox-space-1) var(--ox-space-2);
      border: 1px solid var(--ox-line-strong);
      border-radius: var(--ox-radius-sm);
      background: var(--ox-surface-1);
      color: var(--ox-text);
      font-family: var(--ox-font-sans);
      font-size: var(--ox-text-md);
      line-height: inherit;
      cursor: pointer;
    }
    button:hover:not(:disabled) {
      background: var(--ox-surface-2);
    }
    button:active:not(:disabled),
    :host([toggle][pressed]) button:not(:disabled) {
      background: var(--ox-mark);
      border-color: var(--ox-accent);
    }
    button:focus-visible {
      outline: 2px solid var(--ox-focus-ring);
      outline-offset: 2px;
    }
    /* The accent mixed with the text colour darkens it in light and lightens it in dark, so the
       label's contrast on it only grows. */
    :host([variant='primary']) button {
      border-color: var(--ox-accent);
      background: var(--ox-accent);
      color: var(--ox-on-accent);
    }
    :host([variant='primary']) button:hover:not(:disabled) {
      background: color-mix(in srgb, var(--ox-accent) 85%, var(--ox-text));
    }
    :host([variant='primary']) button:active:not(:disabled),
    :host([variant='primary'][toggle][pressed]) button:not(:disabled) {
      background: color-mix(in srgb, var(--ox-accent) 70%, var(--ox-text));
    }
    :host([variant='inline']) button {
      padding: 0;
      border-color: transparent;
      background: transparent;
      color: var(--ox-accent);
      font-family: var(--ox-font-mono);
      text-decoration: underline;
    }
    /* The accent on its own tint falls under 4.5:1 in light, so the label turns to the text colour. */
    :host([variant='inline']) button:hover:not(:disabled),
    :host([variant='inline']) button:active:not(:disabled),
    :host([variant='inline'][toggle][pressed]) button:not(:disabled) {
      background: var(--ox-mark);
      color: var(--ox-text);
    }
    button:disabled,
    :host([variant]) button:disabled {
      border-color: var(--ox-line);
      background: var(--ox-surface-2);
      color: var(--ox-text-faint);
      cursor: not-allowed;
    }
  `;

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
