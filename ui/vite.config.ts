import { defineConfig } from 'vite';
import { cssTarget } from './browsers.ts';

export default defineConfig({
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
