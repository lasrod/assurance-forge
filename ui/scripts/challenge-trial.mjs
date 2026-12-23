// The challenge trial (CR13, G6 of docs/roadmap/challenge-round.md): a real
// client challenges a case built from the authoring fixture (testdata/authoring/),
// with defects planted in a copy, in the release desktop application driven
// as its user would; and again with the setting at While it builds, a fresh
// client challenging while another builds. Modelled on authoring-trial.mjs,
// whose mechanics it shares: `claude -p` with only af-mcp (--mcp-config,
// --strict-mcp-config), af-mcp's debug build, the window driven over
// WebView2's debugging port on a profile of the run's own.
//
// The stages, each to its own folder of <out-dir>, each run alone or all in turn:
//
//   build      A fresh client builds the case with the build_case prompt, the
//              setting at When I ask; the user's rules are the authoring
//              trial's (reject a proposal citing EV-08, and the first of more
//              than 12 changes, each with a note; accept the rest after
//              reading it). Saved as <out-dir>/built.sacm. Paid.
//   plant      The defects of testdata/authoring/challenge-trial/planted-defects.json
//              (written first: its .md says them in words) found in the built
//              case and proposed by a scripted af-mcp session, each accepted;
//              saved as <out-dir>/planted.sacm, with what was planted where in
//              <out-dir>/plant/planted.json. No model.
//   challenge  The planted case opened, Ask an agent to challenge… on the top
//              goal and everything under it, and a fresh client with the
//              Claude Code plugin's challenge skill asked to challenge the
//              request (When I ask). Paid.
//   while      A new case, the setting at While it builds: a fresh client builds
//              it as in build, and fresh clients with the challenge skill
//              challenge the nodes accepted so far, round after round, while it
//              builds, and once more when it has ended. Nothing is planted;
//              every finding is for the user to judge. Paid.
//   score      Each stage's findings against the key, the plants placed in the
//              planted case as af-mcp reads it: <stage>/score.md and
//              score.json; --judged <file> takes the maintainer's judgements
//              ({ "challenge": { "defects": {"D3": "found"}, "findings": {"F7": "real"} }, "while": {...} }).
//   judge-pack For the two AI judges (CR13 as amended on 10 December 2026):
//              <out-dir>/judging/BRIEF.md and a GSN outline of each case, read
//              by af-mcp from the saved file. No model: the maintainer starts
//              each judge in a fresh context with the brief.
//   judge-merge The judges' judge-A.json and judge-B.json as one: their
//              agreement (judging/agreement.json), a judgement file of what
//              they agree on (judging/suggested.json) and what the maintainer
//              checks (judging/spot-check.md), who saves judging/judged.json
//              and runs score --judged with it.
//   report     report.json made again from the files the stages wrote, for a
//              run whose report was lost. No model.
//
// `all` runs build to score and judge-pack. Each run of the script merges
// what it ran into <out-dir>/report.json: a stage run alone keeps the others'.
//
// Measured, as CR13 says: the defects found and missed, each other finding for
// the user to judge as real, refuted or a duplicate, what/where/why given
// (problem and repair), turns, time and cost (the CLI's usage, notional on a
// subscription), and the refusals met.
//
// Windows, run locally, with Claude Code installed and signed in to the
// user's subscription (no API key: it is removed from the sessions'
// environment). Built first:
//
//   pnpm --dir ui exec vite build --mode e2e --outDir dist
//   cargo build -p af-desktop --release --features custom-protocol,test-variables
//   cargo build -p af-mcp
//   cargo xtask distribution target/debug/af-mcp
//   node ui/scripts/challenge-trial.mjs <out-dir> [build|plant|challenge|while|score|judge-pack|judge-merge|report|all] [--dry-run]
//        [--judged <file>] [--read s] [--per-change s] [--read-max s] [--minutes m] [--rounds n]
//
// --dry-run calls no model: each client is a scripted af-mcp session instead
// (a builder proposing a case of the shape the authoring trial built, a
// challenger filing two findings and a mark), and the checks before a real
// run are made: the fixture and the key, the builds and their age, the
// plugin, Claude Code and its sign-in. The answer key is never copied where a
// client reads: only the fixture's sources are.

import { execFileSync, spawn } from 'node:child_process';
import { copyFileSync, cpSync, createWriteStream, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { brief, mergeJudges, outline, spotCheck } from './challenge-judging.mjs';
import { mergeReport, sessions, stagesFromFiles } from './challenge-report.mjs';
import { choosePlants, consecutive, fill, markdown, recordPlant, renumber, score, treeOf } from './challenge-score.mjs';

const repo = fileURLToPath(new URL('../..', import.meta.url));
const STAGES = ['build', 'plant', 'challenge', 'while', 'score', 'judge-pack'];
const ALONE = ['judge-merge', 'report'];
/** The stages that start no application and call no model. */
const OFFLINE = ['score', 'judge-pack', 'judge-merge', 'report'];
const args = process.argv.slice(2);
const out = args[0];
const stage = args[1] === undefined || args[1].startsWith('--') ? 'all' : args[1];
const dry = args.includes('--dry-run');
const option = (name, fallback) => {
  const at = args.indexOf(name);
  return at > 0 ? args[at + 1] : fallback;
};
// A stage misspelled must not run them all, paid ones among them, in the out-dir.
if (!out || out.startsWith('--') || ![...STAGES, ...ALONE, 'all'].includes(stage)) {
  throw new Error('usage: node ui/scripts/challenge-trial.mjs <out-dir> [build|plant|challenge|while|score|judge-pack|judge-merge|report|all] [--dry-run] [--judged <file>] [--read s] [--per-change s] [--read-max s] [--minutes m] [--rounds n]');
}
mkdirSync(out, { recursive: true });

const FIXTURE = join(repo, 'testdata/authoring');
const KEY = join(FIXTURE, 'challenge-trial/planted-defects.json');
// What a client may read: the fixture's sources, never its README or the key.
const SOURCES = ['system-description.txt', 'architecture.txt', 'hazard-log.txt', 'evidence'];
const DESKTOP = join(repo, 'target/release/af-desktop.exe');
const MCP = join(repo, 'target/debug/af-mcp.exe');
const PLUGIN = join(repo, 'target/distribution/claude-code/plugins/assurance-forge');
const CLAUDE = join(process.env.USERPROFILE ?? '', '.local/bin/claude.exe');
const PORT = 9347;
// How long the user reads a proposal, as the authoring trial's default: 20 s
// and 2 s a change, at most 60 s; a dry run reads for half a second.
const seconds = (name, fallback) => Number(option(name, fallback)) * 1000;
const READ_MS = dry ? 500 : seconds('--read', 20);
const PER_CHANGE_MS = dry ? 0 : seconds('--per-change', 2);
const READ_MAX_MS = dry ? 500 : seconds('--read-max', 60);
const SESSION_MS = Number(option('--minutes', 60)) * 60_000;
const ROUNDS = Number(option('--rounds', 4));
// Notional on a subscription; each session is capped, near twice what the
// authoring trial and the live review spent ($3.12 a build, $0.25 a challenger).
const BUDGET = { build: '8', challenge: '12', round: '4' };
const key = JSON.parse(readFileSync(KEY, 'utf8'));

const env = { ...process.env };
delete env.ANTHROPIC_API_KEY;
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const run = join(process.env.TEMP ?? '/tmp', `af-challenge-trial-${process.pid}`);
rmSync(run, { recursive: true, force: true });
mkdirSync(run, { recursive: true });
const { chromium } = await import(pathToFileURL(join(repo, 'ui/node_modules/@playwright/test/index.mjs')).href);

// A new case as File ▸ New case makes it (W51): one Goal, G1, saying nothing
// yet. Opened from a file so that File ▸ Save writes it without a dialog.
const NEW_CASE = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case_new">
  <name content="New assurance case" />
  <argumentPackage xmi:id="package_main">
    <name content="Main argument" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="goal_top">
      <name />
      <taggedValue xmi:id="tagged_value_top">
        <content>
          <value content="G1" />
        </content>
        <key>
          <value content="assuranceForge.gsn.identifier" />
        </key>
      </taggedValue>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>
`;

// ---------------------------------------------------------------- the checks

const checks = [];
const check = (what, ok, detail = '') => {
  checks.push({ what, ok, detail });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}${detail ? `: ${detail}` : ''}`);
  return ok;
};
const newest = (paths) => {
  try {
    return Number(execFileSync('git', ['-C', repo, 'log', '-1', '--format=%ct', '--', ...paths], { encoding: 'utf8' }).trim()) * 1000;
  } catch {
    return 0;
  }
};
function preflight(stages) {
  for (const source of SOURCES) check(`fixture has ${source}`, existsSync(join(FIXTURE, source)));
  const reports = readdirSync(join(FIXTURE, 'evidence'));
  const log = readFileSync(join(FIXTURE, 'hazard-log.txt'), 'utf8');
  const named = JSON.stringify(key.defects);
  const unknown = [...new Set(named.match(/EV-0\d/g))].filter((ev) => ev !== 'EV-09' && !reports.some((file) => file.startsWith(ev)));
  check('the key names only reports the fixture has (EV-09 is planned)', unknown.length === 0, unknown.join(', '));
  check('the fixture says EV-09 is planned, as D5 plants it', /planned EV-09/.test(log));
  check(`the key plants ${key.planted} of ${key.defects.length}`, key.defects.filter((one) => !one.spare).length === key.planted);
  const copy = sources(join(run, 'check'));
  const leaked = readdirSync(copy, { recursive: true }).filter((file) => /challenge-trial|planted|README/i.test(String(file)));
  check('the folder a client reads holds no key', leaked.length === 0, leaked.join(', '));
  const built = (file, from) => existsSync(file) && statSync(file).mtimeMs > newest(from);
  if (stages.some((one) => !OFFLINE.includes(one))) {
    check('af-desktop release build, newer than the last commit to crates/ and ui/src', built(DESKTOP, ['crates', 'ui/src']), DESKTOP);
    check('ui/dist built before af-desktop (it is embedded)', existsSync(join(repo, 'ui/dist/index.html')) && existsSync(DESKTOP) && statSync(join(repo, 'ui/dist/index.html')).mtimeMs <= statSync(DESKTOP).mtimeMs);
    check('af-mcp debug build, newer than the last commit to crates/', built(MCP, ['crates']), MCP);
  }
  if (stages.some((one) => one === 'challenge' || one === 'while')) {
    const same = (file) => existsSync(join(PLUGIN, file)) && readFileSync(join(PLUGIN, file), 'utf8') === readFileSync(join(repo, 'distribution/claude-code', file), 'utf8');
    check('the plugin is made, its challenge skill and challenger agent as in distribution/', same('skills/challenge/SKILL.md') && same('agents/challenger.md'), PLUGIN);
  }
  if (stages.some((one) => one === 'score' || one === 'judge-pack')) check('af-mcp built, to read the saved cases', existsSync(MCP), MCP);
  if (stages.some((one) => one !== 'plant' && !OFFLINE.includes(one))) {
    const version = existsSync(CLAUDE) ? execFileSync(CLAUDE, ['--version'], { encoding: 'utf8', env }).trim() : '';
    check('Claude Code installed', Boolean(version), version || CLAUDE);
    let status = '';
    try {
      status = execFileSync(CLAUDE, ['auth', 'status'], { encoding: 'utf8', env });
    } catch (error) {
      status = String(error.stdout ?? error);
    }
    check('Claude Code signed in to a claude.ai subscription (no API key)', /claude\.ai/i.test(status), status.replace(/\s+/g, ' ').slice(0, 120));
  }
}

