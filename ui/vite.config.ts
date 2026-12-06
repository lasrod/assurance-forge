/// <reference types="vitest/config" />
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import type { Connect, Plugin, Rollup } from 'vite';
import { build, defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

const testdata = resolve(__dirname, '../testdata/sacm');

/**
 * Serves the sample cases at /samples/<file> in the development and preview
 * servers, so `?sample=<file>` opens one. A production build has no such route.
 */
function samples(): Plugin {
  const handler: Connect.NextHandleFunction = (request, response, next) => {
    const match = /^\/samples\/([\w.-]+\.xmi)$/.exec(request.url ?? '');
    if (!match) return next();
    readFile(resolve(testdata, match[1])).then(
      (bytes) => {
        response.setHeader('Content-Type', 'application/xml');
        response.end(bytes);
      },
      () => {
        response.statusCode = 404;
        response.end();
      },
    );
  };
  return {
    name: 'assurance-forge-samples',
    configureServer: (server) => void server.middlewares.use(handler),
    configurePreviewServer: (server) => void server.middlewares.use(handler),
  };
}

/** The interactive page's viewer (src/viewer/), as `virtual:af-viewer` gives it. */
const VIEWER = 'virtual:af-viewer';

/**
 * Builds the interactive page's viewer (X3 of docs/roadmap/diagram-export.md)
 * on its own, as one classic script, and gives it with its style as two
 * strings: `import { script, style } from 'virtual:af-viewer'`. The export
 * hands them to the core, which puts them in the page and names each by its
 * SHA-256 (DX14). The page imports it only when it exports one.
 */
function viewer(): Plugin {
  const resolved = `\0${VIEWER}`;
  const entry = resolve(__dirname, 'src/viewer/main.ts');
  return {
    name: 'assurance-forge-viewer',
    resolveId: (id) => (id === VIEWER ? resolved : null),
    async load(id) {
      if (id !== resolved) return null;
      const output = (await build({
        configFile: false,
        logLevel: 'warn',
        build: {
          write: false,
          target: 'es2022',
          minify: true,
          lib: { entry, formats: ['iife'], name: 'afViewer', fileName: () => 'viewer.js' },
        },
      })) as Rollup.RollupOutput | Rollup.RollupOutput[];
      const chunk = (Array.isArray(output) ? output[0] : output).output.find((each) => each.type === 'chunk');
      if (!chunk || chunk.type !== 'chunk') throw new Error('The viewer was not built.');
      for (const module of Object.keys(chunk.modules)) this.addWatchFile(module);
      const css = resolve(__dirname, 'src/viewer/viewer.css');
      this.addWatchFile(css);
      const style = await readFile(css, 'utf-8');
      return `export const script = ${JSON.stringify(chunk.code.trim())};\nexport const style = ${JSON.stringify(style)};\n`;
    },
  };
}

export default defineConfig({
  plugins: [react(), samples(), viewer()],
  // Its own port, and only that one: the desktop application's debug build
  // loads this address (crates/af-desktop/tauri.conf.json), and must never be
  // shown another project's page that happens to hold Vite's default port.
  server: { port: 5183, strictPort: true, fs: { allow: ['..'] } },
  build: { target: 'es2022' },
  // The browser's core runs in a module worker (src/core/wasm.worker.ts):
  // bundled as a module too, so it loads af-wasm as the page did.
  worker: { format: 'es' },
  test: { include: ['src/**/*.test.{ts,tsx}'] },
});
