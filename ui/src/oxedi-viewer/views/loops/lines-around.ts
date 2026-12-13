// The lines around a segment in the file: a few before and after it from the segment pages read so
// far, the segment's own line marked, and a dashed gap where the file goes on.
import { html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import { rowAt } from '../../segment-pages/page-cache.ts';
import type { CachedRow, PageCache } from '../../segment-pages/page-cache.ts';
import styles from './lines-around.css?inline';

export const linesAroundStyles = unsafeCSS(styles);

/** Lines shown on each side of the segment. */
export const AROUND = 4;

/** The segments around `segment` (0-based) in a file of `total`, both ends included. */
export const aroundOf = (segment: number, total: number): { readonly first: number; readonly last: number } => ({
  first: Math.max(segment - AROUND, 0),
  last: Math.min(segment + AROUND, total - 1),
});

function text(cached: CachedRow): TemplateResult {
  switch (cached.kind) {
    case 'pending':
      return html`<span class="note">Reading…</span>`;
    case 'failed':
      return html`<span class="note">not read: ${cached.reason}</span>`;
    case 'row':
      return cached.row.text.kind === 'shown'
        ? html`${cached.row.text.text}`
        : html`<span class="note">${cached.row.id.kind === 'named' ? cached.row.id.id : ''} text hidden while masked</span>`;
  }
}

/** The lines around `segment` in a file of `total` segments, from `pages`. */
export function linesAround(pages: PageCache, segment: number, total: number): TemplateResult {
  const { first, last } = aroundOf(segment, total);
  const lines = Array.from({ length: last - first + 1 }, (_, at) => first + at);
  return html`<ol class="ctx" aria-label="Lines ${first} to ${last} of the file">
    ${first > 0 ? html`<li class="gap" aria-hidden="true"></li>` : nothing}
    ${lines.map(
      (line) => html`<li class=${line === segment ? 'cur' : ''} aria-current=${line === segment ? 'true' : nothing}>
        <span class="num">${line}</span><span class="txt">${text(rowAt(pages, line))}</span>
      </li>`,
    )}
    ${last < total - 1 ? html`<li class="gap" aria-hidden="true"></li>` : nothing}
  </ol>`;
}
