import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect } from 'storybook/test';
import { OxBadge } from './ox-badge.ts';

const meta: Meta = {
  title: 'ox-badge',
  component: 'ox-badge',
};

export default meta;

/** The first `ox-badge` of the canvas, rendered and updated, with the text of its badge part. */
async function rendered(canvasElement: HTMLElement): Promise<[OxBadge, () => string | null]> {
  const host = canvasElement.querySelector('ox-badge');
  if (!(host instanceof OxBadge)) {
    throw new Error('the story rendered no <ox-badge> element in its canvas');
  }
  await host.updateComplete;
  return [host, () => host.shadowRoot?.querySelector('[part="badge"]')?.textContent ?? null];
}

/** Every tone, in the light and dark themes. */
export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`
    <ox-badge></ox-badge>
    <ox-badge tone="ok" count="12"></ox-badge>
    <ox-badge tone="info" count="1234"></ox-badge>
    <ox-badge tone="warn" count="3"></ox-badge>
    <ox-badge tone="error" count="987654"></ox-badge>
  `,
  play: async ({ canvasElement }) => {
    const themes = [...canvasElement.querySelectorAll('[data-theme]')].map((panel) =>
      panel.getAttribute('data-theme'),
    );
    await expect(themes).toEqual(['light', 'dark']);
    await expect(canvasElement.querySelectorAll('ox-badge')).toHaveLength(10);
  },
};

/** The count is written with the reader's number format, not a fixed one. */
export const NumberFormat: StoryObj = {
  render: () => html`<ox-badge count="1234"></ox-badge>`,
  play: async ({ canvasElement }) => {
    const [host, text] = await rendered(canvasElement);
    await expect(text()).toBe(new Intl.NumberFormat().format(1234));
    host.count = 1234567;
    await host.updateComplete;
    await expect(text()).toBe(new Intl.NumberFormat().format(1234567));
  },
};

/** A value that is not a non-negative safe integer shows and reads as 0, never NaN or a rounded number. */
export const InvalidCount: StoryObj = {
  render: () => html`<ox-badge count="abc"></ox-badge>`,
  play: async ({ canvasElement }) => {
    const [host, text] = await rendered(canvasElement);
    const zero = new Intl.NumberFormat().format(0);
    await expect(text()).toBe(zero);
    await expect(host.count).toBe(0);
    for (const bad of [-1, 2.5, Number.NaN, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
      host.count = 7;
      await host.updateComplete;
      host.count = bad;
      await host.updateComplete;
      await expect(text()).toBe(zero);
      await expect(host.count).toBe(0);
      await expect(host.getAttribute('count')).toBe('0');
    }
    host.setAttribute('count', '-3');
    await host.updateComplete;
    await expect(text()).toBe(zero);
  },
};

/** `count` and `tone` default to 0 and neutral, are written back to attributes, and attributes set them. */
export const Reflection: StoryObj = {
  render: () => html`<ox-badge></ox-badge>`,
  play: async ({ canvasElement }) => {
    const [host, text] = await rendered(canvasElement);
    await expect(host.count).toBe(0);
    await expect(host.tone).toBe('neutral');
    await expect(host.getAttribute('count')).toBe('0');
    await expect(host.getAttribute('tone')).toBe('neutral');

    host.count = 5;
    host.tone = 'warn';
    await host.updateComplete;
    await expect(host.getAttribute('count')).toBe('5');
    await expect(host.getAttribute('tone')).toBe('warn');

    host.setAttribute('count', '9');
    host.setAttribute('tone', 'ok');
    await host.updateComplete;
    await expect(host.count).toBe(9);
    await expect(host.tone).toBe('ok');
    await expect(text()).toBe(new Intl.NumberFormat().format(9));
  },
};
