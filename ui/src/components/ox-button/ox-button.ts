import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-button.css?inline';

const VARIANTS = ['primary', 'secondary', 'quiet', 'inline'] as const;
const SIZES = ['md', 'sm', 'xs'] as const;
const TYPES = ['button', 'submit', 'reset'] as const;
export type OxButtonVariant = (typeof VARIANTS)[number];
export type OxButtonSize = (typeof SIZES)[number];
export type OxButtonType = (typeof TYPES)[number];

function oneOf<T extends string>(value: string, allowed: readonly T[], fallback: T): T {
  return allowed.find((item) => item === value) ?? fallback;
}

// Text or an unslotted element is a visible label; whitespace and Lit's comment markers are not.
function showsLabel(host: HTMLElement): boolean {
  return [...host.childNodes].some((node) =>
    node instanceof Element
      ? !node.hasAttribute('slot')
      : node instanceof Text && node.data.trim() !== '',
  );
}

/**
 * An action, a toggle when `toggle` is set, or its form's submit or reset when `type` says so.
 *
 * @slot - The label: text, or an `ox-badge` beside it. Empty for an icon-only button.
 * @slot icon - An icon before the label; give it `aria-hidden="true"`.
 * @csspart button - The native button.
 * @csspart label - The box around the label, which ends in an ellipsis when it does not fit.
 */
export class OxButton extends LitElement {
  static override properties = {
    variant: { reflect: true },
    size: { reflect: true },
    type: { reflect: true },
    label: {},
    disabled: { type: Boolean, reflect: true },
    toggle: { type: Boolean, reflect: true },
    pressed: { type: Boolean, reflect: true },
  };

  static override shadowRootOptions: ShadowRootInit = {
    ...LitElement.shadowRootOptions,
    delegatesFocus: true,
  };

  static formAssociated = true;

  static override styles = unsafeCSS(styles);

  /** Any value other than these becomes `'secondary'`. */
  declare variant: OxButtonVariant;
  /** Any value other than these becomes `'md'`; the `inline` variant has no size. */
  declare size: OxButtonSize;
  /** Any value other than these becomes `'button'`. */
  declare type: OxButtonType;
  /** The accessible name; an icon-only button requires it and shows it as its tooltip. */
  declare label: string;
  /** While set, no `click` reaches a listener. */
  declare disabled: boolean;
  declare toggle: boolean;
  /** Read only while `toggle` is set; the host sets it, the component never flips it. */
  declare pressed: boolean;

  private readonly internals: ElementInternals;
  private iconOnly = false;
  private reportedUnnamed = false;

  constructor() {
    super();
    this.variant = 'secondary';
    this.size = 'md';
    this.type = 'button';
    this.label = '';
    this.disabled = false;
    this.toggle = false;
    this.pressed = false;
    this.internals = this.attachInternals();
    // A click aimed at the host itself skips the disabled inner button; this capture stops it.
    this.addEventListener('click', (event) => this.blockWhileDisabled(event), { capture: true });
    this.addEventListener('click', (event) => this.submitOrReset(event));
  }

  private blockWhileDisabled(event: Event): void {
    if (this.disabled) {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
  }

  private submitOrReset(event: Event): void {
    const form = this.internals.form;
    if (form === null || event.defaultPrevented) {
      return;
    }
    if (this.type === 'submit') {
      form.requestSubmit();
    } else if (this.type === 'reset') {
      form.reset();
    }
  }

  // Runs before render, so the reflected attributes carry the checked values.
  protected override willUpdate(): void {
    this.variant = oneOf(this.variant, VARIANTS, 'secondary');
    this.size = oneOf(this.size, SIZES, 'md');
    this.type = oneOf(this.type, TYPES, 'button');
    this.iconOnly = !showsLabel(this);
  }

  protected override updated(): void {
    const unnamed = this.iconOnly && this.label === '';
    if (unnamed && !this.reportedUnnamed) {
      console.error('<ox-button> shows only an icon and has no name: set its label, as label="Zoom in"');
    }
    this.reportedUnnamed = unnamed;
  }

  override render(): TemplateResult {
    const name = this.label === '' ? nothing : this.label;
    return html`<button
      part="button"
      type="button"
      class=${this.iconOnly ? 'icon-only' : ''}
      ?disabled=${this.disabled}
      aria-pressed=${this.toggle ? String(this.pressed) : nothing}
      aria-label=${name}
      title=${this.iconOnly ? name : nothing}
    >
      <slot name="icon"></slot><span part="label"
        ><slot @slotchange=${() => this.requestUpdate()}></slot
      ></span>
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
