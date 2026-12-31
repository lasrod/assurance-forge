// The SCCG review-quality eval (#1397, lane L9; docs/testing/review-eval.md):
// the same review cases, reviewed by Claude Code over af-mcp on two commits,
// the baseline (SCCG 0.11) and the candidate (0.12), with no API key and no
// provider call from Assurance Forge (RA1).
//
//   node scripts/eval/review-eval.mjs <build|run|stage2|report|clean-report|all> <out>
//     --baseline <sha> --candidate <sha> [--cases <path[#ID+ID],...>]
//     [--runs n] [--model <full id>] [--concurrency 2] [--budget-usd 1]
//     [--timeout-minutes 15] [--seed n] [--expect-sccg 0.11.0,0.12.x]
//     [--claude claude] [--dry-run] [--keyed-only] [--stage2 n]
//     [--reuse-baseline <earlier out>] [--deciding]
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
//   session that did not start, ended in an error, or saved a review that
//   does not cover its pass (incomplete) is run again. A pass left
//   unmarked whose reviewer said a guideline of it could not be judged
//   (cannot-judge) is kept, listed and counted not closed.
// report: report.md and report.json from the records; it refuses to compare
//   when the model or Claude Code version differs between sessions.
// clean-report: a one-stage sample of clean nodes, no verdict (#1614).
// all: build, run, then report, each only if the one before succeeded.
// stage2: with --stage2, once stage 1 is run and judged, decides from its
//   score which items get more runs (stages.mjs), pins them, and runs them.
// The deciding run (decided on 19 December 2026, "a cheaper deciding
//   eval"): --keyed-only reviews only the nodes the verdict uses;
//   --reuse-baseline takes the baseline's records from an earlier run with
//   the same pins, and runs only the candidate; --deciding is --keyed-only
//   --runs 3 --stage2 2.
//
// <out>/manifest.json comes first and pins everything: the arguments, the
// commits and the cases frozen into <out>/cases/ are written to it before
// anything else, and every stage compares the arguments it is given with
// the pinned ones, and the builds and the plan with theirs, refusing a
// difference before it writes. Every file is written whole (to .tmp, then
// renamed); a record that does not read is set aside and its unit run
// again, and the report counts it as missing.
// --dry-run: a scripted MCP client in place of the model, which marks every
//   pass as having found nothing; it checks the harness, not a review.
//
// Exits 0 when the stage did what it was asked, 1 when a pin or a session
// failed or the stage was refused, 2 on a usage error or an output folder
// inside a project.

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, dirname, join, parse, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { billingSourceLabel, billingFailure, claudeVersion, killTree, mcpClient, planOnlyEnv, readTranscript, runClaude, summarizeTranscript } from '../lib/claude-session.mjs';
import { aboveOf } from '../../ui/scripts/challenge-score.mjs';
import { caseParents, CASES_FOLDER, FROZEN, ANSWERS_SUFFIX, ANSWERS_FOLDER, fileSha256, frozenFiles, frozenProblems, frozenScope, keysInFolder, readFrozen, readKeys, repoPath, WRITTEN_PROFILES } from './keys.mjs';
import { copyCaseFolder, folderDigest, freezeCase, readJsonSafe, readPlannedRecord, readSavedReview, runPool, setAside, writeJsonAtomic, writeTextAtomic } from './scratch.mjs';
import {
  allTreeRows,
  argumentPins,
  failedPasses,
  folderName,
  dryFiles,
  keyedPlan,
  stageTwoNodes,
  keysChanged,
  reuseProblems,
  reusedUnits,
  mergedPasses,
  onlyDigest,
  packetProblem,
  parseAgentDefinition,
  parseArguments,
  passOutcome,
  cannotJudgeStated,
  recordsAssessments,
  RESULT_OUTCOMES,
  stoppingPackages,
  NO_PACKET_CODES,
  passPrompt,
  pinDifferences,
  pinFailures,
  catalogueChange,
  planFailures,
  planNodes,
  resumeAction,
  earlierAttempts,
  leftOpen,
  passesLeftOpen,
  PROMPT_TEMPLATE,
  schedule,
  sccgMatches,
  sessionTools,
  unitDone,
  USAGE,
  UsageError,
  recordMismatch,
  reusedFault,
  validRecord,
} from './eval-lib.mjs';
import { normalizeReport, passCoverage, passFindings } from './normalize.mjs';
import { cleanSample, refusedMarkdown, ScoreRefusal, scoreEval, verdictMarkdown } from './score.mjs';
import { readJudging, writeSpotCheck } from './judge-findings.mjs';
import { JUDGING_FOLDER, judgeSystem, modeOf } from './judging.mjs';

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
// An earlier output folder's baseline, taken as it is (--reuse-baseline):
// the baseline is then neither built nor run here.
if (options.reuseBaseline) options.reuseBaseline = resolve(options.reuseBaseline);
const REUSED = options.reuseBaseline ? 'baseline' : null;
// The sides this run reviews.
const RUN_SIDES = SIDES.filter((side) => side !== REUSED);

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
// Every file is written whole or not at all.
const writeJson = writeJsonAtomic;
const MANIFEST = join(out, 'manifest.json');
const BUILDS = join(out, 'builds.json');
const MANIFEST_FORMAT = 'assurance-forge-review-eval';
const MANIFEST_VERSION = 3;

// A stage that will not go on: said as `refused: ...`, exit 1.
class Refusal extends Error {}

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
  if (typeof status.sccg_version !== 'string' || typeof status.server_version !== 'string') {
    throw new Error(`af-mcp at ${sha} answered status without sccg_version or server_version: ${JSON.stringify(status).slice(0, 200)}`);
  }
  const passReviewer = join(src, PASS_REVIEWER);
  return {
    sha,
    // The submodule commit the tree records, and the one checked out.
    sccgSubmodule: git(['rev-parse', `HEAD:${SCCG_SUBMODULE}`], src),
    sccgSubmoduleCheckedOut: git(['rev-parse', 'HEAD'], join(src, SCCG_SUBMODULE)),
    sccgVersion: status.sccg_version,
    serverVersion: status.server_version,
    src,
    afMcp,
    afMcpSha256: sha256File(afMcp),
    passReviewer,
    passReviewerSha256: sha256File(passReviewer),
    // Read here, so a definition that does not parse stops the build.
    sessionTools: sessionTools(parseAgentDefinition(readFileSync(passReviewer, 'utf8')), SERVER),
  };
}

// What the manifest pins of a build: everything but its paths on disk.
const SIDE_PINS = ['sha', 'sccgSubmodule', 'sccgSubmoduleCheckedOut', 'sccgVersion', 'serverVersion', 'afMcpSha256', 'passReviewerSha256', 'sessionTools'];
const sidePins = (build) => Object.fromEntries(SIDE_PINS.map((name) => [name, build[name]]));
const differingPins = (pinned, build) => SIDE_PINS.filter((name) => JSON.stringify(pinned[name]) !== JSON.stringify(build[name]));

async function build(manifest) {
  const full = Object.fromEntries(RUN_SIDES.map((side) => [side, manifest.pins[side]]));
  const made = new Map();
  for (const sha of new Set(Object.values(full))) made.set(sha, await buildOne(sha));
  const builds = Object.fromEntries(RUN_SIDES.map((side) => [side, made.get(full[side])]));
  // A reused side is the build the earlier run pinned: its pins, and its
  // source folder for the catalogue the plans are compared by.
  if (REUSED) builds[REUSED] = reusedBuild(manifest);
  const expected = manifest.pins.expectedSccg;
  for (const side of SIDES) log(`${side} ${builds[side].sha.slice(0, 12)}: SCCG ${builds[side].sccgVersion}, Assurance Forge ${builds[side].serverVersion}`);
  const wrong = SIDES.filter((side) => !sccgMatches(builds[side].sccgVersion, expected[side]));
  if (wrong.length) {
    // Neither pinned nor recorded: the run stage finds no build to use.
    for (const side of wrong) console.error(`the ${side} reports SCCG ${builds[side].sccgVersion}, not ${expected[side]}`);
    return false;
  }
  // A build again must be the build pinned: the same af-mcp, pass reviewer
  // and catalogue, byte for byte.
  if (manifest.sides !== null) {
    for (const side of SIDES) {
      const differ = differingPins(manifest.sides[side], builds[side]);
      if (differ.length) throw new Refusal(`the ${side} ${side === REUSED ? 'reused' : 'built again'} differs from the build ${MANIFEST} pins in ${differ.join(', ')}; use a new output folder`);
    }
  } else {
    manifest.sides = Object.fromEntries(SIDES.map((side) => [side, sidePins(builds[side])]));
    writeJson(MANIFEST, manifest);
  }
  writeJson(BUILDS, builds);
  return true;
}