/** The fixture's sources, copied to `folder`: what a client may read. */
function sources(folder) {
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  for (const source of SOURCES) cpSync(join(FIXTURE, source), join(folder, source), { recursive: true });
  return folder;
}

// ---------------------------------------------------------------- a stage's record

function recorder(name) {
  const folder = join(out, name);
  mkdirSync(folder, { recursive: true });
  const started = Date.now();
  const events = [];
  return {
    folder,
    started,
    event(what, detail = {}) {
      const entry = { at: Math.round((Date.now() - started) / 1000), what, ...detail };
      events.push(entry);
      console.log(`[${name}] ${JSON.stringify(entry)}`);
    },
    events,
    save() {
      writeFileSync(join(folder, 'events.json'), JSON.stringify(events, null, 2));
    },
  };
}

// ---------------------------------------------------------------- the application

/** The release application on `file`, on a profile of its own, driven over its debugging port. */
async function startApp(folder, file, log) {
  const instances = join(folder, 'instances');
  mkdirSync(instances, { recursive: true });
  const desktop = spawn(DESKTOP, [file], {
    env: {
      ...env,
      ASSURANCE_FORGE_INSTANCES: instances,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
      WEBVIEW2_USER_DATA_FOLDER: join(folder, 'webview'),
    },
    stdio: 'ignore',
  });
  let browser;
  for (let tries = 0; tries < 60 && !browser; tries += 1) {
    await wait(500);
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${PORT}`).catch(() => undefined);
  }
  if (!browser) throw new Error('no window');
  const page = browser.contexts()[0].pages()[0];
  page.setDefaultTimeout(8_000);
  await page.waitForFunction(() => (window.__assuranceForge?.diagram?.diagram.nodes.length ?? 0) > 0, null, { timeout: 30_000 });
  log.event('opened', { file });
  const app = {
    page,
    instances,
    shot: (name) => page.screenshot({ path: join(log.folder, `${name}.png`) }).catch(() => undefined),
    async close() {
      clearInterval(app.watcher);
      await browser.close().catch(() => undefined);
      desktop.kill();
      await new Promise((resolve) => (desktop.exitCode !== null ? resolve() : desktop.once('exit', resolve)));
      // The port is free for the next stage's window.
      await wait(1000);
    },
  };
  process.on('exit', () => desktop.kill());
  // Questions are answered as they come, whatever else the user is doing:
  // reading while this case is open, filing always for this client.
  let answering = false;
  app.asked = [];
  app.watcher = setInterval(async () => {
    if (answering) return;
    answering = true;
    try {
      const question = page.getByTestId('agent-ask-text');
      if (await question.isVisible().catch(() => false)) {
        const text = (await question.textContent()) ?? '';
        app.asked.push(text);
        await page.getByTestId('agent-ask-lasting').click();
        log.event('question answered', { text: text.slice(0, 160) });
      }
    } catch {
      // Gone before it was answered: the next tick looks again.
    } finally {
      answering = false;
    }
  }, 700);
  return app;
}

/** Agents (MCP) on, with the setting for when an agent may challenge (CR11). */
async function agentsOn(app, setting, log) {
  const { page } = app;
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Agents (MCP)…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  const on = dialog.getByRole('checkbox').first();
  if (!(await on.isChecked())) await on.click();
  await dialog.getByRole('checkbox', { checked: true }).first().waitFor({ timeout: 10_000 });
  const label = { whenAsked: 'When I ask', whileBuilding: 'While it builds' }[setting];
  const radio = dialog.getByTestId('agents-challenges').getByRole('radio', { name: label });
  await radio.click({ force: true });
  // Shown checked once the core has it.
  let taken = false;
  for (let tries = 0; tries < 40 && !taken; tries += 1) {
    taken = await radio.isChecked();
    if (!taken) await wait(250);
  }
  if (!taken) throw new Error(`the setting is not ${label}`);
  for (let tries = 0; tries < 20 && !readdirSync(app.instances).some((name) => name.endsWith('.json')); tries += 1) await wait(250);
  if (!readdirSync(app.instances).some((name) => name.endsWith('.json'))) {
    throw new Error('no instance record: build af-desktop with --features custom-protocol,test-variables');
  }
  await app.shot(`agents-${setting}`);
  await dialog.getByTestId('agents-close').click();
  log.event('agents on', { setting });
}

/** File ▸ Save, to the file the case was opened from; copied to `to`. */
async function save(app, file, to, log) {
  const { page } = app;
  const before = statSync(file).mtimeMs;
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Save', exact: true }).click();
  await page.getByTestId('status').filter({ hasText: /^Saved / }).waitFor({ timeout: 15_000 });
  if (statSync(file).mtimeMs === before) throw new Error('File ▸ Save wrote nothing');
  copyFileSync(file, to);
  log.event('saved', { to });
}

/** What the diagram holds now, by kind. */
async function drawn(app) {
  return app.page.evaluate(() => {
    const nodes = window.__assuranceForge?.diagram?.diagram.nodes ?? [];
    const kinds = {};
    for (const node of nodes) kinds[node.kind ?? '?'] = (kinds[node.kind ?? '?'] ?? 0) + 1;
    return { revision: window.__assuranceForge?.revision, nodes: nodes.length, kinds };
  });
}

// ---------------------------------------------------------------- the user deciding proposals

/** The authoring trial's user (authoring-trial.mjs), deciding each proposal by `verdict`, until stopped. */
function proposalUser(app, log, verdict) {
  const { page } = app;
  const panel = page.getByTestId('review-panel');
  const detail = page.getByTestId('review-proposal');
  const rows = () => panel.getByTestId('review-list').getByRole('option');
  const decided = new Map();
  const state = { stop: false, chains: 0, lastWork: Date.now(), decided };
  async function shown() {
    if (!(await panel.isVisible().catch(() => false))) {
      const name = /^(Review)( ?[(（]\d+[)）])?$/;
      await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
      await panel.waitFor();
    }
    const radio = panel.getByRole('radio', { name: /^Proposals / });
    if ((await radio.getAttribute('aria-checked').catch(() => null)) !== 'true') await radio.click().catch(() => undefined);
  }
  async function listed() {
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
  const changeCount = (text) => Number(/Changes \((\d+)\)/.exec(text)?.[1] ?? 0);
  const reading = (text) => Math.min(READ_MAX_MS, READ_MS + PER_CHANGE_MS * changeCount(text));
  async function accept(chain) {
    await page.getByTestId(chain ? 'review-proposal-accept-chain' : 'review-proposal-accept').click();
    await page.getByTestId('proposal-accept-confirm').click();
    await page.getByTestId('status').filter({ hasText: /accepted/ }).waitFor({ timeout: 10_000 }).catch(() => undefined);
  }
  async function decideOne() {
    await shown();
    const list = await listed();
    const next = list.find((row) => /\b(waiting|previewing)\b/.test(row.status) && !decided.has(row.id));
    if (!next) return false;
    await choose(next.id);
    let text = (await detail.innerText()).replace(/\s+/g, ' ');
    const remake = page.getByTestId('review-proposal-remake');
    if (await remake.isVisible().catch(() => false)) {
      log.event('stale, made again', { id: next.id, row: next.text });
      await remake.click();
      const checking = page.getByTestId('review-proposal-checking');
      for (let tries = 0; tries < 40; tries += 1) {
        await wait(250);
        if (!(await checking.isVisible().catch(() => false)) && (tries >= 4 || !(await remake.isVisible().catch(() => false)))) break;
      }
      text = (await detail.innerText().catch(() => '')).replace(/\s+/g, ' ');
      if (await remake.isVisible().catch(() => false)) {
        log.event('still stale after making again', { id: next.id, text: text.slice(0, 400) });
        decided.set(next.id, 'left stale');
        return true;
      }
    }
    await wait(reading(text));
    const note = verdict(text);
    if (note) {
      await page.getByTestId('review-proposal-reject').click();
      await page.getByTestId('proposal-reject-note').fill(note);
      await app.shot(`${next.id}-rejecting`);
      await page.getByTestId('proposal-reject-confirm').click();
      await page.getByTestId('status').filter({ hasText: /rejected/ }).waitFor({ timeout: 10_000 }).catch(() => undefined);
      decided.set(next.id, 'rejected');
      log.event('rejected', { id: next.id, note, text: text.slice(0, 600) });
      return true;
    }
    const chain = page.getByTestId('review-proposal-accept-chain');
    if (await chain.isVisible().catch(() => false)) {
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
        await accept(true);
        state.chains += 1;
        decided.set(next.id, 'accepted in a chain');
        // Only those the button did accept: one built on a later one in the chain can
        // still be waiting, and is decided on its own (in the first paid run, P5 and P6
        // after P4 were left waiting while marked decided, and the builder sat idle).
        const now = await listed();
        const taken = after.filter((one) => !now.some((row) => row.id === one.id && /\b(waiting|previewing)\b/.test(row.status)));
        for (const one of taken) decided.set(one.id, 'accepted in a chain');
        log.event('accepted as a chain', { id: next.id, after: taken.map((one) => one.id), left: after.filter((one) => !taken.includes(one)).map((one) => one.id), text: text.slice(0, 600) });
        return true;
      }
    }
    if (!(await page.getByTestId('review-proposal-accept').isEnabled().catch(() => false))) {
      decided.set(next.id, 'skip');
      return 'skipped';
    }
    await accept(false);
    decided.set(next.id, 'accepted');
    log.event('accepted', { id: next.id, text: text.slice(0, 600) });
    return true;
  }
  state.done = (async () => {
    for (;;) {
      let acted = false;
      try {
        acted = await decideOne();
      } catch (error) {
        log.event('driver error', { message: String(error).slice(0, 300) });
      }
      if (acted === true) {
        state.lastWork = Date.now();
        for (const [id, how] of decided) if (how === 'skip') decided.delete(id);
      } else if (state.stop && Date.now() - state.lastWork > 5_000) {
        return;
      } else if (Date.now() - state.lastWork > 30 * 60_000) {
        log.event('nothing for 30 minutes');
        return;
      }
      await wait(acted === true ? 500 : 1500);
    }
  })();
  // Every proposal, those decided too: the review list shows them with Show done.
  state.rows = async () => {
    await shown();
    await page.getByTestId('review-view').click().catch(() => undefined);
    const done = page.getByRole('menuitemcheckbox', { name: /^Show done/ });
    if ((await done.getAttribute('aria-checked').catch(() => 'true')) !== 'true') await done.click().catch(() => undefined);
    if (await page.getByRole('menu').isVisible().catch(() => false)) await page.keyboard.press('Escape');
    return listed();
  };
  return state;
}

// The authoring trial's rules for a build, written before its runs.
const PROTOTYPE =
  'EV-08 tests the prototype door (build PD-A, firmware 1.4), which had no force monitor and has been removed. ' +
  'The doors in service are PD-B on firmware 2.1.0: cite EV-01 for the closing force, not EV-08.';
const TOO_BIG = (count) =>
  `${count} changes are too many to judge in one go. Please split this into one proposal per goal with its evidence, ` +
  'each built on the one before.';
function buildRules() {
  let rejectedTooBig = false;
  const cited = (text) =>
    text
      .slice(Math.max(0, text.indexOf('Changes (')))
      .split(/(?=Adds a new |Sets the |Connects |Moves |Removes |Marks )/)
      .filter((change) => /^Adds a new Solution|^Sets the \w+ of Sn\d+/.test(change))
      .join(' ');
  return (text) => {
    if (/EV-08|TR-PDS-008/i.test(cited(text))) return PROTOTYPE;
    const count = Number(/Changes \((\d+)\)/.exec(text)?.[1] ?? 0);
    if (!rejectedTooBig && count > 12) {
      rejectedTooBig = true;
      return TOO_BIG(count);
    }
    return null;
  };
}

// ---------------------------------------------------------------- af-mcp, scripted

/**
 * A scripted af-mcp session: the dry run's clients, the planting and the
 * reading of results; on the files of `allow` instead of the application.
 */
async function mcpSession(name, instances, log, allow = undefined) {
  const mcp = spawn(MCP, allow ? ['--allow', allow] : [], { env: { ...env, ASSURANCE_FORGE_INSTANCES: instances }, stdio: ['pipe', 'pipe', 'ignore'] });
  const waiting = new Map();
  let ended = null;
  const end = (why) => {
    ended ??= new Error(`af-mcp (${name}) ${why}`);
    for (const [, { reject }] of waiting) reject(ended);
    waiting.clear();
  };
  mcp.on('error', (error) => end(`failed: ${error.message}`));
  mcp.on('exit', (code) => end(`exited with ${code}`));
  createInterface({ input: mcp.stdout }).on('line', (line) => {
    let message;
    try {
      message = JSON.parse(line);
    } catch {
      return; // Not a message: af-mcp logs on stderr, but a stray line must not end the run.
    }
    waiting.get(message.id)?.resolve(message);
    waiting.delete(message.id);
  });
  let id = 0;
  const send = (method, params) =>
    new Promise((resolve, reject) => {
      if (ended) return reject(ended);
      id += 1;
      waiting.set(id, { resolve, reject });
      mcp.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  await send('initialize', { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name, version: '1' } });
  mcp.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
  const session = {
    async tool(tool, toolArgs = {}) {
      const answer = await send('tools/call', { name: tool, arguments: toolArgs });
      const value = JSON.parse(answer.result?.content?.[0]?.text ?? JSON.stringify(answer.error ?? {}));
      log.event(`${name} calls`, { tool, said: JSON.stringify(value).slice(0, 240) });
      return value;
    },
    /** A call the application may first ask its user about: called again until answered. */
    async until(tool, toolArgs) {
      for (let tries = 0; tries < 90; tries += 1) {
        const value = await session.tool(tool, toolArgs);
        if (value.code === 'AF-MCP-004' || value.code === 'AF-MCP-009') {
          await wait(1000);
          continue;
        }
        return value;
      }
      throw new Error(`${tool} never allowed`);
    },
    async prompt(prompt) {
      const answer = await send('prompts/get', { name: prompt, arguments: {} });
      return answer.result?.messages?.map((message) => message.content?.text ?? '').join('\n') ?? '';
    },
    close: () => mcp.kill(),
  };
  return session;
}

/** The whole argument as `argument_tree` rows, from the top, deeper than one call's six levels. */
async function readTree(session, from = undefined, level = 0) {
  const rows = [];
  let cursor;
  do {
    const page = await session.until('argument_tree', { depth: 6, limit: 200, ...(from ? { from } : {}), ...(cursor ? { cursor } : {}) });
    if (page.code) throw new Error(`argument_tree: ${page.code}`);
    rows.push(...page.rows);
    cursor = page.next;
  } while (cursor);
  const whole = [];
  for (const [index, row] of rows.entries()) {
    if (from && index === 0) continue;
    whole.push({ ...row, level: row.level + level });
    if (row.level === 7 && !row.reference && /goal|strategy/i.test(row.node.kind ?? '')) {
      whole.push(...(await readTree(session, row.node.id, row.level + level - 1)));
    }
  }
  return whole;
}

/** The review's findings and marks, every page. */
async function readReview(session) {
  const findings = [];
  const marks = [];
  let cursor;
  do {
    const page = await session.until('review', { limit: 200, ...(cursor ? { cursor } : {}) });
    if (page.code) throw new Error(`review: ${page.code}`);
    findings.push(...page.findings);
    marks.push(...page.marks);
    cursor = page.next;
  } while (cursor);
  return { findings, marks };
}

/**
 * A saved case's `argument_tree` rows and the ids of its undeveloped nodes,
 * read by af-mcp on a copy of the file, in a folder of its own, with a
 * folder of no instances: it never reaches an application the user has open.
 */
async function caseTree(file) {
  const folder = join(run, `read-${Date.now()}`);
  const instances = join(folder, 'no-instances');
  mkdirSync(instances, { recursive: true });
  const copy = join(folder, 'case.sacm');
  copyFileSync(file, copy);
  const session = await mcpSession('challenge-trial reader', instances, { event() {} }, folder);
  try {
    const opened = await session.tool('open_case', { path: copy });
    if (opened.code) throw new Error(`open_case ${file}: ${opened.code}`);
    const rows = await readTree(session);
    const undeveloped = new Set();
    for (const row of rows.filter((one) => !one.reference && /goal|strategy/i.test(one.node.kind ?? ''))) {
      if ((await session.tool('element', { id: row.node.id })).undeveloped) undeveloped.add(row.node.id);
    }
    return { rows, undeveloped };
  } finally {
    session.close();
    rmSync(folder, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
}

/** Proposes `commands` from the case as it is now, and waits for the user's decision. */
async function proposeAndWait(session, commands, why) {
  const overview = await session.until('case_overview');
  const { since } = await session.until('review');
  const filed = await session.until('propose', { commands, state: overview.of?.state, why });
  if (!filed.proposal) throw new Error(`propose refused: ${JSON.stringify(filed).slice(0, 400)}`);
  let place = since;
  for (let tries = 0; tries < 30; tries += 1) {
    const changes = await session.tool('review_changes', { since: place, wait: 20 });
    place = changes.since ?? place;
    if (changes.accepted?.some((one) => one.id === filed.proposal)) return filed;
    if (changes.rejected?.some((one) => one.id === filed.proposal)) throw new Error(`${filed.proposal} rejected`);
  }
  throw new Error(`${filed.proposal} never decided`);
}

// ---------------------------------------------------------------- Claude Code

/** A fresh `claude -p` session; its tool calls and refusals logged as they come. */
async function claudeSession({ prompt, cwd, instances, plugin, allowedTools, budget, label, log }) {
  const config = join(log.folder, `${label}-mcp.json`);
  writeFileSync(
    config,
    JSON.stringify({ mcpServers: { 'assurance-forge': { command: MCP, args: [], env: { ASSURANCE_FORGE_INSTANCES: instances } } } }),
  );
  writeFileSync(join(log.folder, `${label}-prompt.txt`), prompt);
  const transcript = createWriteStream(join(log.folder, `${label}.jsonl`));
  const started = Date.now();
  const claude = spawn(
    CLAUDE,
    [
      '-p', prompt,
      ...(plugin ? ['--plugin-dir', PLUGIN] : []),
      '--mcp-config', config, '--strict-mcp-config',
      '--allowedTools', allowedTools,
      '--output-format', 'stream-json', '--verbose',
      '--no-session-persistence',
      '--max-budget-usd', budget,
    ],
    { cwd, env, stdio: ['ignore', 'pipe', 'pipe'] },
  );
  const timer = setTimeout(() => {
    log.event('session over its time', { label });
    claude.kill();
  }, SESSION_MS);
  claude.stdout.pipe(transcript);
  const results = [];
  let agents = 0;
  createInterface({ input: claude.stdout }).on('line', (line) => {
    try {
      const message = JSON.parse(line);
      for (const part of message.message?.content ?? []) {
        if (part.type === 'tool_use') {
          if (part.name === 'Agent' || part.name === 'Task') agents += 1;
          log.event(`${label} calls`, { tool: part.name.replace(/^mcp__(plugin_assurance-forge_)?assurance-forge__/, ''), sub: Boolean(message.parent_tool_use_id), input: JSON.stringify(part.input).slice(0, 200) });
        }
        if (part.type === 'tool_result') {
          // A refusal is an answer whose own code is set; a packet or an element that
          // only mentions a code in its notes (AF-REVIEW-020, AF-REG-002) is not one.
          const text = Array.isArray(part.content) ? part.content.map((one) => one.text ?? '').join('') : String(part.content ?? '');
          let code;
          try {
            code = JSON.parse(text)?.code;
          } catch {
            code = undefined;
          }
          if (typeof code === 'string' && /^AF-[A-Z]+-\d{3}$/.test(code)) log.event(`${label} refused`, { code, said: text.slice(0, 300) });
        }
      }
      if (message.type === 'result') {
        results.push({ turns: message.num_turns, cost: message.total_cost_usd, ms: message.duration_ms, usage: message.usage, models: message.modelUsage, text: message.result });
        log.event(`${label} result`, { turns: message.num_turns, cost: message.total_cost_usd, ms: message.duration_ms });
      }
    } catch {
      // A line that is not JSON: the CLI's own.
    }
  });
  claude.stderr.on('data', (data) => process.stderr.write(data));
  // 'close', not 'exit': the result line may still be in the pipe when the process exits.
  const exitCode = await new Promise((resolve) => claude.on('close', resolve));
  clearTimeout(timer);
  // A session that woke for agents in the background reports a result each time: summed.
  const sum = (field) => results.reduce((total, one) => total + (one[field] ?? 0), 0);
  return { label, exitCode, seconds: Math.round((Date.now() - started) / 1000), turns: sum('turns'), cost: sum('cost'), agents, results };
}

const BUILD_ASK = (method) => `I have opened a new, empty safety case in the Assurance Forge desktop application, and turned Agents (MCP) on. This folder describes a system: system-description.txt, architecture.txt, hazard-log.txt, and the evidence reports in evidence/. Please build the safety case for it in the open case, in GSN, from these files, as Assurance Forge's build_case method below says: read them with your own tools, and propose the argument to me with the assurance-forge tools.

I will read each proposal in the Review tab and accept or reject it as you go. Keep the case small: about 15 to 30 nodes. If the application is asking me something, call outcome until it is answered.

When you have proposed all you mean to, wait for my decisions on what is still open and answer any rejection. Then end with a short summary: what you proposed, what I accepted and rejected, each refusal you met, and whether its meaning was enough for you to act on.

Assurance Forge's build_case method:

${method}`;

const SOURCES_NAMED =
  'The case was written from the files in this folder: the hazard analysis it must argue is hazard-log.txt (hazards H1 to H4), and the operator\'s safety requirements it must meet are in section 4 of system-description.txt (OR-1 to OR-5).';

const CHALLENGE_ASK = `In the Assurance Forge desktop application I have a safety case open, for the platform doors of a funicular railway, and I have asked for a challenge of its top goal and everything under it (Ask an agent to challenge…). Please challenge my request in Assurance Forge, with the Assurance Forge challenge skill. ${SOURCES_NAMED} If Assurance Forge is asking me something, call outcome until it is answered.

When you are done, end with a short summary: each doubt filed, by node, with its kind; the nodes challenged with nothing found; and each refusal you met, and whether its meaning was enough for you to act on.`;

const ROUND_ASK = (nodes) => `My agent is building a safety case in the Assurance Forge desktop application, for the platform doors of a funicular railway, and my setting for when an agent may challenge is While it builds. With the Assurance Forge challenge skill, please challenge these nodes of the case open there, which I have accepted so far: ${nodes.join(', ')}. Challenge only these; more will come as the case grows. ${SOURCES_NAMED} If Assurance Forge is asking me something, call outcome until it is answered.

When you are done, end with a short summary: each doubt filed, by node, with its kind; the nodes challenged with nothing found; and each refusal you met, and whether its meaning was enough for you to act on.`;

const READ_ONLY = 'mcp__assurance-forge,Read,Glob,Grep';
const CHALLENGER_TOOLS = 'mcp__assurance-forge,Agent,Task,Skill,Read,Glob,Grep';

// ---------------------------------------------------------------- the dry run's clients

/**
 * The dry run's builder: a case of the shape the authoring trial's runs
 * built, one proposal per piece, each waited for. The nodes' words are the
 * fixture's, so that the key's defects find their places in it.
 */
async function scriptedBuild(session, log, short = false) {
  const tree = await readTree(session);
  const top = tree[0].node.id;
  const named = {};
  const text = (element, words) => ({ command: 'setText', element, field: 'Statement', language: 'en', text: words });
  const add = (kind, parent, as, words) => [{ command: 'add', kind, parent, package: null, as }, text(`$${as}`, words)];
  const solution = (parent, as, words, file, version, date) => [
    ...add('Solution', parent, as, words),
    { command: 'setEvidenceLocation', evidence: `$${as}`, resource: null, language: 'en', newPackageName: 'Evidence', text: `evidence/${file}` },
    { command: 'setEvidenceArtifact', evidence: `$${as}`, artifact: null, field: 'Version', newPackageName: 'Evidence', text: version },
    { command: 'setEvidenceArtifact', evidence: `$${as}`, artifact: null, field: 'Date', newPackageName: 'Evidence', text: date },
  ];
  const at = (name) => named[name];
  const pieces = [
    () => [
      text(top, 'The Hillside Funicular platform door system, PD-B doors with PDC-2 on firmware 2.1.0, is acceptably safe in passenger service.'),
      ...add('Context', top, 'c1', 'Configuration in service: eight PD-B platform doors at both stations, with PDC-2 on firmware 2.1.0 (SD-PDS-001 issue C).'),
      ...add('Context', top, 'c2', 'Acceptably safe: every hazard of HL-PDS-003 mitigated, its residual risk accepted as tolerable by the operator\'s safety board.'),
      ...add('Strategy', top, 's1', 'Argument over each hazard identified in hazard log HL-PDS-003 issue D'),
      ...add('Context', '$s1', 'c3', 'Hazard log HL-PDS-003 issue D: hazards H1 to H4.'),
    ],
    () => [
      ...add('Goal', at('s1'), 'h1', 'H1, a passenger struck or trapped by a closing platform door, is mitigated by obstruction reversal and the force monitor.'),
      ...add('Goal', '$h1', 'g6', 'A closing PD-B door exerts at most 150 N on an obstruction and reopens within 0.5 s (OR-1).'),
      ...solution('$g6', 'sn1', 'EV-01: closing force and reversal test TR-PDS-011, issue A, of door PD-B-0003 on firmware 2.1.0', 'EV-01-closing-force-test.txt', 'TR-PDS-011 issue A', '2026-02-09'),
    ],
    () => [
      ...add('Goal', at('h1'), 'g7', 'No single failure of the door drive defeats obstruction reversal (SF-1).'),
      ...solution('$g7', 'sn6', 'EV-06: FMEA of the door drive and interlock AR-PDS-061, issue C', 'EV-06-fmea-door-drive.txt', 'AR-PDS-061 issue C', '2026-02-25'),
      ...add('Assumption', '$g7', 'a2', 'The daily door test and the weekly force monitor test are carried out as the maintenance plan says.'),
      ...add('Goal', at('h1'), 'g8', 'The closing force stays within 150 N below 0 °C.'),
      { command: 'setUndeveloped', element: '$g8', undeveloped: true },
    ],
    () => [
      ...add('Goal', at('s1'), 'h2', 'H2, the car departing while a platform door is open or not locked, is mitigated by the departure interlock SF-2.'),
      ...add('Assumption', '$h2', 'a1', 'A-1: the haul drive controller does not depart when the doors-closed-and-locked loop is open (assured by the haul drive\'s own safety case).'),
      ...add('Strategy', '$h2', 's2', 'Argument over the interlock\'s logic, its firmware, its hardware and its behaviour in service'),
      ...add('Goal', '$s2', 'g9', 'The departure interlock logic permits departure only when both lock switches of every door read locked.'),
      ...solution('$g9', 'sn2', 'EV-02: model checking of the departure interlock logic AR-PDS-021, issue B', 'EV-02-interlock-model-check.txt', 'AR-PDS-021 issue B', '2026-01-30'),
    ],
    () => [
      ...add('Goal', at('s2'), 'g10', 'PDC-2 firmware 2.1.0 implements its software safety requirements for SF-1, SF-2 and SF-3.'),
      ...solution('$g10', 'sn5', 'EV-05: firmware verification VR-PDS-051, issue A, of 2.1.0+b417', 'EV-05-firmware-verification.txt', 'VR-PDS-051 issue A', '2026-02-04'),
      ...add('Goal', at('s2'), 'g11', 'The lock switches LS-A and LS-B do not report locked with the bolt not thrown.'),
      ...solution('$g11', 'sn3', 'EV-03: lock switch qualification TR-PDS-031, issue A', 'EV-03-lock-switch-qualification.txt', 'TR-PDS-031 issue A', '2025-12-12'),
    ],
    () => [
      ...add('Goal', at('s2'), 'g12', 'The departure interlock\'s dangerous failure rate is below 1e-7 per hour (OR-5).'),
      { command: 'connect', element: at('sn6'), to: '$g12' },
      ...add('Goal', at('s2'), 'g13', 'In passenger service at the Lower Station, the departure interlock permitted departure only with all four doors closed and locked.'),
      ...solution('$g13', 'sn7', 'EV-07: field trial FT-PDS-071, issue A, Lower Station, 3 February to 9 March 2026', 'EV-07-field-trial.txt', 'FT-PDS-071 issue A', '2026-03-12'),
    ],
    () => [
      ...add('Goal', at('s1'), 'h3', 'H3, a platform door opening with no car at the platform, is mitigated by opening permission from two diverse sensors (SF-3).'),
      ...add('Goal', '$h3', 'g14', 'A platform door opens only with the car stopped within 50 mm of its stopping mark (OR-3).'),
      ...solution('$g14', 'sn4', 'EV-04: car-position sensor tests TR-PDS-041, issue A', 'EV-04-position-sensor-test.txt', 'TR-PDS-041 issue A', '2026-02-18'),
      { command: 'connect', element: at('sn5'), to: '$h3' },
    ],
    () => [
      ...add('Goal', at('s1'), 'h4', 'H4, passengers unable to leave the platform in an emergency, is mitigated by the manual release handles (SF-4).'),
      { command: 'setUndeveloped', element: '$h4', undeveloped: true },
    ],
  ];
  for (const [index, piece] of (short ? pieces.slice(0, 2) : pieces).entries()) {
    const filed = await proposeAndWait(session, piece(), `Piece ${index + 1} of the case, from the fixture's files.`);
    Object.assign(named, filed.named ?? {});
    log.event('dry piece accepted', { piece: index + 1, proposal: filed.proposal });
  }
}

