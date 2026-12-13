// The card that takes a file before one is loaded, and the two lines that share its place: a problem,
// and what runs while a file is read.
import { html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-alert/ox-alert.ts';
import '../../../components/ox-button/ox-button.ts';
import '../../../components/ox-switch/ox-switch.ts';
import type { MaskKind } from '../../../engine/index.ts';
import styles from './intake.css?inline';

export const intakeStyles = unsafeCSS(styles);

export interface IntakeCard {
  readonly mask: MaskKind;
  readonly onMask: (mask: MaskKind) => void;
  /** Called with the files the user chose; the first is opened. */
  readonly onFiles: (files: readonly File[]) => void;
  readonly onSample: () => void;
}

// The button opens the file input that sits beside it in the card.
const choose = (event: Event): void => {
  const card = event.target instanceof Element ? event.target.closest('[part="intake"]') : null;
  card?.querySelector('input')?.click();
};

export function intakeCard({ mask, onMask, onFiles, onSample }: IntakeCard): TemplateResult {
  const chosen = (event: Event): void => {
    const input = event.target;
    if (!(input instanceof HTMLInputElement)) return;
    onFiles([...(input.files ?? [])]);
    input.value = '';
  };
  const flipped = (event: CustomEvent<{ readonly checked: boolean }>): void => onMask(event.detail.checked ? 'masked' : 'shown');
  return html`<div part="intake">
    <p class="prompt" aria-hidden="true"><b>ISA</b>*00*…*00501*<b>~</b></p>
    <h2>Drop an X12 file anywhere</h2>
    <p>An 835 or an 837 is read right here, in this page. It is never uploaded.</p>
    <div class="actions">
      <ox-button variant="primary" @click=${choose}>Choose a file</ox-button>
      <ox-button @click=${onSample}>Try the sample</ox-button>
      <ox-switch ?checked=${mask === 'masked'} @oxedi-switch-change=${flipped}>Mask patient data</ox-switch>
    </div>
    <input type="file" hidden @change=${chosen} />
  </div>`;
}

export const problem = (title: string, message: string): TemplateResult =>
  html`<ox-alert><span slot="title">${title}</span> ${message}</ox-alert>`;

export const waiting = (text: string): TemplateResult => html`<p part="status" role="status">${text}</p>`;
