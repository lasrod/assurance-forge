/// <reference types="vitest/config" />
import { execFileSync } from 'node:child_process';
import { readFileSync, statSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import type { Connect, Plugin } from 'vite';
import { build, defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { buildViewer } from './website/viewer.mjs';
import { previewHeaders } from '../deploy/web/site.mjs';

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

/** What a build says it is (src/build.ts): `__AF_BUILD__`, and `/version.json` beside the page. */
interface BuildInfo {
  version: string;
  channel: '' | 'daily' | 'release';
  commit: string;
  date: string;
}

/** `git` with `args` in the repository, its output trimmed, or null where there is no git or no repository. */
function git(...args: string[]): string | null {
  try {
    return execFileSync('git', args, { cwd: __dirname, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  } catch {
    return null;
  }
}

/**
 * The build names itself (#562): the workspace's version, the commit it is
 * built from, that commit's date (UTC), so that a commit always names the
 * same date wherever it is built, and its channel: `daily` for the daily
 * build of main, `release` for a release, nothing for any other build.
 * The Web application workflow sets AF_BUILD_CHANNEL; the commit and the
 * date can be given as AF_BUILD_COMMIT and AF_BUILD_DATE where there is no
 * git.
 */
function buildInfo(): BuildInfo {
  const cargo = readFileSync(resolve(__dirname, '../Cargo.toml'), 'utf8');
  // Line by line, as the Web application workflow's sed reads it: from the
  // section's header to the next line that starts a section.
  const lines = cargo.split(/\r?\n/);
  const start = lines.indexOf('[workspace.package]');
  const end = lines.findIndex((line, at) => at > start && line.startsWith('['));
  const section = start < 0 ? [] : lines.slice(start + 1, end < 0 ? undefined : end);
  const version = section.map((line) => /^version\s*=\s*"([^"]+)"/.exec(line)?.[1]).find(Boolean);
  if (!version) throw new Error('vite.config.ts: no [workspace.package] version in Cargo.toml');
  const channel = process.env.AF_BUILD_CHANNEL ?? '';
  if (channel !== '' && channel !== 'daily' && channel !== 'release') throw new Error(`vite.config.ts: AF_BUILD_CHANNEL is daily, release or unset, not ${channel}`);
  const commit = process.env.AF_BUILD_COMMIT ?? git('rev-parse', 'HEAD') ?? '';
  if (commit !== '' && !/^[0-9a-f]{40}$/.test(commit)) throw new Error(`vite.config.ts: the commit is 40 hexadecimal digits, not ${commit}`);
  const seconds = Number(git('show', '-s', '--format=%ct', commit || 'HEAD'));
  const date = process.env.AF_BUILD_DATE ?? (seconds > 0 ? new Date(seconds * 1000).toISOString().slice(0, 10) : '');
  if (date !== '' && !/^\d{4}-\d{2}-\d{2}$/.test(date)) throw new Error(`vite.config.ts: the date is YYYY-MM-DD, not ${date}`);
  return { version, channel, commit, date };
}

const BUILD = buildInfo();
const START_SIZES = startSizes();

/**
 * The sizes of the files a start downloads (#1110): the core's WebAssembly
 * and the five measured faces, as `__AF_START_SIZES__`. The splash counts
 * the bytes read against them: a compressed response says only its
 * compressed length. 0 for a file not there (a check run before `pnpm
 * wasm`): the splash then has no percentage for it.
 */
function startSizes(): Record<string, number> {
  const size = (path: string) => {
    try {
      return statSync(path).size;
    } catch {
      return 0;
    }
  };
  const faces = resolve(__dirname, 'node_modules/@assurance-forge/datum-fonts/dist/measured');
  return {
    core: size(resolve(__dirname, 'src/wasm/af_wasm_bg.wasm')),
    sansRegular: size(resolve(faces, 'IBMPlexSans-Regular.ttf')),
    sansSemiBold: size(resolve(faces, 'IBMPlexSans-SemiBold.ttf')),
    japaneseRegular: size(resolve(faces, 'IBMPlexSansJP-Regular.ttf')),
    japaneseSemiBold: size(resolve(faces, 'IBMPlexSansJP-SemiBold.ttf')),
    monoRegular: size(resolve(faces, 'IBMPlexMono-Regular.ttf')),
  };
}

/** A build knows the size of every file a start downloads (`startSizes`): built after `pnpm wasm`, never before. */
function startSizesKnown(): Plugin {
  return {
    name: 'assurance-forge-start-sizes',
    apply: 'build',
    buildStart() {
      const missing = Object.entries(START_SIZES).filter(([, size]) => size === 0);
      if (missing.length > 0) throw new Error(`vite.config.ts: no size for ${missing.map(([name]) => name).join(', ')} (run pnpm wasm first)`);
    },
  };
}

/** `/version.json`: what the build says it is, read by a person or a script without opening the page. */
function version(): Plugin {
  return {
    name: 'assurance-forge-version',
    apply: 'build',
    generateBundle() {
      this.emitFile({ type: 'asset', fileName: 'version.json', source: `${JSON.stringify({ product: 'Assurance Forge', ...BUILD }, null, 2)}\n` });
    },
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
 * `af-diagram-1.css`. Both are built by website/viewer.mjs, as the website's
 * files are (X6 of the plan), so the two are the same bytes.
 */
function viewer(): Plugin {
  return {
    name: 'assurance-forge-viewer',
    resolveId: (id) => (id === VIEWER || id === KIT ? `\0${id}` : null),
    async load(id) {
      const form = id === `\0${VIEWER}` ? 'page' : id === `\0${KIT}` ? 'kit' : null;
      if (!form) return null;
      const { script, style, files } = await buildViewer(build, form);
      for (const file of files) this.addWatchFile(file);
      return `export const script = ${JSON.stringify(script)};\nexport const style = ${JSON.stringify(style)};\n`;
    },
  };
}

export default defineConfig({
  plugins: [react(), samples(), viewer(), version(), startSizesKnown()],
  define: { __AF_BUILD__: JSON.stringify(BUILD), __AF_START_SIZES__: JSON.stringify(START_SIZES) },
  // Its own port, and only that one: the desktop application's debug build
  // loads this address (crates/af-desktop/tauri.conf.json), and must never be
  // shown another project's page that happens to hold Vite's default port.
  server: { port: 5183, strictPort: true, fs: { allow: ['..'] } },
  // AF_PREVIEW_HEADERS=1: the preview sends the web application's headers
  // (deploy/web/_headers, #562), as the hosting does: the browser tests'
  // second server (e2e/csp.spec.ts) and the nightly ZAP baseline.
  preview: process.env.AF_PREVIEW_HEADERS === '1' ? { headers: previewHeaders() } : {},
  build: { target: 'es2022' },
  // The browser's core runs in a module worker (src/core/wasm.worker.ts):
  // bundled as a module too, so it loads af-wasm as the page did.
  worker: { format: 'es' },
  test: {
    include: ['src/**/*.test.{ts,tsx}'],
    // Measured only when asked (`vitest run --coverage`): the Coverage
    // workflow does, on main (docs/testing/coverage.md). The interface's own
    // sources, not the tests, nor the core's WebAssembly glue wasm-pack writes.
    coverage: {
      provider: 'v8',
      include: ['src/**/*.{ts,tsx}'],
      exclude: ['src/**/*.test.{ts,tsx}', 'src/wasm/**', 'src/wasm-export/**', 'src/**/*.d.ts'],
      reporter: ['text-summary', 'json-summary', 'lcov'],
      reportsDirectory: 'coverage',
    },
  },
});
