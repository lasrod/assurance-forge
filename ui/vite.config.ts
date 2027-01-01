/// <reference types="vitest/config" />
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, statSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import type { Connect, Plugin } from 'vite';
import { build, defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { buildViewer } from './website/viewer.mjs';
import { previewHeaders } from '../deploy/web/site.mjs';
import { japaneseFacePaths, measuredFaceSizes } from './src/design/measuredFaces.mjs';
import { keptOnce, woff2Of } from './scripts/woff2.mjs';
import { licences } from './scripts/licences.mjs';
import { changelog } from './scripts/changelog.mjs';

const testdata = resolve(import.meta.dirname, '../testdata/sacm');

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

/** What a build says it is (src/shell/build.ts): `__AF_BUILD__`, and `/version.json` beside the page. */
interface BuildInfo {
  version: string;
  channel: '' | 'daily' | 'release';
  commit: string;
  date: string;
  agents: string;
}

/** `git` with `args` in the repository, its output trimmed, or null where there is no git or no repository. */
function git(...args: string[]): string | null {
  try {
    return execFileSync('git', args, { cwd: import.meta.dirname, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  } catch {
    return null;
  }
}

/**
 * The build names itself (#562): the workspace's version, the commit it is
 * built from, that commit's date (UTC), so that a commit always names the
 * same date wherever it is built, and its channel: `daily` for the daily
 * build of main, `release` for a release, nothing for any other build.
 * The Web application and Release workflows set AF_BUILD_CHANNEL. The
 * commit is the one checked out as the build, or the development server,
 * starts: changes not committed are not marked. The commit and the date can
 * be given as AF_BUILD_COMMIT and AF_BUILD_DATE where there is no
 * git. The release af-mcp is downloaded from (#1465) is a release's own,
 * and AF_AGENTS_RELEASE for any other build: none where that is not set.
 */
function buildInfo(): BuildInfo {
  const cargo = readFileSync(resolve(import.meta.dirname, '../Cargo.toml'), 'utf8');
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
  const agents = channel === 'release' ? version : (process.env.AF_AGENTS_RELEASE ?? '');
  if (agents !== '' && !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(agents)) throw new Error(`vite.config.ts: AF_AGENTS_RELEASE is a release's version, not ${agents}`);
  return { version, channel, commit, date, agents };
}

const BUILD = buildInfo();
const START_SIZES = startSizes();

/**
 * The sizes of the files a start downloads (#1110): the core's WebAssembly
 * and the three measured faces every start downloads, as
 * `__AF_START_SIZES__`; the Japanese faces' are `japaneseFontSizes`
 * (`japaneseFaces`, #1124). The splash counts
 * the bytes read against them: a compressed response says only its
 * compressed length. 0 for a file not there (a check run before `pnpm
 * wasm`): the splash then has no percentage for it.
 */
function startSizes(): Record<string, number> {
  let core = 0;
  try {
    core = statSync(resolve(import.meta.dirname, 'src/wasm/af_wasm_bg.wasm')).size;
  } catch {
    // Not built yet.
  }
  return { core, ...measuredFaceSizes() };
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

/** A JSON file beside the page, `name`, made by a build, and by the development server when asked. */
function made(name: string, json: () => unknown): Plugin {
  const body = () => `${JSON.stringify(json())}\n`;
  return {
    name: `assurance-forge-${name}`,
    generateBundle() {
      if (process.env.VITEST) return;
      this.emitFile({ type: 'asset', fileName: name, source: body() });
    },
    configureServer(server) {
      server.middlewares.use((request, response, next) => {
        if (request.url !== `/${name}`) return next();
        try {
          const text = body();
          response.setHeader('Content-Type', 'application/json');
          response.end(text);
        } catch (error) {
          response.statusCode = 500;
          response.end(String(error));
        }
      });
    },
  };
}

/**
 * `/licences.json`: what Assurance Forge is made of and under which licences
 * (#1453, MB7), read by Help ▸ About when it opens: made from the packages
 * it is built of (scripts/licences.mjs).
 */
const licencesListed = () => made('licences.json', licences);

/** `/changelog.json`: the changelog and what is not yet released (#1577), read by Help ▸ What's New… (scripts/changelog.mjs). */
const changelogRead = () => made('changelog.json', () => changelog(BUILD.commit));

/** The Japanese measured faces as WOFF2 (#1124), as `virtual:af-japanese-faces` gives them. */
const JAPANESE = 'virtual:af-japanese-faces';
/** Each Japanese face by the name the page gives it, and its file's name. */
const JAPANESE_FILES = { japaneseRegular: 'IBMPlexSansJP-Regular', japaneseSemiBold: 'IBMPlexSansJP-SemiBold' } as const;
/** Where the development server serves them. */
const JAPANESE_SERVED = '/@af-fonts/';

/** The WOFF2 files made in this run, by the TrueType file's path and the quality. */
const madeWoff2 = new Map<string, Promise<Uint8Array>>();
/** Brotli's quality for the WOFF2 files: its best for a build; fast for the development server, which makes them as it starts. */
const BUILT = 11;
const SERVED = 4;

/** Where a file made from `inputs` is kept between runs: node_modules/.cache, named by their SHA-256 and `kind`. */
async function keptName(inputs: string[], kind: string): Promise<string> {
  const hash = createHash('sha256');
  for (const file of inputs) hash.update(await readFile(file));
  return resolve(import.meta.dirname, 'node_modules/.cache/af-woff2', `${hash.digest('hex')}.${kind}`);
}

/**
 * The WOFF2 of the TrueType face at `path` (scripts/woff2.mjs), its Brotli
 * at `quality`, made once: at its best Brotli takes some 20 s for a Japanese
 * face, so each is kept, named by the face, the code that makes it and the
 * quality.
 */
function woff2Kept(path: string, quality: number): Promise<Uint8Array> {
  const key = `${path}:${quality}`;
  let made = madeWoff2.get(key);
  if (!made) {
    made = (async () => {
      const kept = await keptName([path, resolve(import.meta.dirname, 'src/fonts/woff2.ts'), resolve(import.meta.dirname, 'scripts/woff2.mjs')], `q${quality}.woff2`);
      return keptOnce(kept, () => woff2Of(path, quality));
    })();
    madeWoff2.set(key, made);
  }
  return made;
}

/** The coverage made in this run. */
let madeCoverage: Promise<number[]> | null = null;

/**
 * The characters the two Japanese faces have, as the core's shaper finds
 * them (#1124; af-layout's `Coverage::of`), as ranges' first and last code
 * points in turn, told as `coverageOf` reads it: made by the core itself, af-wasm run here, so it is the
 * very test the core makes of a face it has, and kept, named by the faces
 * and the core. The page hands it to a core started without the faces, so
 * a character they lack never wants them.
 */
function coverageKept(command: 'build' | 'serve'): Promise<number[]> {
  madeCoverage ??= coverageMade().catch((error: unknown) => {
    // A build ships the coverage, or a character the Japanese faces lack
    // would fetch them: it fails without a current af-wasm (`pnpm wasm`).
    // The development server goes on without it, any character the Latin
    // faces lack then wanting the faces, so a checkout whose af-wasm is
    // missing or older still serves the page (the desktop's debug window).
    if (command === 'build') throw error;
    console.warn(`The Japanese faces' coverage could not be made (${String(error)}): run \`pnpm wasm\`. Until then any character the Latin faces lack fetches them.`);
    return [];
  });
  return madeCoverage;
}

function coverageMade(): Promise<number[]> {
  return (async () => {
    const paths = japaneseFacePaths();
    const wasm = resolve(import.meta.dirname, 'src/wasm/af_wasm_bg.wasm');
    const kept = await keptName([paths.japaneseRegular, paths.japaneseSemiBold, wasm], 'coverage');
    const bytes = await keptOnce(kept, async () => {
      const core = await import('./src/wasm/af_wasm.js');
      core.initSync({ module: await readFile(wasm) });
      const flat = core.japaneseCoverage(await readFile(paths.japaneseRegular), await readFile(paths.japaneseSemiBold));
      return new Uint8Array(flat.buffer, flat.byteOffset, flat.byteLength);
    });
    // Each range as the gap before it and its length less one, which are
    // small numbers: some 20 kB in the page's script, 5 kB in transit.
    const flat = new Uint32Array(bytes.slice().buffer);
    const told: number[] = [];
    for (let at = 0, last = -1; at < flat.length; last = flat[at + 1], at += 2) told.push(flat[at] - last - 1, flat[at + 1] - flat[at]);
    return told;
  })();
}

/**
 * The two Japanese measured faces as WOFF2 files (#1124), made from DATUM's
 * TrueType files: the page fetches them only when the interface is in
 * Japanese or a text needs them, and the core reads the TrueType tables back
 * out of them (af-layout's `woff2`). A build emits them as assets beside
 * the others, with their sizes for the progress; the development server
 * serves them at /@af-fonts/, saying their lengths itself.
 */
function japaneseFaces(): Plugin {
  let command: 'build' | 'serve' = 'serve';
  return {
    name: 'assurance-forge-japanese-faces',
    configResolved(config) {
      command = config.command;
    },
    resolveId: (id) => (id === JAPANESE ? `\0${JAPANESE}` : null),
    async load(id) {
      if (id !== `\0${JAPANESE}`) return null;
      const names = Object.keys(JAPANESE_FILES) as Array<keyof typeof JAPANESE_FILES>;
      // The unit tests start no core: nothing is made for them.
      if (process.env.VITEST) {
        const urls = Object.fromEntries(names.map((name) => [name, `${JAPANESE_SERVED}${JAPANESE_FILES[name]}.woff2`]));
        return `export const japaneseFontUrls = ${JSON.stringify(urls)};\nexport const japaneseFontSizes = { japaneseRegular: 0, japaneseSemiBold: 0 };\nexport const japaneseCoverage = [];\n`;
      }
      const paths = japaneseFacePaths();
      const coverage = `export const japaneseCoverage = ${JSON.stringify(await coverageKept(command))};`;
      if (command !== 'build') {
        const sizes = await Promise.all(names.map(async (name) => [name, (await woff2Kept(paths[name], SERVED)).byteLength]));
        const urls = Object.fromEntries(names.map((name) => [name, `${JAPANESE_SERVED}${JAPANESE_FILES[name]}.woff2`]));
        return `export const japaneseFontUrls = ${JSON.stringify(urls)};\nexport const japaneseFontSizes = ${JSON.stringify(Object.fromEntries(sizes))};\n${coverage}\n`;
      }
      const faces = await Promise.all(
        names.map(async (name) => {
          const source = await woff2Kept(paths[name], BUILT);
          return { name, size: source.byteLength, file: this.emitFile({ type: 'asset', name: `${JAPANESE_FILES[name]}.woff2`, source }) };
        }),
      );
      return [
        `export const japaneseFontUrls = { ${faces.map((face) => `${face.name}: import.meta.ROLLUP_FILE_URL_${face.file}`).join(', ')} };`,
        `export const japaneseFontSizes = ${JSON.stringify(Object.fromEntries(faces.map((face) => [face.name, face.size])))};`,
        coverage,
        '',
      ].join('\n');
    },
    configureServer(server) {
      // Made as the server starts, fast, rather than on the first request.
      if (!process.env.VITEST) for (const path of Object.values(japaneseFacePaths())) void woff2Kept(path, SERVED).catch(() => undefined);
      server.middlewares.use((request, response, next) => {
        const name = (Object.keys(JAPANESE_FILES) as Array<keyof typeof JAPANESE_FILES>).find((each) => request.url === `${JAPANESE_SERVED}${JAPANESE_FILES[each]}.woff2`);
        if (!name) return next();
        woff2Kept(japaneseFacePaths()[name], SERVED).then(
          (bytes) => {
            response.setHeader('Content-Type', 'font/woff2');
            response.setHeader('Content-Length', String(bytes.byteLength));
            response.end(Buffer.from(bytes));
          },
          () => {
            response.statusCode = 500;
            response.end();
          },
        );
      });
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

/** The splash's stylesheet, as index.html links it. */
const SPLASH_LINK = /[ \t]*<link rel="stylesheet" href="\/src\/design\/splash\.css" \/>\r?\n/;
/** And its script. */
const SPLASH_SCRIPT = '<script src="/splash.js"></script>';

/**
 * What a build's page fetches first (#2027, #2028). The splash's stylesheet
 * stays a file of its own, in the head, and the application's is the splash's
 * script's to fetch and then add (`data-style`): one written in the page holds
 * up its paint, in WebKit wherever it stands.
 * The application waits for it (src/application.tsx). And that script is told
 * the core's worker (`data-core`), to start it; not where the build has
 * another beside it, an application's own (`ApplicationOptions.worker`): which
 * of them is its core's is that application's script's to say, which starts it.
 * The development server serves index.html as it is written.
 */
function startFiles(): Plugin {
  return {
    name: 'assurance-forge-start-files',
    apply: 'build',
    config: () => ({ build: { rolldownOptions: { input: { index: resolve(__dirname, 'index.html'), splash: resolve(__dirname, 'src/design/splash.css') } } } }),
    transformIndexHtml: {
      order: 'pre',
      handler(html) {
        if (!SPLASH_LINK.test(html)) throw new Error('vite.config.ts: index.html does not link src/design/splash.css');
        return html.replace(SPLASH_LINK, '');
      },
    },
    generateBundle: {
      order: 'post',
      handler(_options, bundle) {
        const page = bundle['index.html'];
        if (page?.type !== 'asset') throw new Error('vite.config.ts: no index.html in the build');
        const one = (pattern: RegExp) => {
          const names = Object.keys(bundle).filter((name) => pattern.test(name));
          if (names.length !== 1) throw new Error(`vite.config.ts: ${names.length} files in the build for ${pattern}, not one`);
          return `/${names[0]}`;
        };
        let html = String(page.source);
        const links = html.match(/[ \t]*<link rel="stylesheet"[^>]*>\r?\n?/g) ?? [];
        const style = /href="\/assets\/([\w.-]+)"/.exec(links[0] ?? '')?.[1];
        if (links.length !== 1 || !style) throw new Error(`vite.config.ts: index.html links ${links.length} stylesheets of the application's, not one`);
        if (!html.includes(SPLASH_SCRIPT)) throw new Error('vite.config.ts: index.html does not run splash.js');
        const workers = Object.keys(bundle).filter((name) => /^assets\/[\w.-]*worker-[\w-]+\.js$/.test(name));
        if (workers.length === 0) throw new Error('vite.config.ts: no worker in the build');
        const core = workers.length === 1 ? ` data-core="/${workers[0]}"` : '';
        html = html
          .replace(links[0], '')
          .replace('</title>', `</title>\n    <link rel="stylesheet" href="${one(/^assets\/splash-[\w-]+\.css$/)}">`)
          .replace(SPLASH_SCRIPT, `<script src="/splash.js"${core} data-style="${style}"></script>`);
        page.source = html;
      },
    },
  };
}

/**
 * The preview with the web application's headers answers for a file under
 * `/assets` whole each time. The hosting has such a file asked for once and
 * for good, and its "not modified" has every header; Vite's has none of them,
 * and WebKit refuses a worker whose answer has no Cross-Origin-Embedder-Policy.
 */
function previewAssetsWhole(): Plugin {
  return {
    name: 'assurance-forge-preview-assets-whole',
    configurePreviewServer(server) {
      if (process.env.AF_PREVIEW_HEADERS !== '1') return;
      server.middlewares.use((request, _response, next) => {
        if (request.url?.startsWith('/assets/')) delete request.headers['if-none-match'];
        next();
      });
    },
  };
}

export default defineConfig({
  plugins: [react(), startFiles(), previewAssetsWhole(), samples(), viewer(), japaneseFaces(), version(), licencesListed(), changelogRead(), startSizesKnown()],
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
    setupFiles: ['src/vitest.setup.ts'],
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
