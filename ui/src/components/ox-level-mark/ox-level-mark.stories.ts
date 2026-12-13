import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect } from 'storybook/test';
import './ox-level-mark.ts';
import { LEVELS, levelLabel } from './ox-level-mark.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { part, rendered } from '../../../.storybook/stories.ts';

const meta: Meta = {
  title: 'ox-level-mark',
  component: 'ox-level-mark',
};

export default meta;

// Every level with its label beside it, at the tree's size and larger.
export const Levels: StoryObj = {
  parameters: { themes: 'both' },
  render: () =>
    html`<div style="display: grid; grid-template-columns: auto auto 1fr; align-items: center; gap: var(--ox-space-2) var(--ox-space-3); font-size: var(--ox-text-sm)">
      ${LEVELS.map(
        (level) => html`<ox-level-mark level=${level}></ox-level-mark><ox-level-mark level=${level} style="width: 24px; height: 24px"></ox-level-mark><span>${levelLabel(level)}</span>`,
      )}
    </div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const marks = [...canvasElement.querySelectorAll('ox-level-mark')];
    await expect(marks).toHaveLength(4 * LEVELS.length);
    const host = await rendered(canvasElement, 'ox-level-mark', 10);
    await expect(part(host, 'mark', SVGSVGElement).getAttribute('aria-label')).toBe('Loop, depth 3');
  },
};

// A level outside the set is drawn as the deepest one, not left blank.
export const UnknownLevel: StoryObj = {
  render: () => html`<ox-level-mark level="depth-9"></ox-level-mark>`,
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-level-mark');
    await expect([host.level, host.getAttribute('level')]).toEqual(['deeper', 'deeper']);
    await expect(part(host, 'mark', SVGSVGElement).getAttribute('aria-label')).toBe('Loop, depth 4 or deeper');
  },
};
