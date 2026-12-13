import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyDeclarations, TemplateResult } from 'lit';
import panelStyles from './ox-tab-panel.css?inline';
import tabStyles from './ox-tab.css?inline';
import tabsStyles from './ox-tabs.css?inline';

export interface OxTabChangeDetail {
  readonly tab: string;
}

class OxTabsChild extends LitElement {
  static override properties: PropertyDeclarations = { name: { reflect: true } };
  /** A tab and its panel share it. */
  declare name: string;

  constructor() {
    super();
    this.name = '';
  }
}

/**
 * One tab of an `ox-tabs`, written with `slot="tab"`.
 *
 * @slot - The label: text, or an `ox-badge` beside it.
 * @csspart tab - The box around the label.
 */
export class OxTab extends OxTabsChild {
  static override properties: PropertyDeclarations = {
    ...OxTabsChild.properties,
    disabled: { type: Boolean, reflect: true },
  };
  static override styles = unsafeCSS(tabStyles);
  declare disabled: boolean;

  constructor() {
    super();
    this.disabled = false;
  }

  override render(): TemplateResult {
    return html`<span part="tab"><slot></slot></span>`;
  }
}

/**
 * The view of one tab, a direct child of `ox-tabs`, hidden while another tab is selected; it fills the height left under the bar.
 *
 * @slot - The view.
 * @csspart panel - The box around the view.
 */
export class OxTabPanel extends OxTabsChild {
  static override styles = unsafeCSS(panelStyles);

  override render(): TemplateResult {
    return html`<div part="panel"><slot></slot></div>`;
  }
}

let serial = 0;
function ensureId(element: HTMLElement): void {
  if (element.id === '') {
    serial += 1;
    element.id = `ox-tabs-${serial}`;
  }
}

const put = (element: Element, attribute: string, value: string | undefined): void =>
  value === undefined ? element.removeAttribute(attribute) : element.setAttribute(attribute, value);

/** Of two tabs or two panels sharing a name, the first wins. */
const byName = <T extends OxTabsChild>(elements: readonly T[]): Map<string, T> =>
  new Map(elements.map((element) => [element.name, element] as const).reverse());

const selectable = (tab: OxTab): boolean => !tab.disabled && tab.name !== '';

// A tab without a name can never be selected; it is reported once.
const reported = new WeakSet<OxTab>();
function reportUnnamed(tab: OxTab): void {
  if (tab.name === '' && !reported.has(tab)) {
    reported.add(tab);
    console.error('<ox-tab> has no name and cannot be selected: give it the name of its panel, as name="loops"');
  }
}

// Pixels per line of a wheel that reports lines, as Firefox's does.
const LINE = 16;

const STEPS = new Map<string, (at: number, count: number) => number>([
  ['ArrowRight', (at, count) => (at + 1) % count],
  ['ArrowLeft', (at, count) => (at - 1 + count) % count],
  ['Home', () => 0],
  ['End', (_at, count) => count - 1],
]);

/**
 * Tabs that switch between views: APG Tabs with automatic activation, and an ink under the selected one.
 *
 * @slot tab - The `ox-tab` elements, each written with `slot="tab"`.
 * @slot end - Controls at the end of the bar, such as a search button.
 * @slot - The `ox-tab-panel` elements.
 * @csspart bar - The row of the tablist and the end slot.
 * @csspart tablist - The row that holds the tabs; when they do not fit it scrolls sideways, also with
 *   a vertical wheel, and fades out on each side that hides a tab.
 * @csspart ink - The line under the selected tab.
 * @fires oxedi-tab-change - The user selected another tab; `detail.tab` is its `name`.
 */
export class OxTabs extends LitElement {
  static override properties: PropertyDeclarations = {
    selected: { reflect: true, noAccessor: true },
    label: { reflect: true },
  };
  static override styles = unsafeCSS(tabsStyles);
  declare label: string;