// The builds of builds.json, each the build the manifest pins, with its
// af-mcp and pass reviewer still the files hashed.
function pinnedBuilds(manifest) {
  if (manifest.sides === null) throw new Refusal(`${MANIFEST} pins no builds yet: run the build stage first`);
  const valid = (value) => value !== null && typeof value === 'object' && RUN_SIDES.every((side) => value[side] && typeof value[side].afMcp === 'string' && typeof value[side].passReviewer === 'string') && (!REUSED || (value[REUSED] && value[REUSED].reused === true && typeof value[REUSED].src === 'string'));
  const read = readJsonSafe(BUILDS, valid);
  if (read.state !== 'ok') throw new Refusal(`${BUILDS} is ${read.state === 'missing' ? 'not there' : `damaged (${read.why})`}: run the build stage again`);
  const builds = read.value;
  for (const side of SIDES) {
    const differ = differingPins(manifest.sides[side], builds[side]);
    if (differ.length) throw new Refusal(`builds.json's ${side} differs from the build ${MANIFEST} pins in ${differ.join(', ')}: run the build stage again`);
    if (side === REUSED) continue;
    if (!existsSync(builds[side].afMcp) || sha256File(builds[side].afMcp) !== manifest.sides[side].afMcpSha256) throw new Refusal(`the ${side}'s af-mcp changed since it was built: run the build stage again`);
    if (!existsSync(builds[side].passReviewer) || sha256File(builds[side].passReviewer) !== manifest.sides[side].passReviewerSha256) throw new Refusal(`the ${side}'s pass reviewer changed since it was built: run the build stage again`);
  }
  return builds;
}

// The keys the manifest pins, read now and refused when not as pinned:
// a Map of each keyed case's path to its key.
function pinnedKeys(manifest) {
  const keys = new Map();
  for (const { case: path, path: keyPath, sha256: pinned } of manifest.keys ?? []) {
    const bytes = readFileSync(join(repo, keyPath));
    if (sha256(bytes) !== pinned) throw new Refusal(`${keyPath} is not the key ${MANIFEST} pins`);
    keys.set(path, JSON.parse(bytes.toString('utf8')));
  }
  return keys;
}

// The reused side, as pinFailures checks its sessions: on the Claude Code
// version the earlier run pinned.
const reusedPin = (manifest) => (manifest.baselineFrom ? { side: 'baseline', claudeCodeVersion: manifest.baselineFrom.claudeCodeVersion } : null);

// ===== the reused baseline =====

// The earlier run's manifest, checked to be the one this run pinned.
function reusedManifest(manifest) {
  const path = join(options.reuseBaseline, 'manifest.json');
  if (!existsSync(path)) throw new Refusal(`${path} is not there: the run whose baseline is reused is gone`);
  const bytes = readFileSync(path);
  if (manifest.baselineFrom && sha256(bytes) !== manifest.baselineFrom.manifestSha256) throw new Refusal(`${path} changed since this run pinned it; use a new output folder`);
  return { manifest: JSON.parse(bytes.toString('utf8')), sha256: sha256(bytes) };
}

// The reused side as builds.json holds it: the earlier run's pins and the
// source folder its catalogue is read from, never an af-mcp to run.
function reusedBuild(manifest) {
  const earlier = readJsonSafe(join(options.reuseBaseline, 'builds.json'));
  if (earlier.state !== 'ok' || typeof earlier.value?.baseline?.src !== 'string') throw new Refusal(`${join(options.reuseBaseline, 'builds.json')} does not read: the reused run's build folder is needed for its catalogue`);
  return { ...manifest.baselineFrom.sides, reused: true, src: earlier.value.baseline.src };
}

// The reused baseline's units, copied whole from the earlier run into this
// one under the same folders: each record must be its unit's, complete (a
// result for every planned pass), of the pinned SCCG and run kind, and is
// pinned by its SHA-256 the first time; later stages refuse one changed.
function takeReused(manifest, units, planned) {
  const pinned = new Map((manifest.baselineFrom.records ?? []).map((one) => [one.dir, one.sha256]));
  const records = [];
  for (const unit of units) {
    const from = join(options.reuseBaseline, unit.dir);
    const into = join(out, unit.dir);
    if (!existsSync(join(into, 'record.json'))) {
      if (!existsSync(join(from, 'record.json'))) throw new Refusal(`${from} holds no record to reuse`);
      cpSync(from, into, { recursive: true });
    }
    const path = join(into, 'record.json');
    const read = readJsonSafe(path, validRecord);
    if (read.state !== 'ok') throw new Refusal(`the reused record ${unit.dir} does not read (${read.why ?? read.state})`);
    const record = read.value;
    if (record.side !== unit.side || record.casePath !== unit.case || record.node !== unit.node || record.run !== unit.run) throw new Refusal(`the reused record ${unit.dir} is another unit's`);
    const node = planned.find((entry) => entry.case === unit.case)?.nodes.find((one) => one.identifier === unit.node);
    const mismatch = recordMismatch(record, manifest.sides[REUSED], manifest.pins.dryRun, node);
    if (mismatch) throw new Refusal(`the reused record ${unit.dir} ${mismatch}`);
    if (!node.passes.every((pass) => record.passes.some((entry) => entry.pass === pass.id && RESULT_OUTCOMES.includes(entry.outcome) && !leftOpen(entry, pass.guidelines)))) throw new Refusal(`the reused record ${unit.dir} has no result for a pass it plans: a baseline is reused only complete`);
    const hash = sha256File(path);
    const source = join(from, 'record.json');
    const fault = reusedFault({ taken: hash, pinned: pinned.get(unit.dir), source: existsSync(source) ? sha256File(source) : null });
    if (fault) throw new Refusal(`the reused record ${unit.dir} ${fault}; use a new output folder`);
    records.push({ dir: unit.dir, sha256: hash });
  }
  return records;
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
// Why the run stops early, once something says it must: no unit starts
// after it, no pass of a unit under way, and the sessions running are
// killed at once.
let stopReason = null;
const stopRun = (why) => {
  if (stopReason === null) {
    stopReason = why;
    console.error(`stopping the run: ${why}`);
  }
  killLive();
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
  return withClient(build, folder, instances, async (mcp) => {
    const answer = await mcp.tool('open_case', { path: caseName });
    if (!('review' in answer) || (answer.review !== null && typeof answer.review !== 'string')) throw new Error(`open_case answered no review name: ${JSON.stringify(answer).slice(0, 200)}`);
    return answer.review;
  });
}

// One case on one commit: its nodes to review, by identifier and SACM id,
// and each one's passes as that commit's packet gives them.
async function planCase(build, spec, source, scratch) {
  const caseName = basename(source);
  const folder = join(scratch, 'case');
  rmSync(scratch, { recursive: true, force: true });
  copyCase(source, folder);
  return withClient(build, folder, join(scratch, 'instances'), async (mcp) => {
    await mcp.tool('open_case', { path: caseName });
    const rows = await treeRows(mcp);
    const { nodes, skipped } = await planNodes({ path: spec.path, wanted: spec.nodes, rows, packet: (id) => mcp.tool('review_packet', { node: id, passes_only: true }) });
    return { caseName, source, casePath: spec.path, folderName: folderName(spec.path), rows: rows.length, nodes, skipped };
  });
}

// The scripted pass of a dry run: what a reviewer does that marks the pass
// as having found nothing or, where dryFiles says so, files one finding
// under the pass's first guideline.
async function dryPass(build, folder, instances, { caseName, sacmId, pass, guidelines, file }) {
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
    if (typeof packet.packet_ref !== 'string') throw new Error(`review_packet answered no packet_ref: ${JSON.stringify(packet).slice(0, 200)}`);
    if (file) {
      const [guideline, ...rest] = guidelines;
      // af-mcp from L6b (#1440) on takes one `guideline`; an earlier one
      // the list `guidelines`, and each refuses the other's field. The
      // one form first, the other on its refusal; both refused fails.
      const asked = { packet: packet.packet_ref, ...(pass ? { pass } : {}), problem: "A dry run's scripted finding: no model reviewed this node." };
      try {
        await call(mcp, 'file_finding', { ...asked, guideline });
      } catch (one) {
        try {
          await call(mcp, 'file_finding', { ...asked, guidelines: [guideline] });
        } catch (other) {
          throw new Error(`file_finding refused both forms: ${one.message}; ${other.message}`);
        }
      }
      if (rest.length && recordsAssessments(build.sessionTools)) {
        await call(mcp, 'assess', { packet: packet.packet_ref, assessments: rest.map((guideline) => ({ guideline, code: 'no_finding' })) });
      }
    } else await call(mcp, 'mark_nothing_found', pass ? { packet: packet.packet_ref, pass } : { packet: packet.packet_ref });
    await call(mcp, 'save_review', {});
  }).catch((caught) => {
    error = caught instanceof Error ? caught.message : String(caught);
  });
  return {
    exitCode: error ? 1 : 0,
    timedOut: false,
    spawnError: null,
    seconds: (Date.now() - started) / 1000,
    summary: { model: null, modelsUsed: [], claudeCodeVersion: null, billingSource: null, final: null, turns: null, costUsd: null, toolsCalled, refusals: error ? [{ code: null, text: error }] : [] },
  };
}

