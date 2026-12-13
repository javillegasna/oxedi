import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './ox-path-bar.css?inline';
import '../ox-button/ox-button.ts';
import '../ox-level-mark/ox-level-mark.ts';
import type { Level } from '../ox-level-mark/ox-level-mark.ts';
import { oneOf } from '../checks.ts';

/** One place on the path: its nesting level and what it is called. */
export interface PathStep {
  readonly level: Level;
  readonly label: string;
}

export interface OxPathStepDetail {
  /** 0-based, the step the user chose. */
  readonly index: number;
}

/** How the steps read: `navigate`, each step before the last a button and Copy path offered, or `static`, text only. */
export const PATH_MODES = ['navigate', 'static'] as const;
export type PathMode = (typeof PATH_MODES)[number];

/** What Copy path last did: nothing yet, copied, or not copied with the reason. */
type Copied = { readonly kind: 'idle' } | { readonly kind: 'copied' } | { readonly kind: 'failed'; readonly reason: string };

const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/**
 * The path to a place as breadcrumbs, each with its level's mark, the last one the place itself;
 * navigable, with Copy path, which writes the path as text on the user's click, or static.
 *
 * @csspart path - The list of steps.
 * @csspart step - A step before the last: a button the user can go to, or text when static.
 * @csspart here - The last step, the place itself.
 * @csspart status - What Copy path did, read aloud when it changes.
 * @fires oxedi-path-step - The user chose a step before the last; `detail.index` is its index.
 */
export class OxPathBar extends LitElement {
  static override properties = { steps: { attribute: false }, label: {}, mode: { reflect: true }, copied: { state: true } };

  static override styles = unsafeCSS(styles);

  /** The steps from the outermost; with none the bar says nothing is selected. */
  declare steps: readonly PathStep[];
  /** The bar's accessible name. */
  declare label: string;
  /** Any value other than these becomes `'navigate'`. */
  declare mode: PathMode;
  private declare copied: Copied;

  constructor() {
    super();
    this.steps = [];
    this.label = 'Path';
    this.mode = 'navigate';
    this.copied = { kind: 'idle' };
  }

  /** The path as text, the labels joined by slashes. */
  get text(): string {
    return this.steps.map((step) => step.label).join(' / ');
  }

  protected override willUpdate(changed: Map<PropertyKey, unknown>): void {
    this.mode = oneOf(this.mode, PATH_MODES, 'navigate');
    if (changed.has('steps')) this.copied = { kind: 'idle' };
  }

  override render(): TemplateResult {
    // A group, not a landmark: a page may hold several bars, as cards that show where they point.
    if (this.steps.length === 0) return html`<div class="bar" role="group" aria-label=${this.label}><span class="none">No place selected</span></div>`;
    return html`<div class="bar" role="group" aria-label=${this.label}>
      <ol part="path">${this.steps.map((step, index) => this.step(step, index))}</ol>
      ${this.mode === 'static' ? nothing : html`<ox-button variant="quiet" size="xs" @click=${this.copy}>Copy path</ox-button><span part="status" role="status">${this.said()}</span>`}
    </div>`;
  }

  private step({ level, label }: PathStep, index: number): TemplateResult {
    const mark = html`<ox-level-mark level=${level}></ox-level-mark>`;
    const last = index === this.steps.length - 1;
    const body = last
      ? html`<span part="here" aria-current="location">${mark}${label}</span>`
      : this.mode === 'static'
        ? html`<span part="step">${mark}${label}</span>`
        : html`<button part="step" @click=${() => this.choose(index)}>${mark}${label}</button>`;
    return html`<li>${index > 0 ? html`<span class="sep" aria-hidden="true">/</span>` : nothing}${body}</li>`;
  }

  private said(): string {
    switch (this.copied.kind) {
      case 'idle':
        return '';
      case 'copied':
        return 'Path copied';
      case 'failed':
        return `The path was not copied: ${this.copied.reason}`;
    }
  }

  private choose(index: number): void {
    this.dispatchEvent(new CustomEvent<OxPathStepDetail>('oxedi-path-step', { detail: { index }, bubbles: true, composed: true }));
  }

  // Runs only on the user's click, which the clipboard asks for.
  private readonly copy = async (): Promise<void> => {
    try {
      await navigator.clipboard.writeText(this.text);
      this.copied = { kind: 'copied' };
    } catch (error) {
      this.copied = { kind: 'failed', reason: reasonOf(error) };
    }
  };
}

if (!customElements.get('ox-path-bar')) {
  customElements.define('ox-path-bar', OxPathBar);
}

declare global {
  interface HTMLElementTagNameMap {
    'ox-path-bar': OxPathBar;
  }
  interface HTMLElementEventMap {
    'oxedi-path-step': CustomEvent<OxPathStepDetail>;
  }
}
