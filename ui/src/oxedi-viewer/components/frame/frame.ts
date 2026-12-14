// The frame around a loaded file: the title bar, a tab per row of the views table with its count,
// each view's panel, and the status bar; it knows the data of no view.
import { html, nothing, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-badge/ox-badge.ts';
import '../../../components/ox-tabs/ox-tabs.ts';
import type { LoadedFile } from '../../../engine/index.ts';
import { metadataOf, statusOf } from '../../frame-data.ts';
import type { TabCount, ViewMemory, ViewRow } from '../../frame-data.ts';
import { NOT_ARRIVED } from '../../navigation.ts';
import type { Arrival, ShowDetail, ShownDetail, ShownRange } from '../../navigation.ts';
import type { Selection } from '../../selection.ts';
import { sidePanel, sidePanelStyles } from '../side-panel/side-panel.ts';
import { statusBar, statusBarStyles } from '../status-bar/status-bar.ts';
import '../../overview/file-overview.ts';
import { VIEWS } from '../../views/index.ts';
import { titleBar, titleBarStyles } from '../title-bar/title-bar.ts';
import type { TitleBar } from '../title-bar/title-bar.ts';
import styles from './frame.css?inline';

export const frameStyles = [titleBarStyles, sidePanelStyles, statusBarStyles, unsafeCSS(styles)];

export interface Frame extends TitleBar {
  /** The loaded file, one object per load. */
  readonly file: LoadedFile;
  /** The id of the view whose tab is selected. */
  readonly tab: string;
  readonly selection: Selection;
  /** The text the views keep for the open file. */
  readonly memory: ViewMemory;
  /** The view a show intent opened last, with its turn; only that view is handed the arrival. */
  readonly arrival: { readonly view: string; readonly arrival: Arrival };
  /** Called with the name of the tab the user chose. */
  readonly onTab: (name: string) => void;
  /** Called with the place a view's user chose, from the view's `oxedi-select`. */
  readonly onSelect: (selection: Selection) => void;
  /** Called with a view's intent to show a place in another view, from its `oxedi-show`. */
  readonly onShow: (show: ShowDetail) => void;
  /** The segments the active view shows, which the overview brackets. */
  readonly bracket: ShownRange;
  /** Called with a view's id and the segments it shows, from its `oxedi-shown-range`. */
  readonly onShown: (view: string, range: ShownRange) => void;
}

function badge(count: TabCount): TemplateResult | typeof nothing {
  switch (count.kind) {
    case 'none':
      return nothing;
    case 'count':
      return html`<ox-badge variant="filled" count=${count.count} unit=${count.unit}></ox-badge>`;
  }
}

// Every view is handed the file's facts as the side panel; the view places it or leaves it out.
function panel(view: ViewRow, { file, selection, memory, arrival, onShown }: Frame): TemplateResult {
  const input = { file, selection, facts: sidePanel(metadataOf(file.facts)), memory, arrival: arrival.view === view.id ? arrival.arrival : NOT_ARRIVED };
  return html`<ox-tab-panel name=${view.id} @oxedi-shown-range=${(event: CustomEvent<ShownDetail>) => onShown(view.id, event.detail.range)}>
    <div class="view">${view.render(input)}</div>
  </ox-tab-panel>`;
}

export function frame(given: Frame): TemplateResult {
  const { file, tab, selection, mask, bracket, onTab, onSelect, onShow, onClose } = given;
  const { facts } = file;
  const closed = (event: Event): void => {
    event.stopPropagation();
    onClose();
  };
  return html`<div part="frame" @oxedi-select=${(event: CustomEvent<{ readonly selection: Selection }>) => onSelect(event.detail.selection)} @oxedi-close-file=${closed}
    @oxedi-show=${(event: CustomEvent<ShowDetail>) => onShow(event.detail)}>
    ${titleBar(given)}
    <oxedi-file-overview .file=${file} .selection=${selection} .bracket=${bracket}></oxedi-file-overview>
    <ox-tabs selected=${tab} @oxedi-tab-change=${(event: CustomEvent<{ readonly tab: string }>) => onTab(event.detail.tab)}>
      ${VIEWS.map((each) => html`<ox-tab slot="tab" name=${each.id}>${each.label}${badge(each.count(facts))}</ox-tab>`)}
      ${VIEWS.map((each) => panel(each, given))}
    </ox-tabs>
    ${statusBar(statusOf(facts, mask, selection))}
  </div>`;
}