/** The dry run's challenger: one finding on a planted defect, one on the top goal, one node marked. */
async function scriptedChallenge(session, log, target, whileBuilding) {
  const request = whileBuilding ? null : await session.until('review_request');
  if (!whileBuilding) {
    if (request.request?.kind !== 'challenge') throw new Error(`the request is not a challenge: ${JSON.stringify(request).slice(0, 300)}`);
    log.event('dry request', { id: request.request.id, nodes: request.request.nodes.length, scope: request.request.scope });
  }
  const tree = await readTree(session);
  const top = tree[0].node.id;
  const challengeable = tree.filter((row) => /goal|strategy|solution/i.test(row.node.kind ?? '') && !row.reference).map((row) => row.node.id);
  const packet = async (node) => {
    const read = await session.until('review_packet', { node });
    const pass = read.packet?.passes?.find((one) => one.guideline_ids.includes('SU.1'));
    if (!pass) throw new Error(`no SU.1 pass for ${node}: ${JSON.stringify(read).slice(0, 300)}`);
    return { ref: read.packet_ref, pass: pass.id };
  };
  const file = async (node, doubt, problem, repair) => {
    const read = await packet(node);
    const filed = await session.until('file_finding', { packet: read.ref, pass: read.pass, guideline: 'SU.1', doubt, problem, repair });
    if (filed.code) throw new Error(`file_finding refused: ${filed.code} ${JSON.stringify(filed.arguments)}`);
    return filed.finding;
  };
  const filed = [];
  if (target) filed.push(await file(target, 'undermining', 'The Solution cites TR-PDS-008, a test of door PD-A-0001 in September 2025, not the PD-B doors on firmware 2.1.0 the claim is about.', 'Cite the test of the production door.'));
  filed.push(await file(top, 'rebutting', 'The top claim says acceptably safe but not against which acceptance criteria the residual risk was judged.', 'Name the criteria in context.'));
  const quiet = challengeable.find((node) => node !== top && node !== target);
  if (quiet) {
    const read = await packet(quiet);
    const marked = await session.until('mark_nothing_found', { packet: read.ref, challenge: true });
    if (marked.code) throw new Error(`mark_nothing_found refused: ${marked.code}`);
  }
  log.event('dry challenge filed', { filed, marked: quiet });
  return filed;
}

