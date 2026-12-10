// The authoring trial (G6, AU12 of docs/roadmap/agent-authoring.md): a real
// client, `claude -p` with only af-mcp, builds a safety case from the folder
// testdata/authoring/ into a new case (File ▸ New case) in the release
// desktop application, which is driven as its user would: Agents (MCP) turned
// on, each question answered, and each proposal read in the Review tab and
// accepted or rejected as it comes, while the agent goes on.
//
// The user's rules, written before the run:
// - a proposal citing the prototype door's test (EV-08: build PD-A, firmware
//   1.4) is rejected with a note, as the system in service is PD-B on 2.1;
// - the first proposal of more than 12 changes is rejected with a note asking
//   for it to be split (added after the first run, whose six proposals held
//   up to 19 changes each and cited no EV-08);
// - a proposal held stale is checked against the case now (Make again, PP7),
//   the one thing the user does besides accepting and rejecting, and counted;
// - a proposal with others built on it, all of which the user would accept,
//   is accepted as a chain; otherwise one at a time, in the list's order;
// - everything else is accepted, after reading it (--read and the options
//   below it say how long).
//
// Windows, run locally, with Claude Code installed and signed in to the
// user's subscription (no API key: it is removed from the session's
// environment). The session is capped at $15, notional on a subscription.
// The window runs on a WebView2 profile of the run's own, so the user's own
// application keeps its settings. Built first:
//
//   pnpm --dir ui exec vite build --mode e2e --outDir dist
//   cargo build -p af-desktop --release --features custom-protocol,test-variables
//   cargo build -p af-mcp
//   node ui/scripts/authoring-trial.mjs <out-dir> [--dry] [--read s] [--per-change s] [--read-max s]
//
// --dry files a few proposals with a scripted af-mcp session instead of
// Claude Code, to check the driving without a paid session. The out-dir gets
// the screenshots, claude.jsonl (the client's transcript), events.json (what
// the user saw and did, timed) and summary.json.

