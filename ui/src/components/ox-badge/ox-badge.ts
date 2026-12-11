import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-badge.css?inline';
import { TONES, toneStyles } from '../tone.ts';
import { MissingInput, oneOf, visuallyHidden } from '../checks.ts';
import type { Tone } from '../tone.ts';

const VARIANTS = ['filled', 'plain'] as const;
export type OxBadgeVariant = (typeof VARIANTS)[number];

/**
 * A count in the reader's number format, with the noun it counts.
 *
 * @csspart badge - The box around the count and its unit.
 * @csspart unit - The noun after the count; in the `filled` variant only screen readers read it.
 */
export class OxBadge extends LitElement {
  static override properties = {
    count: { type: Number, reflect: true },
    tone: { reflect: true },
    variant: { reflect: true },
    unit: {},
  };

  static override styles = [toneStyles, visuallyHidden, unsafeCSS(styles)];

  /** A value that is not a non-negative safe integer becomes 0. */
  declare count: number;
  /** Any value other than these becomes `'neutral'`. */
  declare tone: Tone;
  /** `filled` beside a label, as in a tab; `plain` in a row or the status bar. Others become `'filled'`. */
  declare variant: OxBadgeVariant;
  /** What is counted, as "errors" or "claims"; the `filled` variant requires it. */
  declare unit: string;

  private readonly unnamed = new MissingInput(
    '<ox-badge> shows a bare number to screen readers: set its unit, as unit="errors"',
  );

  constructor() {
    super();
    this.count = 0;
    this.tone = 'neutral';
    this.variant = 'filled';
    this.unit = '';
  }

  // Runs before render, so the reflected attributes carry the checked values.
  protected override willUpdate(): void {
    if (!(Number.isSafeInteger(this.count) && this.count >= 0)) {
      this.count = 0;
    }
    this.tone = oneOf(this.tone, TONES, 'neutral');
    this.variant = oneOf(this.variant, VARIANTS, 'filled');
  }

  protected override updated(): void {
    this.unnamed.check(this.variant === 'filled' && this.unit === '');
  }

  override render(): TemplateResult {
    const hidden = this.variant === 'filled' ? 'visually-hidden' : '';
    const unit = this.unit === '' ? nothing : html`<span part="unit" class=${hidden}> ${this.unit}</span>`;
    return html`<span part="badge">${new Intl.NumberFormat().format(this.count)}${unit}</span>`;
  }
}

if (!customElements.get('ox-badge')) {
  customElements.define('ox-badge', OxBadge);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-badge': OxBadge;
  }
}