async function claudePass(build, dir, folder, instances, prompt, agent, tools, env) {
  const work = join(dir, 'work');
  mkdirSync(work, { recursive: true });
  const config = join(dir, 'mcp.json');
  writeJson(config, { mcpServers: { [SERVER]: { command: resolve(build.afMcp), args: ['--allow', folder], env: { ASSURANCE_FORGE_INSTANCES: instances } } } });
  const agents = join(dir, 'agents.json');
  writeJson(agents, { 'pass-reviewer': { description: agent.description, prompt: agent.body, tools } });
  writeTextAtomic(join(dir, 'prompt.txt'), `${prompt}\n`);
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
    // A session billing an API account, or on another model, is stopped at
    // its init event, before its first turn, and so is the whole run.
    onInit: (init) => {
      const billing = billingFailure({ model: init.model ?? null, claudeCodeVersion: init.claude_code_version ?? null, billingSource: billingSourceLabel(init.apiKeySource) });
      if (billing) stopRun(billing);
      else if (init.model !== options.model) stopRun(`a session ran on ${JSON.stringify(init.model)}, not ${options.model}`);
    },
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
  // Null where no report was read: what follows says so, never "covered".
  const recorded = recordsAssessments(build.sessionTools);
  const request = { node: node.sacmId, pass: pass.id, guidelines: pass.guidelines, recordsAssessments: recorded };
  const coverage = normalized ? passCoverage(normalized, request) : null;
  const { summary } = ran;
  // A pass left open is cannot-judge only where the answer names a
  // guideline of it with the code and a supporting package the packet sent
  // (stoppingPackages; #1397, L6a); the packet is read again, from the
  // case the session left unchanged, only for such an answer.
  // A build whose pass reviewer has `assess` (L6c) records it instead, and
  // its answer is not read for it: there a pass with a guideline left
  // unassessed is incomplete, whatever else could not be judged.
  let cannotJudge = recorded ? (coverage?.cannotJudge ?? []).map((each) => each.guideline) : [];
  const answer = summary.final?.result;
  if (!recorded && coverage !== null && !coverage.covered && typeof answer === 'string' && /cannot[-_ ]judge/i.test(answer)) {
    try {
      const packet = await withClient(build, folder, join(dir, 'check-instances'), async (mcp) => {
        await mcp.tool('open_case', { path: plan.caseName });
        return mcp.tool('review_packet', pass.id ? { node: node.sacmId, pass: pass.id } : { node: node.sacmId });
      });
      cannotJudge = cannotJudgeStated(answer, pass.guidelines ?? [], stoppingPackages(packet.packet?.data_packages, build.sccgVersion));
    } catch (error) {
      reportError = reportError ?? `the check's own client, reading the packet: ${error.message}`;
      checkFailed = true;
    }
  }
  const samePass = (entry) => entry.node === node.sacmId && entry.pass === pass.id;
  const initSeen = summary.model != null || summary.claudeCodeVersion != null;
  const scratchCase = join(folder, plan.caseName);
  return {
    pass: pass.id,
    packetDigest: onlyDigest(saved.report?.snapshots, node.sacmId),
    outcome: passOutcome({ dryRun: options.dryRun, exitCode: ran.exitCode, timedOut: ran.timedOut, spawnError: ran.spawnError, final: summary.final, initSeen, checkFailed, saved: normalized !== null, covered: coverage !== null && coverage.covered, cannotJudge: !recorded && cannotJudge.length > 0 }),
    // The guidelines that could not be judged: as the review records them
    // (L6c; the package of each is in `coverage`), or as the answer of a
    // reviewer without `assess` says (L6a).
    cannotJudge,
    seconds: ran.seconds === null ? null : Math.round(ran.seconds * 10) / 10,
    turns: summary.turns,
    costUsd: summary.costUsd,
    model: summary.model,
    billingSource: summary.billingSource,
    modelsUsed: summary.modelsUsed,
    claudeCodeVersion: summary.claudeCodeVersion,
    exitCode: ran.exitCode,
    timedOut: ran.timedOut,
    spawnError: ran.spawnError,
    // Shown only: a dry run, or a session with no result event, has none.
    resultSubtype: summary.final === null ? null : (summary.final.subtype ?? null),
    caseChanged: !existsSync(scratchCase) || !readFileSync(scratchCase).equals(readFileSync(plan.source)),
    toolsCalled: summary.toolsCalled,
    refusals: summary.refusals,
    coverage,
    report: reportFile ? relative(unitDir, join(folder, reportFile)).replaceAll('\\', '/') : null,
    reportError,
    shape: normalized === null ? null : normalized.shape,
    findings: normalized ? passFindings(normalized, request) : [],
    withdrawn: normalized ? normalized.withdrawn.filter(samePass).length : 0,
    marks: normalized ? normalized.coverage.filter(samePass) : [],
  };
}

// A session recorded before, as checkPass needs it: from its transcript
// where there is one, else (a dry run, or a transcript gone) from the
// record, which validRecord has checked holds every field. With no
// transcript there is no result event: a real session's then reads as
// no-result, and runs again.
function ranBefore(dir, before) {
  const transcript = join(dir, 'transcript.jsonl');
  const summary = existsSync(transcript)
    ? summarizeTranscript(readTranscript(transcript))
    : { model: before.model, modelsUsed: before.modelsUsed, claudeCodeVersion: before.claudeCodeVersion, billingSource: before.billingSource, final: null, turns: before.turns, costUsd: before.costUsd, toolsCalled: before.toolsCalled, refusals: before.refusals };
  return { exitCode: before.exitCode, timedOut: before.timedOut, spawnError: before.spawnError, seconds: before.seconds, summary };
}

// A unit's record as the run wrote it, or null: one that does not read, or
// is not this unit's, is set aside as damaged and the unit runs again.
function readRecord(unit, recordPath) {
  const read = readJsonSafe(recordPath, (record) => validRecord(record, unit.build.sccgVersion) && sameUnit(unit, record));
  if (read.state === 'missing') return null;
  const why = read.state === 'damaged' ? read.why : recordMismatch(read.value, unit.build, options.dryRun, unit.node);
  if (!why) return read.value;
  const aside = setAside(recordPath);
  log(`${unit.key}: record.json is damaged (${why}); set aside as ${relative(out, aside)}, and the unit runs again`);
  return null;
}
const sameUnit = (unit, record) => record.side === unit.side && record.casePath === unit.plan.casePath && record.node === unit.node.identifier && record.run === unit.run;