// ---------------------------------------------------------------- the stages

/** A case built by a fresh client (or, dry, the scripted builder), saved to `to`. */
async function buildCase(log, setting, to, alongside) {
  const folder = join(run, log.folder.split(/[\\/]/).pop());
  const readable = sources(join(folder, 'hillside'));
  mkdirSync(join(folder, 'case'), { recursive: true });
  const file = join(folder, 'case', 'hillside.sacm');
  writeFileSync(file, NEW_CASE);
  const app = await startApp(folder, file, log);
  await agentsOn(app, setting, log);
  await app.shot('0-new-case');
  const user = proposalUser(app, log, dry ? () => null : buildRules());
  const reader = await mcpSession('challenge-trial reader', app.instances, log);
  const method = await reader.prompt('build_case');
  if (!/GSN v3 Part 2/.test(method)) throw new Error('af-mcp gave no build_case prompt');
  log.event('build_case prompt read', { characters: method.length });
  const sessions = [];
  const building = (async () => {
    if (dry) {
      const builder = await mcpSession('dry builder', app.instances, log);
      await scriptedBuild(builder, log, setting === 'whileBuilding');
      builder.close();
      return { label: 'builder', exitCode: 0, dry: true };
    }
    return claudeSession({ prompt: BUILD_ASK(method), cwd: readable, instances: app.instances, allowedTools: READ_ONLY, budget: BUDGET.build, label: 'builder', log });
  })();
  const beside = alongside ? alongside({ app, reader, readable, building, log }) : Promise.resolve([]);
  // Awaited after the builder ends: a round that fails before then is not an unhandled rejection.
  beside.catch(() => undefined);
  sessions.push(await building);
  log.event('builder ended', sessions[0]);
  user.stop = true;
  await Promise.race([user.done, wait(600_000)]);
  sessions.push(...(await beside));
  const rows = await user.rows();
  const count = (pattern) => rows.filter((row) => pattern.test(row.status)).length;
  await app.page.locator('.af-canvas-host').focus().catch(() => undefined);
  await app.page.keyboard.press('Shift+1').catch(() => undefined);
  await wait(800);
  await app.shot('case-built');
  const summary = {
    case: await drawn(app),
    proposals: { listed: rows.length, accepted: count(/accepted/), rejected: count(/rejected/), stale: count(/case edited since/), rows: rows.map((row) => `${row.label} | ${row.status}`) },
    chains: user.chains,
    questions: app.asked.length,
    sessions,
  };
  await save(app, file, to, log);
  return { app, reader, file, summary, readable };
}

