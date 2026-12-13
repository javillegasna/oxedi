import type { StorybookConfig } from '@storybook/web-components-vite';
import { mergeConfig } from 'vite';
import { cssTarget } from '../browsers.ts';
import { engineFilesPlugin } from '../engine-files.ts';
import { flagDefines } from '../build-flags.ts';

const config: StorybookConfig = {
  framework: '@storybook/web-components-vite',
  addons: ['@storybook/addon-a11y', '@storybook/addon-vitest'],
  stories: ['../src/**/*.stories.ts'],
  core: {
    // The sandbox's run phase has no network: nothing may try to reach one.
    disableTelemetry: true,
    disableWhatsNewNotifications: true,
  },
  // Lit's development build announces itself once per page; the stories and their tests run it
  // on purpose, for its extra checks, so the notice is silenced by its code before Lit loads.
  previewHead: (head) =>
    `${head}<script>(globalThis.litIssuedWarnings ??= new Set()).add('dev-mode');</script>`,
  // The renderer imports `lit/directive-helpers.js` besides `lit`; pre-bundling both together
  // keeps one copy of lit-html in the page. The static Storybook is a local tool whose axe and
  // engine chunks are each over Vite's 500 kB advice, so its limit is set above them. Storybook
  // keeps only `build.target` of vite.config.ts, so the CSS target and the flags are passed here too.
  viteFinal: (viteConfig) =>
    mergeConfig(viteConfig, {
      plugins: [engineFilesPlugin()],
      optimizeDeps: { include: ['lit', 'lit/directive-helpers.js'] },
      build: { chunkSizeWarningLimit: 1024, cssTarget },
      define: flagDefines(),
    }),
};

export default config;