// One unit: one node's review on one commit in one run, pass by pass, each
// pass a session on a scratch copy of its own, as the review skill gives
// each pass a reviewer that has not seen the others' work. A run going on
// keeps each pass's result, checks again a pass the harness failed to
// check (its session and saved review kept), and runs again only a session
// that did not run as a review, saved a review that does not cover its
// pass, or whose saved review is gone.
async function runUnit(unit, context) {
  const { build, plan, node } = unit;
  const unitDir = join(out, unit.dir);
  const recordPath = join(unitDir, 'record.json');
  const previous = readRecord(unit, recordPath);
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
    passes: mergedPasses(node.passes, passes, previous === null ? [] : previous.passes),
  });
  // Written after each pass, so an interruption loses at most the pass
  // under way.
  // Each session opens its own copy. Never pool passes from different
  // packet sets in a single review, including after a resumed run.
  const pushPass = (entry) => {
    const problem = packetProblem([...passes, entry], build.sccgVersion);
    if (problem) throw new Refusal(`${unit.key}: ${problem}, start a new review`);
    passes.push(entry);
    writeJson(recordPath, record());
  };
  for (const pass of node.passes) {
    // A run stopping starts no further session; the passes not run stay
    // unrecorded, and a run going on runs them.
    if (stopReason !== null) break;
    const dir = join(unitDir, `pass-${folderName(pass.id === null ? 'one' : pass.id)}`);
    const folder = join(dir, 'case');
    const instances = join(dir, 'instances');
    // Undefined when the record has no entry for the pass: run it.
    const before = previous === null ? null : (previous.passes.find((entry) => entry.pass === pass.id) ?? null);
    const action = resumeAction(before, pass.guidelines);
    if (action === 'keep') {
      pushPass(before);
      continue;
    }
    if (action === 'recheck') {
      const checked = await checkPass({ build, plan, node, pass, unitDir, dir, folder, ran: ranBefore(dir, before) });
      // Gone, the saved review cannot be checked: the session runs again.
      if (checked.outcome !== 'not-saved') {
        log(`${unit.key} ${pass.id ?? 'one'}: checked again, ${checked.outcome}`);
        // The same session: the attempts before it are its own.
        pushPass({ ...checked, earlier: before.earlier ?? [] });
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
      ? await dryPass(build, folder, instances, { caseName: plan.caseName, sacmId: node.sacmId, pass: pass.id, guidelines: pass.guidelines, file: dryFiles({ seed: context.seed, side: unit.side, casePath: plan.casePath, node: node.identifier, pass: pass.id, run: unit.run }) })
      : await claudePass(build, dir, folder, instances, prompt, context.agents[unit.side], context.tools[unit.side], context.env);
    pushPass({ ...(await checkPass({ build, plan, node, pass, unitDir, dir, folder, ran })), earlier: earlierAttempts(before) });
  }
  const done = record();
  writeJson(recordPath, done);
  return done;
}

// A unit the harness failed part way through: the passes it finished, as
// recorded after each, kept; each other pass an error, run again by a run
// going on.
function failedUnitRecord(unit, error) {
  const recorded = readRecord(unit, join(out, unit.dir, 'record.json'));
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
    error: error instanceof Error ? error.message : String(error),
    passes: failedPasses(unit.node.passes, recorded === null ? [] : recorded.passes),
  };
}

