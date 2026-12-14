// The elements table: one row per element and per component of a composite, the row pointed at
// tinted; pointing at a row or choosing it is the detail's to handle.
import { html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import type { ElementName } from '../../../engine/index.ts';
import type { Selection } from '../../selection.ts';
import { isPointed } from './detail-data.ts';
import type { ElementRow, Pointed, RowValue } from './detail-data.ts';
import styles from './elements-table.css?inline';

export const elementsTableStyles = unsafeCSS(styles);

export interface ElementsTable {
  readonly rows: readonly ElementRow[];
  readonly pointed: Pointed;
  /** Called with the row's key when the pointer or the focus comes to it, and with none when it leaves. */
  readonly onPoint: (pointed: Pointed) => void;
  readonly onChoose: (choice: Selection) => void;
}

const nameOf = (name: ElementName): TemplateResult =>
  name.kind === 'named' ? html`${name.name}` : html`<span class="na">not given</span>`;

function valueCell(value: RowValue): TemplateResult {
  if (value.kind === 'hidden') return html`<span class="na">hidden while masked</span>`;
  return value.text === '' ? html`<span class="na">empty</span>` : html`${value.text}`;
}

function row({ key, label, name, value, level, choice }: ElementRow, { pointed, onPoint, onChoose }: ElementsTable): TemplateResult {
  const point = (): void => onPoint({ kind: 'piece', key });
  return html`<tr class="${level} ${isPointed(pointed, key) ? 'hl' : ''}" @pointerenter=${point}>
    <td><button class="pos" aria-label="Select ${level} ${label}" @focus=${point} @click=${() => onChoose(choice)}>${label}</button></td>
    <td>${nameOf(name)}</td>
    <td class="val">${valueCell(value)}</td>
  </tr>`;
}

export function elementsTable(table: ElementsTable): TemplateResult {
  const leave = (event: Event): void => {
    const next = event instanceof FocusEvent ? event.relatedTarget : null;
    if (!(next instanceof Element && next.closest('.els'))) table.onPoint({ kind: 'none' });
  };
  return html`<table class="els" @pointerleave=${leave} @focusout=${leave}>
    <thead><tr><th scope="col">Pos</th><th scope="col">Element</th><th scope="col">Value</th></tr></thead>
    <tbody>${table.rows.map((each) => row(each, table))}</tbody>
  </table>`;
}
