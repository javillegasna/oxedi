// One diagnostic as a card: its level on the pill, the rule's name and sentence, where it points
// with the loops open there, and the segment's line; "Select" selects its place.
import { html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-alert/ox-alert.ts';
import '../../../components/ox-button/ox-button.ts';
import { levelOf } from '../../../components/ox-level-mark/ox-level-mark.ts';
import '../../../components/ox-path-bar/ox-path-bar.ts';
import type { PathStep } from '../../../components/ox-path-bar/ox-path-bar.ts';
import type { DiagnosticPlace, DiagnosticRow } from '../../../engine/index.ts';
import type { Selection } from '../../selection.ts';
import type { CachedRow } from '../../segment-pages/page-cache.ts';
import styles from './diagnostic-card.css?inline';

export const diagnosticCardStyles = unsafeCSS(styles);

/** The line a card shows: none for a diagnostic of no segment, or its segment's row as read so far. */
export type CardLine = { readonly kind: 'none' } | { readonly kind: 'segment'; readonly cached: CachedRow };

export interface DiagnosticCard {
  readonly row: DiagnosticRow;
  readonly line: CardLine;
  /** Whether the selection names this diagnostic's place. */
  readonly selected: boolean;
  readonly onSelect: (selection: Selection) => void;
}

/** Where a diagnostic points, in words: its element and component positions and its segment number. */
export function placeText(place: DiagnosticPlace): string {
  switch (place.kind) {
    case 'file':
      return 'no segment';
    case 'segment':
      return `segment ${place.segment}`;
    case 'element':
      return `element ${place.element}, segment ${place.segment}`;
    case 'component':
      return `element ${place.element}, component ${place.component}, segment ${place.segment}`;
  }
}

function raw(line: CardLine): TemplateResult | typeof nothing {
  if (line.kind === 'none') return nothing;
  const { cached } = line;
  const text =
    cached.kind === 'row'
      ? cached.row.text.kind === 'shown'
        ? cached.row.text.text
        : 'text hidden while masked'
      : cached.kind === 'failed'
        ? `not read: ${cached.reason}`
        : 'Reading…';
  return html`<div slot="raw">${text}</div>`;
}

const stepsOf = (row: DiagnosticRow): readonly PathStep[] =>
  row.path.map(({ name, ordinal }, depth) => ({ level: levelOf(depth), label: `${name}#${ordinal}` }));

export function diagnosticCard({ row, line, selected, onSelect }: DiagnosticCard): TemplateResult {
  const { place } = row;
  return html`<ox-alert role="article" tone="neutral" aria-current=${selected ? 'true' : nothing}>
    <span slot="word">SNIP ${row.level}</span>
    <span slot="title">${row.kind}</span>
    ${place.kind === 'file' ? nothing : html`<ox-button slot="action" size="sm" @click=${() => onSelect(place)}>Select</ox-button>`}
    ${row.rule}
    <div slot="where" class="where">
      <span>${placeText(place)}</span>
      ${row.path.length === 0 ? nothing : html`<ox-path-bar mode="static" label="Loops open there" .steps=${stepsOf(row)}></ox-path-bar>`}
    </div>
    ${raw(line)}
  </ox-alert>`;
}