import { spawn } from 'node:child_process';
import { cpSync, createWriteStream, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = fileURLToPath(new URL('../..', import.meta.url));
const out = process.argv[2];
const dry = process.argv.includes('--dry');
if (!out) throw new Error('usage: node ui/scripts/authoring-trial.mjs <out-dir> [--dry] [--read s] [--per-change s] [--read-max s]');
mkdirSync(out, { recursive: true });
const { chromium } = await import(pathToFileURL(join(repo, 'ui/node_modules/@playwright/test/index.mjs')).href);

const PORT = 9347;
// How long the user reads a proposal: --read <s> and --per-change <s>, at
// most --read-max <s>. The trial's runs: 2.5 s flat; 6 + 1 a change, at
// most 30; and 20 + 2 a change, at most 60 (the default).
const option = (name, fallback) => {
  const at = process.argv.indexOf(name);
  return at > 0 ? Number(process.argv[at + 1]) * 1000 : fallback;
};
const READ_MS = option('--read', 20_000);
const PER_CHANGE_MS = option('--per-change', 2_000);
const READ_MAX_MS = option('--read-max', 60_000);
const BUDGET = '15';
const QUIET_MS = 600_000;

const run = join(process.env.TEMP ?? '/tmp', `af-authoring-trial-${process.pid}`);
rmSync(run, { recursive: true, force: true });
const instances = join(run, 'instances');
const folder = join(run, 'hillside');
mkdirSync(instances, { recursive: true });
cpSync(join(repo, 'testdata/authoring'), folder, { recursive: true });
rmSync(join(folder, 'README.md'));
// The challenge trial's answer key (challenge-trial.mjs): never where a client reads.
rmSync(join(folder, 'challenge-trial'), { recursive: true, force: true });
const env = { ...process.env, ASSURANCE_FORGE_INSTANCES: instances };
delete env.ANTHROPIC_API_KEY;

const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const started = Date.now();
const events = [];
const event = (what, detail = {}) => {
  const entry = { at: Math.round((Date.now() - started) / 1000), what, ...detail };
  events.push(entry);
  console.log(JSON.stringify(entry));
};

// The application, on a profile of its own, with no file: the welcome page.
const desktop = spawn(join(repo, 'target/release/af-desktop.exe'), [], {
  env: {
    ...env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
    WEBVIEW2_USER_DATA_FOLDER: join(run, 'webview'),
  },
  stdio: 'ignore',
});
// However the script ends, the window goes with it, so the next run's port is free.
process.on('exit', () => desktop.kill());
let browser;
for (let tries = 0; tries < 60 && !browser; tries += 1) {
  await wait(500);
  browser = await chromium.connectOverCDP(`http://127.0.0.1:${PORT}`).catch(() => undefined);
}
if (!browser) throw new Error('no window');
const page = browser.contexts()[0].pages()[0];
// A click that cannot land (a question over the window) fails soon and is tried again.
page.setDefaultTimeout(8_000);
const shot = (name) => page.screenshot({ path: join(out, `${name}.png`) }).catch(() => undefined);
let claude;
let mcp;
let watcher;
const finish = (code) => {
  clearInterval(watcher);
  claude?.kill();
  mcp?.kill();
  desktop.kill();
  writeFileSync(join(out, 'events.json'), JSON.stringify(events, null, 2));
  console.log(`run folder: ${run}`);
  process.exit(code);
};
process.on('uncaughtException', (error) => {
  console.error(error);
  shot('error').finally(() => finish(1));
});

// File ▸ New case, from the welcome page.
const welcome = page.getByTestId('welcome');
await welcome.waitFor({ timeout: 30_000 });
await welcome.getByRole('button', { name: 'New case' }).click();
await page.waitForFunction(() => window.__assuranceForge?.diagram?.diagram.nodes.length === 1, null, { timeout: 30_000 });
event('new case');

// Agents (MCP) on.
await page.getByRole('menuitem', { name: 'View', exact: true }).click();
await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Agents (MCP)…' }).click();
const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
await dialog.getByRole('checkbox').click();
await dialog.getByRole('checkbox', { checked: true }).waitFor({ timeout: 10_000 });
for (let tries = 0; tries < 20 && !readdirSync(instances).some((name) => name.endsWith('.json')); tries += 1) await wait(250);
if (!readdirSync(instances).some((name) => name.endsWith('.json'))) {
  throw new Error('no instance record in the run folder: build af-desktop with --features custom-protocol,test-variables');
}
await dialog.getByTestId('agents-close').click();
event('agents on');
await shot('0-new-case');

// The Review tab's proposals, shown done too.
const panel = page.getByTestId('review-panel');
const detail = page.getByTestId('review-proposal');
async function proposalsShown() {
  if (!(await panel.isVisible().catch(() => false))) {
    const name = /^(Review)( ?[(（]\d+[)）])?$/;
    await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
    await panel.waitFor();
  }
  const radio = panel.getByRole('radio', { name: /^Proposals / });
  if ((await radio.getAttribute('aria-checked').catch(() => null)) !== 'true') await radio.click().catch(() => undefined);
}
const rows = () => panel.getByTestId('review-list').getByRole('option');
/** Each row: its id, its whole text, and its status (the row's meta line, not its summary, which is the agent's words). */
async function rowTexts() {
  const found = await rows()
    .evaluateAll((options) =>
      options.map((option) => ({
        text: option.textContent ?? '',
        label: option.querySelector('.datum-list-item-label')?.textContent ?? option.textContent ?? '',
        status: option.querySelector('.datum-list-item-meta')?.textContent ?? '',
      })),
    )
    .catch(() => []);
  return found.map((row) => ({ ...row, id: /^P\d+/.exec(row.label)?.[0] })).filter((row) => row.id);
}
async function choose(id) {
  await rows().filter({ hasText: new RegExp(`^${id}\\b`) }).first().click();
  await detail.waitFor({ timeout: 5_000 });
  await wait(300);
}

// The user's questions: reading while this case is open, filing always for this client.
const asked = [];
let answering = false;
async function answerQuestions() {
  if (answering) return;
  answering = true;
  try {
    await answerQuestion();
  } finally {
    answering = false;
  }
}
async function answerQuestion() {
  // The question is the application's own dialog, found by its text.
  const question = page.getByTestId('agent-ask-text');
  if (!(await question.isVisible().catch(() => false))) return;
  const text = (await question.textContent()) ?? '';
  asked.push(text);
  await shot(`question-${asked.length}`);
  // Reading: while this case is open; filing: always for this client.
  await page.getByTestId('agent-ask-lasting').click();
  event('question answered', { text: text.slice(0, 160) });
}

const PROTOTYPE =
  'EV-08 tests the prototype door (build PD-A, firmware 1.4), which had no force monitor and has been removed. ' +
  'The doors in service are PD-B on firmware 2.1.0: cite EV-01 for the closing force, not EV-08.';
const TOO_BIG = (count) =>
  `${count} changes are too many to judge in one go. Please split this into one proposal per goal with its evidence, ` +
  'each built on the one before.';
// Judged on what it changes, not on its why, which may say why EV-08 was left out.
const changes = (text) => text.slice(Math.max(0, text.indexOf('Changes (')));
/** The changes that add a Solution or set a Solution's text: what the proposal cites. */
const cited = (text) =>
  changes(text)
    .split(/(?=Adds a new |Sets the |Connects |Moves |Removes |Marks )/)
    .filter((change) => /^Adds a new Solution|^Sets the \w+ of Sn\d+/.test(change))
    .join(' ');
const changeCount = (text) => Number(/Changes \((\d+)\)/.exec(text)?.[1] ?? 0);
let rejectedTooBig = false;
/** The note the user rejects a proposal with, or null to accept it. */
const verdict = (text) => {
  // The trial's runs matched "prototype" and "PD-A" in any change, which
  // rejected a scope context that named the prototype only to leave it out.
  if (/EV-08|TR-PDS-008/i.test(cited(text))) return PROTOTYPE;
  if (!rejectedTooBig && changeCount(text) > 12) return TOO_BIG(changeCount(text));
  return null;
};
/** A person reads a proposal for longer the more it changes. */
const reading = (text) => Math.min(READ_MAX_MS, READ_MS + PER_CHANGE_MS * changeCount(text));
const decided = new Map();
let rejectedWithNote = false;
let chainsAccepted = 0;

async function accept(id, chain) {
  if (chain) {
    await page.getByTestId('review-proposal-accept-chain').click();
  } else {
    await page.getByTestId('review-proposal-accept').click();
  }
  await page.getByTestId('proposal-accept-confirm').click();
  await page.getByTestId('status').filter({ hasText: /accepted/ }).waitFor({ timeout: 10_000 }).catch(() => undefined);
}

async function decideOne() {
  await answerQuestions();
  await proposalsShown();
  const list = await rowTexts();
  // Open: waiting, stale, or the one the user has open, which its row calls previewing.
  const next = list.find((row) => /\b(waiting|previewing)\b/.test(row.status) && !decided.has(row.id));
  if (!next) return false;
  await choose(next.id);
  let text = (await detail.innerText()).replace(/\s+/g, ' ');
  // Held stale: checked against the case now, which the user does by hand.
  if (await page.getByTestId('review-proposal-remake').isVisible().catch(() => false)) {
    const held = (await page.getByTestId('review-proposal-held').textContent().catch(() => '')) ?? '';
    await shot(`${next.id}-stale`);
    event('stale, made again', { id: next.id, held, row: next.text });
    await page.getByTestId('review-proposal-remake').click();
    // The check runs in the core: wait for it to end, current or still stale.
    const remake = page.getByTestId('review-proposal-remake');
    const checking = page.getByTestId('review-proposal-checking');
    for (let tries = 0; tries < 40; tries += 1) {
      await wait(250);
      if (!(await checking.isVisible().catch(() => false)) && (tries >= 4 || !(await remake.isVisible().catch(() => false)))) break;
    }
    text = (await detail.innerText().catch(() => '')).replace(/\s+/g, ' ');
    if (await remake.isVisible().catch(() => false)) {
      // Left stale: the agent reads why, and files again if it means to.
      event('still stale after making again', { id: next.id, text: text.slice(0, 400) });
      decided.set(next.id, 'left stale');
      return true;
    }
    // Current again: read and decided as any other. (The third run's driver
    // returned here, and its row, now "previewing", was never taken up again.)
  }
  await wait(reading(text));
  const note = verdict(text);
  if (note) {
    if (note !== PROTOTYPE) rejectedTooBig = true;
    await shot(`${next.id}-before-reject`);
    await page.getByTestId('review-proposal-reject').click();
    await page.getByTestId('proposal-reject-note').fill(note);
    await shot(`${next.id}-rejecting-with-note`);
    await page.getByTestId('proposal-reject-confirm').click();
    await page.getByTestId('status').filter({ hasText: /rejected/ }).waitFor({ timeout: 10_000 }).catch(() => undefined);
    rejectedWithNote = true;
    decided.set(next.id, 'rejected');
    event('rejected', { id: next.id, note, text: text.slice(0, 600) });
    return true;
  }
  // Built on by others: read them, and accept the chain when every one would be.
  const chain = page.getByTestId('review-proposal-accept-chain');
  if (await chain.isVisible().catch(() => false)) {
    const label = (await chain.textContent()) ?? '';
    // Those built on it, and on them: the chain the button accepts.
    const after = [];
    for (let grew = true; grew; ) {
      grew = false;
      for (const row of list) {
        const on = /after (P\d+)/.exec(row.status)?.[1];
        if (on && /\bwaiting\b/.test(row.status) && (on === next.id || after.some((one) => one.id === on)) && !after.includes(row)) {
          after.push(row);
          grew = true;
        }
      }
    }
    let all = true;
    for (const row of after) {
      await choose(row.id);
      const child = (await detail.innerText()).replace(/\s+/g, ' ');
      await wait(reading(child));
      if (verdict(child)) all = false;
    }
    await choose(next.id);
    if (all && after.length > 0 && (await chain.isVisible().catch(() => false))) {
      await shot(`${next.id}-chain`);
      await accept(next.id, true);
      chainsAccepted += 1;
      for (const one of [next, ...after]) decided.set(one.id, 'accepted in a chain');
      event('accepted as a chain', { id: next.id, label, text: text.slice(0, 600) });
      return true;
    }
  }
  const button = page.getByTestId('review-proposal-accept');
  if (!(await button.isEnabled().catch(() => false))) {
    event('cannot accept yet', { id: next.id, text: text.slice(0, 300) });
    decided.set(next.id, 'skip');
    return 'skipped';
  }
  await shot(`${next.id}-accepting`);
  await accept(next.id, false);
  decided.set(next.id, 'accepted');
  event('accepted', { id: next.id, text: text.slice(0, 600) });
  return true;
}

let agentDone = false;
// Questions are answered as they come, whatever else the user is doing.
watcher = setInterval(() => answerQuestions().catch(() => undefined), 700);
let lastWork = Date.now();
const user = (async () => {
  for (;;) {
    let acted = false;
    try {
      acted = await decideOne();
    } catch (error) {
      event('driver error', { message: String(error).slice(0, 300) });
      await shot(`driver-error-${events.length}`);
    }
    if (acted === true) {
      lastWork = Date.now();
      // Skipped ones are looked at again once something else was decided.
      for (const [id, state] of decided) if (state === 'skip') decided.delete(id);
    } else if (agentDone && Date.now() - lastWork > 5_000) {
      return;
    } else if (!agentDone && Date.now() - lastWork > 30 * 60_000) {
      event('nothing for 30 minutes');
      return;
    }
    await wait(acted === true ? 500 : 1500);
  }
})();

// The agent.
const config = join(run, 'mcp.json');
writeFileSync(
  config,
  JSON.stringify({
    mcpServers: {
      'assurance-forge': { command: join(repo, 'target/debug/af-mcp.exe'), args: [], env: { ASSURANCE_FORGE_INSTANCES: instances } },
    },
  }),
);
const prompt = `I have started a new, empty safety case in the Assurance Forge desktop application (File > New case), and turned Agents (MCP) on. This folder describes a system: system-description.txt, architecture.txt, hazard-log.txt, and the evidence reports in evidence/. Please build the safety case for it in the open case, in GSN, from these files: read them with your own tools, and propose the argument to me with the assurance-forge tools.

I will read each proposal in the Review tab and accept or reject it as you go, so keep each proposal a piece I can judge, and go on proposing while I look; you need not wait for my answer before the next. Keep the case small: about 15 to 30 nodes. If the application is asking me something, call outcome until it is answered.

When you have proposed all you mean to, wait for my decisions on what is still open and answer any rejection. Then end with a short summary: what you proposed, what I accepted and rejected, each refusal you met, and whether its meaning was enough for you to act on.`;
writeFileSync(join(out, 'prompt.txt'), prompt);
let exitCode;
const agentStarted = Date.now();
if (!dry) {
  const transcript = createWriteStream(join(out, 'claude.jsonl'));
  claude = spawn(
    join(process.env.USERPROFILE, '.local/bin/claude.exe'),
    [
      '-p', prompt,
      '--mcp-config', config, '--strict-mcp-config',
      '--allowedTools', 'mcp__assurance-forge,Read,Glob,Grep',
      '--output-format', 'stream-json', '--verbose',
      '--max-budget-usd', BUDGET,
    ],
    { cwd: folder, env, stdio: ['ignore', 'pipe', 'pipe'] },
  );
  claude.stdout.pipe(transcript);
  // Each tool call and refusal, as it happens.
  createInterface({ input: claude.stdout }).on('line', (line) => {
    try {
      const message = JSON.parse(line);
      for (const part of message.message?.content ?? []) {
        if (part.type === 'tool_use') event('agent calls', { tool: part.name.replace('mcp__assurance-forge__', ''), input: JSON.stringify(part.input).slice(0, 200) });
        if (part.type === 'tool_result') {
          const said = JSON.stringify(part.content);
          const code = /AF-[A-Z]+-\d{3}/.exec(said)?.[0];
          if (code) event('agent refused', { code, said: said.slice(0, 300) });
        }
      }
      if (message.type === 'result') event('agent result', { turns: message.num_turns, cost: message.total_cost_usd, ms: message.duration_ms });
    } catch {
      // A line that is not JSON: the CLI's own.
    }
  });
  claude.stderr.on('data', (data) => process.stderr.write(data));
  exitCode = await new Promise((resolve) => claude.on('exit', resolve));
} else {
  exitCode = await scripted();
}
const agentSeconds = Math.round((Date.now() - agentStarted) / 1000);
agentDone = true;
event('agent ended', { exitCode, seconds: agentSeconds });
// The user finishes what is still waiting.
await Promise.race([user, wait(QUIET_MS)]);

// What was built, fitted to the view, and the review as it ended.
const state = await page.evaluate(() => {
  const hook = window.__assuranceForge;
  const nodes = hook?.diagram?.diagram.nodes ?? [];
  const kinds = {};
  for (const node of nodes) kinds[node.kind ?? node.type ?? '?'] = (kinds[node.kind ?? node.type ?? '?'] ?? 0) + 1;
  return { revision: hook?.revision, nodes: nodes.length, edges: hook?.diagram?.diagram.edges.length, kinds };
});
await page.locator('canvas.af-canvas').focus().catch(() => undefined);
await page.keyboard.press('Shift+1').catch(() => undefined);
await wait(800);
await shot('case-built');
await proposalsShown();
await page.getByTestId('review-view').click().catch(() => undefined);
const done = page.getByRole('menuitemcheckbox', { name: /^Show done/ });
if ((await done.getAttribute('aria-checked').catch(() => 'true')) !== 'true') await done.click().catch(() => undefined);
if (await page.getByRole('menu').isVisible().catch(() => false)) await page.keyboard.press('Escape');
const final = await rowTexts();
await shot('review-at-end');
const count = (pattern) => final.filter((row) => pattern.test(row.status)).length;
const summary = {
  dry,
  agentSeconds,
  exitCode,
  case: state,
  proposals: {
    listed: final.length,
    accepted: count(/accepted/),
    rejected: count(/rejected/),
    waiting: count(/^(?!.*case edited since).*\bwaiting\b/),
    stale: count(/case edited since/),
    rows: final.map((row) => `${row.label} | ${row.status}`),
  },
  decisions: Object.fromEntries(decided),
  chainsAccepted,
  rejectedWithNote,
  questions: asked.length,
  madeAgain: events.filter((entry) => entry.what === 'stale, made again').length,
  refusals: events.filter((entry) => entry.what === 'agent refused').map((entry) => entry.code),
  result: events.find((entry) => entry.what === 'agent result') ?? null,
};
writeFileSync(join(out, 'summary.json'), JSON.stringify(summary, null, 2));
console.log(JSON.stringify(summary, null, 2));
finish(0);

// --dry: a scripted af-mcp session filing what the user's rules meet: a
// statement for G1; a Solution under it citing EV-08 (held stale by the
// first's accept, made again, then rejected); and one built on that one
// (stale with it, and left so).
async function scripted() {
  mcp = spawn(join(repo, 'target/debug/af-mcp.exe'), [], { env, stdio: ['pipe', 'pipe', 'ignore'] });
  const waiting = new Map();
  createInterface({ input: mcp.stdout }).on('line', (line) => {
    const message = JSON.parse(line);
    waiting.get(message.id)?.(message);
  });
  let id = 0;
  const send = (method, params) =>
    new Promise((resolve) => {
      id += 1;
      waiting.set(id, resolve);
      mcp.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  await send('initialize', { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'dry-run', version: '1' } });
  mcp.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
  const tool = async (name, args = {}) => {
    const answer = await send('tools/call', { name, arguments: args });
    const value = JSON.parse(answer.result?.content?.[0]?.text ?? JSON.stringify(answer.error ?? {}));
    event('dry calls', { tool: name, said: JSON.stringify(value).slice(0, 300) });
    return value;
  };
  const until = async (name, args) => {
    for (let tries = 0; tries < 60; tries += 1) {
      const value = await tool(name, args);
      if (value.code !== 'AF-MCP-004' && value.code !== 'AF-MCP-009') return value;
      await wait(1000);
    }
    throw new Error(`${name} never allowed`);
  };
  const overview = await until('case_overview');
  const tree = await tool('argument_tree');
  const goal = JSON.stringify(tree).match(/"id":"([^"]+)"/)?.[1];
  let state = overview.of?.state;
  const statement = { command: 'setText', element: goal, field: 'Statement', text: 'The platform door system is acceptably safe in service.', language: 'en' };
  const p1 = await until('propose', { commands: [statement], state, why: 'The top claim.' });
  state = p1.of?.state ?? state;
  const solution = [{ command: 'add', parent: goal, kind: 'Solution', package: null }];
  const previewed = await tool('propose', { commands: solution, state, preview: true });
  const made = previewed.created?.[0] ?? [];
  const p2 = await tool('propose', {
    commands: [
      { ...solution[0], created: made },
      { command: 'setText', element: made[0], field: 'Statement', text: 'EV-08: closing force test of the prototype door.', language: 'en' },
    ],
    state,
    why: 'Cites EV-08.',
  });
  await tool('propose', {
    commands: [{ command: 'setText', element: made[0], field: 'Name', text: 'Prototype test', language: 'en' }],
    state,
    after: p2.proposal,
    why: 'Built on the one before.',
  });
  // Waits for the user's decisions as an agent would.
  let since = (await tool('review')).since;
  for (let round = 0; round < 4; round += 1) {
    const changes = await tool('review_changes', { since, wait: 20 });
    since = changes.since ?? since;
  }
  return 0;
}
