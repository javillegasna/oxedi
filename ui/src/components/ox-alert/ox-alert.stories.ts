import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect } from 'storybook/test';
import { OxAlert } from './ox-alert.ts';

const meta: Meta = {
  title: 'ox-alert',
  component: 'ox-alert',
};

export default meta;

/** The first `ox-alert` of the canvas, rendered and updated. */
async function rendered(canvasElement: HTMLElement): Promise<OxAlert> {
  const host = canvasElement.querySelector('ox-alert');
  if (!(host instanceof OxAlert)) {
    throw new Error('the story rendered no <ox-alert> element in its canvas');
  }
  await host.updateComplete;
  return host;
}

/** The edge colour an alert paints, read from its box. */
function edgeOf(host: OxAlert): string {
  const box = host.shadowRoot?.querySelector('[part="alert"]');
  if (!box) {
    throw new Error('the <ox-alert> rendered no alert part');
  }
  return getComputedStyle(box).borderTopColor;
}

/** Both tones, in the light and dark themes. */
export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`
    <ox-alert>The file could not be read.</ox-alert>
    <ox-alert tone="warn">The file has 3 unmatched segments.</ox-alert>
  `,
  play: async ({ canvasElement }) => {
    const themes = [...canvasElement.querySelectorAll('[data-theme]')].map((panel) =>
      panel.getAttribute('data-theme'),
    );
    await expect(themes).toEqual(['light', 'dark']);
    await expect(canvasElement.querySelectorAll('ox-alert')).toHaveLength(4);
  },
};

/** `tone` defaults to error, is written back to its attribute, and the attribute sets it. */
export const Reflection: StoryObj = {
  render: () => html`<ox-alert>Failed</ox-alert>`,
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement);
    await expect(host.tone).toBe('error');
    await expect(host.getAttribute('tone')).toBe('error');

    host.tone = 'warn';
    await host.updateComplete;
    await expect(host.getAttribute('tone')).toBe('warn');

    host.setAttribute('tone', 'error');
    await host.updateComplete;
    await expect(host.tone).toBe('error');
  },
};

/** A tone outside the subset looks like the default `error`, never like another tone. */
export const UnknownTone: StoryObj = {
  render: () => html`
    <ox-alert tone="ok">Not an alert tone</ox-alert>
    <ox-alert tone="x">Not a tone</ox-alert>
    <ox-alert tone="error">The default</ox-alert>
  `,
  play: async ({ canvasElement }) => {
    const alerts = [...canvasElement.querySelectorAll('ox-alert')];
    await Promise.all(alerts.map((alert) => alert.updateComplete));
    await expect(alerts.map((alert) => alert.tone)).toEqual(['error', 'error', 'error']);
    await expect(alerts.map((alert) => alert.getAttribute('tone'))).toEqual([
      'error',
      'error',
      'error',
    ]);
    await expect(new Set(alerts.map(edgeOf)).size).toBe(1);
  },
};

/** The host is the live region, unless the author gave another role. */
export const Role: StoryObj = {
  render: () => html`
    <ox-alert>Failed</ox-alert>
    <ox-alert role="status">Reading</ox-alert>
  `,
  play: async ({ canvasElement }) => {
    const [first, second] = [...canvasElement.querySelectorAll('ox-alert')];
    await expect(first?.getAttribute('role')).toBe('alert');
    await expect(second?.getAttribute('role')).toBe('status');
  },
};

/** Long text without spaces wraps inside the alert instead of overflowing its width. */
export const LongText: StoryObj = {
  render: () => html`
    <div style="width: 200px">
      <ox-alert>${'x'.repeat(300)}</ox-alert>
    </div>
  `,
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement);
    const box = host.shadowRoot?.querySelector('[part="alert"]');
    await expect(host.getBoundingClientRect().width).toBeLessThanOrEqual(200);
    await expect(box?.scrollWidth).toBeLessThanOrEqual(box?.clientWidth ?? 0);
  },
};
