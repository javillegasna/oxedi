import type { Preview } from '@storybook/web-components-vite';
import { html } from 'lit';
import { ifDefined } from 'lit/directives/if-defined.js';
import '../src/tokens.css';

// The themes each toolbar value renders; `os` is one panel with no forced theme.
const PANELS: Record<string, readonly (string | undefined)[]> = {
  os: [undefined],
  light: ['light'],
  dark: ['dark'],
  both: ['light', 'dark'],
};

const preview: Preview = {
  parameters: {
    // The panels fill the canvas, so Storybook adds no padding around them.
    layout: 'fullscreen',
    // An accessibility violation fails the story's test instead of only being listed.
    a11y: { test: 'error' },
  },
  globalTypes: {
    theme: {
      description: 'Theme of the canvas',
      toolbar: {
        title: 'Theme',
        icon: 'contrast',
        dynamicTitle: true,
        items: [
          { value: 'story', title: 'Story default' },
          { value: 'light', title: 'Light' },
          { value: 'dark', title: 'Dark' },
          { value: 'both', title: 'Side by side' },
        ],
      },
    },
  },
  initialGlobals: { theme: 'story' },
  // "Story default" is both panels for a story with `parameters: { themes: 'both' }` (so its test
  // checks light and dark) and one panel under the OS theme otherwise; the other values override it.
  decorators: [
    (story, { globals, parameters }) => {
      const own = parameters.themes === 'both' ? 'both' : 'os';
      const key = globals.theme === 'story' ? own : globals.theme;
      return html`<div style="display: flex; min-height: 100vh">
        ${PANELS[key]?.map(
          (theme) =>
            html`<div
              data-theme=${ifDefined(theme)}
              style="flex: 1; background: var(--ox-surface); color: var(--ox-text); padding: var(--ox-space-4)"
            >
              ${story()}
            </div>`,
        )}
      </div>`;
    },
  ],
};

export default preview;
