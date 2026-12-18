// The SCCG review-quality eval (#1397, lane L9; docs/testing/review-eval.md):
// the same review cases, reviewed by Claude Code over af-mcp on two commits,
// the baseline (SCCG 0.11) and the candidate (0.12), with no API key and no
// provider call from Assurance Forge (RA1).
//
//   node scripts/eval/review-eval.mjs <build|run|report|all> <out>
//     --baseline <sha> --candidate <sha> [--cases <path[#ID+ID],...>]
//     [--runs n] [--model <full id>] [--concurrency 2] [--budget-usd 1]
//     [--timeout-minutes 15] [--seed n] [--expect-sccg 0.11.0,0.12.0]
//     [--claude claude] [--dry-run]
//
// build: each commit in a worktree and target folder of its own under
//   <out>/builds/, af-mcp built there, and the SCCG version it reports
//   through `status` checked against the one expected.
// run: one `claude -p` session per review pass, on a scratch copy of the
//   case of its own, with the pass reviewer of that commit's
//   distribution/claude-code/agents/pass-reviewer.md; the passes of a node
//   one after another, each saving its review. The two commits' units
//   alternate in a shuffled order. Each unit writes
//   runs/<case>/<node>/<side>/run<k>/record.json. A record already there is
//   kept, so a run stopped part way goes on where it stopped; one with a
//   session that did not start or ended in an error is run again.
// report: report.md and report.json from the records; it refuses to compare
//   when the model or Claude Code version differs between sessions.
// --dry-run: a scripted MCP client in place of the model, which marks every
//   pass as having found nothing; it checks the harness, not a review.
//
// Exits 0 when the stage did what it was asked, 1 when a pin or a session
// failed, 2 on a usage error or an output folder inside a project.

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, dirname, join, parse, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { claudeVersion, killTree, mcpClient, planOnlyEnv, readTranscript, runClaude, summarizeTranscript } from '../lib/claude-session.mjs';
import { copyCaseFolder, freezeCase, readSavedReview, runPool } from './scratch.mjs';
import {
  allTreeRows,
  expectedSccg,
  failedPasses,
  folderName,
  mergedPasses,
  parseAgentDefinition,
  parseArguments,
  passOutcome,
  NO_PACKET_CODES,
  passPrompt,
  pinFailures,
  planFailures,
  resumeAction,
  PROMPT_TEMPLATE,
  schedule,
  sameRunSettings,
  sessionTools,
  unitDone,
  USAGE,
  UsageError,
} from './eval-lib.mjs';
import { normalizeReport, passCoverage } from './normalize.mjs';

const repo = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const SERVER = 'assurance-forge';
const PASS_REVIEWER = 'distribution/claude-code/agents/pass-reviewer.md';
const SCCG_SUBMODULE = 'external/safety-case-core-guidelines';

let options;
try {
  options = parseArguments(process.argv.slice(2));
} catch (error) {
  if (!(error instanceof UsageError)) throw error;
  console.error(`${error.message}\n${USAGE}`);
  process.exit(2);
}
const out = resolve(options.out);
const SIDES = ['baseline', 'candidate'];

// A session's folder is under <out>, and Claude Code reads CLAUDE.md and
// .claude/ from the folders above the one it starts in: <out> must be in
// no repository and below no such file, or the reviewers would read
// Assurance Forge's own development instructions.
function outsideProjects(folder) {
  const home = resolve(homedir());
  for (let at = folder; ; at = dirname(at)) {
    if (existsSync(join(at, '.git'))) return `${at} is a git checkout`;
    for (const name of ['CLAUDE.md', 'CLAUDE.local.md']) if (existsSync(join(at, name))) return `${join(at, name)} exists`;
    if (at !== home && existsSync(join(at, '.claude'))) return `${join(at, '.claude')} exists`;
    if (at === parse(at).root) return null;
  }
}
const outsideWhy = outsideProjects(out);
if (outsideWhy) {
  console.error(`refused: the output folder must be outside any project, and ${outsideWhy}`);
  process.exit(2);
}

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const sha256File = (path) => sha256(readFileSync(path));
const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'));
const writeJson = (path, value) => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
};
const log = (line) => console.log(`[${new Date().toISOString().slice(11, 19)}] ${line}`);

function git(args, cwd = repo) {
  const answer = spawnSync('git', args, { cwd, encoding: 'utf8', windowsHide: true });
  if (answer.status !== 0) throw new Error(`git ${args.join(' ')}: ${answer.stderr.trim()}`);
  return answer.stdout.trim();
}

const exe = process.platform === 'win32' ? '.exe' : '';

// A fresh af-mcp of a build, allowed `folder` alone, with an empty folder
// for the desktop application to be looked for in.
function client(build, folder, instances) {
  mkdirSync(instances, { recursive: true });
  return mcpClient({
    command: build.afMcp,
    args: ['--allow', folder],
    env: { ...process.env, ASSURANCE_FORGE_INSTANCES: instances },
    clientName: 'review-eval',
  });
}

