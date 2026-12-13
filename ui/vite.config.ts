import { defineConfig } from 'vite';
import { cssTarget } from './browsers.ts';
import { flagDefines } from './build-flags.ts';

export default defineConfig({
  // The flags are constants at build time, so the code behind one that is off is left out.
  define: flagDefines(),
  build: {
    cssTarget,
    lib: {
      entry: 'src/index.ts',
      formats: ['es'],
      fileName: () => 'oxedi-viewer.js',
    },
    rollupOptions: {
      output: { codeSplitting: false },
    },
  },
});
