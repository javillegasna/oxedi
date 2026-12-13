// The tree's rows as templates: rails for the levels that hold a row, then a loop with its mark,
// name and ordinal, or a segment with its number, identifier and text from the pages read so far.
import { html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-level-mark/ox-level-mark.ts';
import { levelOf } from '../../../components/ox-level-mark/ox-level-mark.ts';
import type { TreeItem } from '../../../components/ox-virtual-list/ox-virtual-list.ts';
import type { LoopRow } from '../../../engine/index.ts';
import type { CachedRow } from '../../segment-pages/page-cache.ts';
import type { Tree, TreeRow } from './tree.ts';
import styles from './rows.css?inline';

export const rowStyles = unsafeCSS(styles);

// One rail per level the marks tell apart; the levels past them share the last, as their marks do.
const RAILS = 7;

/** A loop as the engine's paths name it, its name and its ordinal across the file. */
export const nameOf = (loop: LoopRow | undefined): string => (loop === undefined ? '' : `${loop.name}#${loop.ordinal}`);

/** A row's place for assistive technology: 1-based level, position among siblings, and whether it opens. */
export function treeItemOf(row: TreeRow): TreeItem {
  const expanded = row.kind === 'loop' && row.count > 0 ? (row.open ? 'open' : 'closed') : 'leaf';
  return { level: row.place.depth + 1, position: row.place.position, siblings: row.place.siblings, expanded };
}

const railsOf = (depth: number): TemplateResult =>
  html`${Array.from({ length: Math.min(depth, RAILS) }, (_, level) => html`<span class="rail lv-${levelOf(level)}"></span>`)}`;

function preview(cached: CachedRow): string {
  switch (cached.kind) {
    case 'pending':
      return '…';
    case 'failed':
      return `not read: ${cached.reason}`;
    case 'row':
      return cached.row.text.kind === 'shown' ? cached.row.text.text : 'text hidden while masked';
  }
}

/** The content of a row; a segment's text comes from `cached`, the pages read so far. */
export function rowView(tree: Tree, row: TreeRow, cached: (segment: number) => CachedRow): TemplateResult {
  if (row.kind === 'loop') {
    const loop = tree.loops[row.loop];
    return html`${railsOf(row.place.depth)}<span class="twisty" aria-hidden="true">${row.count > 0 ? (row.open ? '▾' : '▸') : ''}</span>
      <ox-level-mark level=${levelOf(loop?.depth ?? 0)}></ox-level-mark><span class="loop">${nameOf(loop)}</span>
      ${row.open ? nothing : html`<span class="count">${row.count}</span>`}`;
  }
  const page = cached(row.segment);
  const id = page.kind === 'row' && page.row.id.kind === 'named' ? page.row.id.id : '';
  return html`${railsOf(row.place.depth)}<span class="stop lv-${levelOf(row.place.depth - 1)}"></span><span class="num">${row.segment}</span
    ><span class="id">${id}</span><span class="preview">${preview(page)}</span>`;
}
