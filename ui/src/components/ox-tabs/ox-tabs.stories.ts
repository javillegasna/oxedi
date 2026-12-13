import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html, nothing } from 'lit';
import { expect, userEvent } from 'storybook/test';
import { OxTab, OxTabPanel } from './ox-tabs.ts';
import type { OxTabs } from './ox-tabs.ts';
import '../ox-badge/ox-badge.ts';
import '../ox-button/ox-button.ts';
import { expectThemes, resolved } from '../../../.storybook/themes.ts';
import { part as shadowPart, rendered as shown, withErrors } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-tabs', component: 'ox-tabs' };

export default meta;

const VIEWS = ['loops', 'diagnostics', 'text', 'sql'] as const;
type View = (typeof VIEWS)[number];
const LABELS: Readonly<Record<View, string>> = { loops: 'Loops', diagnostics: 'Diagnostics', text: 'Text', sql: 'SQL' };

interface Row {
  readonly selected: View;
  readonly disabled: readonly View[];
  readonly end: boolean;
}
const FIRST: Row = { selected: 'loops', disabled: [], end: true };
const ROWS: readonly Row[] = [
  FIRST,
  { selected: 'diagnostics', disabled: [], end: false },
  { selected: 'sql', disabled: ['text'], end: false },
];

const counts = html`<ox-badge variant="filled" tone="error" count="20" unit="errors"></ox-badge
  ><ox-badge variant="filled" tone="warn" count="3" unit="warnings"></ox-badge>`;

const tabs = ({ selected, disabled, end }: Row) => html`<ox-tabs selected=${selected}>
  ${VIEWS.map(
    (name) =>
      html`<ox-tab slot="tab" name=${name} ?disabled=${disabled.includes(name)}
        >${LABELS[name]}${name === 'diagnostics' ? counts : nothing}</ox-tab
      >`,
  )}
  ${end ? html`<ox-button slot="end" size="sm">Go to segment</ox-button>` : nothing}
  ${VIEWS.map((name) => html`<ox-tab-panel name=${name}>The ${LABELS[name]} view.</ox-tab-panel>`)}
</ox-tabs>`;

// Diagnostics disabled, so the keyboard and the fallbacks have a tab to skip.
const views = () => tabs({ selected: 'loops', disabled: ['diagnostics'], end: false });

async function rendered(canvas: HTMLElement, at = 0): Promise<[OxTabs, OxTab[], OxTabPanel[]]> {
  const host = await shown(canvas, 'ox-tabs', at);
  return [host, [...host.querySelectorAll('ox-tab')], [...host.querySelectorAll('ox-tab-panel')]];
}

const part = (host: OxTabs, name: string) => shadowPart(host, name, HTMLElement);

function changes(canvas: HTMLElement): string[] {
  const seen: string[] = [];
  canvas.addEventListener('oxedi-tab-change', (event) => seen.push(event.detail.tab));
  return seen;
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
// A ResizeObserver reports between layout and paint, so two frames see its work done.
const frames = () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));

async function expectShown(host: OxTabs, name: string): Promise<void> {
  await expect(host.selected).toBe(name);
  for (const tab of host.querySelectorAll('ox-tab')) {
    await expect(tab.getAttribute('aria-selected')).toBe(String(tab.name === name));
    await expect(tab.tabIndex).toBe(tab.name === name ? 0 : -1);
  }
  for (const panel of host.querySelectorAll('ox-tab-panel')) {
    await expect(panel.hidden).toBe(panel.name !== name);
  }
}

// The ink, its slide finished, spans the tab less the space-2 inset at each end.
async function expectInkUnder(host: OxTabs, tab: OxTab | undefined): Promise<void> {
  const ink = part(host, 'ink');
  for (const slide of ink.getAnimations()) slide.finish();
  const [line, box] = [ink.getBoundingClientRect(), tab?.getBoundingClientRect()];
  await expect(box).toBeDefined();
  await expect(line.left - (box?.left ?? 0)).toBeCloseTo(8, 0);
  await expect(line.width - (box?.width ?? 0)).toBeCloseTo(-16, 0);
  await expect([line.height, Math.round(line.bottom)]).toEqual([2, Math.round(part(host, 'bar').getBoundingClientRect().bottom)]);
}

