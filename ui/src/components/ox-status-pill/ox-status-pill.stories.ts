import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect } from 'storybook/test';
import { OxStatusPill } from './ox-status-pill.ts';

const meta: Meta = {
  title: 'ox-status-pill',
  component: 'ox-status-pill',
};

export default meta;

/** The first `ox-status-pill` of the canvas, rendered and updated. */
async function rendered(canvasElement: HTMLElement): Promise<OxStatusPill> {
  const host = canvasElement.querySelector('ox-status-pill');
  if (!(host instanceof OxStatusPill)) {
    throw new Error('the story rendered no <ox-status-pill> element in its canvas');
  }
  await host.updateComplete;
  return host;
}

/** Every tone, in the light and dark themes. */
export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`
    <ox-status-pill>Idle</ox-status-pill>
    <ox-status-pill tone="ok">Loaded</ox-status-pill>
    <ox-status-pill tone="info">Reading</ox-status-pill>
    <ox-status-pill tone="warn">3 warnings</ox-status-pill>
    <ox-status-pill tone="error">Failed</ox-status-pill>
  `,
  play: async ({ canvasElement }) => {
    const themes = [...canvasElement.querySelectorAll('[data-theme]')].map((panel) =>
      panel.getAttribute('data-theme'),
    );
    await expect(themes).toEqual(['light', 'dark']);
    await expect(canvasElement.querySelectorAll('ox-status-pill')).toHaveLength(10);
  },
};

/** The default slot is the text of the pill, which is exposed as the `pill` part and no live region. */
export const SlotText: StoryObj = {
  render: () => html`<ox-status-pill>Loaded 42 segments</ox-status-pill>`,
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement);
    await expect(host.textContent).toBe('Loaded 42 segments');
    const pill = host.shadowRoot?.querySelector('[part="pill"]');
    await expect(pill?.querySelector('slot')?.assignedNodes()).toHaveLength(1);
    await expect(host.shadowRoot?.querySelector('[aria-live], [role]')).toBeNull();
  },
};

/** `tone` defaults to neutral, is written back to its attribute, and the attribute sets it. */
export const Reflection: StoryObj = {
  render: () => html`<ox-status-pill>Idle</ox-status-pill>`,
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement);
    await expect(host.tone).toBe('neutral');
    await expect(host.getAttribute('tone')).toBe('neutral');

    host.tone = 'error';
    await host.updateComplete;
    await expect(host.getAttribute('tone')).toBe('error');

    host.setAttribute('tone', 'warn');
    await host.updateComplete;
    await expect(host.tone).toBe('warn');
  },
};