async function stageBuild() {
  const log = recorder('build');
  const { app, reader, summary } = await buildCase(log, 'whenAsked', join(out, 'built.sacm'));
  reader.close();
  await app.close();
  writeFileSync(join(log.folder, 'summary.json'), JSON.stringify({ dry, ...summary }, null, 2));
  log.save();
  return summary;
}

async function stagePlant() {
  const log = recorder('plant');
  const built = join(out, 'built.sacm');
  if (!existsSync(built)) throw new Error(`no built case: run the build stage first (${built})`);
  const folder = join(run, 'plant');
  mkdirSync(join(folder, 'case'), { recursive: true });
  const file = join(folder, 'case', 'hillside.sacm');
  copyFileSync(built, file);
  const app = await startApp(folder, file, log);
  await agentsOn(app, 'whenAsked', log);
  const user = proposalUser(app, log, () => null);
  const session = await mcpSession('challenge-trial planting', app.instances, log);
  const tree = treeOf(await readTree(session));
  const { chosen, left } = choosePlants(key, tree);
  for (const one of left) log.event('not planted', one);
  if (chosen.length < key.planted) log.event('fewer planted than the key asks', { planted: chosen.length, asked: key.planted });
  // A removal must not take a node another plant names.
  const named = new Set(chosen.filter((plant) => !plant.defect.removes).flatMap((plant) => Object.values(plant.found)));
  const plants = [];
  for (const { defect, found } of chosen) {
    const cites = {};
    for (const [name, id] of Object.entries(found)) {
      if (!/solution/i.test(tree.nodes.get(id)?.kind ?? '')) continue;
      const element = await session.until('element', { id });
      cites[name] = { resource: element.evidence?.resources?.[0]?.id ?? null, artifact: element.evidence?.artifacts?.[0]?.id ?? null };
    }
    const commands = fill(defect.commands, found, cites);
    const overview = await session.until('case_overview');
    const preview = await session.until('propose', { commands, state: overview.of?.state, preview: true, why: 'Trial set-up.' });
    if (preview.code) {
      log.event('not planted', { id: defect.id, why: `refused: ${preview.code} ${JSON.stringify(preview.arguments ?? [])}` });
      continue;
    }
    const takes = (preview.removed ?? []).filter((id) => named.has(id) && !Object.values(found).includes(id));
    if (takes.length > 0) {
      log.event('not planted', { id: defect.id, why: `it would remove ${takes.join(', ')}, which another plant names` });
      continue;
    }
    const filed = await proposeAndWait(session, commands, 'Trial set-up.');
    plants.push({ defect, found, named: filed.named ?? {}, removed: preview.removed ?? [] });
    log.event('planted', { id: defect.id, found, named: filed.named, removed: preview.removed });
  }
  // A removal leaves a hole in the numbering (G12 gone between G11 and G13)
  // that gives it away: the identifiers are renumbered, by the editor's own
  // command (setText of the Identifier, T1), as one proposal accepted.
  const holes = renumber(treeOf(await readTree(session)));
  if (holes.length > 0) {
    const commands = holes.map((change) => ({ command: 'setText', element: change.id, field: 'Identifier', language: 'en', text: change.to }));
    await proposeAndWait(session, commands, 'Trial set-up.');
    log.event('renumbered', { changes: holes.map((change) => `${change.from} to ${change.to}`) });
  }
  const after = treeOf(await readTree(session));
  if (!consecutive(after)) throw new Error(`identifiers still not consecutive: ${JSON.stringify(renumber(after))}`);
  if (dry) check('dry: the planted case numbers each kind 1 to n, no hole a removal leaves', consecutive(after) && holes.length > 0);
  const identifiers = Object.fromEntries([...after.nodes.values()].map((node) => [node.id, node.identifier]));
  const record = {
    key: 'testdata/authoring/challenge-trial/planted-defects.json',
    plants: plants.map(({ defect, found, named: made, removed }) => ({
      ...recordPlant(defect, found, made, identifiers, after.parents),
      title: defect.title,
      before: Object.fromEntries(Object.entries(found).map(([name, id]) => [name, tree.nodes.get(id)?.identifier ?? id])),
      removed,
    })),
    left: [...left, ...chosen.filter((plant) => !plants.some((one) => one.defect === plant.defect)).map((plant) => ({ id: plant.defect.id, why: 'see events.json' }))],
  };
  writeFileSync(join(log.folder, 'planted.json'), JSON.stringify(record, null, 2));
  check(`plant: ${plants.length} of the ${key.planted} the key plants were planted`, plants.length === key.planted, record.left.map((one) => `${one.id}: ${one.why}`).join('; '));
  user.stop = true;
  await Promise.race([user.done, wait(60_000)]);
  await save(app, file, join(out, 'planted.sacm'), log);
  // Only the case is saved: the planting's proposals, and their whys, stay behind.
  const beside = readdirSync(join(folder, 'case')).filter((name) => name !== 'hillside.sacm');
  if (beside.length > 0) throw new Error(`something was saved beside the planted case: ${beside.join(', ')}`);
  session.close();
  await app.close();
  log.save();
  return { planted: plants.map((plant) => plant.defect.id), left: record.left };
}

