// The desktop's Content Security Policy, and devtools being off, in the
// running application (SD15, #1167, #1180). A debug build loads the
// development server with no CSP at all and has devtools, so both are
// checked in a release build (`custom-protocol`) that embeds a probe page as
// its interface. On its own origin, which `default-src 'self'` alone would
// let it reach, the page
//
// - adds a `<base>`: `base-uri 'none'` must keep the document's base
//   address, with a violation reported;
// - adds an `<object>`: `object-src 'none'` must block it, with a violation
//   reported;
// - frames itself: `frame-ancestors 'none'` must keep the frame empty. The
//   page that frames is told of no violation, so the probe also frames a
//   text file, which Tauri serves with no policy and which must show: a frame
//   can load here, and the page's own policy is what keeps it out. (A browser
//   ignores `frame-ancestors` in a `<meta>` element; Tauri sends the policy
//   as a response header, and this check would fail if it did not.);
// - asks Tauri to open the devtools, with the command its page scripts use
//   and the `core:default` capability allows: the command must not exist. It
//   is compiled in, as the webview's own devtools setting is, only in a debug
//   build or with Tauri's `devtools` feature. Another command must answer, so
//   that a page whose calls do not arrive does not pass;
// - submits a form: `form-action 'none'` must stop it, with a violation
//   reported. Where it is not stopped, the page loads again at the form's
//   address and says so.
//
// The page then tries to leave for `<result>.csp-check.invalid`, which the
// application's navigation guard refuses and names on standard error; the
// check reads the result there. No debugging port is needed: on CI's Windows
// runner WebView2 opened none.
//
// Not shown here: macOS and Linux, whose webviews get the same header; and
// the key and the menu that open devtools, which the page cannot press.
//
// CI's Desktop job writes the probe as its placeholder `ui/dist` and runs the
// check on its release build. By hand, keep `ui/dist` and point the build at
// a scratch folder instead (TAURI_CONFIG, which `page` prints):
//
//   node crates/af-desktop/packaging/csp-check.mjs page target/csp-check-page
//   TAURI_CONFIG='{"build":{"frontendDist":"../../target/csp-check-page"}}' cargo build -p af-desktop --release --features custom-protocol
//   node crates/af-desktop/packaging/csp-check.mjs target/release/af-desktop.exe
//
// That build embeds the probe, not the interface: build again without
// TAURI_CONFIG afterwards (with sccache as the rustc-wrapper, a change to the
// configuration alone was seen to keep the old one; build with
// `--config "build.rustc-wrapper=''"`).
//
// It starts the application with no file, with its WebView2 profile in a
// scratch folder, and stops what it started, by its process id. The
// application itself still uses the user's own app data folder, as a release
// build does (its settings, and the instance record af-mcp finds it by),
// while it runs.

import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const DOMAIN = 'csp-check.invalid';
/** The file the page frames beside itself, and the address its form is sent to (Tauri answers a path it has no file for with the page). */
const FRAMED = 'csp-check-framed.txt';
const FORM = '/csp-check-form';

// Inline, so that it needs no file of its own: Tauri adds its hash to the
// policy's script-src when it embeds the page.
const PAGE = `<!doctype html>
<meta charset="utf-8">
<title>Assurance Forge</title>
<script>
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const leave = (result) => { location.href = 'https://' + result.join('.') + '.${DOMAIN}/'; };

/** Whether a frame of this origin's path shows it: null when its document is another origin's, as a refused frame's error page is. */
const framed = async (path) => {
  const frame = document.createElement('iframe');
  const loaded = new Promise((done) => frame.addEventListener('load', done));
  frame.src = new URL(path, location.href).href;
  document.body.append(frame);
  await Promise.race([loaded, wait(10000)]);
  const shown = frame.contentDocument;
  if (shown === null) return 'blocked';
  return shown.URL === frame.src ? 'shown' : 'unknown';
};

/** Whether Tauri has the command that opens the devtools. */
const devtools = async () => {
  try {
    const { invoke } = window.__TAURI_INTERNALS__;
    if (!(await invoke('plugin:app|version'))) return 'unknown';
    try {
      await invoke('plugin:webview|internal_toggle_devtools');
      return 'openable';
    } catch (error) {
      return /not found/.test(String(error)) ? 'absent' : 'unknown';
    }
  } catch {
    return 'unknown';
  }
};

const probe = async () => {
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
  const page = await framed('/index.html');
  const text = await framed('/${FRAMED}');
  const tools = await Promise.race([devtools(), wait(10000).then(() => 'unknown')]);
  await wait(2000);
  const result = [
    kept && seen.includes('base-uri') ? 'base-blocked' : 'base-allowed',
    seen.includes('object-src') ? 'object-blocked' : 'object-allowed',
    'frame-' + page,
    'text-' + text,
    'devtools-' + tools,
  ];
  const form = document.createElement('form');
  form.action = '${FORM}';
  const held = document.createElement('input');
  held.type = 'hidden';
  held.name = 'result';
  held.value = result.join('.');
  form.append(held);
  document.body.append(form);
  form.submit();
  await wait(2000);
  leave([...result, seen.includes('form-action') ? 'form-blocked' : 'form-unknown']);
};

// The page in its own frame does nothing more, and at the form's address says that the form was sent.
if (window.parent === window) addEventListener('load', () => {
  if (location.pathname === '${FORM}') leave([...new URLSearchParams(location.search).get('result').split('.'), 'form-sent']);
  else probe();
});
</script>
`;

