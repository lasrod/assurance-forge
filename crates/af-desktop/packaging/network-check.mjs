// The desktop's webview makes no connection beyond the computer (#1225): a
// release build is started and left alone, with Chromium's own network log
// written by its WebView2, and the check fails on a TCP connection tried, or
// a UDP datagram sent, to an address that is not the loopback's, and on a
// host looked up, which asks a name server even where nothing then connects. It
// fails too on a request the page makes to another host, which the arguments
// the webview is started with refuse before any connection. WebView2
// looks for its components' updates about a minute after it starts, so the
// application is left for 90 seconds (`--seconds`).
//
// CI's Desktop job runs it on its release build. By hand, on Windows:
//
//   cargo build -p af-desktop --release --features custom-protocol
//   node crates/af-desktop/packaging/network-check.mjs target/release/af-desktop.exe
//
// CI's runner runs everything as an administrator, and there WebView2 takes
// nothing from the environment
// (https://learn.microsoft.com/microsoft-edge/webview2/concepts/security).
// With `--policy` the log is asked for in the machine's policies instead, for
// an executable of this name alone, and the policy removed afterwards. That
// needs an administrator and is meant for a machine thrown away: the profile
// is then the application's own.
//
// With `--use <case>` it is used instead of left alone (#1679): started with a
// copy of that case, which is edited, saved and exported (`network-use.mjs`),
// then left open for the rest of the time, and for 30 seconds at least. This
// takes a build of the interface that ships, not a placeholder page. With
// `--ask-outside` the page then asks for an address outside the computer, and
// connects to a port of the computer itself, and tries WebRTC (#1722), which
// is to send nothing. The check passes only when it has noticed the first two
// and nothing else: `.github/workflows/properties.yml`
// runs both each week. Requests of the webview's own that its arguments refuse
// are printed, and fail nothing.
//
//   pnpm --dir ui wasm && pnpm --dir ui build
//   cargo build -p af-desktop --release --features custom-protocol
//   node crates/af-desktop/packaging/network-check.mjs target/release/af-desktop.exe --use testdata/sacm/prechecks.sacm.xmi
//
// It starts the application with no file or the copy, with its WebView2 profile in a
// scratch folder (WebView2 takes the one named in the environment before the
// application's), and stops what it started, by its process id. The log is
// of the webview alone: that the project's own crates open no connection is
// held by `crates/xtask/tests/network.rs` and deny.toml's `[bans]`.

import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, realpathSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { NOBODY, askOutside, freePort, pageAt, use } from './network-use.mjs';

const [command, ...rest] = process.argv.slice(2);
const policy = rest.includes('--policy');
const seconds = rest.includes('--seconds') ? Number(rest[rest.indexOf('--seconds') + 1]) : 90;
const sample = rest.includes('--use') ? rest[rest.indexOf('--use') + 1] : null;
const outsideAsked = rest.includes('--ask-outside');
if (!command || !(seconds > 0) || sample === undefined || (outsideAsked && !sample)) {
  console.error('usage: node network-check.mjs <af-desktop.exe> [--seconds <n>] [--policy] [--use <case> [--ask-outside]]');
  process.exit(2);
}
if (process.platform !== 'win32') {
  console.error('network-check: Windows only; WKWebView and WebKitGTK write no such log');
  process.exit(2);
}

/** What Chromium logs when it asks the system's resolver, or a name server, for a host. */
const LOOKUPS = ['HOST_RESOLVER_SYSTEM_TASK', 'HOST_RESOLVER_DNS_TASK'];

/** Where the page of `csp-check.mjs`, which CI's Desktop job builds in, tries to leave for: no name in .invalid exists (RFC 6761). */
const PROBED = '.csp-check.invalid';