async function withClient(build, folder, instances, work) {
  const mcp = client(build, folder, instances);
  try {
    await mcp.start();
    return await work(mcp);
  } finally {
    mcp.stop();
  }
}

// ===== build =====

async function buildOne(sha) {
  const dir = join(out, 'builds', sha.slice(0, 12));
  const src = join(dir, 'src');
  const target = join(dir, 'target');
  if (!existsSync(src)) {
    mkdirSync(dir, { recursive: true });
    git(['worktree', 'add', '--detach', src, sha]);
  }
  if (git(['rev-parse', 'HEAD'], src) !== sha) throw new Error(`${src} is not at ${sha}`);
  git(['submodule', 'update', '--init', SCCG_SUBMODULE], src);
  log(`building af-mcp at ${sha.slice(0, 12)} into ${target}`);
  const cargo = spawnSync('cargo', ['build', '-p', 'af-mcp'], {
    cwd: src,
    env: { ...process.env, CARGO_TARGET_DIR: target },
    stdio: 'inherit',
    windowsHide: true,
  });
  if (cargo.status !== 0) throw new Error(`cargo build -p af-mcp failed at ${sha}`);
  const afMcp = join(target, 'debug', `af-mcp${exe}`);
  const probe = join(dir, 'probe');
  mkdirSync(join(probe, 'allowed'), { recursive: true });
  const status = await withClient({ afMcp }, join(probe, 'allowed'), join(probe, 'instances'), (mcp) => mcp.tool('status', {}));
  const passReviewer = join(src, PASS_REVIEWER);
  return {
    sha,
    // The submodule commit the tree records, and the one checked out.
    sccgSubmodule: git(['rev-parse', `HEAD:${SCCG_SUBMODULE}`], src),
    sccgSubmoduleCheckedOut: git(['rev-parse', 'HEAD'], join(src, SCCG_SUBMODULE)),
    sccgVersion: status.sccg_version ?? null,
    serverVersion: status.server_version ?? null,
    src,
    afMcp,
    afMcpSha256: sha256File(afMcp),
    passReviewer,
    passReviewerSha256: sha256File(passReviewer),
  };
}

async function build() {
  const full = Object.fromEntries(SIDES.map((side) => [side, git(['rev-parse', `${options[side]}^{commit}`])]));
  const made = new Map();
  for (const sha of new Set(Object.values(full))) made.set(sha, await buildOne(sha));
  const builds = Object.fromEntries(SIDES.map((side) => [side, made.get(full[side])]));
  writeJson(join(out, 'builds.json'), builds);
  const expected = expectedSccg(options);
  const wrong = SIDES.filter((side) => builds[side].sccgVersion !== expected[side]);
  for (const side of SIDES) log(`${side} ${builds[side].sha.slice(0, 12)}: SCCG ${builds[side].sccgVersion}, Assurance Forge ${builds[side].serverVersion}`);
  if (wrong.length) {
    for (const side of wrong) console.error(`the ${side} reports SCCG ${builds[side].sccgVersion}, not ${expected[side]}`);
    return false;
  }
  return true;
}

// ===== run =====

// Every row of the case's argument tree, however deep: argument_tree lists
// at most TREE_DEPTH levels below its start, so the walk asks again from
// each row at the deepest level (af_agent::MAX_DEPTH).
const TREE_DEPTH = 6;
const treeRows = (mcp) => allTreeRows((args) => mcp.tool('argument_tree', args), TREE_DEPTH);

// The case's folder is copied whole (copyCaseFolder), without any saved
// review: each review starts with none.
const CASE_FOLDER_MAX = 64 * 1024 * 1024;
function folderSize(folder) {
  let size = 0;
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) size += entry.name === '.git' ? 0 : folderSize(path);
    else size += statSync(path).size;
  }
  return size;
}
const copyCase = copyCaseFolder;

// The sessions running now, each killed with its children if the run ends
// before they do.
const live = new Set();
const killLive = () => {
  for (const child of live) killTree(child);
  live.clear();
};
process.on('SIGINT', () => {
  killLive();
  process.exit(130);
});
// Whatever escapes, the sessions running do not outlive the run.
for (const event of ['uncaughtException', 'unhandledRejection']) {
  process.on(event, (error) => {
    console.error(`${event}: ${error?.stack ?? error}`);
    killLive();
    process.exit(1);
  });
}

// The name of the review saved beside the scratch case, as af-mcp's
// open_case gives it: null when none was saved.
async function savedReviewName(build, folder, instances, caseName) {
  return withClient(build, folder, instances, async (mcp) => (await mcp.tool('open_case', { path: caseName })).review ?? null);
}