  // Markup can set `selected` before its tabs exist, so the name asked for waits in `asked`.
  private shown = '';
  private asked = '';
  private inkTab: OxTab | undefined;
  private inkWasUnder: OxTab | undefined;
  private readonly resizes = new ResizeObserver(() => this.placeInk());
  private readonly wheel = { handleEvent: (event: WheelEvent) => scrollSideways(event), passive: false };

  // Only the children's own changes rewire: a change inside a panel has another target.
  private readonly observer = new MutationObserver((records) => {
    if (records.some((record) => record.target === this || record.target.parentNode === this)) {
      this.wire();
    }
  });

  constructor() {
    super();
    this.label = 'Views';
    this.addEventListener('click', (event) => this.choose(this.tabOf(event)));
    this.addEventListener('keydown', (event) => this.onKeydown(event));
  }

  /** `''` while no tab can be selected; a name no selectable tab has is refused. */
  get selected(): string {
    return this.shown;
  }
  set selected(name: string) {
    this.asked = name;
    this.wire();
  }

  override connectedCallback(): void {
    super.connectedCallback();
    const attributeFilter = ['name', 'disabled', 'slot'];
    this.observer.observe(this, { childList: true, subtree: true, attributeFilter });
    this.wire();
  }

  override disconnectedCallback(): void {
    super.disconnectedCallback();
    this.observer.disconnect();
    this.resizes.disconnect();
  }

  protected override firstUpdated(): void {
    this.wire();
  }

  // The tablist is the tabs' ancestor in the flat tree, which the accessibility tree follows; the
  // ids stay in the light DOM, where `aria-controls` and `aria-labelledby` resolve.
  override render(): TemplateResult {
    return html`<div part="bar">
        <div part="tablist" role="tablist" aria-label=${this.label} @wheel=${this.wheel} @scroll=${this.fade}>
          <slot name="tab"></slot><span part="ink" aria-hidden="true"></span>
        </div>
        <slot name="end"></slot>
      </div>
      <slot></slot>`;
  }

  private slotted<T extends Element>(type: abstract new () => T, slot: string): T[] {
    const fits = (child: Element): child is T => child instanceof type && child.slot === slot;
    return [...this.children].filter(fits);
  }

  private wire(): void {
    const tabs = this.slotted(OxTab, 'tab');
    const panels = this.slotted(OxTabPanel, '');
    const names = tabs.filter(selectable).map((tab) => tab.name);
    const next = [this.asked, this.shown].find((name) => names.includes(name)) ?? names[0] ?? '';
    if (tabs.length > 0) this.asked = next;
    if (next !== this.shown) {
      const old = this.shown;
      this.shown = next;
      this.requestUpdate('selected', old);
    }
    [...tabs, ...panels].forEach(ensureId);
    const tabFor = byName(tabs);
    const panelFor = byName(panels);
    for (const tab of tabs) {
      reportUnnamed(tab);
      const panel = tabFor.get(tab.name) === tab ? panelFor.get(tab.name) : undefined;
      wireTab(tab, tab === tabFor.get(next), panel);
    }
    for (const panel of panels) {
      const tab = panelFor.get(panel.name) === panel ? tabFor.get(panel.name) : undefined;
      wirePanel(panel, panel === panelFor.get(next), tab);
    }
    this.inkTab = tabFor.get(next);
    this.track(tabs);
  }

  // A tab's width changes with its label or a count beside it, so the ink follows every tab's size.
  private track(tabs: readonly OxTab[]): void {
    this.resizes.disconnect();
    const list = this.shadowRoot?.querySelector('[part="tablist"]');
    if (!list) return;
    for (const box of [list, ...tabs]) this.resizes.observe(box);
    this.placeInk();
  }