const wait = (ms) => new Promise((done) => setTimeout(done, ms));
// By its long name: CI's runner gives the short one, RUNNER~1.
const scratch = realpathSync.native(mkdtempSync(join(tmpdir(), 'af-network-check-')));
const logFile = join(scratch, 'netlog.json');
const port = sample ? await freePort() : null;
const netLog = `--log-net-log="${logFile}"${port ? ` --remote-debugging-port=${port}` : ''}`;
const file = sample ? join(scratch, basename(sample)) : null;
if (file) copyFileSync(sample, file);
const env = { ...process.env };
if (policy) {
  // WebView2 reads the policies only where the environment names nothing.
  for (const name of Object.keys(env)) if (/^WEBVIEW2_/i.test(name)) delete env[name];
  const set = reg('add', '/t', 'REG_SZ', '/d', netLog, '/f');
  if (set.status !== 0) {
    console.error(`network-check: the policy is not set, which needs an administrator: ${set.stderr}`);
    process.exit(2);
  }
} else {
  env.WEBVIEW2_USER_DATA_FOLDER = join(scratch, 'profile');
  env.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = netLog;
}
const app = spawn(command, file ? [file] : [], {
  env,
  stdio: ['ignore', 'ignore', 'pipe'],
});
let stderr = '';
let exited = null;
app.stderr.on('data', (chunk) => (stderr += chunk));
app.on('error', (error) => {
  stderr += error.message;
  exited = 'not started';
});
app.on('exit', (code) => (exited = code ?? 'signal'));

let until = Date.now() + seconds * 1000;
let since = Date.now();
let unused = null;
/** The port of the computer the page connected to for `--ask-outside`. */
let known = null;
if (sample) {
  try {
    const page = await pageAt(port, () => exited !== null);
    since = Date.now();
    await use(page, { file, folder: scratch, pid: app.pid });
    if (outsideAsked) known = await askOutside(page);
    until = Math.max(until, Date.now() + 30_000);
  } catch (error) {
    unused = error.message;
  }
}
while (Date.now() < until && exited === null && unused === null) await wait(1000);
const early = exited;
const open = Math.round((Date.now() - since) / 1000);

if (exited === null) {
  // The application alone is stopped: its window would ask the page before it
  // closes, and CI's placeholder page does not answer. WebView2 then closes by
  // itself and writes its log to the end, which it does not when stopped.
  const webview = webviewOf(app.pid);
  spawnSync('taskkill', ['/PID', String(app.pid), '/F'], { stdio: 'ignore' });
  for (let left = 20; left > 0 && running(webview); left -= 1) await wait(500);
  if (running(webview)) spawnSync('taskkill', ['/PID', String(webview), '/T', '/F'], { stdio: 'ignore' });
}
app.stderr.destroy();
if (policy && reg('delete', '/f').status !== 0) console.warn('network-check: the policy is left behind');
await wait(2000);

const failures = [];
if (unused !== null) failures.push(`the application was not used as it should be: ${unused}`);
const outside = new Map();
let loopback = 0;
const reached = new Set();
if (early !== null) failures.push(`af-desktop ended on its own (${early}) after ${open} s`);
else if (!existsSync(logFile)) failures.push('the webview wrote no network log, so nothing was checked');
else {
  const log = parse(readFileSync(logFile, 'utf8'));
  if (!log) failures.push('the network log is cut short, so what it leaves out was not checked');
  else read(log);
}