// One case on one commit: its nodes to review, by identifier and SACM id,
// and each one's passes as that commit's packet gives them.
async function planCase(build, spec, source, scratch) {
  const caseName = basename(source);
  const folder = join(scratch, 'case');
  copyCase(source, folder);
  return withClient(build, folder, join(scratch, 'instances'), async (mcp) => {
    await mcp.tool('open_case', { path: caseName });
    const rows = (await treeRows(mcp)).filter((row) => !row.reference && !row.away && !row.names);
    const byIdentifier = new Map();
    for (const row of rows) if (row.node?.identifier && !byIdentifier.has(row.node.identifier)) byIdentifier.set(row.node.identifier, row.node);
    const wanted = spec.nodes.length ? spec.nodes : [...byIdentifier.keys()];
    const nodes = [];
    const skipped = [];
    for (const identifier of wanted) {
      const node = byIdentifier.get(identifier);
      if (!node) throw new Error(`${spec.path} has no node ${identifier}`);
      try {
        const answer = await mcp.tool('review_packet', { node: node.id, passes_only: true });
        const passes = (answer.packet?.passes ?? []).map((pass) => ({ id: pass.id ?? null, guidelines: pass.guideline_ids?.length ? pass.guideline_ids : null }));
        nodes.push({ identifier, sacmId: node.id, kind: node.kind ?? null, passes: passes.length ? passes : [{ id: null, guidelines: null }] });
      } catch (error) {
        // A node with no review here (a neutral node, an ACP's
        // description) is skipped; any other failure stops the plan.
        if (spec.nodes.length || !NO_PACKET_CODES.includes(error.code)) throw new Error(`${spec.path} ${identifier}: ${error.message}`);
        skipped.push({ identifier, why: error.code });
      }
    }
    return { caseName, source, casePath: spec.path, folderName: folderName(spec.path), rows: rows.length, nodes, skipped };
  });
}

// The scripted pass of a dry run: what a reviewer that found nothing does.
async function dryPass(build, folder, instances, { caseName, sacmId, pass }) {
  const started = Date.now();
  const toolsCalled = {};
  const call = async (mcp, name, args) => {
    toolsCalled[name] = (toolsCalled[name] ?? 0) + 1;
    return mcp.tool(name, args);
  };
  let error = null;
  await withClient(build, folder, instances, async (mcp) => {
    await call(mcp, 'open_case', { path: caseName });
    const packet = await call(mcp, 'review_packet', pass ? { node: sacmId, pass } : { node: sacmId });
    await call(mcp, 'mark_nothing_found', pass ? { packet: packet.packet_ref, pass } : { packet: packet.packet_ref });
    await call(mcp, 'save_review', {});
  }).catch((caught) => {
    error = String(caught.message ?? caught);
  });
  return {
    exitCode: error ? 1 : 0,
    timedOut: false,
    spawnError: null,
    seconds: (Date.now() - started) / 1000,
    summary: { model: null, claudeCodeVersion: null, final: null, turns: null, costUsd: null, toolsCalled, refusals: error ? [{ code: null, text: error }] : [] },
  };
}

async function claudePass(build, dir, folder, instances, prompt, agent, tools, env) {
  const work = join(dir, 'work');
  mkdirSync(work, { recursive: true });
  const config = join(dir, 'mcp.json');
  writeJson(config, { mcpServers: { [SERVER]: { command: resolve(build.afMcp), args: ['--allow', folder], env: { ASSURANCE_FORGE_INSTANCES: instances } } } });
  const agents = join(dir, 'agents.json');
  writeJson(agents, { 'pass-reviewer': { description: agent.description, prompt: agent.body, tools } });
  writeFileSync(join(dir, 'prompt.txt'), `${prompt}\n`);
  const transcriptPath = join(dir, 'transcript.jsonl');
  const args = [
    '-p',
    prompt,
    '--model',
    options.model,
    // The session is the commit's pass reviewer: its prompt and its tools.
    '--agents',
    agents,
    '--agent',
    'pass-reviewer',
    '--mcp-config',
    config,
    '--strict-mcp-config',
    '--allowedTools',
    tools.join(','),
    // No built-in tool: the reviewer reaches the case through af-mcp alone.
    '--tools',
    '',
    '--disable-slash-commands',
    // The user's own settings, hooks and plugins stay out of the run.
    '--setting-sources',
    'project',
    '--no-session-persistence',
    '--max-budget-usd',
    String(options.budgetUsd),
    '--output-format',
    'stream-json',
    '--verbose',
  ];
  const ran = await runClaude({
    claudeCommand: options.claude,
    args,
    prompt,
    cwd: work,
    env,
    transcriptPath,
    stderrPath: join(dir, 'claude-stderr.log'),
    timeoutMinutes: options.timeoutMinutes,
    onSpawn: (child) => live.add(child),
    onClose: (child) => live.delete(child),
  });
  return { ...ran, summary: summarizeTranscript(readTranscript(transcriptPath)) };
}

