// The Text view: one segment per line in file order on a virtual list, the selected segment marked,
// its text read page by page from the cache.
import { html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-virtual-list/ox-virtual-list.ts';
import type { ListSelection } from '../../../components/ox-virtual-list/ox-virtual-list.ts';
import type { Fact, SegmentId } from '../../../engine/index.ts';
import { byFact } from '../../frame-data.ts';
import { rowAt } from '../../page-cache.ts';
import type { CachedRow, PageCache } from '../../page-cache.ts';
import type { Selection } from '../../selection.ts';
import styles from './text-view.css?inline';

export const textViewStyles = unsafeCSS(styles);

export interface TextView {
  /** Rows of the `segments` table, every piece of the file. */
  readonly count: Fact<number>;
  readonly pages: PageCache;
  readonly selection: Selection;
  /** Called with the first and last row shown (0-based, included), to read their pages. */
  readonly onShown: (first: number, last: number) => void;
  /** Called with the segment (0-based) the user chose. */
  readonly onSelect: (segment: number) => void;
}

/** One line of the view, whatever its page holds. */
type Line =
  | { readonly kind: 'pending' }
  | { readonly kind: 'failed'; readonly reason: string }
  | { readonly kind: 'shown'; readonly id: SegmentId; readonly text: string }
  | { readonly kind: 'hidden'; readonly id: SegmentId };

function lineOf(cached: CachedRow): Line {
  if (cached.kind !== 'row') return cached;
  const { id, text } = cached.row;
  return text.kind === 'shown' ? { kind: 'shown', id, text: text.text } : { kind: 'hidden', id };
}

const idText = (id: SegmentId): string => (id.kind === 'named' ? id.id : '');

function body(line: Line): TemplateResult {
  switch (line.kind) {
    case 'pending':
      return html`<span class="note">Reading this part of the file…</span>`;
    case 'failed':
      return html`<span class="note">This part of the file was not read: ${line.reason}</span>`;
    case 'shown':
      return html`<span class="text">${line.text}</span>`;
    case 'hidden':
      return html`<span class="id">${idText(line.id)}</span><span class="note">text hidden while masked</span>`;
  }
}

const selectedOf = (selection: Selection): ListSelection =>
  selection.kind === 'none' ? { kind: 'none' } : { kind: 'row', index: selection.segment };

function list({ pages, selection, onShown, onSelect }: TextView, count: number): TemplateResult {
  const row = (index: number): TemplateResult => html`<span class="num">${index}</span>${body(lineOf(rowAt(pages, index)))}`;
  return html`<ox-virtual-list
    part="text-view"
    label="Segments of the file"
    row-height="21"
    .count=${count}
    .selected=${selectedOf(selection)}
    .renderRow=${row}
    @oxedi-range-change=${(event: CustomEvent<{ readonly first: number; readonly last: number }>) => onShown(event.detail.first, event.detail.last)}
    @oxedi-row-select=${(event: CustomEvent<{ readonly index: number }>) => onSelect(event.detail.index)}
  ></ox-virtual-list>`;
}

export function textView(view: TextView): TemplateResult {
  const refused = (reason: string): TemplateResult => html`<p class="empty">The segments of the file were not read: ${reason}</p>`;
  return byFact(view.count, (count) => list(view, count), refused);
}