async function runAll(manifest) {
  const { pins } = manifest;
  const builds = pinnedBuilds(manifest);
  // The auto-updater off, so Claude Code is the same version all run.
  // The plan alone, never the API: the variables that would bill it are
  // removed, and the manifest names them (never their values).
  const { env, removed: removedEnv } = planOnlyEnv({ ...process.env, DISABLE_AUTOUPDATER: '1' });
  if (removedEnv.length) log(`left out of every session, so it runs on the Claude plan: ${removedEnv.join(', ')}`);
  const versionBefore = options.dryRun ? 'dry-run' : claudeVersion(options.claude, env);
  if (manifest.claudeCodeVersion !== null && manifest.claudeCodeVersion !== versionBefore) {
    throw new Refusal(`${MANIFEST} pins Claude Code ${manifest.claudeCodeVersion}, and claude --version now says ${versionBefore}; use a new output folder`);
  }
  const early = pinFailures({ expected: pins.expectedSccg, builds: manifest.sides, model: pins.model, claudeVersions: [versionBefore] });
  if (early.length) throw new Refusal(early.join('; '));
  const reused = REUSED ? reusedManifest(manifest).manifest : null;

  // pinnedBuilds checked each pass reviewer against its hash.
  const agents = {};
  const tools = {};
  for (const side of RUN_SIDES) {
    agents[side] = parseAgentDefinition(readFileSync(builds[side].passReviewer, 'utf8'));
    tools[side] = manifest.sides[side].sessionTools;
  }

  // The plan: each case's nodes and passes, as each commit gives them,
  // from the cases frozen in <out>/cases/.
  // A reused side's plan is the earlier run's; with --keyed-only each
  // side's plan is cut to the keyed nodes (keyedPlan), failing closed on a
  // keyed node not planned.
  const keys = pins.keyedOnly ? pinnedKeys(manifest) : null;
  const plans = [];
  // How many of the candidate's planned nodes are keyed: the report says.
  const keyedCount = { keyed: 0, of: 0 };
  for (const [at, entry] of manifest.cases.entries()) {
    const spec = { path: entry.path, nodes: entry.nodes };
    for (const side of SIDES) {
      let plan;
      if (side === REUSED) {
        const earlier = reused.plan.find((one) => one.side === side && one.case === spec.path);
        if (!earlier) throw new Refusal(`the reused run plans no ${side} of ${spec.path}`);
        plan = { caseName: basename(spec.path), source: frozenSource(entry), casePath: spec.path, folderName: folderName(spec.path), rows: null, nodes: earlier.nodes, skipped: earlier.skipped ?? [] };
      } else plan = await planCase(builds[side], spec, frozenSource(entry), join(out, 'plan', `${at}-${side}`));
      if (keys) {
        if (side === 'candidate') keyedCount.of += plan.nodes.length;
        const key = keys.get(spec.path);
        if (!key) throw new Refusal(`--keyed-only: ${spec.path} has no answer key`);
        try {
          plan = keyedPlan(plan, key);
        } catch (error) {
          throw new Refusal(error.message);
        }
      }
      if (keys && side === 'candidate') keyedCount.keyed += plan.nodes.length;
      plans.push({ side, spec, plan });
      log(`${side}${side === REUSED ? ' (reused)' : ''}: ${spec.path}, ${plan.rows ?? '-'} row(s) in its tree, ${plan.nodes.length} node(s) planned${keys ? ' (the keyed nodes)' : ''}, ${plan.nodes.reduce((sum, node) => sum + node.passes.length, 0)} pass(es)${plan.skipped.length ? `, ${plan.skipped.length} without a review` : ''}`);
    }
  }
  const seen = new Set();
  for (const { side, spec, plan } of plans) {
    for (const node of plan.nodes) {
      const key = `${side}/${spec.path}/${node.identifier}`;
      if (seen.has(key)) throw new Refusal(`${spec.path} ${node.identifier} is named twice in --cases`);
      seen.add(key);
    }
  }
  // Each side's catalogue, from its build's SCCG submodule: what the
  // candidate's added to or removed from a pass is all its plan may differ
  // by from the baseline's.
  const catalogues = {};
  for (const side of SIDES) {
    const path = join(builds[side].src, 'external', 'safety-case-core-guidelines', 'dist', 'sccg.full.json');
    if (!existsSync(path)) throw new Refusal(`the ${side}'s SCCG catalogue is not at ${path}`);
    catalogues[side] = JSON.parse(readFileSync(path, 'utf8'));
    if (catalogues[side].sccg_version !== builds[side].sccgVersion) throw new Refusal(`the ${side}'s catalogue is SCCG ${catalogues[side].sccg_version}, and its af-mcp reports ${builds[side].sccgVersion}`);
  }
  const planned = planFailures(plans, { change: catalogueChange(catalogues.baseline, catalogues.candidate) });
  if (planned.length) throw new Refusal(planned.join('; '));
  const plan = plans.map(({ side, spec, plan: one }) => ({ side, case: spec.path, nodes: one.nodes, skipped: one.skipped }));

  // Stage 1: runs 1 to `runs` of every planned node, on each side this run
  // reviews. Stage 2, once decided (stage2 stage): `stage2Runs` more runs of
  // the nodes it picked, after them.
  const unitsOf = (nodesOf, runs) => {
    const made = [];
    for (const { side, plan: one } of plans) {
      if (side === REUSED) continue;
      for (const node of one.nodes.filter((entry) => nodesOf(one.casePath, entry))) {
        for (const run of runs) {
          const dir = ['runs', one.folderName, folderName(node.identifier), side, `run${run}`].join('/');
          made.push({ side, build: builds[side], plan: one, node, run, key: dir.slice('runs/'.length), dir });
        }
      }
    }
    return made;
  };
  const range = (from, count) => Array.from({ length: count }, (_, at) => from + at);
  const firstOrder = schedule(unitsOf(() => true, range(1, pins.runs)), pins.seed);
  const stageTwo = manifest.stage2?.needed ? manifest.stage2.nodes : null;
  const secondOrder = stageTwo ? schedule(unitsOf((path, node) => stageTwo.some((one) => one.case === path && one.identifier === node.identifier), range(pins.runs + 1, pins.stage2Runs)), pins.seed + 1) : [];
  const order = [...firstOrder, ...secondOrder];
  const toPin = (unit) => ({ dir: unit.dir, side: unit.side, case: unit.plan.casePath, node: unit.node.identifier, run: unit.run });
  // A reused side's units: the earlier run's of the nodes planned here,
  // every run it has, copied whole and pinned by hash.
  const reusedOnes = REUSED ? reusedUnits(reused, plan.filter((one) => one.side === REUSED)).map((unit) => ({ dir: unit.dir, side: unit.side, case: unit.case, node: unit.node, run: unit.run })) : [];
  const pinnedUnits = [...reusedOnes, ...order.map(toPin)];

  // The plan is pinned before the first session; a run going on must plan
  // the same, unit for unit. Stage 2's units are pinned once it is decided.
  const stageOneUnits = [...reusedOnes, ...firstOrder.map(toPin)];
  if (manifest.plan === null) {
    manifest.plan = plan;
    manifest.units = pinnedUnits;
    manifest.claudeCodeVersion = versionBefore;
    manifest.environmentRemoved = removedEnv;
    manifest.keyedNodes = keys ? keyedCount : null;
    if (REUSED) manifest.baselineFrom.records = takeReused(manifest, reusedOnes, plan.filter((one) => one.side === REUSED));
    writeTextAtomic(join(out, 'prompt-template.txt'), `${PROMPT_TEMPLATE}\n`);
    writeJson(MANIFEST, manifest);
  } else if (stageTwo && !manifest.stage2.unitsPinned && JSON.stringify(manifest.plan) === JSON.stringify(plan) && JSON.stringify(manifest.units) === JSON.stringify(stageOneUnits)) {
    manifest.units = pinnedUnits;
    manifest.stage2.unitsPinned = true;
    writeJson(MANIFEST, manifest);
  } else if (JSON.stringify(manifest.plan) !== JSON.stringify(plan) || JSON.stringify(manifest.units) !== JSON.stringify(pinnedUnits)) {
    throw new Refusal(`the cases plan other nodes or passes than ${MANIFEST} pins; use a new output folder`);
  }
  if (REUSED) takeReused(manifest, reusedOnes, plan.filter((one) => one.side === REUSED));

  if (keys) log(`only the keyed nodes: ${keyedCount.keyed} of the ${keyedCount.of} the candidate plans`);
  log(`${order.length} unit(s)${stageTwo ? ` (stage 2's ${secondOrder.length} among them)` : ''}, ${order.reduce((sum, unit) => sum + unit.node.passes.length, 0)} session(s), ${pins.concurrency} at once, seed ${pins.seed}${options.dryRun ? ', dry run' : `, ${pins.model}`}${REUSED ? `; the ${REUSED}'s ${reusedOnes.length} unit(s) reused from ${options.reuseBaseline}` : ''}`);
  // Stage 2 is not finished until its units are, so the report waits for
  // them; cleared only here, once every check that may refuse has passed,
  // so a refusal leaves stage 1 finished and reportable.
  if (stageTwo && manifest.finished !== null) {
    manifest.finished = null;
    writeJson(MANIFEST, manifest);
  }
  const records = [];
  let stillOpen = 0;
  const context = { agents, tools, env, seed: pins.seed };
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
    records.push(record);
    // Checking again failed, so the pass is as the older rule left it.
    stillOpen += passesLeftOpen(unit.node.passes, record);
    const line = record.passes.map((pass) => `${pass.pass === null ? 'one' : pass.pass} ${pass.outcome} ${pass.seconds}s ${pass.turns ?? '-'}t ${pass.costUsd ?? '-'}$`).join(', ');
    log(`${unit.key}: ${line}`);
    // A session on another model than the one pinned, or billing an API
    // account, stops the run (onInit has already, for a live session).
    for (const pass of record.passes) {
      if (options.dryRun) break;
      const billing = billingFailure(pass);
      if (billing) stopRun(billing);
      else if (pass.model !== null && pass.model !== pins.model) stopRun(`a session ran on ${pass.model}, not ${pins.model}`);
    }
  };
  const results = await runPool(order, pins.concurrency, runOne, () => stopReason !== null);
  // A unit whose failure could not even be recorded: the stage fails, and
  // a run going on runs it again (it has no record).
  const unrecorded = results.filter((result) => result.error !== null);
  for (const { item, error } of unrecorded) console.error(`${item.key}: no record written: ${error instanceof Error ? error.message : String(error)}`);

  const versionAfter = options.dryRun ? 'dry-run' : claudeVersion(options.claude, env);
  const sessions = records.flatMap((record) => record.passes.map((pass) => ({ ...pass, side: record.side, dryRun: record.dryRun })));
  manifest.modelSeen = [...new Set(sessions.map((session) => session.model).filter((model) => model !== null))];
  manifest.claudeCodeVersionAfter = versionAfter;
  manifest.pinFailures = pinFailures({ expected: pins.expectedSccg, builds: manifest.sides, model: pins.model, claudeVersions: [versionBefore, versionAfter], sessions, reused: reusedPin(manifest) });
  if (stopReason) manifest.pinFailures.push(stopReason);
  if (unrecorded.length) manifest.pinFailures.push(`${unrecorded.length} unit(s) failed with no record written`);
  if (stopReason === null && records.length !== order.length) manifest.pinFailures.push(`${order.length - records.length} of ${order.length} planned unit(s) have no record`);
  // The billing line from what the sessions said, once none billed an API
  // account; null (not known) otherwise, with the failure in pinFailures.
  const reached = sessions.filter((session) => !session.dryRun && (session.model !== null || session.claudeCodeVersion !== null));
  manifest.billingSourcesSeen = [...new Set(reached.map((session) => session.billingSource))];
  const billed = reached.some((session) => billingFailure(session) !== null);
  manifest.billing = options.dryRun
    ? 'none: a dry run, with no model session'
    : billed
      ? null
      : `the Claude plan: ${reached.length} session(s) reported apiKeySource "none", and none another`;
  manifest.finished = new Date().toISOString();
  writeJson(MANIFEST, manifest);
  const failedSessions = sessions.filter((session) => !RESULT_OUTCOMES.includes(session.outcome)).length;
  for (const failure of manifest.pinFailures) console.error(`pin failed: ${failure}`);
  if (failedSessions) console.error(`${failedSessions} of ${sessions.length} session(s) did not complete`);
  if (stillOpen) console.error(`${stillOpen} pass(es) could not be checked again and still leave a guideline open`);
  return manifest.pinFailures.length === 0 && failedSessions === 0 && stillOpen === 0;
}

// ===== report =====

