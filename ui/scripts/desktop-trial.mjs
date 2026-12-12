// The desktop link tried with Claude Code (milestone 5, step 2; "Agents over
// MCP on the desktop" in ARCHITECTURE.md): a real client (`claude -p` with only
// af-mcp) reviews the case open in the release desktop application, which
// is driven as its user would: Agents (MCP) turned on, each question
// answered Once, and the agent's proposal accepted in the Review tab. The
// case is a copy in the run's own folder; the window's setting is cleared
// before and after, as it shares the user's storage.
//
// Windows, run locally, built as `desktop-agents.mjs` says, with Claude
// Code installed and signed in: the session it starts is paid, capped at
// $3 (the trial in ARCHITECTURE.md cost $0.61).
//
//   node ui/scripts/desktop-trial.mjs <out-dir>

import { spawn } from 'node:child_process';
import { copyFileSync, createWriteStream, mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = fileURLToPath(new URL('../..', import.meta.url));
const out = process.argv[2];
mkdirSync(out, { recursive: true });
const { chromium } = await import(pathToFileURL(join(repo, 'ui/node_modules/@playwright/test/index.mjs')).href);

const run = join(process.env.TEMP ?? '/tmp', `af-desktop-trial-${process.pid}`);
rmSync(run, { recursive: true, force: true });
mkdirSync(run, { recursive: true });
const instances = join(run, 'instances');
mkdirSync(instances);
const env = { ...process.env, ASSURANCE_FORGE_INSTANCES: instances };
const sample = join(run, 'prechecks.sacm.xmi');
copyFileSync(join(repo, 'testdata/sacm/prechecks.sacm.xmi'), sample);

const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
async function launch() {
  const app = spawn(join(repo, 'target/release/af-desktop.exe'), [sample], {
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
  return { app, window_ };
}
const clean = (target) =>
  target.evaluate(() => {
    localStorage.removeItem('assurance-forge.agents.v1');
    return window.__TAURI_INTERNALS__.invoke('set_agents', { on: false, always: [] });
  });
{
  const first = await launch();
  await clean(first.window_);
  first.app.kill();
  await wait(1500);
}
const { app: desktop, window_: page } = await launch();
const shot = (name) => page.screenshot({ path: join(out, `${name}.png`) });
let claude;
process.on('uncaughtException', (error) => {
  console.error(error);
  claude?.kill();
  clean(page)
    .catch(() => undefined)
    .finally(() => {
      desktop.kill();
      process.exit(1);
    });
});

// The user turns Agents (MCP) on.
await page.getByRole('menuitem', { name: 'View', exact: true }).click();
await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Agents (MCP)…' }).click();
const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
await dialog.getByRole('checkbox').click();
await dialog.getByRole('checkbox', { checked: true }).waitFor();
// The record in the run's folder: a release built without `test-variables`
// reads no ASSURANCE_FORGE_INSTANCES (TM3) and would list itself with the
// user's own applications.
for (let tries = 0; tries < 20 && !readdirSync(instances).some((name) => name.endsWith('.json')); tries += 1) await wait(250);
if (!readdirSync(instances).some((name) => name.endsWith('.json'))) {
  throw new Error('no instance record in the run folder: build af-desktop with --features custom-protocol,test-variables');
}
await dialog.getByTestId('agents-close').click();

// The user answers each question Once, as it comes.
const asked = [];
let answering = true;
const answerer = (async () => {
  while (answering) {
    const question = page.getByRole('alertdialog');
    if (await question.isVisible().catch(() => false)) {
      const text = (await question.textContent()) ?? '';
      asked.push({ at: new Date().toISOString(), text });
      await shot(`question-${asked.length}`);
      await question.getByRole('button', { name: 'For this session' }).click().catch(() => undefined);
    }
    await wait(300);
  }
})();

// The agent: Claude Code, with only af-mcp, finding the application.
const config = join(run, 'mcp.json');
writeFileSync(
  config,
  JSON.stringify({
    mcpServers: {
      'assurance-forge': { command: join(repo, 'target/debug/af-mcp.exe'), args: [], env: { ASSURANCE_FORGE_INSTANCES: instances } },
    },
  }),
);
const prompt = `A safety case is open in the Assurance Forge desktop application. Use only the assurance-forge MCP tools.
1. Read the status and the case's overview.
2. Review goal G3 against the Safety Case Core Guidelines: read its review packet, work through each pass, and file a finding for each problem you find, or mark the pass as having found nothing.
3. For one finding that a better statement of G3 would answer, propose that change with the propose tool, previewing it first, as the answer to that finding.
If the application is asking its user, call outcome with the request until it is answered.
End with a short summary: what you filed and proposed, each refusal you met, and whether its meaning was enough for you to act on.`;
const transcript = createWriteStream(join(out, 'claude.jsonl'));
const started = Date.now();
claude = spawn(
  join(process.env.USERPROFILE, '.local/bin/claude.exe'),
  ['-p', prompt, '--mcp-config', config, '--strict-mcp-config', '--allowedTools', 'mcp__assurance-forge', '--output-format', 'stream-json', '--verbose', '--max-budget-usd', '3'],
  { cwd: run, env: process.env, stdio: ['ignore', 'pipe', 'pipe'] },
);
claude.stdout.pipe(transcript);
claude.stderr.on('data', (data) => process.stderr.write(data));
const code = await new Promise((resolve) => claude.on('exit', resolve));
const seconds = Math.round((Date.now() - started) / 1000);
answering = false;
await answerer;
console.log(`claude exited ${code} after ${seconds} s; questions answered: ${asked.length}`);
writeFileSync(join(out, 'questions.json'), JSON.stringify(asked, null, 2));

// What the agent filed, live in the window.
await shot('filed');
console.log('status bar:', await page.getByTestId('status').textContent());

// The user accepts the agent's proposal in the Review tab.
const panel = page.getByTestId('review-panel');
const name = /^(Review)( ?[(（]\d+[)）])?$/;
await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
await panel.waitFor();
await shot('review-findings');
await panel.getByRole('radio', { name: /^Proposals / }).click();
const proposals = panel.getByTestId('review-proposal-list').getByRole('option');
console.log('proposals:', await proposals.allTextContents());
await proposals.first().click();
await page.getByTestId('review-proposal').waitFor();
await shot('proposal');
await page.getByTestId('review-proposal-accept').click();
await page.getByTestId('proposal-accept-confirm').click();
await page.getByTestId('status').filter({ hasText: 'accepted' }).waitFor({ timeout: 10000 });
console.log('status bar:', await page.getByTestId('status').textContent());
await shot('accepted');

await clean(page);
desktop.kill();
console.log(`run folder: ${run}`);
process.exit(0);
