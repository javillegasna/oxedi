import { LitElement, html, svg, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-level-mark.css?inline';
import { oneOf } from '../checks.ts';

/** Nesting levels by depth: the interchange, its group, its transaction, then loops by depth. */
export const LEVELS = ['interchange', 'group', 'transaction', 'loop-1', 'loop-2', 'loop-3', 'deeper'] as const;
export type Level = (typeof LEVELS)[number];

/** The level of a nesting depth (0 is the interchange); every depth past loop depth 3 is `deeper`. */
export const levelOf = (depth: number): Level => LEVELS[Math.min(Math.max(Math.trunc(depth), 0), LEVELS.length - 1)] ?? 'deeper';

const LABELS: Readonly<Record<Level, string>> = {
  interchange: 'Interchange',
  group: 'Functional group',
  transaction: 'Transaction',
  'loop-1': 'Loop, depth 1',
  'loop-2': 'Loop, depth 2',
  'loop-3': 'Loop, depth 3',
  deeper: 'Loop, depth 4 or deeper',
};

// One shape per level, so that no level is told apart by colour alone.
const SHAPES: Readonly<Record<Level, TemplateResult>> = {
  interchange: svg`<path d="M2 2h12v12H2z" />`,
  group: svg`<path d="M8 .8 15.2 8 8 15.2 .8 8z" />`,
  transaction: svg`<circle cx="8" cy="8" r="6.5" />`,
  'loop-1': svg`<path d="M8 1.5 15 14.5H1z" />`,
  'loop-2': svg`<path d="M5.5 3h5a5 5 0 0 1 0 10h-5a5 5 0 0 1 0-10z" />`,
  'loop-3': svg`<circle class="hollow" cx="8" cy="8" r="5.4" />`,
  deeper: svg`<path d="M4.2 1.5h7.6L15.5 8l-3.7 6.5H4.2L.5 8z" />`,
};

/** The label a level is read with. */
export const levelLabel = (level: Level): string => LABELS[level];

/**
 * The mark of a nesting level: its shape and colour, read by assistive technology as its label.
 *
 * @csspart mark - The shape.
 */
export class OxLevelMark extends LitElement {
  static override properties = { level: { reflect: true } };

  static override styles = unsafeCSS(styles);

  /** Any value other than these becomes `'deeper'`. */
  declare level: Level;

  constructor() {
    super();
    this.level = 'interchange';
  }

  protected override willUpdate(): void {
    this.level = oneOf(this.level, LEVELS, 'deeper');
  }

  override render(): TemplateResult {
    return html`<svg part="mark" viewBox="0 0 16 16" role="img" aria-label=${LABELS[this.level]}>${SHAPES[this.level]}</svg>`;
  }
}

if (!customElements.get('ox-level-mark')) {
  customElements.define('ox-level-mark', OxLevelMark);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-level-mark': OxLevelMark;
  }
}