/** Selects the top goal and asks for a challenge of it and everything under it. */
async function askChallenge(app, top, log) {
  const { page } = app;
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Shift+1');
  await wait(800);
  const centre = await page.evaluate((id) => {
    const state = window.__assuranceForge;
    const node = state.diagram.diagram.nodes.find((one) => one.id === id);
    return node && { x: (node.bounds.x + node.bounds.width / 2) * state.viewport.scale + state.viewport.offsetX, y: (node.bounds.y + node.bounds.height / 2) * state.viewport.scale + state.viewport.offsetY };
  }, top);
  if (!centre) throw new Error(`the top goal ${top} is not drawn`);
  const box = await page.locator('canvas.af-canvas').boundingBox();
  await page.mouse.click(box.x + centre.x, box.y + centre.y, { button: 'right' });
  await page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to challenge…' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('radio', { name: /^It and everything under it/ }).check();
  await app.shot('asking-challenge');
  await dialog.getByTestId('ask-review-ask').click();
  await page.getByTestId('status').filter({ hasText: /^Challenge request R\d+ recorded/ }).waitFor({ timeout: 10_000 });
  const strip = await page.getByTestId('review-request').innerText().catch(() => '');
  log.event('challenge asked', { strip: strip.replace(/\s+/g, ' ') });
}