const [command, argument] = process.argv.slice(2);
if (command === 'page' && argument) {
  mkdirSync(argument, { recursive: true });
  writeFileSync(join(argument, 'index.html'), PAGE);
  writeFileSync(join(argument, FRAMED), 'csp-check\n');
  console.log(`csp-check: the probe page written to ${join(argument, 'index.html')}`);
  // Relative to tauri.conf.json: Tauri reads an absolute Windows path as an address.
  const from = relative(fileURLToPath(new URL('..', import.meta.url)), resolve(argument)).replaceAll('\\', '/');
  console.log(`  to embed it from there: TAURI_CONFIG='${JSON.stringify({ build: { frontendDist: from } })}'`);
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
let timedOut = false;

/** The host the page tried to leave for, as the navigation guard names it, or why there is none. */
const report = await new Promise((settle) => {
  const pattern = new RegExp(`navigation-refused scheme=https host=([a-z.-]+)\\.${DOMAIN.replaceAll('.', '\\.')}`);
  const timer = setTimeout(() => {
    timedOut = true;
    settle(null);
  }, 120_000);
  app.stderr.on('data', (chunk) => {
    log += chunk;
    const found = pattern.exec(log);
    if (found) {
      clearTimeout(timer);
      settle(found[1]);
    }
  });
  app.on('exit', (code) => (exited = code ?? 'signal'));
  // Once its standard error is closed too, so that a last line is not lost.
  app.on('close', (code) => {
    exited = code ?? exited ?? 'signal';
    clearTimeout(timer);
    settle(pattern.exec(log)?.[1] ?? null);
  });
});

if (exited === null && app.pid) {
  // The WebView2 processes are the application's children: its tree, by its id.
  if (process.platform === 'win32') spawnSync('taskkill', ['/PID', String(app.pid), '/T', '/F'], { stdio: 'ignore' });
  else app.kill();
}
// A WebView2 process that outlives the kill must not hold the pipe open, nor its lock fail the check.
app.stderr.destroy();
await new Promise((done) => setTimeout(done, 1000));
try {
  rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
} catch (error) {
  console.warn(`csp-check: the scratch WebView2 profile ${profile} is left behind: ${error.message}`);
}

const failures = [];
if (report === null) {
  failures.push(
    `no result from the probe page ${timedOut ? 'in two minutes' : `before af-desktop exited (${exited})`}. ` +
      'Either the build does not embed the probe (it takes a release build, --release --features custom-protocol, over the page ' +
      '`csp-check.mjs page` writes; a debug build loads the development server, which enforces no CSP), ' +
      'or the page never loaded, or its script was blocked (Tauri adds the inline script\'s hash to script-src), ' +
      'or the navigation guard no longer refuses the page leaving, or no longer names the host it refused on standard error',
  );
} else {
  const result = report.split('.');
  console.log(`af-desktop's page reported: ${result.join(', ')}`);
  if (!result.includes('base-blocked')) failures.push("a <base> added by script changed the document's base address: base-uri 'none' is not enforced");
  if (!result.includes('object-blocked')) failures.push("an <object> added by script was not blocked: object-src 'none' is not enforced");
  if (!result.includes('text-shown')) failures.push('a text file of the page\'s own origin did not show in a frame, so nothing can be said of framing the page');
  if (!result.includes('frame-blocked')) failures.push("the page could be framed: frame-ancestors 'none' is not enforced");
  if (!result.includes('form-blocked')) failures.push("a form was sent, or was stopped with no violation reported: form-action 'none' is not enforced");
  if (result.includes('devtools-openable')) failures.push('the page opened the devtools: the build has Tauri\'s devtools feature');
  else if (!result.includes('devtools-absent')) failures.push('Tauri answered neither call the page made as expected, so nothing can be said of the devtools');
}
if (failures.length) {
  for (const failure of failures) console.error(`csp-check: ${failure}`);
  console.error(`af-desktop's standard error:\n${log || '(nothing)'}`);
  process.exit(1);
}
console.log("csp-check: base-uri, object-src, form-action and frame-ancestors 'none' hold in the release build, and it has no devtools to open");
process.exit(0);
