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
/** The website kit's viewer (src/viewer/element.ts), as `virtual:af-viewer-kit` gives it. */
const KIT = 'virtual:af-viewer-kit';

/**
 * Builds the interactive page's viewer (X3 of docs/roadmap/diagram-export.md)
 * on its own, as one classic script, and gives it with its style as two
 * strings: `import { script, style } from 'virtual:af-viewer'`. The export
 * hands them to the core, which puts them in the page and names each by its
 * SHA-256 (DX14). The page imports it only when it exports one.
 *
 * The website kit's (X5) is the same viewer as an ES module defining
 * `<af-diagram>`, its style the kit's before the viewer's:
 * `import { script, style } from 'virtual:af-viewer-kit'`. The core writes
 * them as `af-diagram-1.js` and, after the colours and the drawing's rules,
 * `af-diagram-1.css`.
 */
function viewer(): Plugin {
  const built = async (watch: (file: string) => void, entry: string, format: 'iife' | 'es', styles: string[]) => {
    const output = (await build({
      configFile: false,
      logLevel: 'warn',
      build: {
        write: false,
        target: 'es2022',
        minify: true,
        lib: { entry: resolve(__dirname, entry), formats: [format], name: 'afViewer', fileName: () => 'viewer.js' },
      },
    })) as Rollup.RollupOutput | Rollup.RollupOutput[];
    const chunk = (Array.isArray(output) ? output[0] : output).output.find((each) => each.type === 'chunk');
    if (!chunk || chunk.type !== 'chunk') throw new Error('The viewer was not built.');
    for (const module of Object.keys(chunk.modules)) watch(module);
    let style = '';
    for (const sheet of styles) {
      const css = resolve(__dirname, sheet);
      watch(css);
      style += await readFile(css, 'utf-8');
    }
    return `export const script = ${JSON.stringify(chunk.code.trim())};\nexport const style = ${JSON.stringify(style)};\n`;
  };
  return {
    name: 'assurance-forge-viewer',
    resolveId: (id) => (id === VIEWER || id === KIT ? `\0${id}` : null),
    async load(id) {
      const watch = (file: string) => this.addWatchFile(file);
      if (id === `\0${VIEWER}`) return built(watch, 'src/viewer/main.ts', 'iife', ['src/viewer/viewer.css']);
      if (id === `\0${KIT}`) return built(watch, 'src/viewer/element.ts', 'es', ['src/viewer/viewer.css', 'src/viewer/kit.css']);
      return null;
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