// What af-mcp left after a pass's session, checked by the harness: the
// case's own saved review, read and normalized. A failure here is the
// harness's own (its client, a report named but unreadable, the reader),
// never counted against the reviewer.
async function checkPass({ build, plan, node, pass, unitDir, dir, folder, ran }) {
  let reviewName = null;
  let reportError = null;
  try {
    reviewName = await savedReviewName(build, folder, join(dir, 'check-instances'), plan.caseName);
  } catch (error) {
    reportError = `the check's own client: ${error.message}`;
  }
  let checkFailed = reportError !== null;
  const saved = readSavedReview(folder, reviewName);
  const reportFile = saved.report ? saved.name : null;
  if (saved.error) {
    reportError = reportError ?? saved.error;
    checkFailed = true;
  }
  let normalized = null;
  if (saved.report) {
    try {
      normalized = normalizeReport(saved.report);
    } catch (error) {
      reportError = error.message;
      checkFailed = true;
    }
  }
  const coverage = normalized ? passCoverage(normalized, { node: node.sacmId, pass: pass.id, guidelines: pass.guidelines }) : null;
  const { summary } = ran;
  const samePass = (entry) => entry.node === node.sacmId && (entry.pass ?? null) === (pass.id ?? null);
  const initSeen = summary.model != null || summary.claudeCodeVersion != null;
  const scratchCase = join(folder, plan.caseName);
  return {
    pass: pass.id,
    outcome: passOutcome({ dryRun: options.dryRun, exitCode: ran.exitCode, timedOut: ran.timedOut, spawnError: ran.spawnError, final: summary.final, initSeen, checkFailed, saved: Boolean(normalized), covered: coverage?.covered ?? false }),
    seconds: ran.seconds === null ? null : Math.round(ran.seconds * 10) / 10,
    turns: summary.turns,
    costUsd: summary.costUsd,
    model: summary.model,
    modelsUsed: summary.modelsUsed,
    claudeCodeVersion: summary.claudeCodeVersion,
    exitCode: ran.exitCode,
    timedOut: ran.timedOut,
    spawnError: ran.spawnError,
    resultSubtype: summary.final?.subtype ?? null,
    caseChanged: !existsSync(scratchCase) || !readFileSync(scratchCase).equals(readFileSync(plan.source)),
    toolsCalled: summary.toolsCalled,
    refusals: summary.refusals,
    coverage,
    report: reportFile ? relative(unitDir, join(folder, reportFile)).replaceAll('\\', '/') : null,
    reportError,
    shape: normalized?.shape ?? null,
    findings: normalized ? normalized.findings.filter(samePass) : [],
    withdrawn: normalized ? normalized.withdrawn.filter(samePass).length : 0,
    marks: normalized ? normalized.coverage.filter(samePass) : [],
  };
}

// A session recorded before, as checkPass needs it: from its transcript
// where there is one, else (a dry run) from the record.
function ranBefore(dir, before) {
  const transcript = join(dir, 'transcript.jsonl');
  const summary = existsSync(transcript)
    ? summarizeTranscript(readTranscript(transcript))
    : { model: before.model ?? null, modelsUsed: before.modelsUsed ?? [], claudeCodeVersion: before.claudeCodeVersion ?? null, final: null, turns: before.turns ?? null, costUsd: before.costUsd ?? null, toolsCalled: before.toolsCalled ?? {}, refusals: before.refusals ?? [] };
  return { exitCode: before.exitCode ?? null, timedOut: before.timedOut ?? false, spawnError: before.spawnError ?? null, seconds: before.seconds ?? null, summary };
}

// One unit: one node's review on one commit in one run, pass by pass, each
// pass a session on a scratch copy of its own, as the review skill gives
// each pass a reviewer that has not seen the others' work. A run going on
// keeps each pass's result, checks again a pass the harness failed to
// check (its session and saved review kept), and runs again only a session
// that did not run as a review, or whose saved review is gone.
async function runUnit(unit, context) {
  const { build, plan, node } = unit;
  const unitDir = join(out, unit.dir);
  const recordPath = join(unitDir, 'record.json');
  const previous = existsSync(recordPath) ? readJson(recordPath) : null;
  if (unitDone(node.passes, previous)) return previous;
  // Never deleted: a pass finished before is kept as recorded, and one
  // left unfinished is set aside below.
  const passes = [];
  const record = () => ({
    case: plan.caseName,
    casePath: plan.casePath,
    node: node.identifier,
    sacmId: node.sacmId,
    side: unit.side,
    sha: build.sha,
    sccgVersion: build.sccgVersion,
    run: unit.run,
    dryRun: options.dryRun,
    finishedAt: new Date().toISOString(),
    passes: mergedPasses(node.passes, passes, previous?.passes),
  });
  // Written after each pass, so an interruption loses at most the pass
  // under way.
  const pushPass = (entry) => {
    passes.push(entry);
    writeJson(recordPath, record());
  };
  for (const pass of node.passes) {
    const dir = join(unitDir, `pass-${folderName(pass.id ?? 'one')}`);
    const folder = join(dir, 'case');
    const instances = join(dir, 'instances');
    const before = previous?.passes.find((entry) => (entry.pass ?? null) === (pass.id ?? null)) ?? null;
    const action = resumeAction(before);
    if (action === 'keep') {
      passes.push(before);
      continue;
    }
    if (action === 'recheck') {
      const checked = await checkPass({ build, plan, node, pass, unitDir, dir, folder, ran: ranBefore(dir, before) });
      // Gone, the saved review cannot be checked: the session runs again.
      if (checked.outcome !== 'not-saved') {
        log(`${unit.key} ${pass.id ?? 'one'}: checked again, ${checked.outcome}`);
        pushPass(checked);
        continue;
      }
    }
    if (existsSync(dir)) {
      const aside = `${dir}.attempt-${Date.now()}`;
      renameSync(dir, aside);
      log(`${unit.key} ${pass.id ?? 'one'}: run again; the earlier attempt is in ${relative(out, aside)}`);
    }
    mkdirSync(instances, { recursive: true });
    copyCase(plan.source, folder);
    const prompt = passPrompt({ caseName: plan.caseName, identifier: node.identifier, sacmId: node.sacmId, pass: pass.id });
    const ran = options.dryRun
      ? await dryPass(build, folder, instances, { caseName: plan.caseName, sacmId: node.sacmId, pass: pass.id })
      : await claudePass(build, dir, folder, instances, prompt, context.agents[unit.side], context.tools[unit.side], context.env);
    pushPass(await checkPass({ build, plan, node, pass, unitDir, dir, folder, ran }));
  }
  const done = record();
  writeJson(recordPath, done);
  return done;
}

