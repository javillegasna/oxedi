// The frame around a loaded file: the title bar, the tabs of its views with their counts, each view's
// panel, and the status bar.
import { html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-badge/ox-badge.ts';
import '../../../components/ox-tabs/ox-tabs.ts';
import type { FileFacts } from '../../../engine/index.ts';
import { TABS, metadataOf, statusOf } from '../../frame-data.ts';
import type { Tab, TabCount, TabId } from '../../frame-data.ts';
import type { Selection } from '../../selection.ts';
import { sidePanel, sidePanelStyles } from '../side-panel/side-panel.ts';
import { statusBar, statusBarStyles } from '../status-bar/status-bar.ts';
import { titleBar, titleBarStyles } from '../title-bar/title-bar.ts';
import type { TitleBar } from '../title-bar/title-bar.ts';
import styles from './frame.css?inline';

export const frameStyles = [titleBarStyles, sidePanelStyles, statusBarStyles, unsafeCSS(styles)];

export interface Frame extends TitleBar {
  readonly facts: FileFacts;
  readonly tab: TabId;
  readonly selection: Selection;
  /** Called with the name of the tab the user chose. */
  readonly onTab: (name: string) => void;
}

function badge(count: TabCount): TemplateResult | typeof nothing {
  switch (count.kind) {
    case 'none':
      return nothing;
    case 'count':
      return html`<ox-badge variant="filled" count=${count.count} unit=${count.unit}></ox-badge>`;
  }
}

function panel(tab: Tab, facts: FileFacts): TemplateResult {
  return html`<ox-tab-panel name=${tab.id}>
    <div class="view">${tab.side ? sidePanel(metadataOf(facts)) : nothing}<p class="empty">${tab.empty}</p></div>
  </ox-tab-panel>`;
}

export function frame(given: Frame): TemplateResult {
  const { facts, tab, selection, mask, onTab } = given;
  return html`<div part="frame">
    ${titleBar(given)}
    <ox-tabs selected=${tab} @oxedi-tab-change=${(event: CustomEvent<{ readonly tab: string }>) => onTab(event.detail.tab)}>
      ${TABS.map((each) => html`<ox-tab slot="tab" name=${each.id}>${each.label}${badge(each.count(facts))}</ox-tab>`)}
      ${TABS.map((each) => panel(each, facts))}
    </ox-tabs>
    ${statusBar(statusOf(facts, mask, selection))}
  </div>`;
}
