import { LitElement, html, svg, unsafeCSS } from 'lit';
import type { SVGTemplateResult, TemplateResult } from 'lit';
import styles from './ox-alert.css?inline';
import { toneStyles } from '../tone.ts';
import type { Tone } from '../tone.ts';
import { MissingInput, oneOf, visuallyHidden } from '../checks.ts';
import '../ox-status-pill/ox-status-pill.ts';

const SEVERITIES = ['error', 'warn', 'neutral'] as const satisfies readonly Tone[];
const VARIANTS = ['card', 'tinted'] as const;
export type AlertTone = (typeof SEVERITIES)[number];
export type AlertVariant = (typeof VARIANTS)[number];

// The word and the shape say the severity without colour: an octagon for an error, a triangle
// for a warning, each with its exclamation mark; neutral states none, a ring with a dot.
const SEVERITY: Record<AlertTone, { word: string; shape: SVGTemplateResult }> = {
  error: {
    word: 'Error',
    shape: svg`<path d="M5.3 1.3h5.4l4 4v5.4l-4 4H5.3l-4-4V5.3z" /><path d="M8 4.6v4.1M8 11v.3" />`,
  },
  warn: {
    word: 'Warning',
    shape: svg`<path d="M8 1.8L15 14H1z" /><path d="M8 6v3.6M8 11.6v.3" />`,
  },
  neutral: {
    word: 'Note',
    shape: svg`<circle cx="8" cy="8" r="6.5" /><path d="M8 8v.3" />`,
  },
};

/**
 * A problem to read now, as a card with its severity; a live region with `role="alert"` unless the author sets another.
 *
 * @slot - The message: what failed and what to do.
 * @slot title - One line naming the problem; required.
 * @slot word - The pill's word, in place of the tone's own (Error, Warning, Note).
 * @slot action - A control at the top right, such as an `ox-button` that shows the problem elsewhere.
 * @slot where - Where it happened (the rule, the element, a path), drawn small and muted.
 * @slot raw - The raw segment in a sunken box; its underline can use `--ox-alert-severity`.
 * @csspart alert - The card.
 * @csspart mark - The severity's shape.
 * @csspart severity - The `ox-status-pill` with the severity's word; its `--ox-status-pill-*` variables restyle it.
 * @csspart heading - The line with the severity's word and the title.
 * @csspart message - The box around the message.
 */
export class OxAlert extends LitElement {
  static override properties = {
    tone: { reflect: true },
    variant: { reflect: true },
  };

  static override styles = [toneStyles, visuallyHidden, unsafeCSS(styles)];

  /** `'neutral'` states no severity, as a diagnostic that has only a level; any other value becomes `'error'`. */
  declare tone: AlertTone;
  /** `'card'` on a panel, `'tinted'` in the severity's background; any other value becomes `'card'`. */
  declare variant: AlertVariant;

  private readonly untitled = new MissingInput(
    '<ox-alert> has no title: add one line naming the problem, as <span slot="title">Unreadable file</span>',
  );

  constructor() {
    super();
    this.tone = 'error';
    this.variant = 'card';
  }

  // The role sits on the host, whose light-DOM content is the message; a role inside the shadow
  // tree would depend on how each screen reader maps slotted text.
  override connectedCallback(): void {
    super.connectedCallback();
    if (!this.hasAttribute('role')) {
      this.setAttribute('role', 'alert');
    }
  }

  // Runs before render, so the reflected attributes carry the checked values.
  protected override willUpdate(): void {
    this.tone = oneOf(this.tone, SEVERITIES, 'error');
    this.variant = oneOf(this.variant, VARIANTS, 'card');
  }

  protected override updated(): void {
    this.untitled.check(this.querySelector(':scope > [slot="title"]') === null);
  }

  override render(): TemplateResult {
    const { word, shape } = SEVERITY[this.tone];
    return html`<div part="alert">
      <svg part="mark" viewBox="0 0 16 16" aria-hidden="true">${shape}</svg>
      <div part="heading">
        <ox-status-pill part="severity" tone=${this.tone}><slot name="word">${word}</slot><span class="visually-hidden">: </span></ox-status-pill
        ><slot name="title" @slotchange=${() => this.requestUpdate()}></slot>
      </div>
      <slot name="action"></slot>
      <div part="message"><slot></slot></div>
      <slot name="where"></slot>
      <slot name="raw"></slot>
    </div>`;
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