export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<div style="display: grid; gap: var(--ox-space-4)">${ROWS.map(tabs)}</div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    await expect(canvasElement.querySelectorAll('[data-theme] ox-tabs')).toHaveLength(2 * ROWS.length);
    await frames();
    for (const [at, row] of ROWS.entries()) {
      const [host, all] = await rendered(canvasElement, at);
      await expectShown(host, row.selected);
      await expectInkUnder(host, all.find((tab) => tab.name === row.selected));
    }
    const [host, all, panels] = await rendered(canvasElement);
    await expect(part(host, 'tablist').getAttribute('aria-label')).toBe('Views');
    await expect(host.getAttribute('selected')).toBe('loops');
    const [first, second] = [...host.querySelectorAll('ox-badge')].map((badge) => badge.getBoundingClientRect());
    await expect((second?.left ?? 0) - (first?.right ?? 0)).toBeCloseTo(6, 0);
    for (const [at, tab] of all.entries()) {
      await expect(tab.getAttribute('role')).toBe('tab');
      await expect(panels[at]?.getAttribute('role')).toBe('tabpanel');
      await expect(tab.getAttribute('aria-controls')).toBe(panels[at]?.id);
      await expect(panels[at]?.getAttribute('aria-labelledby')).toBe(tab.id);
      await expect(panels[at]?.tabIndex).toBe(0);
    }
    const [, last] = await rendered(canvasElement, 2);
    await expect(last[2]?.getAttribute('aria-disabled')).toBe('true');
    await expect(last[0]?.hasAttribute('aria-disabled')).toBe(false);
  },
};

export const Click: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host, all] = await rendered(canvasElement);
    const seen = changes(canvasElement);
    for (const at of [2, 2, 1]) await userEvent.click(all[at] ?? host);
    await expect(seen).toEqual(['text']);
    await expectShown(host, 'text');
  },
};

export const Keyboard: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host, all] = await rendered(canvasElement);
    const seen = changes(canvasElement);
    all[0]?.focus();
    const moves = [
      ['{ArrowRight}', 'text'],
      ['{ArrowRight}', 'sql'],
      ['{ArrowRight}', 'loops'],
      ['{ArrowLeft}', 'sql'],
      ['{Home}', 'loops'],
      ['{End}', 'sql'],
    ] as const;
    for (const [key, name] of moves) {
      await userEvent.keyboard(key);
      await expectShown(host, name);
      await expect(document.activeElement).toBe(all.find((tab) => tab.name === name));
    }
    await expect(seen).toEqual(['text', 'sql', 'loops', 'sql', 'loops', 'sql']);
  },
};

export const Script: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host] = await rendered(canvasElement);
    const seen = changes(canvasElement);
    for (const name of ['text', 'nope', 'diagnostics']) host.selected = name;
    await expectShown(host, 'text');
    await host.updateComplete;
    await expect(host.getAttribute('selected')).toBe('text');
    await expect(seen).toEqual([]);
  },
};

export const Children: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host, all, panels] = await rendered(canvasElement);
    const seen = changes(canvasElement);
    host.selected = 'text';
    all[2]?.remove();
    await settle();
    await expectShown(host, 'loops');
    await expect(panels[2]?.hasAttribute('aria-labelledby')).toBe(false);

    const tab = Object.assign(new OxTab(), { name: 'elements', slot: 'tab', textContent: 'Elements' });
    const panel = Object.assign(new OxTabPanel(), { name: 'elements' });
    host.append(tab, panel);
    await settle();
    await expect(tab.getAttribute('aria-controls')).toBe(panel.id);
    await expect(panel.getAttribute('aria-labelledby')).toBe(tab.id);

    for (const old of [all[0], all[3]]) if (old) old.disabled = true;
    await settle();
    await expectShown(host, 'elements');
    tab.disabled = true;
    await settle();
    await expectShown(host, '');
    await expect(part(host, 'ink').hidden).toBe(true);
    await expect(seen).toEqual([]);
  },
};

// The ink slides to a newly selected tab, unless the reader asks for reduced motion, and follows
// a tab whose count grows.
export const Ink: StoryObj = {
  render: () => tabs(FIRST),
  play: async ({ canvasElement }) => {
    const [host, all] = await rendered(canvasElement);
    const ink = part(host, 'ink');
    await frames();
    await expectInkUnder(host, all[0]);
    await userEvent.click(all[2] ?? host);
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    await expect(getComputedStyle(ink).transitionDuration).toBe(still ? '0s' : '0.22s, 0.22s');
    await expectInkUnder(host, all[2]);
    await userEvent.click(all[1] ?? host);
    const badge = host.querySelector('ox-badge');
    if (badge) badge.count = 13388;
    await badge?.updateComplete;
    await frames();
    await expectInkUnder(host, all[1]);
  },
};

