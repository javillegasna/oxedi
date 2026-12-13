// The frame's side panel: the file's facts as rows, a fact the engine refused with its reason.
import { html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import type { MetaRow, Shown } from '../../frame-data.ts';
import styles from './side-panel.css?inline';

export const sidePanelStyles = unsafeCSS(styles);

function shown(value: Shown): TemplateResult {
  switch (value.kind) {
    case 'read':
      return html`<dd>${value.text}</dd>`;
    case 'unavailable':
      return html`<dd class="unavailable">unavailable: ${value.reason}</dd>`;
  }
}

export function sidePanel(rows: readonly MetaRow[]): TemplateResult {
  // No heading of its own: the view that places it names it, as the Loops view's disclosure does.
  return html`<div part="side-panel" role="group" aria-label="File facts">
    <dl>${rows.map(({ label, shown: value }) => html`<dt>${label}</dt>${shown(value)}`)}</dl>
  </div>`;
}
