import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-sql-editor.css?inline';
import { MissingInput } from '../checks.ts';

/** `oxedi-statement-change` and `oxedi-run`'s detail: the editor's whole text. */
export interface OxStatementDetail {
  readonly statement: string;
}

/**
 * A plain text area for one SQL statement; Control+Enter or Command+Enter asks to run it. Tab leaves it, as in any text field.
 *
 * @csspart input - The text area.
 * @fires oxedi-statement-change - The user changed the text; `detail.statement` is all of it.
 * @fires oxedi-run - The user asked to run the text; `detail.statement` is all of it.
 */
export class OxSqlEditor extends LitElement {
  static override properties = { value: {}, label: {}, placeholder: {} };

  static override styles = unsafeCSS(styles);

  /** The statement shown; the owner keeps it in step with `oxedi-statement-change`. */
  declare value: string;
  /** The text area's accessible name; required. */
  declare label: string;
  declare placeholder: string;

  private readonly unnamed = new MissingInput('<ox-sql-editor> has no label: name the editor, as label="SQL statement"');

  constructor() {
    super();
    this.value = '';
    this.label = '';
    this.placeholder = '';
  }

  protected override updated(): void {
    this.unnamed.check(this.label === '');
  }

  override render(): TemplateResult {
    return html`<textarea part="input" aria-label=${this.label || nothing} placeholder=${this.placeholder || nothing} spellcheck="false" autocapitalize="off"
      autocomplete="off" .value=${this.value} @input=${this.changed} @keydown=${this.keyed}></textarea>`;
  }

  /** Puts the focus in the text area. */
  override focus(): void {
    this.shadowRoot?.querySelector('textarea')?.focus();
  }

  private readonly changed = (event: Event): void => {
    if (!(event.target instanceof HTMLTextAreaElement)) return;
    this.value = event.target.value;
    this.announce('oxedi-statement-change');
  };

  // Typing stays in the editor: a page's single-key shortcuts do not see it.
  private readonly keyed = (event: KeyboardEvent): void => {
    event.stopPropagation();
    if (event.key !== 'Enter' || !(event.ctrlKey || event.metaKey)) return;
    event.preventDefault();
    this.announce('oxedi-run');
  };

  private announce(type: 'oxedi-statement-change' | 'oxedi-run'): void {
    this.dispatchEvent(new CustomEvent<OxStatementDetail>(type, { detail: { statement: this.value }, bubbles: true, composed: true }));
  }
}

if (!customElements.get('ox-sql-editor')) {
  customElements.define('ox-sql-editor', OxSqlEditor);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-sql-editor': OxSqlEditor;
  }
  interface HTMLElementEventMap {
    'oxedi-statement-change': CustomEvent<OxStatementDetail>;
    'oxedi-run': CustomEvent<OxStatementDetail>;
  }
}
