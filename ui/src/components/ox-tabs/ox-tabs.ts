import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyDeclarations, TemplateResult } from 'lit';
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
 * The view of one tab, a direct child of `ox-tabs`, hidden while another tab is selected.
 *
 * @slot - The view.
 * @csspart panel - The box around the view.
 */
export class OxTabPanel extends OxTabsChild {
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

const STEPS = new Map<string, (at: number, count: number) => number>([
  ['ArrowRight', (at, count) => (at + 1) % count],
  ['ArrowLeft', (at, count) => (at - 1 + count) % count],
  ['Home', () => 0],
  ['End', (_at, count) => count - 1],
]);

/**
 * Tabs that switch between views: APG Tabs with automatic activation.
 *
 * @slot tab - The `ox-tab` elements, each written with `slot="tab"`.
 * @slot - The `ox-tab-panel` elements.
 * @csspart tablist - The row that holds the tabs.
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
  }

  // The tablist is the tabs' ancestor in the flat tree, which the accessibility tree follows; the
  // ids stay in the light DOM, where `aria-controls` and `aria-labelledby` resolve.
  override render(): TemplateResult {
    return html`<div part="tablist" role="tablist" aria-label=${this.label}>
        <slot name="tab"></slot>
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
      const panel = tabFor.get(tab.name) === tab ? panelFor.get(tab.name) : undefined;
      wireTab(tab, tab === tabFor.get(next), panel);
    }
    for (const panel of panels) {
      const tab = panelFor.get(panel.name) === panel ? tabFor.get(panel.name) : undefined;
      wirePanel(panel, panel === panelFor.get(next), tab);
    }
  }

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
