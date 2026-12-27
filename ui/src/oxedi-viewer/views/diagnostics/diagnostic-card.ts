// One diagnostic as a card: its level on the pill, the rule's name and sentence, where it points
// with the loops open there, and the segment's line; "Show in Loops" asks for its place there.
import { html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-alert/ox-alert.ts';
import '../../../components/ox-button/ox-button.ts';
import { levelOf } from '../../../components/ox-level-mark/ox-level-mark.ts';
import '../../../components/ox-path-bar/ox-path-bar.ts';
import type { PathStep } from '../../../components/ox-path-bar/ox-path-bar.ts';
import type { DiagnosticPlace, DiagnosticRow, ElementDetail, SegmentDetail } from '../../../engine/index.ts';
import type { Selection } from '../../selection.ts';
import type { CachedRow } from '../../segment-pages/page-cache.ts';
import styles from './diagnostic-card.css?inline';

export const diagnosticCardStyles = unsafeCSS(styles);

/** The line a card shows: none for a diagnostic of no segment, its segment's row as read so far, or its segment decoded. */
export type CardLine =
  | { readonly kind: 'none' }
  | { readonly kind: 'segment'; readonly cached: CachedRow }
  | { readonly kind: 'decoded'; readonly detail: Extract<SegmentDetail, { readonly kind: 'shown' }> };

export interface DiagnosticCard {
  readonly row: DiagnosticRow;
  readonly line: CardLine;
  /** Whether the selection names this diagnostic's place. */
  readonly selected: boolean;
  /** Called with the card's place, to show it in the Loops view. */
  readonly onShow: (selection: Selection) => void;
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

/** The characters of the decoded line a place covers: its component or its whole element, or none for a segment. */
export type Fault = { readonly kind: 'none' } | { readonly kind: 'span'; readonly start: number; readonly end: number };

const NO_FAULT: Fault = { kind: 'none' };
const spanOf = (found: { readonly start: number; readonly end: number } | undefined): Fault =>
  found === undefined ? NO_FAULT : { kind: 'span', start: found.start, end: found.end };

// A place names no repetition, so an element that repeats is marked from its first to its last.
function wholeOf(repetitions: readonly ElementDetail[]): Fault {
  const [first, last] = [repetitions[0], repetitions.at(-1)];
  return first === undefined || last === undefined ? NO_FAULT : { kind: 'span', start: first.start, end: last.end };
}

export function faultOf(detail: Extract<CardLine, { readonly kind: 'decoded' }>['detail'], place: DiagnosticPlace): Fault {
  if (place.kind !== 'element' && place.kind !== 'component') return NO_FAULT;
  const repetitions = detail.elements.filter((each) => each.position === place.element);
  if (place.kind === 'element' || repetitions.length > 1) return wholeOf(repetitions);
  return spanOf(repetitions[0]?.components.find((each) => each.position === place.component));
}

// The element at fault is underlined in the line; an empty one is a mark of no width.
function decoded(detail: Extract<CardLine, { readonly kind: 'decoded' }>['detail'], place: DiagnosticPlace): TemplateResult {
  const fault = faultOf(detail, place);
  if (fault.kind === 'none') return html`<div slot="raw">${detail.line}</div>`;
  const { line } = detail;
  return html`<div slot="raw">${line.slice(0, fault.start)}<mark class="fault">${line.slice(fault.start, fault.end)}</mark>${line.slice(fault.end)}</div>`;
}

function raw(line: CardLine, place: DiagnosticPlace): TemplateResult | typeof nothing {
  if (line.kind === 'none') return nothing;
  if (line.kind === 'decoded') return decoded(line.detail, place);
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

export function diagnosticCard({ row, line, selected, onShow }: DiagnosticCard): TemplateResult {
  const { place } = row;
  return html`<ox-alert role="article" tone="neutral" aria-current=${selected ? 'true' : nothing}>
    <span slot="word">SNIP ${row.level}</span>
    <span slot="title">${row.kind}</span>
    ${place.kind === 'file' ? nothing : html`<ox-button slot="action" size="sm" label="Show in Loops, segment ${place.segment}" @click=${() => onShow(place)}>Show in Loops</ox-button>`}
    ${row.rule}
    <div slot="where" class="where">
      <span>${placeText(place)}</span>
      ${row.path.length === 0 ? nothing : html`<ox-path-bar mode="static" label="Loops open there" .steps=${stepsOf(row)}></ox-path-bar>`}
    </div>
    ${raw(line, place)}
  </ox-alert>`;
}