  // The ink takes its first place without sliding; from the first move on it slides, as in a resize.
  private placeInk(): void {
    const list = this.shadowRoot?.querySelector('[part="tablist"]');
    const ink = this.shadowRoot?.querySelector<HTMLElement>('[part="ink"]');
    if (!list || !ink) return;
    this.fade();
    ink.hidden = this.inkTab === undefined;
    if (this.inkTab === undefined) return;
    const box = this.inkTab.getBoundingClientRect();
    const origin = list.getBoundingClientRect().left - list.scrollLeft;
    if (this.inkWasUnder !== undefined && this.inkWasUnder !== this.inkTab) ink.classList.add('slides');
    ink.style.setProperty('--ox-tabs-ink-x', `${box.left - origin}px`);
    ink.style.setProperty('--ox-tabs-ink-w', `${box.width}px`);
    this.inkWasUnder = this.inkTab;
  }

  // The side that hides a tab fades out; the class names are physical, as the arrow keys are.
  private readonly fade = (): void => {
    const list = this.shadowRoot?.querySelector('[part="tablist"]');
    if (!list) return;
    list.classList.toggle('more-left', list.scrollLeft > 0);
    list.classList.toggle('more-right', list.scrollLeft + list.clientWidth < list.scrollWidth - 1);
  };

  private choose(tab: OxTab | undefined): void {
    const before = this.shown;
    if (tab !== undefined) this.selected = tab.name;
    if (this.shown === before) return;
    const detail: OxTabChangeDetail = { tab: this.shown };
    const init = { detail, bubbles: true, composed: true };
    this.dispatchEvent(new CustomEvent('oxedi-tab-change', init));
  }

  /** A nested `ox-tabs` keeps its own tabs. */
  private tabOf(event: Event): OxTab | undefined {
    const target = event.target;
    if (!(target instanceof Node)) return undefined;
    return this.slotted(OxTab, 'tab').find((tab) => tab.contains(target));
  }

  private onKeydown(event: KeyboardEvent): void {
    const step = STEPS.get(event.key);
    const from = this.tabOf(event);
    if (step === undefined || from === undefined) return;
    const enabled = this.slotted(OxTab, 'tab').filter(selectable);
    const to = enabled[step(enabled.indexOf(from), enabled.length)];
    event.preventDefault();
    this.choose(to);
    to?.focus();
  }
}

// Roving `tabindex`: only the selected tab is in the tab order.
function wireTab(tab: OxTab, selected: boolean, panel: OxTabPanel | undefined): void {
  tab.setAttribute('role', 'tab');
  tab.setAttribute('aria-selected', String(selected));
  tab.tabIndex = selected ? 0 : -1;
  put(tab, 'aria-disabled', tab.disabled ? 'true' : undefined);
  put(tab, 'aria-controls', panel?.id);
}

// A wheel that only turns vertically scrolls the tabs sideways, and leaves the page alone at an end.
function scrollSideways(event: WheelEvent): void {
  const list = event.currentTarget;
  if (!(list instanceof HTMLElement) || event.deltaX !== 0) return;
  const before = list.scrollLeft;
  list.scrollLeft += event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? event.deltaY : event.deltaY * LINE;
  if (list.scrollLeft !== before) event.preventDefault();
}

function wirePanel(panel: OxTabPanel, shown: boolean, tab: OxTab | undefined): void {
  panel.setAttribute('role', 'tabpanel');
  panel.tabIndex = 0;
  panel.hidden = !shown;
  put(panel, 'aria-labelledby', tab?.id);
}

// The children are defined first, so `ox-tabs` finds them upgraded.
if (!customElements.get('ox-tab')) customElements.define('ox-tab', OxTab);
if (!customElements.get('ox-tab-panel')) customElements.define('ox-tab-panel', OxTabPanel);
if (!customElements.get('ox-tabs')) customElements.define('ox-tabs', OxTabs);

declare global {
  interface HTMLElementTagNameMap {
    'ox-tabs': OxTabs;
    'ox-tab': OxTab;
    'ox-tab-panel': OxTabPanel;
  }
  interface HTMLElementEventMap {
    'oxedi-tab-change': CustomEvent<OxTabChangeDetail>;
  }
}
