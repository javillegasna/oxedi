import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, spyOn } from 'storybook/test';
import { OxStatusPill } from './ox-status-pill.ts';
import type { Tone } from '../tone.ts';
import { expectThemes } from '../../../.storybook/themes.ts';

const meta: Meta = {
  title: 'ox-status-pill',
  component: 'ox-status-pill',
};

export default meta;

async function rendered(canvasElement: HTMLElement, at = 0): Promise<[OxStatusPill, HTMLElement]> {
  const host = canvasElement.querySelectorAll('ox-status-pill')[at];
  if (!(host instanceof OxStatusPill)) {
    throw new Error(`the story rendered no <ox-status-pill> number ${at + 1} in its canvas`);
  }
  await host.updateComplete;
  const pill = host.shadowRoot?.querySelector<HTMLElement>('[part="pill"]');
  if (!pill) {
    throw new Error('the <ox-status-pill> rendered no pill part in its shadow root');
  }
  return [host, pill];
}

const WORDS: readonly [Tone, string][] = [
  ['error', 'Error'],
  ['warn', 'Warning'],
  ['ok', 'Balanced'],
  ['info', 'Note'],
  ['adjusted', 'Adjusted'],
  ['neutral', 'Unchecked'],
];

// A card's heading, where the viewer shows the pill before the diagnostic's title.
const heading = (tone: Tone, word: string, title: string) =>
  html`<div
    style="display: flex; align-items: center; gap: var(--ox-space-2);
      font-family: var(--ox-font-sans); font-size: var(--ox-text-lg); font-weight: var(--ox-weight-strong)"
  >
    <ox-status-pill tone=${tone}>${word}</ox-status-pill>${title}
  </div>`;

export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<div style="display: grid; gap: var(--ox-space-3)">
    ${heading('error', 'Error', 'Claim CLM-0002 does not balance')}
    ${heading('warn', 'Warning', 'Service date after the claim period')}
    <div style="display: flex; flex-wrap: wrap; gap: var(--ox-space-2)">
      ${WORDS.map(([tone, word]) => html`<ox-status-pill tone=${tone}>${word}</ox-status-pill>`)}
    </div>
  </div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    await expect(canvasElement.querySelectorAll('ox-status-pill')).toHaveLength(2 * (2 + WORDS.length));
    const colours = await Promise.all(
      WORDS.map(async (_, at) => getComputedStyle((await rendered(canvasElement, 2 + at))[1]).color),
    );
    await expect(new Set(colours).size).toBe(WORDS.length);
  },
};

export const Box: StoryObj = {
  render: () => heading('error', 'Error', 'Claim CLM-0002 does not balance'),
  play: async ({ canvasElement }) => {
    const [, pill] = await rendered(canvasElement);
    const style = getComputedStyle(pill);
    await expect(pill.getBoundingClientRect().height).toBe(20);
    await expect([style.paddingLeft, style.paddingRight, style.borderTopWidth]).toEqual(['8px', '8px', '0px']);
    await expect([style.fontSize, style.fontWeight, style.borderTopLeftRadius]).toEqual(['11.5px', '600', '999px']);
  },
};

export const PlainText: StoryObj = {
  render: () => html`<ox-status-pill tone="warn">Warning</ox-status-pill>`,
  play: async ({ canvasElement }) => {
    const [host, pill] = await rendered(canvasElement);
    await expect(host.textContent).toBe('Warning');
    await expect(pill.querySelector('slot')?.assignedNodes()).toHaveLength(1);
    await expect(host.shadowRoot?.querySelector('[aria-live], [role]')).toBeNull();
  },
};

// The tone reflects to its attribute, and a value outside the list falls back to neutral.
export const Attributes: StoryObj = {
  render: () => html`<ox-status-pill tone="fatal">Error</ox-status-pill>`,
  play: async ({ canvasElement }) => {
    const [host] = await rendered(canvasElement);
    await expect([host.tone, host.getAttribute('tone')]).toEqual(['neutral', 'neutral']);
    host.tone = 'error';
    await host.updateComplete;
    await expect(host.getAttribute('tone')).toBe('error');
    host.setAttribute('tone', 'warn');
    await host.updateComplete;
    await expect(host.tone).toBe('warn');
  },
};

export const PageOverride: StoryObj = {
  render: () => html`<ox-status-pill tone="error" style="--ox-status-pill-bg: transparent">Error</ox-status-pill>`,
  play: async ({ canvasElement }) => {
    const [, pill] = await rendered(canvasElement);
    await expect(getComputedStyle(pill).backgroundColor).toBe('rgba(0, 0, 0, 0)');
  },
};

// A pill with no text says nothing: the component reports it once, until text arrives.
export const MissingText: StoryObj = {
  render: () => html``,
  play: async ({ canvasElement }) => {
    const errors = spyOn(console, 'error').mockImplementation(() => undefined);
    try {
      canvasElement.append(Object.assign(document.createElement('ox-status-pill'), { tone: 'error' }));
      const [host] = await rendered(canvasElement);
      await expect(errors).toHaveBeenCalledWith(expect.stringContaining('has no text: put the state in it'));
      host.append('Error');
      await new Promise(requestAnimationFrame);
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledTimes(1);
    } finally {
      errors.mockRestore();
    }
  },
};

export const LongTextInNarrowBox: StoryObj = {
  render: () => html`<div style="width: 90px">
    <ox-status-pill tone="info">Read in the Text view</ox-status-pill>
  </div>`,
  play: async ({ canvasElement }) => {
    const [host, pill] = await rendered(canvasElement);
    await expect(host.getBoundingClientRect().width).toBeLessThanOrEqual(90);
    await expect(pill.scrollWidth).toBeGreaterThan(pill.clientWidth);
    await expect(getComputedStyle(pill).textOverflow).toBe('ellipsis');
  },
};
