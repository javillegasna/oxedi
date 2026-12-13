import { LitElement, html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-choice-group.css?inline';
import { MissingInput } from '../checks.ts';

/** One choice: the value it stands for and the words it shows. */
export interface Choice {
  readonly value: string;
  readonly label: string;
}

export interface OxChoiceDetail {
  readonly value: string;
}

/**
 * One choice among a few, shown as pressed buttons, as an APG radio group: one tab stop, the
 * arrows move and choose, Home and End go to the ends.
 *
 * @csspart group - The box around the choices.
 * @csspart choice - One choice; the chosen one has `aria-checked="true"`.
 * @fires oxedi-choice - The user chose; `detail.value` is the choice's value.
 */
export class OxChoiceGroup extends LitElement {
  static override properties = { choices: { attribute: false }, value: { reflect: true }, label: {} };

  static override styles = unsafeCSS(styles);

  declare choices: readonly Choice[];
  /** The chosen value; one that names no choice selects the first. */
  declare value: string;
  /** The group's accessible name; required. */
  declare label: string;

  private readonly unnamed = new MissingInput('<ox-choice-group> has no label: name the choice, as label="Show"');

  constructor() {
    super();
    this.choices = [];
    this.value = '';
    this.label = '';
  }

  protected override willUpdate(): void {
    if (!this.choices.some((choice) => choice.value === this.value)) this.value = this.choices[0]?.value ?? '';
  }

  protected override updated(): void {
    this.unnamed.check(this.label === '');
  }

  override render(): TemplateResult {
    return html`<div part="group" role="radiogroup" aria-label=${this.label} @keydown=${this.keyed}>
      ${this.choices.map((choice) => {
        const chosen = choice.value === this.value;
        return html`<button part="choice" role="radio" aria-checked=${String(chosen)} tabindex=${chosen ? 0 : -1} @click=${() => this.choose(choice.value)}>
          ${choice.label}
        </button>`;
      })}
    </div>`;
  }

  private readonly keyed = (event: KeyboardEvent): void => {
    const at = this.choices.findIndex((choice) => choice.value === this.value);
    const last = this.choices.length - 1;
    const next = new Map([['ArrowRight', at + 1], ['ArrowDown', at + 1], ['ArrowLeft', at - 1], ['ArrowUp', at - 1], ['Home', 0], ['End', last]]).get(event.key);
    if (next === undefined || last < 0) return;
    event.preventDefault();
    // The arrows wrap at the ends, as a radio group's do.
    const choice = this.choices[(next + this.choices.length) % this.choices.length];
    if (choice === undefined) return;
    this.choose(choice.value);
    void this.updateComplete.then(() => this.shadowRoot?.querySelector<HTMLElement>('[aria-checked="true"]')?.focus());
  };

  private choose(value: string): void {
    if (value === this.value) return;
    this.value = value;
    this.dispatchEvent(new CustomEvent<OxChoiceDetail>('oxedi-choice', { detail: { value }, bubbles: true, composed: true }));
  }
}

if (!customElements.get('ox-choice-group')) {
  customElements.define('ox-choice-group', OxChoiceGroup);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-choice-group': OxChoiceGroup;
  }
  interface HTMLElementEventMap {
    'oxedi-choice': CustomEvent<OxChoiceDetail>;
  }
}
