// The frame around a loaded file: the title bar, the tabs of its views with their counts, each view's
// panel, and the status bar.
import { html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-badge/ox-badge.ts';
import '../../../components/ox-tabs/ox-tabs.ts';
import type { FileFacts } from '../../../engine/index.ts';
import { TABS, metadataOf, statusOf } from '../../frame-data.ts';
import type { Tab, TabBody, TabCount, TabId } from '../../frame-data.ts';
import type { PageCache } from '../../page-cache.ts';
import type { Selection } from '../../selection.ts';
import { sidePanel, sidePanelStyles } from '../side-panel/side-panel.ts';
import { statusBar, statusBarStyles } from '../status-bar/status-bar.ts';
import { textView, textViewStyles } from '../text-view/text-view.ts';
import { titleBar, titleBarStyles } from '../title-bar/title-bar.ts';
import type { TitleBar } from '../title-bar/title-bar.ts';
import styles from './frame.css?inline';

export const frameStyles = [titleBarStyles, sidePanelStyles, statusBarStyles, textViewStyles, unsafeCSS(styles)];

export interface Frame extends TitleBar {
  readonly facts: FileFacts;
  readonly tab: TabId;
  readonly selection: Selection;
  /** The segments read so far, for the Text view. */
  readonly pages: PageCache;
  /** Called with the name of the tab the user chose. */
  readonly onTab: (name: string) => void;
  /** Called with the first and last segment the Text view shows (0-based, included). */
  readonly onShown: (first: number, last: number) => void;
  /** Called with the segment (0-based) the user chose in a view. */
  readonly onSelect: (segment: number) => void;
}

function badge(count: TabCount): TemplateResult | typeof nothing {
  switch (count.kind) {
    case 'none':
      return nothing;
    case 'count':
      return html`<ox-badge variant="filled" count=${count.count} unit=${count.unit}></ox-badge>`;
  }
}

// The TABS table says which body each tab's panel holds.
function bodyOf(body: TabBody, { facts, pages, selection, onShown, onSelect }: Frame): TemplateResult {
  switch (body.kind) {
    case 'empty':
      return html`<p class="empty">${body.text}</p>`;
    case 'text':
      return textView({ count: facts.segments, pages, selection, onShown, onSelect });
  }
}

function panel(tab: Tab, frame: Frame): TemplateResult {
  return html`<ox-tab-panel name=${tab.id}>
    <div class="view">${tab.side ? sidePanel(metadataOf(frame.facts)) : nothing}${bodyOf(tab.body, frame)}</div>
  </ox-tab-panel>`;
}

export function frame(given: Frame): TemplateResult {
  const { facts, tab, selection, mask, onTab } = given;
  return html`<div part="frame">
    ${titleBar(given)}
    <ox-tabs selected=${tab} @oxedi-tab-change=${(event: CustomEvent<{ readonly tab: string }>) => onTab(event.detail.tab)}>
      ${TABS.map((each) => html`<ox-tab slot="tab" name=${each.id}>${each.label}${badge(each.count(facts))}</ox-tab>`)}
      ${TABS.map((each) => panel(each, given))}
    </ox-tabs>
    ${statusBar(statusOf(facts, mask, selection))}
  </div>`;
}