// A unit the harness failed part way through: the passes it finished, as
// recorded after each, kept; each other pass an error, run again by a run
// going on.
function failedUnitRecord(unit, error) {
  const recordPath = join(out, unit.dir, 'record.json');
  const recorded = existsSync(recordPath) ? readJson(recordPath) : null;
  return {
    case: unit.plan.caseName,
    casePath: unit.plan.casePath,
    node: unit.node.identifier,
    sacmId: unit.node.sacmId,
    side: unit.side,
    sha: unit.build.sha,
    sccgVersion: unit.build.sccgVersion,
    run: unit.run,
    dryRun: options.dryRun,
    finishedAt: new Date().toISOString(),
    error: String(error?.message ?? error),
    passes: failedPasses(unit.node.passes, recorded?.passes),
  };
}

async function runAll() {
  const buildsPath = join(out, 'builds.json');
  if (!existsSync(buildsPath)) throw new Error(`no ${buildsPath}: run the build stage first`);
  const builds = readJson(buildsPath);
  for (const side of SIDES) {
    if (!builds[side].sha.startsWith(options[side])) throw new Error(`builds.json's ${side} is ${builds[side].sha}, not ${options[side]}: build again`);
    if (sha256File(builds[side].afMcp) !== builds[side].afMcpSha256) throw new Error(`the ${side}'s af-mcp changed since it was built: build again`);
  }
  const expected = expectedSccg(options);
  // The auto-updater off, so Claude Code is the same version all run.
  // The plan alone, never the API: the variables that would bill it are
  // removed, and the manifest names them (never their values).
  const { env, removed: removedEnv } = planOnlyEnv({ ...process.env, DISABLE_AUTOUPDATER: '1' });
  if (removedEnv.length) log(`left out of every session, so it runs on the Claude plan: ${removedEnv.join(', ')}`);
  const versionBefore = options.dryRun ? 'dry-run' : claudeVersion(options.claude, env);
  const early = pinFailures({ expected, builds, model: options.model, claudeVersions: [versionBefore] });
  if (early.length) {
    for (const failure of early) console.error(`refused: ${failure}`);
    return false;
  }

  const agents = {};
  const tools = {};
  for (const side of SIDES) {
    agents[side] = parseAgentDefinition(readFileSync(builds[side].passReviewer, 'utf8'));
    tools[side] = sessionTools(agents[side], SERVER);
  }

  // Each case's folder frozen once, into <out>/cases/, and hashed: every
  // pass copies its case from there, never from the checkout. A run going
  // on must find the copy it began with.
  const manifestBefore = existsSync(join(out, 'manifest.json')) ? readJson(join(out, 'manifest.json')) : null;
  const frozen = [];
  for (const spec of options.cases) {
    const source = resolve(repo, spec.path);
    const into = join(out, 'cases', folderName(spec.path));
    if (!existsSync(into) && folderSize(dirname(source)) > CASE_FOLDER_MAX) throw new Error(`${dirname(source)} is over 64 MB; put the case in a folder of its own`);
    const expectedDigest = manifestBefore?.cases?.find((entry) => entry.path === spec.path)?.folderSha256 ?? null;
    frozen.push({ spec, ...freezeCase(source, into, expectedDigest) });
  }

  // The plan: each case's nodes and passes, as each commit gives them.
  const plans = [];
  for (const [at, spec] of options.cases.entries()) {
    for (const side of SIDES) {
      const plan = await planCase(builds[side], spec, frozen[at].source, join(out, 'plan', `${at}-${side}`));
      plans.push({ side, spec, plan });
      log(`${side}: ${spec.path}, ${plan.rows} row(s) in its tree, ${plan.nodes.length} node(s) planned, ${plan.nodes.reduce((sum, node) => sum + node.passes.length, 0)} pass(es)${plan.skipped.length ? `, ${plan.skipped.length} without a review` : ''}`);
    }
  }
  const seen = new Set();
  for (const { side, spec, plan } of plans) {
    for (const node of plan.nodes) {
      const key = `${side}/${spec.path}/${node.identifier}`;
      if (seen.has(key)) throw new Error(`${spec.path} ${node.identifier} is named twice in --cases`);
      seen.add(key);
    }
  }
  const planned = planFailures(plans);
  if (planned.length) {
    for (const failure of planned) console.error(`refused: ${failure}`);
    return false;
  }
  const units = [];
  for (const { side, plan } of plans) {
    for (const node of plan.nodes) {
      for (let run = 1; run <= options.runs; run += 1) {
        const dir = ['runs', plan.folderName, folderName(node.identifier), side, `run${run}`].join('/');
        units.push({ side, build: builds[side], plan, node, run, key: dir.slice('runs/'.length), dir });
      }
    }
  }
  const manifestPath = join(out, 'manifest.json');
  const previous = existsSync(manifestPath) ? readJson(manifestPath) : null;
  const seed = options.seed ?? previous?.seed ?? Math.floor(Math.random() * 2 ** 31) + 1;
  const order = schedule(units, seed);

  const manifest = {
    format: 'assurance-forge-review-eval',
    version: 1,
    date: previous?.date ?? new Date().toISOString(),
    dryRun: options.dryRun,
    seed,
    concurrency: options.concurrency,
    runs: options.runs,
    budgetUsdPerSession: options.budgetUsd,
    timeoutMinutesPerSession: options.timeoutMinutes,
    model: options.dryRun ? null : options.model,
    modelSeen: null,
    claudeCodeVersion: versionBefore,
    autoUpdater: 'off (DISABLE_AUTOUPDATER=1)',
    billing: 'the Claude plan; no API key or provider reaches a session',
    environmentRemoved: removedEnv,
    expectedSccg: expected,
    sides: Object.fromEntries(
      SIDES.map((side) => [
        side,
        {
          sha: builds[side].sha,
          sccgSubmodule: builds[side].sccgSubmodule,
          sccgSubmoduleCheckedOut: builds[side].sccgSubmoduleCheckedOut,
          sccgVersion: builds[side].sccgVersion,
          serverVersion: builds[side].serverVersion,
          afMcpSha256: builds[side].afMcpSha256,
          passReviewerSha256: builds[side].passReviewerSha256,
          sessionTools: tools[side],
        },
      ]),
    ),
    promptTemplateSha256: sha256(PROMPT_TEMPLATE),
    // Each case as frozen in <out>/cases/: its file's hash and its whole
    // folder's (scratch.mjs folderDigest).
    cases: frozen.map(({ spec, source, digest }) => ({ path: spec.path, nodes: spec.nodes, copy: relative(out, dirname(source)).replaceAll('\\', '/'), sha256: sha256File(source), folderSha256: digest })),
    // The answer keys come with the seeded cases (L9's second PR).
    keys: [],
    plan: plans.map(({ side, spec, plan }) => ({ side, case: spec.path, nodes: plan.nodes, skipped: plan.skipped })),
    order: order.map((unit) => unit.key),
    units: order.map((unit) => unit.dir),
    finished: null,
    pinFailures: [],
  };
  if (previous && !sameRunSettings(previous, manifest)) {
    console.error(`refused: ${manifestPath} pins other commits, cases, runs, model, prompt or limits; use a new output folder`);
    return false;
  }
  writeFileSync(join(out, 'prompt-template.txt'), `${PROMPT_TEMPLATE}\n`);
  writeJson(manifestPath, manifest);

  log(`${order.length} unit(s), ${order.reduce((sum, unit) => sum + unit.node.passes.length, 0)} session(s), ${options.concurrency} at once, seed ${seed}${options.dryRun ? ', dry run' : `, ${options.model}`}`);
  const records = [];
  let stop = null;
  const context = { agents, tools, env };
  const runOne = async (unit) => {
    let record;
    try {
      record = await runUnit(unit, context);
    } catch (error) {
      // A unit that failed in the harness is recorded as an error, which a
      // run going on tries again, and the other units go on.
      record = failedUnitRecord(unit, error);
      writeJson(join(out, unit.dir, 'record.json'), record);
    }
    {
      records.push(record);
      const line = record.passes.map((pass) => `${pass.pass ?? 'one'} ${pass.outcome} ${pass.seconds}s ${pass.turns ?? '-'}t ${pass.costUsd ?? '-'}$`).join(', ');
      log(`${unit.key}: ${line}`);
      // A session on another model than the one pinned stops the run.
      const wrongModel = record.passes.find((pass) => !options.dryRun && pass.model && pass.model !== options.model);
      if (wrongModel) stop = `a session ran on ${wrongModel.model}, not ${options.model}`;
    }
  };
  await runPool(order, options.concurrency, runOne, () => Boolean(stop));

  const versionAfter = options.dryRun ? 'dry-run' : claudeVersion(options.claude, env);
  const sessions = records.flatMap((record) => record.passes.map((pass) => ({ ...pass, dryRun: record.dryRun })));
  manifest.modelSeen = [...new Set(sessions.map((session) => session.model).filter(Boolean))];
  manifest.claudeCodeVersionAfter = versionAfter;
  manifest.pinFailures = pinFailures({ expected, builds, model: options.dryRun ? null : options.model, claudeVersions: [versionBefore, versionAfter], sessions });
  if (stop) manifest.pinFailures.push(stop);
  manifest.finished = new Date().toISOString();
  writeJson(manifestPath, manifest);
  const failedSessions = sessions.filter((session) => session.outcome !== 'completed').length;
  if (manifest.pinFailures.length) for (const failure of manifest.pinFailures) console.error(`pin failed: ${failure}`);
  if (failedSessions) console.error(`${failedSessions} of ${sessions.length} session(s) did not complete`);
  return manifest.pinFailures.length === 0 && failedSessions === 0;
}

