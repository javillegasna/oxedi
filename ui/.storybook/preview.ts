import type { Preview } from '@storybook/web-components-vite';
import { html } from 'lit';
import '../src/tokens.css';

const preview: Preview = {
  parameters: {
    // An accessibility violation fails the story's test instead of only being listed.
    a11y: { test: 'error' },
  },
  // A story with `parameters: { themes: 'both' }` renders twice, side by side, under each forced
  // theme, so one test checks it, accessibility included, in light and in dark.
  decorators: [
    (story, { parameters }) =>
      parameters.themes === 'both'
        ? html`${['light', 'dark'].map(
            (theme) =>
              html`<div
                data-theme=${theme}
                style="background: var(--ox-surface); color: var(--ox-text); padding: var(--ox-space-4)"
              >
                ${story()}
              </div>`,
          )}`
        : story(),
  ],
};

export default preview;