export const FocusRing: StoryObj = {
  render: views,
  play: async ({ canvasElement }) => {
    const [host, all] = await rendered(canvasElement);
    const tab = all[0] ?? host;
    await expect(getComputedStyle(tab).outlineStyle).toBe('none');
    tab.focus();
    await expect(tab.matches(':focus-visible')).toBe(true);
    const ring = getComputedStyle(tab);
    await expect([ring.outlineStyle, ring.outlineWidth, ring.outlineOffset]).toEqual(['solid', '2px', '-2px']);
    await expect(ring.outlineColor).toBe(resolved('--ox-focus-ring', host));
  },
};

// Whether the left and the right edge of the tablist fade out.
const fades = (list: HTMLElement) => [list.classList.contains('more-left'), list.classList.contains('more-right')];

// In a narrow box the tabs stay on one row and scroll, faded where a tab is hidden; a vertical wheel
// scrolls them sideways and the keyboard brings the chosen tab into view.
export const Narrow: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<div style="width: 180px">${views()}</div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const [host, all] = await rendered(canvasElement);
    const list = part(host, 'tablist');
    const height = host.getBoundingClientRect().height;
    await expect(host.getBoundingClientRect().width).toBeLessThanOrEqual(180);
    await expect(list.scrollWidth).toBeGreaterThan(list.clientWidth);
    await expect(new Set(all.map((tab) => tab.getBoundingClientRect().top)).size).toBe(1);
    await frames();
    await expect(fades(list)).toEqual([false, true]);
    await expect(getComputedStyle(list).maskImage).toContain('linear-gradient');
    const wheel = new WheelEvent('wheel', { deltaY: 40, bubbles: true, cancelable: true });
    list.dispatchEvent(wheel);
    await frames();
    await expect([list.scrollLeft, wheel.defaultPrevented]).toEqual([40, true]);
    await expect(fades(list)).toEqual([true, true]);
    await expect(host.getBoundingClientRect().height).toBe(height);
    all[0]?.focus();
    await userEvent.keyboard('{End}');
    await expect(list.scrollLeft).toBeGreaterThan(0);
    const [shown, seen] = [all[3]?.getBoundingClientRect(), list.getBoundingClientRect()];
    await expect((shown?.right ?? Infinity) <= seen.right + 0.5).toBe(true);
    await expectInkUnder(host, all[3]);
    await frames();
    await expect(fades(list)).toEqual([true, false]);
    const atEnd = new WheelEvent('wheel', { deltaY: 40, bubbles: true, cancelable: true });
    list.dispatchEvent(atEnd);
    await expect(atEnd.defaultPrevented).toBe(false);
  },
};

// In a host of a given height, the bar keeps its own and the shown panel fills the rest.
export const PanelFillsTheHeight: StoryObj = {
  render: () => html`<ox-tabs style="height: 300px">
    <ox-tab slot="tab" name="text">Text</ox-tab><ox-tab slot="tab" name="sql">SQL</ox-tab>
    <ox-tab-panel name="text"><div style="height: 100%; overflow: auto">The Text view.</div></ox-tab-panel>
    <ox-tab-panel name="sql">The SQL view.</ox-tab-panel>
  </ox-tabs>`,
  play: async ({ canvasElement }) => {
    const [host, , [panel]] = await rendered(canvasElement);
    const bar = part(host, 'bar').getBoundingClientRect().height;
    await expect(panel?.getBoundingClientRect().height).toBeCloseTo(300 - bar, 0);
    await expect(panel?.firstElementChild?.getBoundingClientRect().height).toBeCloseTo(300 - bar, 0);
  },
};

// A tab without a name cannot be selected: the component says so once on the console.
export const Unnamed: StoryObj = {
  render: () => html``,
  play: ({ canvasElement }) =>
    withErrors(async (errors) => {
      const host = document.createElement('ox-tabs');
      host.append(Object.assign(new OxTab(), { slot: 'tab', textContent: 'Loops' }), new OxTabPanel());
      canvasElement.append(host);
      await host.updateComplete;
      host.selected = 'loops';
      await expect(errors).toHaveBeenCalledWith(expect.stringContaining('<ox-tab> has no name'));
      await expect(errors).toHaveBeenCalledTimes(1);
      await expectShown(host, '');
    }),
};