// ===== report =====

// The records of the units the manifest plans, and no others.
function plannedRecords(manifest) {
  return manifest.units.map((dir) => join(out, dir, 'record.json')).filter((path) => existsSync(path)).map(readJson);
}

const mean = (values) => {
  const known = values.filter((value) => typeof value === 'number');
  return known.length ? known.reduce((sum, value) => sum + value, 0) / known.length : null;
};
const median = (values) => {
  const known = values.filter((value) => typeof value === 'number').sort((a, b) => a - b);
  if (!known.length) return null;
  const middle = Math.floor(known.length / 2);
  return known.length % 2 ? known[middle] : (known[middle - 1] + known[middle]) / 2;
};
const round = (value, places = 2) => (value === null ? null : Math.round(value * 10 ** places) / 10 ** places);

// The first report: what ran, what each pass cost, and what each side
// filed. The scores against the answer keys come with the scorer (L9's
// third PR).
function report() {
  const manifestPath = join(out, 'manifest.json');
  if (!existsSync(manifestPath)) throw new Error(`no ${manifestPath}: run the run stage first`);
  const manifest = readJson(manifestPath);
  const records = plannedRecords(manifest);
  const missing = manifest.units.length - records.length;
  const sessions = records.flatMap((record) => record.passes.map((pass) => ({ ...pass, side: record.side, node: record.node, case: record.case, run: record.run, dryRun: record.dryRun })));
  const builds = readJson(join(out, 'builds.json'));
  const failures = pinFailures({
    expected: manifest.expectedSccg,
    builds,
    model: manifest.model,
    claudeVersions: [manifest.claudeCodeVersion, manifest.claudeCodeVersionAfter],
    sessions,
  });
  const sides = {};
  for (const side of SIDES) {
    const own = sessions.filter((session) => session.side === side);
    const outcomes = {};
    for (const session of own) outcomes[session.outcome] = (outcomes[session.outcome] ?? 0) + 1;
    const guidelines = {};
    for (const session of own) for (const finding of session.findings) for (const guideline of finding.guidelines) guidelines[guideline] = (guidelines[guideline] ?? 0) + 1;
    sides[side] = {
      sha: manifest.sides[side].sha,
      sccgVersion: manifest.sides[side].sccgVersion,
      units: records.filter((record) => record.side === side).length,
      sessions: own.length,
      outcomes,
      perPass: {
        secondsMean: round(mean(own.map((session) => session.seconds)), 1),
        secondsMedian: round(median(own.map((session) => session.seconds)), 1),
        turnsMean: round(mean(own.map((session) => session.turns)), 1),
        costUsdMean: round(mean(own.map((session) => session.costUsd)), 4),
        costUsdTotal: round(own.reduce((sum, session) => sum + (session.costUsd ?? 0), 0), 4),
      },
      findings: own.reduce((sum, session) => sum + session.findings.length, 0),
      passesMarkedNothingFound: own.filter((session) => session.coverage?.marked).length,
      guidelinesCited: guidelines,
      refusals: own.flatMap((session) => session.refusals.map((refusal) => refusal.code ?? 'no code')),
    };
  }
  if (missing) failures.push(`${missing} of ${manifest.units.length} planned unit(s) have no record`);
  // A record written part way through a unit lacks the passes not yet run.
  let missingPasses = 0;
  for (const record of records) {
    const planned = manifest.plan.find((entry) => entry.side === record.side && entry.case === record.casePath)?.nodes.find((node) => node.identifier === record.node)?.passes.length ?? 0;
    missingPasses += Math.max(0, planned - record.passes.length);
  }
  if (missingPasses) failures.push(`${missingPasses} planned pass(es) of recorded units have no result`);
  const notCompleted = sessions.filter((session) => session.outcome !== 'completed').length;
  const result = {
    comparable: failures.length === 0,
    sessionsNotCompleted: notCompleted,
    pinFailures: failures,
    model: manifest.model,
    claudeCodeVersion: manifest.claudeCodeVersion,
    dryRun: manifest.dryRun,
    sides,
    sessions: sessions.map(({ findings, marks, toolsCalled, ...rest }) => ({ ...rest, findings: findings.map((finding) => ({ id: finding.id, guidelines: finding.guidelines, problem: finding.problem })), tools: toolsCalled })),
  };
  writeJson(join(out, 'report.json'), result);

  const lines = [
    '# SCCG review-quality eval',
    '',
    `${manifest.dryRun ? 'A dry run (a scripted client, no model). ' : ''}Model \`${manifest.model ?? '-'}\`, Claude Code ${manifest.claudeCodeVersion}; ${manifest.runs} run(s) per node, ${manifest.concurrency} at once, at most ${manifest.budgetUsdPerSession} USD a session; seed ${manifest.seed}.`,
    '',
    ...(notCompleted ? [`**${notCompleted} session(s) did not complete**: see their rows below.`, ''] : []),
    failures.length ? `**Not comparable:**\n\n${failures.map((failure) => `- ${failure}`).join('\n')}` : 'The pins hold: the two sides may be compared.',
    '',
    '| | Baseline | Candidate |',
    '|---|---|---|',
    `| Commit | \`${sides.baseline.sha.slice(0, 12)}\` | \`${sides.candidate.sha.slice(0, 12)}\` |`,
    `| SCCG | ${sides.baseline.sccgVersion} | ${sides.candidate.sccgVersion} |`,
    `| Units (node reviews) | ${sides.baseline.units} | ${sides.candidate.units} |`,
    `| Pass sessions | ${sides.baseline.sessions} | ${sides.candidate.sessions} |`,
    `| Outcomes | ${JSON.stringify(sides.baseline.outcomes)} | ${JSON.stringify(sides.candidate.outcomes)} |`,
    `| Seconds per pass, mean (median) | ${sides.baseline.perPass.secondsMean} (${sides.baseline.perPass.secondsMedian}) | ${sides.candidate.perPass.secondsMean} (${sides.candidate.perPass.secondsMedian}) |`,
    `| Turns per pass, mean | ${sides.baseline.perPass.turnsMean ?? '-'} | ${sides.candidate.perPass.turnsMean ?? '-'} |`,
    `| Notional cost per pass, mean USD | ${sides.baseline.perPass.costUsdMean ?? '-'} | ${sides.candidate.perPass.costUsdMean ?? '-'} |`,
    `| Notional cost in all, USD | ${sides.baseline.perPass.costUsdTotal} | ${sides.candidate.perPass.costUsdTotal} |`,
    `| Findings | ${sides.baseline.findings} | ${sides.candidate.findings} |`,
    `| Passes marked nothing found | ${sides.baseline.passesMarkedNothingFound} | ${sides.candidate.passesMarkedNothingFound} |`,
    `| Guidelines cited | ${JSON.stringify(sides.baseline.guidelinesCited)} | ${JSON.stringify(sides.candidate.guidelinesCited)} |`,
    '',
    '## Each pass',
    '',
    '| Case | Node | Side | Run | Pass | Outcome | s | Turns | USD | Findings (guidelines) |',
    '|---|---|---|---|---|---|---|---|---|---|',
    ...sessions
      .sort((a, b) => `${a.case}/${a.node}/${a.pass}/${a.side}/${a.run}`.localeCompare(`${b.case}/${b.node}/${b.pass}/${b.side}/${b.run}`))
      .map(
        (session) =>
          `| ${session.case} | ${session.node} | ${session.side} | ${session.run} | ${session.pass ?? 'one'} | ${session.outcome} | ${session.seconds} | ${session.turns ?? '-'} | ${session.costUsd === null ? '-' : round(session.costUsd, 4)} | ${session.findings.map((finding) => finding.guidelines.join('+')).join(', ') || (session.coverage?.marked ? 'nothing found' : '-')} |`,
      ),
    '',
  ];
  writeFileSync(join(out, 'report.md'), lines.join('\n'));
  log(`report: ${join(out, 'report.md')}${failures.length ? ' (not comparable)' : ''}${notCompleted ? `, ${notCompleted} session(s) not completed` : ''}`);
  return failures.length === 0 && notCompleted === 0;
}

// ===== main =====

try {
  let passed = true;
  if (options.stage === 'build' || options.stage === 'all') passed = (await build()) && passed;
  if (passed && (options.stage === 'run' || options.stage === 'all')) passed = (await runAll()) && passed;
  if (options.stage === 'report' || (options.stage === 'all' && existsSync(join(out, 'manifest.json')))) passed = report() && passed;
  process.exit(passed ? 0 : 1);
} catch (error) {
  console.error(error.message ?? error);
  killLive();
  process.exit(1);
}
