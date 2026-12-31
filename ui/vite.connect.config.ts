// The page of Assurance Forge Connect (#1621): connect/index.html, built
// into dist-connect, which crates/af-connect-app embeds; for the browser
// tests beside the interface's own, in dist-e2e/connect.

import { resolve } from 'node:path';
import { defineConfig, type Plugin } from 'vite';
import react from '@vitejs/plugin-react';

/** The Japanese faces the diagram measures with: no diagram is here. */
function noJapaneseFaces(): Plugin {
  const id = 'virtual:af-japanese-faces';
  return {
    name: 'assurance-forge-no-japanese-faces',
    resolveId: (asked) => (asked === id ? `\0${id}` : null),
    load: (asked) => (asked === `\0${id}` ? 'export const japaneseFontUrls = {};\nexport const japaneseFontSizes = {};\nexport const japaneseCoverage = [];\n' : null),
  };
}

export default defineConfig(({ mode }) => ({
  root: resolve(import.meta.dirname, 'connect'),
  // Relative, so the page works in the program and in the tests' folder.
  base: './',
  publicDir: false as const,
  plugins: [react(), noJapaneseFaces()],
  define: { __AF_BUILD__: JSON.stringify({ version: '', channel: '', commit: '', date: '', agents: '' }) },
  // Its own port: the program's debug build loads this address (crates/af-connect-app/tauri.conf.json).
  server: { port: 5184, strictPort: true, fs: { allow: ['../..'] } },
  build: { target: 'es2022', outDir: resolve(import.meta.dirname, mode === 'e2e' ? 'dist-e2e/connect' : 'dist-connect'), emptyOutDir: true },
}));
