// What the element shows before a file is loaded, in the intake's place: the card that takes a file,
// a problem, a line while something runs, the question before a large file, and the drop veil.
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

const megabytes = (size: number): string => `${(size / (1024 * 1024)).toFixed(1)} MB`;

export interface Question {
  readonly name: string;
  /** In bytes. */
  readonly size: number;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}

export const question = ({ name, size, onConfirm, onCancel }: Question): TemplateResult =>
  html`<div part="question" role="group" aria-label="Large file">
    <p>${name} is ${megabytes(size)}. Reading a file this large can take a while and use a lot of memory.</p>
    <ox-button variant="primary" @click=${onConfirm}>Read it</ox-button>
    <ox-button @click=${onCancel}>Cancel</ox-button>
  </div>`;

export interface DropVeil {
  readonly onLeave: () => void;
  readonly onFiles: (files: readonly File[]) => void;
}

/** Covers the element while a file is dragged over it; dropping the file opens it. */
export function dropVeil({ onLeave, onFiles }: DropVeil): TemplateResult {
  const dropped = (event: DragEvent): void => {
    event.preventDefault();
    onFiles([...(event.dataTransfer?.files ?? [])]);
  };
  return html`<div part="drop-veil" @dragover=${(event: DragEvent) => event.preventDefault()} @dragleave=${onLeave} @drop=${dropped}>
    <div>Release to read it here</div>
  </div>`;
}
