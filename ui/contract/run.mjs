// Runs the steps (steps.ts) on one runtime's real core and writes what it
// said (docs/testing/contract.md):
//
//   node ui/contract/run.mjs web <out.json>       Chromium, after `pnpm --dir ui wasm`
//   node ui/contract/run.mjs desktop <out.json>   the debug build, after `cargo build -p af-desktop`
//
// The page is served at the development server's address, which is where a
// debug build of the desktop application loads its page from: a development
// server running there is stopped first, by whoever started it.

import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { homedir, tmpdir } from 'node:os';
import { extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'vite';

const PORT = 5183;
const MINUTES = 5;
const STUCK = 30;
const CASE = 'prechecks.sacm.xmi';
const ui = fileURLToPath(new URL('..', import.meta.url));
const testdata = join(ui, '../testdata');

const [runtime, out] = process.argv.slice(2);
if ((runtime !== 'web' && runtime !== 'desktop') || !out) {
  console.error('node ui/contract/run.mjs web|desktop <out.json>');
  process.exit(2);
}

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
const scratch = mkdtempSync(join(tmpdir(), 'af-contract-'));
const pages = join(scratch, 'pages');
const kept = join(scratch, 'kept');

/** The page of `runtime`, built for it alone: the desktop's needs no WebAssembly. */
async function buildPage() {
  await build({
    root: ui,
    configFile: false,
    logLevel: 'warn',
    mode: 'contract',
    publicDir: false,
    worker: { format: 'es' },
    build: { outDir: pages, emptyOutDir: true, target: 'es2022', rolldownOptions: { input: join(ui, `contract/${runtime}.ts`), output: { entryFileNames: 'page.js' } } },
  });
  writeFileSync(join(pages, 'index.html'), '<!doctype html><meta charset="utf-8"><title>Contract</title><script type="module" src="/page.js"></script>');
}

/** Serves the page, the samples and the faces, and gives what the page hands over, with the files `saved` gives. */
function serve(saved) {
  const { promise, resolve: said, reject: failed } = Promise.withResolvers();
  let at = { calls: 0 };
  let stuck;
  const file = (path) => {
    if (path === '/') return join(pages, 'index.html');
    const sample = /^\/samples\/((?:sacm|changes)\/[\w.-]+)$/.exec(path);
    if (sample) return join(testdata, sample[1]);
    const face = /^\/fonts\/([\w-]+\.ttf)$/.exec(path);
    if (face) return join(testdata, 'fonts', face[1]);
    const built = resolve(pages, `.${path}`);
    return built.startsWith(pages) ? built : null;
  };
  const listener = (request, response) => {
    const { pathname } = new URL(request.url, `http://localhost:${PORT}`);
    if (request.method === 'POST') {
      const parts = [];
      request.on('data', (part) => parts.push(part));
      const answer = async () => {
        const body = JSON.parse(Buffer.concat(parts).toString('utf8'));
        if (pathname === '/transcript') {
          said({ ...body, files: await saved() });
        } else if (pathname === '/at') {
          // Told each second: the same call for long is one never answered.
          if (body.calls !== at.calls || !stuck) {
            clearTimeout(stuck);
            stuck = setTimeout(() => failed(new Error(`no answer in ${STUCK} s to call ${at.calls}: ${JSON.stringify(at.last)?.slice(0, 400)}`)), STUCK * 1000);
          }
          at = body;
        }
        else failed(new Error(`${body.runtime}: ${body.error}\n${body.stack ?? ''}`));
        response.end();
      };
      request.on('end', () => void answer().catch(failed));
      return;
    }
    try {
      const path = file(decodeURIComponent(pathname));
      const body = readFileSync(path);
      response.setHeader('Content-Type', TYPES[extname(path)] ?? 'application/octet-stream');
      response.end(body);
    } catch {
      response.statusCode = 404;
      response.end();
    }
  };
  // Both loopback addresses: which one `localhost` is differs by system.
  const servers = ['127.0.0.1', '::1'].map((host) => {
    const server = createServer(listener);
    server.on('error', (error) => {
      if (host === '127.0.0.1' || error.code === 'EADDRINUSE') failed(new Error(`${host}:${PORT}: ${error.message}. Is a development server running?`));
    });
    server.listen(PORT, host);
    return server;
  });
  return { transcript: promise, stop: () => (clearTimeout(stuck), servers.forEach((server) => (server.close(), server.closeAllConnections()))) };
}

/** A report without when it was saved, which is each run's own. */
const timeless = (text) => text.replace(/"savedAt": [\d.]+/, '"savedAt": 0');
const byName = ([a], [b]) => (a < b ? -1 : a > b ? 1 : 0);

/** Where the desktop application keeps the user's recent files (lib.rs), which the run's case would push one off. */
const recent = join(
  { win32: process.env.APPDATA, darwin: join(homedir(), 'Library/Application Support') }[process.platform] ?? process.env.XDG_CONFIG_HOME ?? join(homedir(), '.config'),
  'com.assuranceforge.desktop/recent.json',
);

/** Starts the desktop application with a copy of the case, which it saves over. */
function desktop() {
  const before = existsSync(recent) ? readFileSync(recent) : null;
  const app = spawn(join(process.env.CARGO_TARGET_DIR ?? join(ui, '../target'), 'debug', process.platform === 'win32' ? 'af-desktop.exe' : 'af-desktop'), [join(kept, CASE)], { stdio: ['ignore', 'inherit', 'inherit'] });
  const ended = new Promise((_, reject) => {
    app.on('error', reject);
    app.on('exit', (code) => reject(new Error(`af-desktop ended with ${code}`)));
  });
  const files = () => Object.fromEntries(readdirSync(kept, { withFileTypes: true }).filter((each) => each.isFile()).map(({ name }) => [name, timeless(readFileSync(join(kept, name), 'utf8'))]).sort(byName));
  const stop = async () => {
    if (app.pid !== undefined && app.exitCode === null && app.kill()) await new Promise((gone) => app.once('exit', gone));
    if (before) writeFileSync(recent, before);
    else rmSync(recent, { force: true });
  };
  return { ended, files, stop };
}

/** Opens the page in Chromium, and keeps what it downloads. */
async function web() {
  const { chromium } = await import('@playwright/test');
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const downloads = [];
  page.on('download', (download) => downloads.push(download));
  page.on('console', (message) => message.type() === 'error' && console.error(message.text()));
  await page.goto(`http://localhost:${PORT}/`);
  const files = async () => {
    const kept = [];
    for (const download of downloads) kept.push([download.suggestedFilename(), timeless(readFileSync(await download.path(), 'utf8'))]);
    // The last of a name, as it stands where the user keeps files.
    return Object.fromEntries(kept.sort(byName));
  };
  return { ended: new Promise(() => undefined), files, stop: () => browser.close() };
}

mkdirSync(kept);
copyFileSync(join(testdata, 'sacm', CASE), join(kept, CASE));
await buildPage();
let app;
const server = serve(() => app.files());
let timer;
try {
  app = runtime === 'web' ? await web() : desktop();
  const late = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`${runtime}: nothing said in ${MINUTES} minutes`)), MINUTES * 60_000);
  });
  const transcript = await Promise.race([server.transcript, app.ended, late]);
  writeFileSync(out, JSON.stringify(transcript, null, 1));
  console.log(`${runtime}: ${transcript.said.length} calls, in ${out}`);
} finally {
  clearTimeout(timer);
  app?.ended.catch(() => undefined);
  await app?.stop();
  server.stop();
  // The application may hold its folder a moment after it is stopped.
  rmSync(scratch, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
}
