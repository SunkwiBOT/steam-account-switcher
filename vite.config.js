import { fileURLToPath } from 'node:url';

import { paraglideVitePlugin } from '@inlang/paraglide-js';
import babel from '@rolldown/plugin-babel';
import tailwindcss from '@tailwindcss/vite';
import react, { reactCompilerPreset } from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

const devHost = process.env.TAURI_DEV_HOST;
const windows = process.env.TAURI_ENV_PLATFORM === 'windows';
const debug = Boolean(process.env.TAURI_ENV_DEBUG);

export default defineConfig({
  build: {
    // ! The 29 locales are compiled into the bundle, read from disk, not the network.
    chunkSizeWarningLimit: 2000,
    emptyOutDir: true,
    minify: !debug,
    outDir: 'dist',
    sourcemap: debug,
    target: windows ? 'chrome110' : 'safari16.1',
  },
  clearScreen: false,
  envPrefix: [
    'VITE_',
    'TAURI_ENV_*',
  ],
  plugins: [
    paraglideVitePlugin({
      emitTsDeclarations: true,
      outdir: fileURLToPath(new URL('ui/src/paraglide', import.meta.url)),
      project: fileURLToPath(new URL('project.inlang', import.meta.url)),
      strategy: [
        'globalVariable',
        'baseLocale',
      ],
    }),
    tailwindcss(),
    react(),
    babel({
      presets: [
        reactCompilerPreset(),
      ],
    }),
  ],
  resolve: {
    tsconfigPaths: true,
  },
  root: 'ui',
  server: {
    hmr: devHost
      ? {
          host: devHost,
          port: 1421,
          protocol: 'ws',
        }
      : undefined,
    host: devHost || false,
    port: 5173,
    strictPort: true,
    watch: {
      ignored: [
        '**/src-tauri/**',
      ],
    },
  },
});
