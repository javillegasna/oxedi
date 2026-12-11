import { realpathSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { storybookTest } from '@storybook/addon-vitest/vitest-plugin';
import { playwright } from '@vitest/browser-playwright';
import { defineConfig, mergeConfig } from 'vitest/config';
import { engineFilesPlugin } from './engine-files.ts';
import viteConfig from './vite.config.ts';

// Chromium's own sandbox needs user namespaces, which the sandbox's container does not grant;
// the sandbox sets this variable, and nothing else turns the browser's sandbox off.
const chromiumArgs = process.env.OXEDI_CHROMIUM_NO_SANDBOX === '1' ? ['--no-sandbox'] : [];
// The sandbox's viewer shell carries its own Chromium build and names it here; elsewhere the
// variable is unset and Playwright launches the browser it installed.
const executablePath = process.env.OXEDI_CHROMIUM_EXECUTABLE;
// The test server serves files only from these folders: the package, the generated engine module,
// the real folder of node_modules, which the sandbox links from outside the checkout, and the
// core's fixtures, which the engine's tests load.
const served = [
  fileURLToPath(new URL('.', import.meta.url)),
  fileURLToPath(new URL('../viewer/pkg', import.meta.url)),
  realpathSync(fileURLToPath(new URL('node_modules', import.meta.url))),
  fileURLToPath(new URL('../crates/oxedi_core/tests/fixtures', import.meta.url)),
];
// A new object per project: vitest names each instance after its project.
const browser = () => ({
  enabled: true,
  headless: true,
  // The run must leave nothing outside dist/ and node_modules/.
  screenshotFailures: false,
  provider: playwright({ launchOptions: { args: chromiumArgs, executablePath } }),
  instances: [{ browser: 'chromium' as const }],
});

// The vite config brings the alias to the generated engine module.
export default mergeConfig(
  viteConfig,
  defineConfig({
    plugins: [engineFilesPlugin()],
    server: { fs: { allow: served } },
    test: {
      projects: [
        {
          extends: true,
          plugins: [
            storybookTest({ configDir: fileURLToPath(new URL('.storybook', import.meta.url)) }),
          ],
          test: { name: 'storybook', browser: browser() },
        },
        // The engine's tests boot DuckDB-WASM with the built extension: make ui-engine-test.
        { extends: true, test: { name: 'engine', include: ['src/**/*.browser.test.ts'], testTimeout: 60_000, browser: browser() } },
        {
          extends: true,
          test: { name: 'units', include: ['src/**/*.test.ts'], exclude: ['src/**/*.browser.test.ts'], environment: 'node' },
        },
      ],
    },
  }),
);
