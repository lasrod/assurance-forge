// The desktop's Content Security Policy in the running application (SD15,
// #1167). A debug build loads the development server with no CSP at all, so
// the policy is checked in a release build (`custom-protocol`) that embeds a
// probe page as its interface. The page adds a `<base>` and an `<object>`,
// both on its own origin: `base-uri 'none'` must keep the document's base
// address and `object-src 'none'` must block the object (`default-src 'self'`
// alone would let a same-origin one load), each with a violation reported.
// The page then tries to leave for `<result>.csp-check.invalid`, which the
// application's navigation guard refuses and names on standard error; the
// check reads the result there. No debugging port is needed: on CI's Windows
// runner WebView2 opened none.
//
//   node crates/af-desktop/packaging/csp-check.mjs page <dir>   # writes <dir>/index.html
//   cargo build -p af-desktop --release --features custom-protocol   # with <dir> = ui/dist
//   node crates/af-desktop/packaging/csp-check.mjs <af-desktop.exe>
//
// It starts the application with no file and its own WebView2 profile in a
// scratch folder, and stops what it started, by its process id. CI's Desktop
// job runs it on its release build, whose placeholder page is the probe.

import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const DOMAIN = 'csp-check.invalid';

// Inline, so that it needs no file of its own: Tauri adds its hash to the
// policy's script-src when it embeds the page.
const PAGE = `<!doctype html>
<meta charset="utf-8">
<title>Assurance Forge</title>
<script>
addEventListener('load', async () => {
  const seen = [];
  document.addEventListener('securitypolicyviolation', (event) => seen.push(event.effectiveDirective));
  const before = document.baseURI;
  const base = document.createElement('base');
  base.href = new URL('/csp-check/', location.href).href;
  document.head.append(base);
  const kept = document.baseURI === before;
  const object = document.createElement('object');
  object.data = new URL('/index.html', location.href).href;
  document.body.append(object);
  await new Promise((done) => setTimeout(done, 2000));
  const result = [
    kept && seen.includes('base-uri') ? 'base-blocked' : 'base-allowed',
    seen.includes('object-src') ? 'object-blocked' : 'object-allowed',
  ];
  location.href = 'https://' + result.join('.') + '.${DOMAIN}/';
});
</script>
`;

const [command, argument] = process.argv.slice(2);
if (command === 'page' && argument) {
  mkdirSync(argument, { recursive: true });
  writeFileSync(join(argument, 'index.html'), PAGE);
  console.log(`csp-check: the probe page written to ${join(argument, 'index.html')}`);
  process.exit(0);
}
if (!command || command === 'page') {
  console.error('usage: node csp-check.mjs page <dir> | node csp-check.mjs <af-desktop.exe>');
  process.exit(2);
}

const profile = mkdtempSync(join(tmpdir(), 'af-csp-check-'));
const app = spawn(command, [], {
  env: { ...process.env, WEBVIEW2_USER_DATA_FOLDER: profile },
  stdio: ['ignore', 'ignore', 'pipe'],
});
let log = '';
let exited = null;

/** The host the page tried to leave for, as the navigation guard names it, or why there is none. */
const report = await new Promise((resolve) => {
  const pattern = new RegExp(`navigation-refused scheme=https host=([a-z.-]+)\\.${DOMAIN.replace('.', '\\.')}`);
  const timer = setTimeout(() => resolve(null), 120_000);
  app.stderr.on('data', (chunk) => {
    log += chunk;
    const found = pattern.exec(log);
    if (found) {
      clearTimeout(timer);
      resolve(found[1]);
    }
  });
  app.on('exit', (code) => {
    exited = code ?? 'signal';
    clearTimeout(timer);
    resolve(null);
  });
});

if (exited === null && app.pid) {
  // The WebView2 processes are the application's children: its tree, by its id.
  if (process.platform === 'win32') spawnSync('taskkill', ['/PID', String(app.pid), '/T', '/F'], { stdio: 'ignore' });
  else app.kill();
}
await new Promise((done) => setTimeout(done, 1000));
rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });

const failures = [];
if (report === null) {
  failures.push(
    `no result from the probe page ${exited === null ? 'in two minutes' : `before af-desktop exited (${exited})`}: ` +
      'it is embedded only by a release build (--release --features custom-protocol) over the page `csp-check.mjs page ui/dist` writes; ' +
      'a debug build loads the development server, which enforces no CSP',
  );
} else {
  const result = report.split('.');
  console.log(`af-desktop's page reported: ${result.join(', ')}`);
  if (!result.includes('base-blocked')) failures.push("a <base> added by script changed the document's base address: base-uri 'none' is not enforced");
  if (!result.includes('object-blocked')) failures.push("an <object> added by script was not blocked: object-src 'none' is not enforced");
}
if (failures.length) {
  for (const failure of failures) console.error(`csp-check: ${failure}`);
  console.error(`af-desktop's standard error:\n${log || '(nothing)'}`);
  process.exit(1);
}
console.log("csp-check: base-uri 'none' and object-src 'none' hold in the release build");
