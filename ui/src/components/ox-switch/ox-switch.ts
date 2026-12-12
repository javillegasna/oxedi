import { LitElement, html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-switch.css?inline';
import { MissingInput } from '../checks.ts';

export interface OxSwitchChangeDetail {
  readonly checked: boolean;
}

/**
 * An on or off setting that applies at once, as `role="switch"`; Space and Enter flip it as a click does.
 *
 * @slot - The label, which names the setting.
 * @csspart switch - The native button that holds the track and the label.
 * @csspart track - The track and its thumb.
 * @csspart label - The box around the label.
 * @fires oxedi-switch-change - The user flipped the switch; `detail.checked` is its new state.
 */
export class OxSwitch extends LitElement {
  static override properties = {
    checked: { type: Boolean, reflect: true },
  };

  static override shadowRootOptions: ShadowRootInit = {
    ...LitElement.shadowRootOptions,
    delegatesFocus: true,
  };

  static override styles = unsafeCSS(styles);

  declare checked: boolean;

  private readonly unnamed = new MissingInput(
    '<ox-switch> has no label: write the setting it turns on, as <ox-switch>Mask patient data</ox-switch>',
  );

  constructor() {
    super();
    this.checked = false;
    // On the host, so a click on the element itself flips it as one on its button does.
    this.addEventListener('click', this.flip);
  }

  protected override updated(): void {
    this.unnamed.check((this.textContent ?? '').trim() === '');
  }

  override render(): TemplateResult {
    return html`<button part="switch" type="button" role="switch" aria-checked=${String(this.checked)}>
      <span part="track" aria-hidden="true"></span><span part="label"><slot @slotchange=${() => this.requestUpdate()}></slot></span>
    </button>`;
  }

  private readonly flip = (): void => {
    this.checked = !this.checked;
    const detail: OxSwitchChangeDetail = { checked: this.checked };
    this.dispatchEvent(new CustomEvent('oxedi-switch-change', { detail, bubbles: true, composed: true }));
  };
}

if (!customElements.get('ox-switch')) {
  customElements.define('ox-switch', OxSwitch);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-switch': OxSwitch;
  }
  interface HTMLElementEventMap {
    'oxedi-switch-change': CustomEvent<OxSwitchChangeDetail>;
  }
}