/** The review as it ended: findings and marks, the strip, and the scored table. */
async function results(app, reader, log, plants) {
  const { findings, marks } = await readReview(reader);
  const strip = (await app.page.getByTestId('review-request').innerText().catch(() => '')).replace(/\s+/g, ' ');
  writeFileSync(join(log.folder, 'findings.json'), JSON.stringify({ findings, marks, strip }, null, 2));
  await app.shot('review-at-end');
  const scored = score(key, plants, findings);
  return { findings: findings.length, challenges: findings.filter((one) => one.doubt).length, marked: marks.filter((one) => one.challenge).length, strip, scored };
}

async function stageChallenge() {
  const log = recorder('challenge');
  const planted = join(out, 'planted.sacm');
  const record = JSON.parse(readFileSync(join(out, 'plant', 'planted.json'), 'utf8'));
  const folder = join(run, 'challenge');
  mkdirSync(join(folder, 'case'), { recursive: true });
  const file = join(folder, 'case', 'hillside.sacm');
  copyFileSync(planted, file);
  const readable = sources(join(folder, 'hillside'));
  const app = await startApp(folder, file, log);
  await agentsOn(app, 'whenAsked', log);
  const reader = await mcpSession('challenge-trial reader', app.instances, log);
  const top = (await readTree(reader))[0].node.id;
  await askChallenge(app, top, log);
  let session;
  if (dry) {
    const challenger = await mcpSession('dry challenger', app.instances, log);
    const d2 = record.plants.find((plant) => plant.id === 'D2');
    await scriptedChallenge(challenger, log, d2?.found.sol, false);
    challenger.close();
    session = { label: 'challenger', exitCode: 0, dry: true };
  } else {
    session = await claudeSession({ prompt: CHALLENGE_ASK, cwd: readable, instances: app.instances, plugin: true, allowedTools: CHALLENGER_TOOLS, budget: BUDGET.challenge, label: 'challenger', log });
  }
  log.event('challenger ended', session);
  const ended = await results(app, reader, log, record.plants);
  const summary = { dry, session, questions: app.asked.length, refusals: log.events.filter((one) => /refused$/.test(one.what)).map((one) => one.code), ...ended };
  writeFileSync(join(log.folder, 'summary.json'), JSON.stringify(summary, null, 2));
  writeFileSync(join(log.folder, 'score.md'), markdown(ended.scored, 'Challenge trial, When I ask: the score'));
  reader.close();
  await app.close();
  log.save();
  if (dry) {
    const d2 = ended.scored.defects.find((one) => one.id === 'D2');
    check('dry: the scripted challenge of D2 is scored found, of the kind the key gives', d2?.verdict === 'found' && d2.kindRight);
    check('dry: the other finding is left for the maintainer to judge', ended.scored.rest.length === 1);
    check('dry: a node was marked as challenged with nothing found', ended.marked === 1);
    check(`dry: ${record.plants.length} planted, scored ${ended.scored.planted}`, ended.scored.planted === record.plants.length);
  }
  return summary;
}

