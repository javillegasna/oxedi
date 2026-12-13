// The question asked before a file too large to read at once is read: read it, or cancel.
import { html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-button/ox-button.ts';
import styles from './question.css?inline';

export const questionStyles = unsafeCSS(styles);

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
