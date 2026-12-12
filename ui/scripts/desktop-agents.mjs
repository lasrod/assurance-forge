// Drives the real desktop application and a real af-mcp together
// (milestone 5, step 2; DL6 to DL8, DL15): Agents (MCP) turned on in the window, the
// user's questions answered there, and an agent's finding arriving live.
// The application's records go to a folder of the run's own (the
// `test-variables` feature reads ASSURANCE_FORGE_INSTANCES in a release
// build; TM3); the setting
// is turned off and cleared at the end, as the window shares the user's
// storage.
//
// Windows, run locally (CI has no window to drive), with the release
// application and af-mcp built first:
//
//   pnpm --dir ui build
//   cargo build -p af-desktop --release --features custom-protocol,test-variables
//   cargo build -p af-mcp
//   node ui/scripts/desktop-agents.mjs <screenshots folder>

import { spawn } from 'node:child_process';
import { copyFileSync, mkdirSync, readdirSync, rmSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = fileURLToPath(new URL('../..', import.meta.url));
const out = process.argv[2];
const { chromium } = await import(pathToFileURL(join(repo, 'ui/node_modules/@playwright/test/index.mjs')).href);

const instances = join(process.env.TEMP ?? '/tmp', `af-desktop-agents-${process.pid}`);
rmSync(instances, { recursive: true, force: true });
mkdirSync(instances, { recursive: true });
const env = { ...process.env, ASSURANCE_FORGE_INSTANCES: instances };

// A copy of the sample, so the recovery copy of a run lands in the run's folder.
const sample = join(instances, 'prechecks.sacm.xmi');
copyFileSync(join(repo, 'testdata/sacm/prechecks.sacm.xmi'), sample);
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
async function launch() {
  const process_ = spawn(join(repo, 'target/release/af-desktop.exe'), [sample], {
    env: { ...env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=9333' },
    stdio: 'ignore',
  });
  let connected;
  for (let tries = 0; tries < 60 && !connected; tries += 1) {
    await wait(500);
    connected = await chromium.connectOverCDP('http://127.0.0.1:9333').catch(() => undefined);
  }
  if (!connected) throw new Error('no window');
  const window_ = connected.contexts()[0].pages()[0];
  await window_.getByText('Unintended braking is mitigated.').first().waitFor({ timeout: 20000 });
  return { process_, window_ };
}
// The window shares the user's storage: start from nothing kept, in a
// first run of the application, and leave nothing kept, off.
const clean = (target) =>
  target.evaluate(() => {
    localStorage.removeItem('assurance-forge.agents.v1');
    return window.__TAURI_INTERNALS__.invoke('set_agents', { on: false, always: [] });
  });
{
  const first = await launch();
  await clean(first.window_);
  first.process_.kill();
  await wait(1500);
}
const { process_: desktop, window_: page } = await launch();
const shot = (name) => page.screenshot({ path: join(out, `${name}.png`) });
const reset = () => clean(page);
process.on('uncaughtException', (error) => {
  console.error(error);
  reset()
    .catch(() => undefined)
    .finally(() => {
      desktop.kill();
      process.exit(1);
    });
});

// Agents (MCP) on, in the window.
await page.getByRole('menuitem', { name: 'View', exact: true }).click();
await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Agents (MCP)…' }).click();
const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
await dialog.waitFor({ timeout: 5000 }).catch(async (error) => {
  await shot('0-no-dialog');
  console.log('agents:', JSON.stringify(await page.evaluate(() => window.__TAURI_INTERNALS__.invoke('agents').then((v) => v, (e) => `error ${e}`))));
  throw error;
});
await dialog.getByRole('checkbox').click();
// On, and the link started: the line under the box says only a failure (DAg3).
await dialog.getByRole('checkbox', { checked: true }).waitFor({ timeout: 10000 }).catch(async (error) => {
  await shot('0-not-on');
  throw error;
});
// The record in the run's folder: a release built without `test-variables`
// reads no ASSURANCE_FORGE_INSTANCES (TM3) and would list itself with the
// user's own applications.
for (let tries = 0; tries < 20 && !readdirSync(instances).some((name) => name.endsWith('.json')); tries += 1) await wait(250);
if (!readdirSync(instances).some((name) => name.endsWith('.json'))) {
  throw new Error('no instance record in the run folder: build af-desktop with --features custom-protocol,test-variables');
}
if ((await dialog.getByTestId('agents-state').textContent()).trim() !== '') {
  await shot('0-not-on');
  throw new Error(`state: ${await dialog.getByTestId('agents-state').textContent()}`);
}
await shot('1-agents-on');
await dialog.getByTestId('agents-close').click();

// A real af-mcp, finding the application at each call.
const mcp = spawn(join(repo, 'target/debug/af-mcp.exe'), [], { env, stdio: ['pipe', 'pipe', 'ignore'] });
const lines = createInterface({ input: mcp.stdout });
const waiting = new Map();
lines.on('line', (line) => {
  const message = JSON.parse(line);
  waiting.get(message.id)?.(message);
});
let next = 0;
const send = (method, params) =>
  new Promise((resolve) => {
    next += 1;
    waiting.set(next, resolve);
    mcp.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id: next, method, params })}\n`);
  });
await send('initialize', { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'claude-code', title: 'Claude Code', version: '2' } });
mcp.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
const tool = async (name, args = {}) => {
  const answer = await send('tools/call', { name, arguments: args });
  return JSON.parse(answer.result.content[0].text);
};
const log = [];
const note = (what, value) => { log.push(`${what}: ${JSON.stringify(value).slice(0, 220)}`); console.log(log.at(-1)); };

note('status before', await tool('status'));
const asked = await tool('case_overview');
note('case_overview, not granted', asked);
const question = page.getByRole('alertdialog');
await question.waitFor();
await shot('2-asked-to-read');
await question.getByRole('button', { name: 'For this session' }).click();
note('outcome', await tool('outcome', { request: asked.arguments[0] }));
const overview = await tool('case_overview');
note('case_overview, granted', overview.of);
note('status after', await tool('status'));
const packet = await tool('review_packet', { node: 'G3' });
const pass = packet.packet.passes[0];
const finding = { packet: packet.packet_ref, pass: pass.id, guidelines: [pass.guideline_ids[0]], problem: 'The claim names no bound for “acceptably”.' };
const filing = await tool('file_finding', finding);
note('file_finding, not allowed', filing);
await question.waitFor();
await shot('3-asked-to-file');
await question.getByRole('button', { name: 'Always for this client' }).click();
note('file_finding, allowed', await tool('file_finding', finding));
await page.getByTestId('status').filter({ hasText: 'filed' }).waitFor({ timeout: 10000 });
note('status bar', await page.getByTestId('status').textContent());
note('agent named', await page.getByTestId('agent-connected').textContent());
await shot('4-filed-live');
await page.getByTestId('agent-connected').getByRole('button').click();
await dialog.waitFor();
await shot('5-agents-listed');

// A question waiting when the case closes goes with it, without a click.
await dialog.getByTestId('agents-close').click();
const other = spawn(join(repo, 'target/debug/af-mcp.exe'), [], { env, stdio: ['pipe', 'pipe', 'ignore'] });
const otherLines = createInterface({ input: other.stdout });
const otherWaiting = new Map();
otherLines.on('line', (line) => {
  const message = JSON.parse(line);
  otherWaiting.get(message.id)?.(message);
});
let otherNext = 0;
const otherSend = (method, params) =>
  new Promise((resolve) => {
    otherNext += 1;
    otherWaiting.set(otherNext, resolve);
    other.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id: otherNext, method, params })}\n`);
  });
await otherSend('initialize', { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'Codex', version: '1' } });
other.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
const otherAsked = await otherSend('tools/call', { name: 'case_overview', arguments: {} });
note('Codex case_overview', JSON.parse(otherAsked.result.content[0].text).code);
await page.getByRole('alertdialog').filter({ hasText: 'Codex' }).waitFor();
await page.evaluate(() => window.__TAURI_INTERNALS__.invoke('close'));
await page.getByRole('alertdialog').waitFor({ state: 'detached', timeout: 5000 });
note('question after close', await page.getByRole('alertdialog').count());
other.kill();

// Leave the user's application as it was: off, nothing kept.
await page.getByRole('menuitem', { name: 'View', exact: true }).click();
await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Agents (MCP)…' }).click();
await dialog.getByRole('checkbox').click();
await dialog.getByRole('checkbox', { checked: false }).waitFor();
await reset();
note('records after off', (await import('node:fs')).readdirSync(instances));
mcp.kill();
desktop.kill();
console.log(log.join('\n'));
process.exit(0);