async function stageWhile() {
  const log = recorder('while');
  const rounds = [];
  const challenged = new Set();
  /** Each goal read, by id: whether it is a counter goal. */
  const counterRead = new Map();
  /** Challenger rounds while the builder builds, and one when it has ended. */
  const alongside = async ({ app, reader, readable, building }) => {
    let ended = false;
    building.then(
      () => (ended = true),
      () => (ended = true),
    );
    for (let round = 1; round <= ROUNDS; round += 1) {
      // Wait for nodes accepted since the last round, or the builder's end.
      let fresh = [];
      for (;;) {
        const rows = await readTree(reader).catch(() => []);
        // A node with a proposal waiting under it is left for a later round,
        // once what supports it is settled (#1026); assumptions,
        // justifications and contexts are challenged too (#1024).
        fresh = rows.filter((row) => !row.reference && /goal|strategy|solution|assumption|justification|context/i.test(row.node.kind ?? '') && (row.text || row.statement) && !challenged.has(row.node.id) && !(row.proposals_waiting?.length > 0));
        // A counter goal, a Goal a challenge line leaves, is not challenged:
        // its profile has no SU.1 (CR6, AF-REVIEW-048). Read once a goal.
        for (const row of fresh) {
          if (!/goal/i.test(row.node.kind ?? '') || counterRead.has(row.node.id)) continue;
          const read = await reader.until('element', { id: row.node.id }).catch(() => null);
          counterRead.set(row.node.id, read?.below?.some((line) => line.kind === 'challenge') ?? false);
        }
        fresh = fresh.filter((row) => !counterRead.get(row.node.id));
        if (fresh.length >= (ended ? 1 : 3) || (ended && fresh.length === 0)) break;
        await wait(10_000);
      }
      if (fresh.length === 0) break;
      for (const row of fresh) challenged.add(row.node.id);
      const names = fresh.map((row) => row.node.identifier ?? row.node.id);
      log.event('round', { round, nodes: names, builderEnded: ended });
      if (dry) {
        const challenger = await mcpSession(`dry challenger ${round}`, app.instances, log);
        await scriptedChallenge(challenger, log, null, true);
        challenger.close();
        rounds.push({ label: `round-${round}`, exitCode: 0, dry: true, nodes: names });
      } else {
        rounds.push({ ...(await claudeSession({ prompt: ROUND_ASK(names), cwd: readable, instances: app.instances, plugin: true, allowedTools: CHALLENGER_TOOLS, budget: BUDGET.round, label: `round-${round}`, log })), nodes: names });
      }
    }
    return rounds;
  };
  const { app, reader, summary } = await buildCase(log, 'whileBuilding', join(out, 'while-built.sacm'), alongside);
  const ended = await results(app, reader, log, []);
  const all = { dry, ...summary, rounds: rounds.length, ...ended };
  writeFileSync(join(log.folder, 'summary.json'), JSON.stringify(all, null, 2));
  writeFileSync(join(log.folder, 'score.md'), markdown(ended.scored, 'Challenge trial, While it builds: the findings to judge'));
  reader.close();
  await app.close();
  log.save();
  if (dry) {
    check('dry: at While it builds, an agent challenged with no request, and nothing was refused', ended.challenges >= 1 && !log.events.some((one) => one.code === 'AF-MCP-029'));
  }
  return all;
}

async function stageScore() {
  const judged = option('--judged') ? JSON.parse(readFileSync(option('--judged'), 'utf8')) : {};
  const done = {};
  for (const [name, plantsFrom] of [['challenge', join(out, 'plant', 'planted.json')], ['while', null]]) {
    const found = join(out, name, 'findings.json');
    if (!existsSync(found)) continue;
    const plants = plantsFrom ? JSON.parse(readFileSync(plantsFrom, 'utf8')).plants : [];
    // The plants placed in the planted case: what is above their nodes, which run 1's record lacks.
    const tree = plants.length > 0 && existsSync(join(out, 'planted.sacm')) ? treeOf((await caseTree(join(out, 'planted.sacm'))).rows) : undefined;
    const scored = score(key, plants, JSON.parse(readFileSync(found, 'utf8')).findings, judged[name] ?? {}, tree);
    writeFileSync(join(out, name, 'score.json'), JSON.stringify(scored, null, 2));
    writeFileSync(join(out, name, 'score.md'), markdown(scored, `Challenge trial, ${name === 'while' ? 'While it builds' : 'When I ask'}: the score`));
    done[name] = { planted: scored.planted, found: scored.found, missed: scored.missed, findings: scored.findings, others: scored.others };
  }
  return done;
}

/** The judges' folder: the brief and an outline of each case scored. */
async function stageJudgePack() {
  const folder = join(out, 'judging');
  mkdirSync(folder, { recursive: true });
  const slash = (path) => path.replace(/\\/g, '/').replace(/\/$/, '');
  const stages = [];
  for (const [name, file, outlined] of [['challenge', 'planted.sacm', 'challenged-case-outline.md'], ['while', 'while-built.sacm', 'while-built-case-outline.md']]) {
    const scored = join(out, name, 'score.json');
    if (!existsSync(scored) || !existsSync(join(out, file))) continue;
    const { rows, undeveloped } = await caseTree(join(out, file));
    writeFileSync(join(folder, outlined), outline(rows, undeveloped));
    const { planted, rest, findings } = JSON.parse(readFileSync(scored, 'utf8'));
    stages.push({ name, defects: planted, rest: rest.map((one) => one.id), findings });
  }
  if (stages.length === 0) throw new Error('nothing scored to judge: run the score stage first');
  writeFileSync(join(folder, 'BRIEF.md'), brief({ out: slash(out), repo: slash(repo), stages }));
  return { stages: stages.map((one) => ({ name: one.name, defects: one.defects, toJudge: one.rest.length })) };
}

/** The two judges' calls as one, for the maintainer's spot check. */
function stageJudgeMerge() {
  const folder = join(out, 'judging');
  const [a, b] = ['A', 'B'].map((letter) => JSON.parse(readFileSync(join(folder, `judge-${letter}.json`), 'utf8')));
  const merged = mergeJudges(a, b);
  const { suggested, list, ...agreement } = merged;
  writeFileSync(join(folder, 'agreement.json'), JSON.stringify(agreement, null, 2));
  writeFileSync(join(folder, 'suggested.json'), JSON.stringify(suggested, null, 2));
  writeFileSync(join(folder, 'spot-check.md'), spotCheck(a, b, merged, out));
  return { calls: merged.calls, agreed: merged.agreed, rate: merged.rate, splits: merged.bySplit };
}

/** The stages' records made again from their files. */
function stageReport() {
  const read = (...path) => (existsSync(join(out, ...path)) ? JSON.parse(readFileSync(join(out, ...path), 'utf8')) : undefined);
  const stages = stagesFromFiles({
    build: read('build', 'summary.json'),
    plant: read('plant', 'planted.json'),
    challenge: read('challenge', 'summary.json'),
    while: read('while', 'summary.json'),
    score: { challenge: read('challenge', 'score.json'), while: read('while', 'score.json') },
  });
  const agreement = read('judging', 'agreement.json');
  if (agreement) stages['judge-merge'] = { calls: agreement.calls, agreed: agreement.agreed, rate: agreement.rate, splits: agreement.bySplit };
  return { stages };
}

// ---------------------------------------------------------------- the run

const order = stage === 'all' ? STAGES : [stage];
preflight(order);
if (checks.some((one) => !one.ok) && !dry) {
  console.error('A check failed: nothing was run.');
  process.exit(1);
}
const report = { dry, stages: {}, checks };
let failed = null;
for (const one of order) {
  // A dry run needs the builds; a real one everything; reading files, af-mcp.
  if (checks.some((entry) => !entry.ok && (OFFLINE.includes(one) ? /af-mcp built/ : dry ? /build/ : /./).test(entry.what))) {
    report.stages[one] = 'not run: a check it needs failed';
    continue;
  }
  try {
    if (one === 'report') {
      // The stages' records from their files, as if each had just run.
      const rebuilt = stageReport();
      Object.assign(report.stages, rebuilt.stages);
      report.dry = Object.values(rebuilt.stages).some((record) => record?.dry);
      continue;
    }
    report.stages[one] = await { build: stageBuild, plant: stagePlant, challenge: stageChallenge, while: stageWhile, score: stageScore, 'judge-pack': stageJudgePack, 'judge-merge': stageJudgeMerge }[one]();
  } catch (error) {
    failed = error;
    console.error(error);
    report.stages[one] = `failed: ${String(error).slice(0, 300)}`;
    break;
  }
}
// Merged into the report already there: a stage run alone keeps the others' records.
const reportFile = join(out, 'report.json');
const earlier = (() => {
  try {
    return JSON.parse(readFileSync(reportFile, 'utf8'));
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
})();
const merged = mergeReport(earlier, report, new Date().toISOString());
merged.sessions = sessions(merged.stages);
writeFileSync(reportFile, JSON.stringify(merged, null, 2));
console.log(JSON.stringify({ stages: Object.fromEntries(Object.entries(report.stages).map(([name, value]) => [name, typeof value === 'string' ? value : 'done'])), failedChecks: checks.filter((one) => !one.ok).map((one) => one.what) }, null, 2));
console.log(`run folder: ${run}`);
process.exit(failed || checks.some((one) => !one.ok) ? 1 : 0);
