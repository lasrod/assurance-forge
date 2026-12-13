// The desktop's Content Security Policy in the running application (SD15,
// #1167): a release build (`custom-protocol`) is started, and over WebView2's
// remote debugging port a `<base>` and an `<object>` are added to its page by
// script, both on the page's own origin. `base-uri 'none'` must keep the
// document's base address, and `object-src 'none'` must block the object
// (`default-src 'self'` alone would let a same-origin one load), each with a
// violation reported. A debug build loads the development server with no CSP
// at all, so the check refuses one: the page must be the embedded interface.
// CI's Desktop job runs it on its release build; no dependency but Node 22
// or later (its own fetch and WebSocket).
//
//   node crates/af-desktop/packaging/csp-check.mjs <af-desktop.exe> [port]
//
// It starts the application with no file and its own WebView2 profile in a
// scratch folder, and stops what it started, by its process id.

import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [executable, portArgument] = process.argv.slice(2);
if (!executable) {
  console.error('usage: node csp-check.mjs <af-desktop.exe> [port]');
  process.exit(2);
}
const port = Number(portArgument ?? 9335);
const profile = mkdtempSync(join(tmpdir(), 'af-csp-check-'));
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

const app = spawn(executable, [], {
  env: {
    ...process.env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    WEBVIEW2_USER_DATA_FOLDER: profile,
  },
  stdio: ['ignore', 'ignore', 'pipe'],
});
let log = '';
app.stderr.on('data', (chunk) => (log += chunk));
let exited = null;
app.on('exit', (code) => (exited = code ?? 'signal'));

function stop() {
  if (exited === null && app.pid) {
    // The WebView2 processes are the application's children: its tree, by its id.
    if (process.platform === 'win32') spawnSync('taskkill', ['/PID', String(app.pid), '/T', '/F'], { stdio: 'ignore' });
    else app.kill();
  }
}

/** What there is to see when no page could be reached: the profile WebView2 made, and what the application wrote. */
function diagnosis() {
  const lines = [`af-desktop ${exited === null ? 'still running' : `exited (${exited})`}`];
  try {
    const files = readdirSync(profile, { recursive: true });
    lines.push(`WebView2 profile ${profile}: ${files.length} files`);
    const active = files.find((file) => file.endsWith('DevToolsActivePort'));
    lines.push(active ? `DevToolsActivePort: ${readFileSync(join(profile, active), 'utf8').replace(/\s+/g, ' ')}` : 'no DevToolsActivePort');
  } catch (error) {
    lines.push(`WebView2 profile ${profile}: ${error.message}`);
  }
  if (process.platform === 'win32') {
    // A policy can forbid remote debugging; and which WebView2 runtime ran.
    for (const key of [
      'HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge',
      'HKCU\\SOFTWARE\\Policies\\Microsoft\\Edge',
      'HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
    ]) {
      const query = spawnSync('reg', ['query', key, '/s'], { encoding: 'utf8' });
      lines.push(`${key}: ${(query.stdout || query.stderr || '').trim().replace(/\s*\r?\n\s*/g, '; ') || '(nothing)'}`);
    }
  }
  if (process.platform === 'win32') {
    // Whether the browser process was given the debugging port.
    const browsers = spawnSync(
      'powershell',
      ['-NoProfile', '-Command', "Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Where-Object { $_.CommandLine -notmatch '--type=' -and $_.CommandLine -match 'af-desktop' } | ForEach-Object { $_.CommandLine }"],
      { encoding: 'utf8' },
    );
    lines.push(`WebView2 browser processes: ${(browsers.stdout || browsers.stderr || '').trim() || '(none)'}`);
  }
  lines.push(`af-desktop's standard error:\n${log || '(nothing)'}`);
  return lines.join('\n');
}

/** The application's page, once it shows the interface it embeds. */
async function page() {
  let answered = false;
  let shown = [];
  for (let tries = 0; tries < 240; tries += 1) {
    if (exited !== null) throw new Error(`af-desktop exited (${exited}) before its page could be checked\n${diagnosis()}`);
    try {
      const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
      answered = true;
      const pages = targets.filter((target) => target.type === 'page');
      const embedded = pages.find((target) => /^(http|https):\/\/tauri\.localhost\/|^tauri:\/\/localhost\//.test(target.url));
      if (embedded) return embedded;
      shown = pages.map((target) => target.url);
    } catch {
      // Not listening yet.
    }
    await wait(500);
  }
  if (!answered) throw new Error(`nothing answered on WebView2's debugging port ${port} in two minutes\n${diagnosis()}`);
  throw new Error(
    `af-desktop showed no embedded page (its pages: ${shown.join(', ') || 'none'}): a debug build loads the development server, which enforces no CSP; build with --release --features custom-protocol`,
  );
}

/** Evaluates `expression` in the page, over the DevTools protocol, and gives its value. */
function evaluate(target, expression) {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(target.webSocketDebuggerUrl);
    const timer = setTimeout(() => {
      socket.close();
      reject(new Error('the page did not answer in 30 seconds'));
    }, 30_000);
    socket.addEventListener('open', () =>
      socket.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } })),
    );
    socket.addEventListener('message', (event) => {
      const message = JSON.parse(event.data);
      if (message.id !== 1) return;
      clearTimeout(timer);
      socket.close();
      if (message.error) reject(new Error(message.error.message));
      else if (message.result.exceptionDetails) reject(new Error(message.result.exceptionDetails.exception?.description ?? message.result.exceptionDetails.text));
      else resolve(message.result.result.value);
    });
    socket.addEventListener('error', () => {
      clearTimeout(timer);
      reject(new Error('could not reach the page over the debugging port'));
    });
  });
}

// Same-origin addresses, so that only the two directives under test can refuse them.
const probe = `(async () => {
  if (document.readyState !== 'complete') await new Promise((done) => addEventListener('load', done, { once: true }));
  const seen = [];
  document.addEventListener('securitypolicyviolation', (event) => seen.push(event.effectiveDirective));
  const before = document.baseURI;
  const base = document.createElement('base');
  base.href = new URL('/csp-check/', location.href).href;
  document.head.append(base);
  const after = document.baseURI;
  const object = document.createElement('object');
  object.data = new URL('/index.html', location.href).href;
  document.body.append(object);
  await new Promise((done) => setTimeout(done, 2000));
  return { url: location.href, before, after, seen };
})()`;

let failures = [];
try {
  const target = await page();
  const result = await evaluate(target, probe);
  console.log(`af-desktop page ${result.url}`);
  console.log(`  base address before ${result.before}, after a <base> was added ${result.after}`);
  console.log(`  violations reported: ${result.seen.length ? result.seen.join(', ') : 'none'}`);
  if (result.after !== result.before || !result.seen.includes('base-uri')) {
    failures.push("a <base> added by script changed the document's base address: base-uri 'none' is not enforced");
  }
  if (!result.seen.includes('object-src')) {
    failures.push("an <object> added by script was not blocked: object-src 'none' is not enforced");
  }
} catch (error) {
  failures = [error.message];
} finally {
  stop();
  await wait(1000);
  rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
}

if (failures.length) {
  for (const failure of failures) console.error(`csp-check: ${failure}`);
  process.exit(1);
}
console.log("csp-check: base-uri 'none' and object-src 'none' hold in the release build");