try {
  rmSync(scratch, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
} catch (error) {
  console.warn(`network-check: the scratch folder ${scratch} is left behind: ${error.message}`);
}
if (outsideAsked && unused === null) {
  const expected = `the page asked for ${NOBODY}`;
  const at = failures.indexOf(expected);
  if (at < 0) failures.push(`the page asked for ${NOBODY}, and the check did not notice`);
  else failures.splice(at, 1);
  if (![...reached].some((address) => address.endsWith(`:${known}`))) failures.push(`the page connected to port ${known} of the computer, and the check did not notice`);
  if (!failures.length) {
    console.log("network-check: a request of the page to another computer is noticed, and so is a connection");
    process.exit(0);
  }
}
if (failures.length) {
  for (const failure of failures) console.error(`network-check: ${failure}`);
  console.error(`af-desktop's standard error:\n${stderr || '(nothing)'}`);
  process.exit(1);
}
console.log(
  sample
    ? 'network-check: while a case was opened, edited, saved and exported, the webview made no connection beyond the computer'
    : 'network-check: the webview of the release build made no connection beyond the computer',
);
process.exit(0);

/** Reads a whole log: what it holds of connections made and hosts looked up. */
function read(log) {
  const names = new Map(Object.entries(log.constants.logEventTypes).map(([name, id]) => [id, name]));
  for (const needed of ['TCP_CONNECT_ATTEMPT', 'UDP_CONNECT', 'UDP_BYTES_SENT', ...LOOKUPS]) {
    if (!(needed in log.constants.logEventTypes)) failures.push(`the log knows no event ${needed}: this WebView2 names it otherwise, and the check must be brought up to date`);
  }
  const udp = new Map();
  const asked = new Set();
  const refused = new Set();
  let lookups = 0;
  for (const event of log.events) {
    const name = names.get(event.type);
    const address = event.params?.address;
    if (name === 'UDP_CONNECT' && address) udp.set(event.source.id, address);
    // A UDP socket connected sends nothing: Chromium asks the system for a route so.
    // The event that begins an attempt names the address; the one that ends it need not.
    if (name === 'TCP_CONNECT_ATTEMPT' && (address || event.phase === log.constants.logEventPhase.PHASE_BEGIN)) {
      const to = address ?? 'an address the log does not give';
      count(`tcp ${to}`, to);
    }
    if (LOOKUPS.includes(name)) lookups += 1;
    // The page's own requests, or those of a document with no origin in it (`null`).
    const pages = /^null$|\.localhost(:\d+)?$/.test(event.params?.initiator ?? '');
    for (const host of hostAsked(event, names)) (pages && !host.endsWith(PROBED) ? asked : refused).add(host);
    if (name === 'UDP_BYTES_SENT') {
      const to = address ?? udp.get(event.source.id) ?? 'an address the log does not give';
      count(`udp ${to}`, to);
    }
  }
  // The webview writes to the log as it closes, so one that ended early leaves it short.
  const times = log.events.map((event) => Number(event.time));
  const logged = times.length ? (times.reduce((a, b) => Math.max(a, b)) - times.reduce((a, b) => Math.min(a, b))) / 1000 : 0;
  if (logged < open * 0.9) failures.push(`the network log covers ${Math.round(logged)} s of ${open}: the rest was not checked`);
  for (const host of asked) failures.push(`the page asked for ${host}`);
  if (lookups) failures.push(`the webview looked a host up, ${lookups} event(s)`);
  for (const [what, times] of outside) failures.push(`the webview connected outside the computer: ${what}, ${times} time(s)`);
  if (outside.size || lookups) failures.push(`what it asked for: ${[...new Set(log.events.flatMap((event) => hostAsked(event, names)))].join(', ')}`);
  console.log(`network-check: ${log.events.length} events in ${open} s, ${loopback} connection(s) to the computer itself`);
  if (refused.size) console.log(`network-check: refused, and no failure: ${[...refused].join(', ')}`);
}

/** `reg <verb>` on the policy that gives this executable's WebView2 its arguments. */
function reg(verb, ...rest) {
  const key = 'HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments';
  return spawnSync('reg', [verb, key, '/v', basename(command), ...rest], { encoding: 'utf8' });
}

/** Counts a connection to `address`, unless it is the loopback's. */
function count(what, address) {
  if (/^(127\.\d+\.\d+\.\d+|\[::1\])(:\d+)?$/.test(address)) {
    loopback += 1;
    reached.add(address);
  }
  else outside.set(what, (outside.get(what) ?? 0) + 1);
}

/** The host of a request that is not the application's own page's. */
function hostAsked(event, names) {
  if (names.get(event.type) !== 'URL_REQUEST_START_JOB' || !event.params?.url) return [];
  const { hostname } = new URL(event.params.url);
  return hostname.endsWith('.localhost') ? [] : [hostname];
}

/** The log, or null where its end is missing. */
function parse(text) {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/** The process id of the WebView2 browser that `pid` started. */
function webviewOf(pid) {
  const query = `(Get-CimInstance Win32_Process -Filter "ParentProcessId=${pid} AND Name='msedgewebview2.exe'").ProcessId`;
  return Number.parseInt(spawnSync('powershell', ['-NoProfile', '-Command', query], { encoding: 'utf8' }).stdout, 10);
}

/** Whether the process `pid` runs; false for none. */
function running(pid) {
  if (!(pid > 0)) return false;
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}
