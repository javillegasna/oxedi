import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, spyOn } from 'storybook/test';
import { OxBadge } from './ox-badge.ts';
import type { OxBadgeVariant } from './ox-badge.ts';
import { TONES } from '../tone.ts';
import { expectThemes } from '../../../.storybook/themes.ts';

const meta: Meta = {
  title: 'ox-badge',
  component: 'ox-badge',
};

export default meta;

const format = (count: number) => new Intl.NumberFormat().format(count);

async function rendered(canvasElement: HTMLElement): Promise<[OxBadge, () => string | null]> {
  const host = canvasElement.querySelector('ox-badge');
  if (!(host instanceof OxBadge)) {
    throw new Error('the story rendered no <ox-badge> element in its canvas');
  }
  await host.updateComplete;
  return [host, () => host.shadowRoot?.querySelector('[part="badge"]')?.textContent ?? null];
}

// Each variant as the viewer uses it: counts in a tab, then in a tree row or the status bar.
const ROWS: readonly [OxBadgeVariant, number, string][] = [
  ['filled', 20, 'errors'],
  ['plain', 1380, 'claims'],
];

const galleryRow = ([variant, count, unit]: (typeof ROWS)[number]) =>
  html`<div style="display: flex; flex-wrap: wrap; align-items: center; gap: var(--ox-space-3)">
    <code style="width: 7ch; font-size: var(--ox-text-sm); color: var(--ox-text-muted)">${variant}</code>
    ${TONES.map(
      (tone) => html`<ox-badge variant=${variant} tone=${tone} count=${count} unit=${unit}></ox-badge>`,
    )}
  </div>`;

export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<div style="display: grid; gap: var(--ox-space-3)">${ROWS.map(galleryRow)}</div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    await expect(canvasElement.querySelectorAll('ox-badge')).toHaveLength(2 * ROWS.length * TONES.length);
  },
};

export const NumberFormat: StoryObj = {
  render: () => html`<ox-badge count="1234" unit="segments"></ox-badge>`,
  play: async ({ canvasElement }) => {
    const [host, text] = await rendered(canvasElement);
    await expect(text()).toBe(`${format(1234)} segments`);
    host.count = 1234567;
    await host.updateComplete;
    await expect(text()).toBe(`${format(1234567)} segments`);
  },
};

export const InvalidCount: StoryObj = {
  render: () => html`<ox-badge count="abc" variant="plain"></ox-badge>`,
  play: async ({ canvasElement }) => {
    const [host, text] = await rendered(canvasElement);
    await expect([text(), host.count]).toEqual([format(0), 0]);
    for (const bad of [-1, 2.5, Number.NaN, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
      host.count = 7;
      await host.updateComplete;
      host.count = bad;
      await host.updateComplete;
      await expect([text(), host.count, host.getAttribute('count')]).toEqual([format(0), 0, '0']);
    }
    host.setAttribute('count', '-3');
    await host.updateComplete;
    await expect(text()).toBe(format(0));
  },
};

// The plain variant shows its unit; the filled one keeps it for screen readers only.
export const Unit: StoryObj = {
  render: () => html`<ox-badge variant="plain" count="1380" unit="claims"></ox-badge>`,
  play: async ({ canvasElement }) => {
    const [host, text] = await rendered(canvasElement);
    const unit = () => host.shadowRoot?.querySelector('[part="unit"]')?.getBoundingClientRect().width ?? 0;
    await expect(text()).toBe(`${format(1380)} claims`);
    await expect(unit()).toBeGreaterThan(20);
    host.variant = 'filled';
    await host.updateComplete;
    await expect(text()).toBe(`${format(1380)} claims`);
    await expect(unit()).toBeLessThanOrEqual(1);
  },
};

// A filled count without a unit is a bare number to a screen reader: the component says so once.
export const MissingUnit: StoryObj = {
  render: () => html``,
  play: async ({ canvasElement }) => {
    const errors = spyOn(console, 'error').mockImplementation(() => undefined);
    try {
      canvasElement.append(Object.assign(document.createElement('ox-badge'), { count: 3, tone: 'warn' }));
      const [host] = await rendered(canvasElement);
      await expect(errors).toHaveBeenCalledWith(expect.stringContaining('set its unit'));
      host.count = 4;
      await host.updateComplete;
      host.variant = 'plain';
      await host.updateComplete;
      host.variant = 'filled';
      host.unit = 'warnings';
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledTimes(1);
    } finally {
      errors.mockRestore();
    }
  },
};

// Properties reflect to attributes, and an attribute outside its union falls back to the default.
export const Attributes: StoryObj = {
  render: () => html`<ox-badge tone="loud" variant="huge" unit="errors"></ox-badge>`,
  play: async ({ canvasElement }) => {
    const [host, text] = await rendered(canvasElement);
    const read = () => ['count', 'tone', 'variant'].map((name) => host.getAttribute(name));
    await expect([host.count, host.tone, host.variant]).toEqual([0, 'neutral', 'filled']);
    await expect(read()).toEqual(['0', 'neutral', 'filled']);
    Object.assign(host, { count: 5, tone: 'warn', variant: 'plain' });
    await host.updateComplete;
    await expect(read()).toEqual(['5', 'warn', 'plain']);
    host.setAttribute('count', '9');
    host.setAttribute('tone', 'ok');
    await host.updateComplete;
    await expect([host.count, host.tone, text()]).toEqual([9, 'ok', `${format(9)} errors`]);
  },
};
