import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expectThemes, type Theme } from '../.storybook/themes.ts';

// Each story sets the toolbar's Theme global, as a reader choosing it would.
const meta: Meta = {
  title: 'Themes',
  render: () => html`<p>The surface and text of this panel follow its theme.</p>`,
};

export default meta;

const forced = (theme: string, panels: readonly Theme[]): StoryObj => ({
  globals: { theme },
  play: ({ canvasElement }) => expectThemes(canvasElement, panels),
});

export const Light = forced('light', ['light']);
export const Dark = forced('dark', ['dark']);
export const SideBySide = forced('both', ['light', 'dark']);
