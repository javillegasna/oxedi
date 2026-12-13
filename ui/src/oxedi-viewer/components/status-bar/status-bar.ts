// The frame's status bar: the facts in short, the mask's state and the selection, one item each.
import { html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import type { StatusItem } from '../../frame-data.ts';
import styles from './status-bar.css?inline';

export const statusBarStyles = unsafeCSS(styles);

export function statusBar(items: readonly StatusItem[]): TemplateResult {
  return html`<div part="status-bar">
    ${items.map(({ text, title }) => html`<span title=${title}>${text}</span>`)}
  </div>`;
}