// The record of each unit the manifest plans: one that is not there, does
// not read, or is not its unit's is counted, never read with a default.
function plannedRecords(manifest) {
  const records = [];
  let missing = 0;
  const damaged = [];
  for (const unit of manifest.units) {
    const read = readPlannedRecord(out, manifest, unit);
    if (read.state === 'missing') missing += 1;
    else if (read.state === 'damaged') damaged.push(`${unit.dir} (${read.why})`);
    else records.push({ unit, record: read.value });
  }
  return { records, missing, damaged };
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
// The sum of the values known: a dry run's sessions, and one stopped
// before its result, have no cost.
const knownSum = (values) => values.filter((value) => typeof value === 'number').reduce((sum, value) => sum + value, 0);
const round = (value, places = 2) => (value === null ? null : Math.round(value * 10 ** places) / 10 ** places);

// The score against the answer keys (score.mjs): the keys the manifest
// pins, read now and checked against their pinned hashes there, and each
// keyed case's frozen copy in <out>/cases/. Written to score.json; when it
// is refused, any score.json an earlier report wrote is removed, so no
// verdict outlives the records it was made from.
function scoreOf(manifest, found, failures) {
  const scorePath = join(out, 'score.json');
  if (!(manifest.keys ?? []).length) {
    rmSync(scorePath, { force: true });
    return { score: null, keyless: true, lines: ['## The verdict', '', 'No verdict: no case of this run has an answer key, so there is nothing to score.', ''] };
  }
  try {
    const score = scoreEval({ manifest, records: found, failures, ...scoringInputs(manifest) });
    const { keys, cases } = scoringInputs(manifest);
    writeJson(scorePath, score);
    if (score.judged.length) {
      const pack = writeSpotCheck(join(out, JUDGING_FOLDER), { score, cases, keys, seed: manifest.pins.seed });
      log(`spot check: ${pack}`);
    }
    log(`score: ${scorePath}, ${score.mode === 'aa' ? 'the baseline against itself' : score.verdict}`);
    return { score, lines: verdictMarkdown(score) };
  } catch (error) {
    if (!(error instanceof ScoreRefusal) && !(error?.code === 'ENOENT') && !(error instanceof SyntaxError)) throw error;
    rmSync(scorePath, { force: true });
    const reasons = error instanceof ScoreRefusal ? error.reasons : [error.message];
    for (const reason of reasons) console.error(`score refused: ${reason}`);
    return { score: null, lines: refusedMarkdown(reasons) };
  }
}

// What the scorer reads beside the records: the keys the manifest pins, read
// now (scoreEval checks their hashes), each keyed case's frozen copy, and
// the judges' rulings (judge-findings.mjs) with the system prompt the kept
// catalogue makes now, in the judging's mode: a finding on a keyed case not
// judged as pinned refuses the score.
function scoringInputs(manifest) {
  const keys = (manifest.keys ?? []).map(({ path }) => {
    const bytes = readFileSync(join(repo, path));
    return { path, sha256: sha256(bytes), key: JSON.parse(bytes.toString('utf8')) };
  });
  const cases = new Map();
  for (const { case: path } of manifest.keys ?? []) {
    const entry = manifest.cases.find((one) => one.path === path);
    if (!entry) continue;
    const bytes = readFileSync(frozenSource(entry));
    cases.set(path, { sha256: sha256(bytes), xmi: bytes.toString('utf8') });
  }
  const judged = readJudging(out);
  const judging = judged === null ? null : { ...judged, system: judgeSystem(readFileSync(join(repo, WRITTEN_PROFILES)), { mode: modeOf(judged.manifest) }) };
  return { keys, cases, judging };
}

// ===== stage 2 =====

// Stage 2 (stages.mjs): decided once, from stage 1's score, with every
// finding of stage 1 judged; pinned in the manifest (the items, their
// nodes, stage 1's verdicts), then run as the run stage runs, the units of
// stage 1 kept. With nothing to run (stage 1 decided the verdict), it says
// so and runs nothing. The report then scores the measures stage 1 left
// undecided on all the runs, at 95 %.
async function stageTwo(manifest) {
  const { pins } = manifest;
  if (!(pins.stage2Runs > 0)) throw new Refusal('this run is pinned to one stage (no --stage2)');
  // Once stage 2 is decided, a run not finished is stage 2 cut short,
  // which this goes on with.
  const decided = manifest.stage2 !== null && manifest.stage2 !== undefined;
  if (manifest.plan === null || (manifest.finished === null && !decided)) throw new Refusal('stage 1 has not finished: run the run stage first');
  if (manifest.stage2 === null || manifest.stage2 === undefined) {
    const { records: found, missing, damaged } = plannedRecords(manifest);
    if (missing || damaged.length) throw new Refusal(`stage 1 has ${missing} unit(s) with no record and ${damaged.length} damaged: run the run stage again`);
    const failures = pinFailures({ expected: pins.expectedSccg, builds: manifest.sides, model: pins.model, claudeVersions: [manifest.claudeCodeVersion, manifest.claudeCodeVersionAfter], sessions: found.flatMap(({ record }) => record.passes.map((pass) => ({ ...pass, side: record.side, dryRun: record.dryRun }))), reused: reusedPin(manifest) });
    let score;
    try {
      score = scoreEval({ manifest, records: found, failures, ...scoringInputs(manifest) });
    } catch (error) {
      if (!(error instanceof ScoreRefusal)) throw error;
      throw new Refusal(`stage 1 may not be scored, so stage 2 cannot be decided: ${error.reasons.join('; ')}`);
    }
    const st = score.stages;
    // Each case's picks: a defect on every planned node that can credit
    // it (stageTwoNodes), a clean node itself.
    const nodes = [];
    for (const entry of manifest.cases) {
      const path = entry.path;
      const picks = st.picks.filter((id) => id.startsWith(`${path}#`) || id.startsWith(`${path}@`));
      if (!picks.length) continue;
      const plan = manifest.plan.find((one) => one.case === path && one.side !== REUSED) ?? manifest.plan.find((one) => one.case === path);
      const { parents } = caseParents(readFileSync(frozenSource(entry), 'utf8'));
      for (const identifier of stageTwoNodes({ picks, key: pinnedKeys(manifest).get(path), plan, above: (ids) => aboveOf(ids, parents) })) nodes.push({ case: path, identifier });
    }
    manifest.stage2 = { decided: new Date().toISOString(), needed: st.picks.length > 0, stageOneVerdict: st.stageOneVerdict, stageOne: st.stageOne, picks: st.picks, nodes, unitsPinned: false };
    writeJson(MANIFEST, manifest);
    log(st.picks.length ? `stage 1: ${st.stageOneVerdict}; stage 2 gives ${pins.stage2Runs} more run(s) to ${st.picks.length} item(s) on ${nodes.length} node(s)` : `stage 1: ${st.stageOneVerdict}; no stage 2 is needed`);
  }
  if (!manifest.stage2.needed) return true;
  return runAll(manifest);
}

// Separate files for the first part of #1614. A sample never supplies
// score.json, a stage 2 decision or the full report's spot check.
function reportClean(manifest, found, failures) {
  const folder = join(out, JUDGING_FOLDER, 'clean-only');
  for (const name of ['summary.json', 'spot-check.html', 'spot-check.json']) rmSync(join(folder, name), { force: true });
  const inputs = scoringInputs(manifest);
  const sample = cleanSample({ manifest, records: found, failures, ...inputs });
  const { counts, refutedShare, perCleanNode, level } = sample;
  const { dryRun, seed, model } = manifest.pins;
  const note = (dryRun ? 'Scripted dry run. ' : '') + 'Only findings on nodes marked clean in the frozen keys. No verdict on the comparison.';
  log(note);
  if (sample.passesLeftOpen) log(`${sample.passesLeftOpen} pass(es) on clean nodes left a guideline open and count as recorded: the rate per clean node may be too low (#1872)`);
  for (const side of SIDES) {
    const { upheld, refuted, unresolved } = counts[side];
    const share = refutedShare[side] === null ? 'no rulings' : round(100 * refutedShare[side], 1) + '% refuted';
    log(`${side}: ${upheld} upheld, ${refuted} refuted, ${unresolved} unresolved (${share})`);
  }
  const interval = perCleanNode.differenceInterval.map((v) => round(v, 4)).join(' to ');
  log(`Refuted findings per clean node, candidate minus baseline: ${round(perCleanNode.difference, 4)} (${level * 100}% interval ${interval})`);
  if (sample.judged.length) {
    const page = writeSpotCheck(folder, { score: sample, cases: inputs.cases, keys: inputs.keys, seed, note });
    log('spot check: ' + page);
  }
  const path = join(folder, 'summary.json');
  writeJson(path, { note, dryRun, seed, model, sides: manifest.sides, judge: inputs.judging?.manifest.model ?? null, counts, refutedShare, perCleanNode, level, passesLeftOpen: sample.passesLeftOpen });
  log('sample: ' + path);
  return true;
}

// The report: what ran, what each pass cost, what each side filed, and the
// score against the answer keys with its verdict (scoreOf).
function report(manifest, cleanOnly = false) {
  const { pins } = manifest;
  // Only a full report replaces score.json. Remove its previous verdict
  // before scoring so a refused comparison cannot leave one behind.
  if (!cleanOnly) rmSync(join(out, 'score.json'), { force: true });
  if (manifest.sides === null || manifest.plan === null) throw new Refusal(`${MANIFEST} pins no plan yet: run the run stage first`);
  const { records: found, missing, damaged } = plannedRecords(manifest);
  const records = found.map(({ record }) => record);
  const sessions = records.flatMap((record) => record.passes.map((pass) => ({ ...pass, side: record.side, node: record.node, case: record.case, run: record.run, dryRun: record.dryRun })));
  const failures = pinFailures({
    expected: pins.expectedSccg,
    builds: manifest.sides,
    model: pins.model,
    claudeVersions: manifest.finished === null ? [manifest.claudeCodeVersion] : [manifest.claudeCodeVersion, manifest.claudeCodeVersionAfter],
    sessions,
    reused: reusedPin(manifest),
  });
  if (manifest.finished === null) failures.push('the run stage has not finished');
  if (cleanOnly) return reportClean(manifest, found, failures);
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
        costUsdTotal: round(knownSum(own.map((session) => session.costUsd)), 4),
      },
      // Each attempt set aside and run again, by its outcome: the
      // reviewer's own failures (incomplete) are counted, never hidden by the
      // attempt that closed the pass (#1428).
      runAgain: own.flatMap((session) => session.earlier ?? []).reduce((counts, attempt) => ({ ...counts, [attempt.outcome]: (counts[attempt.outcome] ?? 0) + 1 }), {}),
      findings: own.reduce((sum, session) => sum + session.findings.length, 0),
      passesMarkedNothingFound: own.filter((session) => session.coverage !== null && session.coverage.marked).length,
      passesCannotJudge: own.filter((session) => session.outcome === 'cannot-judge').length,
      guidelinesCited: guidelines,
      // A refusal with no code (a dry run's harness error) is said so.
      refusals: own.flatMap((session) => session.refusals.map((refusal) => refusal.code ?? 'no code')),
    };
  }
  if (missing) failures.push(`${missing} of ${manifest.units.length} planned unit(s) have no record`);
  if (damaged.length) failures.push(`${damaged.length} planned unit(s) have a damaged record, counted as missing (a run going on sets each aside and runs it again): ${damaged.join(', ')}`);
  // A record written part way through a unit lacks the passes not yet run.
  let missingPasses = 0;
  let open = 0;
  for (const { unit, record } of found) {
    const planned = manifest.plan.find((entry) => entry.side === unit.side && entry.case === unit.case)?.nodes.find((node) => node.identifier === unit.node);
    if (planned === undefined) throw new Refusal(`${MANIFEST} plans unit ${unit.dir} and no node for it: use a new output folder`);
    missingPasses += planned.passes.filter((pass) => !record.passes.some((entry) => entry.pass === pass.id)).length;
    open += passesLeftOpen(planned.passes, record);
  }
  if (missingPasses) failures.push(`${missingPasses} planned pass(es) of recorded units have no result`);
  if (open) failures.push(`${open} pass(es) recorded as completed leave a guideline open: a run going on checks them again (#1872)`);
  const notCompleted = sessions.filter((session) => !RESULT_OUTCOMES.includes(session.outcome)).length;
  const result = {
    comparable: failures.length === 0,
    sessionsNotCompleted: notCompleted,
    pinFailures: failures,
    model: pins.model,
    claudeCodeVersion: manifest.claudeCodeVersion,
    claudeCodeVersions: { baseline: manifest.baselineFrom?.claudeCodeVersion ?? manifest.claudeCodeVersion, candidate: manifest.claudeCodeVersion },
    baselineFrom: manifest.baselineFrom ? { out: manifest.baselineFrom.out, manifestSha256: manifest.baselineFrom.manifestSha256, units: manifest.baselineFrom.records.length } : null,
    keyedOnly: pins.keyedOnly === true,
    dryRun: pins.dryRun,
    sides,
    sessions: sessions.map(({ findings, marks, toolsCalled, ...rest }) => ({ ...rest, findings: findings.map((finding) => ({ id: finding.id, guidelines: finding.guidelines, problem: finding.problem })), tools: toolsCalled })),
  };
  const scored = scoreOf(manifest, found, failures.concat(notCompleted ? [`${notCompleted} session(s) did not complete`] : []));
  result.verdict = scored.score === null ? null : scored.score.mode === 'aa' ? 'A/A' : scored.score.verdict;
  writeJson(join(out, 'report.json'), result);

  const lines = [
    '# SCCG review-quality eval',
    '',
    `${pins.dryRun ? 'A dry run (a scripted client, no model). ' : ''}Model \`${pins.model ?? '-'}\`, Claude Code ${result.claudeCodeVersions.baseline === result.claudeCodeVersions.candidate ? manifest.claudeCodeVersion : `${result.claudeCodeVersions.baseline} for the baseline and ${manifest.claudeCodeVersion} for the candidate`}; ${pins.runs} run(s) per node${pins.stage2Runs ? `, and ${pins.stage2Runs} more in stage 2 where needed` : ''}, ${pins.concurrency} at once, at most ${pins.budgetUsdPerSession} USD a session; seed ${pins.seed}.`,
    '',
    ...(pins.keyedOnly ? [`Only the keyed nodes were reviewed: ${manifest.keyedNodes ? `${manifest.keyedNodes.keyed} of the ${manifest.keyedNodes.of} nodes with a review` : 'the nodes'}, each defect's \`countOn\` nodes and each clean node. Every count below, M2 and M5 to M7 among them, is over those nodes.`, ''] : []),
    ...(manifest.baselineFrom ? [`The baseline's ${manifest.baselineFrom.records.length} unit(s) are reused from \`${manifest.baselineFrom.out}\` (run ${manifest.baselineFrom.date}, manifest SHA-256 \`${manifest.baselineFrom.manifestSha256.slice(0, 12)}\`), each record pinned by its hash; only the candidate was reviewed here.${manifest.baselineFrom.keysChanged?.length ? ` The answer keys of ${manifest.baselineFrom.keysChanged.length} case(s) changed since that run; no reviewer reads a key, and both sides are scored with this run's.` : ''} ${result.claudeCodeVersions.baseline === result.claudeCodeVersions.candidate ? `Both sides ran on Claude Code ${manifest.claudeCodeVersion}.` : `**The sides ran on different Claude Code versions: the baseline on ${result.claudeCodeVersions.baseline}, the candidate on ${manifest.claudeCodeVersion}.**`}`, ''] : []),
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
    `| Attempts run again, by their outcome | ${JSON.stringify(sides.baseline.runAgain)} | ${JSON.stringify(sides.candidate.runAgain)} |`,
    `| Seconds per pass, mean (median) | ${sides.baseline.perPass.secondsMean} (${sides.baseline.perPass.secondsMedian}) | ${sides.candidate.perPass.secondsMean} (${sides.candidate.perPass.secondsMedian}) |`,
    `| Turns per pass, mean | ${sides.baseline.perPass.turnsMean ?? '-'} | ${sides.candidate.perPass.turnsMean ?? '-'} |`,
    `| Notional cost per pass, mean USD | ${sides.baseline.perPass.costUsdMean ?? '-'} | ${sides.candidate.perPass.costUsdMean ?? '-'} |`,
    `| Notional cost in all, USD | ${sides.baseline.perPass.costUsdTotal} | ${sides.candidate.perPass.costUsdTotal} |`,
    `| Findings | ${sides.baseline.findings} | ${sides.candidate.findings} |`,
    `| Passes marked nothing found | ${sides.baseline.passesMarkedNothingFound} | ${sides.candidate.passesMarkedNothingFound} |`,
    `| Passes left open, a guideline not judged (cannot-judge) | ${sides.baseline.passesCannotJudge} | ${sides.candidate.passesCannotJudge} |`,
    `| Guidelines cited | ${JSON.stringify(sides.baseline.guidelinesCited)} | ${JSON.stringify(sides.candidate.guidelinesCited)} |`,
    '',
    ...scored.lines,
    '## Each pass',
    '',
    '| Case | Node | Side | Run | Pass | Outcome | s | Turns | USD | Findings (guidelines) |',
    '|---|---|---|---|---|---|---|---|---|---|',
    ...sessions
      .sort((a, b) => `${a.case}/${a.node}/${a.pass}/${a.side}/${a.run}`.localeCompare(`${b.case}/${b.node}/${b.pass}/${b.side}/${b.run}`))
      .map(
        (session) =>
          `| ${session.case} | ${session.node} | ${session.side} | ${session.run} | ${session.pass === null ? 'one' : session.pass} | ${session.outcome} | ${session.seconds} | ${session.turns ?? '-'} | ${session.costUsd === null ? '-' : round(session.costUsd, 4)} | ${session.findings.map((finding) => finding.guidelines.join('+')).join(', ') || (session.coverage !== null && session.coverage.marked ? 'nothing found' : session.outcome === 'cannot-judge' ? `cannot judge ${(session.cannotJudge ?? []).join(', ')}` : '-')} |`,
      ),
    '',
  ];
  writeTextAtomic(join(out, 'report.md'), lines.join('\n'));
  log(`report: ${join(out, 'report.md')}${failures.length ? ' (not comparable)' : ''}${notCompleted ? `, ${notCompleted} session(s) not completed` : ''}`);
  return failures.length === 0 && notCompleted === 0 && (scored.score !== null || scored.keyless === true);
}

// ===== the manifest =====

const validManifest = (value) =>
  value !== null &&
  typeof value === 'object' &&
  value.format === MANIFEST_FORMAT &&
  value.version === MANIFEST_VERSION &&
  value.pins !== null &&
  typeof value.pins === 'object' &&
  Array.isArray(value.cases) &&
  (value.sides === null || typeof value.sides === 'object') &&
  (value.plan === null || (Array.isArray(value.plan) && Array.isArray(value.units))) &&
  'claudeCodeVersion' in value &&
  'finished' in value;

// The manifest in <out>, checked against the arguments before any stage
// writes: one that does not read, or pins other arguments, is refused.
function openManifest() {
  const shas = Object.fromEntries(SIDES.map((side) => [side, git(['rev-parse', `${options[side]}^{commit}`])]));
  const asked = argumentPins(options, shas, sha256(PROMPT_TEMPLATE));
  const read = readJsonSafe(MANIFEST, validManifest);
  if (read.state === 'damaged') {
    const older = readJsonSafe(MANIFEST, (value) => value?.format === MANIFEST_FORMAT && value.version !== MANIFEST_VERSION);
    if (older.state === 'ok') throw new Refusal(`${MANIFEST} is of manifest version ${older.value.version}, not ${MANIFEST_VERSION}; use a new output folder`);
    throw new Refusal(`${MANIFEST} is damaged (${read.why}); use a new output folder`);
  }
  if (read.state === 'missing') return { manifest: null, asked };
  const differ = pinDifferences(read.value.pins, asked);
  if (differ.length) throw new Refusal(`${MANIFEST} differs from these arguments in ${differ.join(', ')}; give the same arguments, or use a new output folder`);
  return { manifest: read.value, asked };
}

// The case's folder may hold no more than this: it is copied for each pass.
function caseEntry(spec) {
  const source = resolve(repo, spec.path);
  if (!existsSync(source)) throw new Refusal(`${spec.path} is not there`);
  if (folderSize(dirname(source)) > CASE_FOLDER_MAX) throw new Refusal(`${dirname(source)} is over 64 MB; put the case in a folder of its own`);
  if (keysInFolder(dirname(source)).length) throw new Refusal(`${dirname(source)} holds an answer key (*${ANSWERS_SUFFIX}); the case is copied whole for each session, so keys are kept in ${ANSWERS_FOLDER}/`);
  const path = repoPath(spec.path);
  return { path, nodes: spec.nodes, copy: `cases/${folderName(path)}`, sha256: sha256File(source), folderSha256: folderDigest(dirname(source)) };
}

// The first write to a new <out>: the pins, the cases' hashes among them,
// before anything is frozen, built or planned.
function createManifest(asked) {
  const cases = options.cases.map(caseEntry);
  const keys = readKeys();
  // A seeded case is scored by its key: one without is refused, never run
  // unscored.
  const unkeyed = cases.filter((entry) => entry.path.startsWith(`${CASES_FOLDER}/`) && !keys.some(({ key }) => key.case === entry.path));
  if (unkeyed.length) throw new Refusal(`${unkeyed.map((entry) => entry.path).join(', ')}: a seeded case in ${CASES_FOLDER}/ with no answer key in ${ANSWERS_FOLDER}/`);
  // A key scores only as it was judged and frozen: each pinned key, every
  // file of its case's folder and the profiles the keys are checked
  // against must be what frozen.json holds, or the run is refused.
  const pinned = keys.filter(({ key }) => cases.some((entry) => entry.path === key.case));
  if (pinned.length) {
    const stale = frozenProblems(frozenFiles(pinned), readFrozen(), fileSha256, frozenScope(pinned));
    if (stale.length) throw new Refusal(`${stale.join('; ')}: a seeded case or key is run only as ${FROZEN} froze it; a change to one is reviewed and frozen again (node scripts/eval/freeze-keys.mjs)`);
  }
  if (asked.keyedOnly) {
    const unkeyedAny = cases.filter((entry) => !pinned.some(({ key }) => key.case === entry.path));
    if (unkeyedAny.length) throw new Refusal(`--keyed-only reviews the nodes the keys name, and ${unkeyedAny.map((entry) => entry.path).join(', ')} has no key`);
  }
  const keyEntries = pinned.map(({ path, key }) => ({ case: key.case, path, sha256: fileSha256(path) }));
  // The reused baseline: every pin that bears on its reviews the same as
  // this run's (reuseProblems), only Claude Code's version may differ.
  let baselineFrom = null;
  let seed = asked.seed;
  if (asked.reuseBaseline) {
    const { manifest: earlier, sha256: manifestSha256 } = reusedManifest({ baselineFrom: null });
    const problems = reuseProblems({ reused: earlier, asked, cases, sccgBaseline: (version) => sccgMatches(version, asked.expectedSccg.baseline) });
    if (problems.length) throw new Refusal(`the baseline of ${asked.reuseBaseline} may not be reused: ${problems.join('; ')}`);
    seed = earlier.pins.seed;
    baselineFrom = { out: asked.reuseBaseline, manifestSha256, date: earlier.date, claudeCodeVersion: earlier.baselineFrom?.claudeCodeVersion ?? earlier.claudeCodeVersion, billing: earlier.baselineFrom?.billing ?? earlier.billing, sides: earlier.sides.baseline, keysChanged: keysChanged(earlier, keyEntries), records: [] };
  }
  const manifest = {
    format: MANIFEST_FORMAT,
    version: MANIFEST_VERSION,
    date: new Date().toISOString(),
    // A seed not asked for is drawn once, and pinned; with a reused
    // baseline it is the earlier run's.
    pins: { ...asked, seed: seed ?? Math.floor(Math.random() * 2 ** 31) + 1 },
    // Where the baseline's reviews come from, when they are reused: the
    // earlier run, its manifest's hash, its Claude Code version and billing,
    // its build's pins, and each record taken by its hash (the run stage).
    baselineFrom,
    autoUpdater: 'off (DISABLE_AUTOUPDATER=1)',
    // Written by the run stage from what the sessions report (apiKeySource),
    // never claimed before.
    billing: null,
    billingSourcesSeen: null,
    // Each case as frozen in <out>/cases/: its file's hash and its whole
    // folder's (scratch.mjs folderDigest).
    cases,
    // The answer key of each case that has one (testdata/review-eval-answers/,
    // frozen in its frozen.json), by its hash. The scorer (L9's third PR)
    // reads them; no session does.
    keys: keyEntries,
    // Pinned by the build stage.
    sides: null,
    // Pinned by the run stage, before its first session.
    plan: null,
    units: null,
    claudeCodeVersion: null,
    environmentRemoved: null,
    // Each run stage's end.
    modelSeen: null,
    claudeCodeVersionAfter: null,
    finished: null,
    pinFailures: [],
    // Stage 2, once the stage2 stage decided it from stage 1's score.
    stage2: null,
  };
  writeJson(MANIFEST, manifest);
  return manifest;
}

// Each case's folder frozen into <out>/cases/: afresh on a new <out>, and
// otherwise checked, with the checkout, against the pinned hashes.
function freezeCases(manifest, first) {
  for (const entry of manifest.cases) {
    const source = resolve(repo, entry.path);
    const frozen = freezeCase(source, join(out, entry.copy), first ? null : entry.folderSha256);
    if (frozen.digest !== entry.folderSha256 || sha256File(frozen.source) !== entry.sha256) {
      throw new Refusal(`the case folder of ${entry.path} changed while it was frozen; use a new output folder`);
    }
  }
}
const frozenSource = (entry) => join(out, entry.copy, basename(entry.path));

// ===== main =====

try {
  const { manifest: pinned, asked } = openManifest();
  let manifest = pinned;
  let passed = true;
  if (options.stage === 'report' || options.stage === 'clean-report') {
    if (manifest === null) throw new Refusal(`no ${MANIFEST}: nothing has run here`);
    passed = report(manifest, options.stage === 'clean-report');
  } else {
    if (manifest === null) {
      // Only a build starts an output folder: the run stage needs its pins.
      if (options.stage === 'run' || options.stage === 'stage2') throw new Refusal(`no ${MANIFEST}: run the build stage first`);
      manifest = createManifest(asked);
      freezeCases(manifest, true);
    } else {
      freezeCases(manifest, false);
    }
    if (options.stage === 'build' || options.stage === 'all') passed = await build(manifest);
    if (passed && (options.stage === 'run' || options.stage === 'all')) passed = await runAll(manifest);
    if (options.stage === 'stage2') passed = await stageTwo(manifest);
    // The report of `all` only once the build and the run succeeded.
    if (passed && options.stage === 'all') passed = report(manifest);
  }
  process.exit(passed ? 0 : 1);
} catch (error) {
  console.error(error instanceof Refusal ? `refused: ${error.message}` : (error instanceof Error ? error.message : String(error)));
  killLive();
  process.exit(1);
}
