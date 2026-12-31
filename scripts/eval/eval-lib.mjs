// The review-quality eval's pure pieces (docs/testing/review-eval.md): its
// arguments, the pins it refuses to compare without, the order its sessions
// run in, and the pass reviewer's definition read from a commit's own
// distribution/. No I/O here, so node --test checks them alone.

import { beforeContractFive } from '../lib/assessments.mjs';
import { createHash } from 'node:crypto';
import { billingFailure } from '../lib/claude-session.mjs';

export const STAGES = ['build', 'run', 'stage2', 'report', 'clean-report', 'all'];
export const DEFAULT_CASES = ['testdata/sacm/sacm_example_core_argument.sacm.xmi'];
// SCCG of the parent of #1411's merge, and of 0.12 itself: any 0.12.x
// release, since a patch release (0.12.1, 0.12.2) changes no guideline.
export const DEFAULT_SCCG = { baseline: '0.11.0', candidate: '0.12.x' };

export const USAGE = `usage: node scripts/eval/review-eval.mjs <build|run|stage2|report|clean-report|all> <out>
  --baseline <sha> --candidate <sha>
  [--cases <path[#ID+ID],...>] [--runs n] [--model <full model id>]
  [--concurrency 2] [--budget-usd 1] [--timeout-minutes 15] [--seed n]
  [--expect-sccg <baseline>,<candidate>] [--claude claude] [--dry-run]
  [--keyed-only] [--stage2 n] [--reuse-baseline <earlier out>] [--deciding]`;

// The deciding run (decided by the maintainer on 19 December 2026, "a
// cheaper deciding eval"): only the keyed nodes, 3 runs, and 2 more where
// stage 1 leaves a measure undecided. --runs and --stage2 given beside it
// win; the baseline is reused only with --reuse-baseline.
export const DECIDING = { keyedOnly: true, runs: 3, stage2Runs: 2 };

export class UsageError extends Error {}

const positiveInteger = (name, text) => {
  if (!/^\d+$/.test(text) || Number(text) < 1) throw new UsageError(`${name} must be a whole number of 1 or more, not ${JSON.stringify(text)}`);
  return Number(text);
};

const positiveNumber = (name, text) => {
  const value = Number(text);
  if (!(value > 0) || !Number.isFinite(value)) throw new UsageError(`${name} must be a number above 0, not ${JSON.stringify(text)}`);
  return value;
};

// A commit as git names it in full or in part: 7 to 40 hexadecimal digits.
const commitish = (name, text) => {
  if (!/^[0-9a-f]{7,40}$/i.test(text ?? '')) throw new UsageError(`${name} must be a commit id (7 to 40 hexadecimal digits), not ${JSON.stringify(text)}`);
  return text.toLowerCase();
};

// A model by its full id, never an alias: an alias moves to a newer model
// between runs, and the two commits would then be judged by different ones.
export function isFullModelId(model) {
  return typeof model === 'string' && /^claude-[a-z0-9.-]*\d[a-z0-9.-]*$/.test(model) && !/^claude-(sonnet|opus|haiku|fable)(-latest)?$/.test(model);
}

// `path` or `path#G1+G2`: a case, and the identifiers of the nodes to review
// in it (every node with a review profile when none is named).
// One case per path: `a.xmi#G1,a.xmi#G2` is a.xmi with G1 and G2, in the
// order named, each once. A path named whole and by node too is refused:
// which of the two was meant is not known.
export function mergeCaseSpecs(specs) {
  const byPath = new Map();
  for (const spec of specs) {
    const merged = byPath.get(spec.path);
    if (!merged) {
      byPath.set(spec.path, { path: spec.path, nodes: [...new Set(spec.nodes)] });
      continue;
    }
    if ((merged.nodes.length === 0) !== (spec.nodes.length === 0)) throw new UsageError(`--cases names ${spec.path} both whole and by node`);
    if (merged.nodes.length === 0) continue;
    for (const node of spec.nodes) if (!merged.nodes.includes(node)) merged.nodes.push(node);
  }
  return [...byPath.values()];
}

export function parseCaseSpec(spec) {
  const at = spec.lastIndexOf('#');
  const path = at >= 0 ? spec.slice(0, at) : spec;
  const nodes = at >= 0 ? spec.slice(at + 1).split('+').filter(Boolean) : [];
  if (!path) throw new UsageError(`a case needs a path: ${JSON.stringify(spec)}`);
  if (at >= 0 && nodes.length === 0) throw new UsageError(`${JSON.stringify(spec)} names no node after #`);
  return { path, nodes };
}

export function parseArguments(argv) {
  const [stage, out, ...rest] = argv;
  if (!STAGES.includes(stage)) throw new UsageError(`the stage is one of ${STAGES.join(', ')}, not ${JSON.stringify(stage)}`);
  if (!out || out.startsWith('--')) throw new UsageError('the output folder is missing');
  const options = {
    stage,
    out,
    baseline: null,
    candidate: null,
    cases: DEFAULT_CASES.map(parseCaseSpec),
    runs: 1,
    model: null,
    concurrency: 2,
    budgetUsd: 1,
    timeoutMinutes: 15,
    seed: null,
    expectSccg: null,
    claude: 'claude',
    dryRun: false,
    // Only the nodes the verdict uses: each defect's countOn and each clean
    // node of the keyed cases.
    keyedOnly: false,
    // More runs, for stage 2, on the items stage 1 leaves undecided; 0 for
    // one stage (stages.mjs).
    stage2Runs: 0,
    // An earlier output folder whose baseline reviews this run takes.
    reuseBaseline: null,
  };
  const given = new Set();
  let deciding = false;
  const valued = new Set(['--baseline', '--candidate', '--cases', '--runs', '--model', '--concurrency', '--budget-usd', '--timeout-minutes', '--seed', '--expect-sccg', '--claude', '--stage2', '--reuse-baseline']);
  for (let at = 0; at < rest.length; at += 1) {
    const name = rest[at];
    if (name === '--dry-run') {
      options.dryRun = true;
      continue;
    }
    if (name === '--keyed-only') {
      options.keyedOnly = true;
      continue;
    }
    if (name === '--deciding') {
      deciding = true;
      continue;
    }
    given.add(name);
    if (!valued.has(name)) throw new UsageError(`unknown option ${JSON.stringify(name)}`);
    const value = rest[at + 1];
    if (value === undefined || value.startsWith('--')) throw new UsageError(`${name} needs a value`);
    at += 1;
    switch (name) {
      case '--baseline':
        options.baseline = commitish(name, value);
        break;
      case '--candidate':
        options.candidate = commitish(name, value);
        break;
      case '--cases':
        options.cases = mergeCaseSpecs(value.split(',').filter(Boolean).map(parseCaseSpec));
        if (options.cases.length === 0) throw new UsageError('--cases names no case');
        break;
      case '--runs':
        options.runs = positiveInteger(name, value);
        break;
      case '--model':
        options.model = value;
        break;
      case '--concurrency':
        options.concurrency = positiveInteger(name, value);
        if (options.concurrency > 4) throw new UsageError('--concurrency is at most 4: more sessions at once meet the plan limits');
        break;
      case '--budget-usd':
        options.budgetUsd = positiveNumber(name, value);
        break;
      case '--timeout-minutes':
        options.timeoutMinutes = positiveNumber(name, value);
        break;
      case '--seed':
        options.seed = positiveInteger(name, value);
        break;
      case '--expect-sccg': {
        const [baseline, candidate] = value.split(',');
        if (!baseline || !candidate) throw new UsageError('--expect-sccg is <baseline>,<candidate>, such as 0.11.0,0.12.x');
        options.expectSccg = { baseline, candidate };
        break;
      }
      case '--claude':
        options.claude = value;
        break;
      case '--stage2':
        if (!/^\d+$/.test(value)) throw new UsageError(`--stage2 must be a whole number, not ${JSON.stringify(value)}`);
        options.stage2Runs = Number(value);
        break;
      case '--reuse-baseline':
        options.reuseBaseline = value;
        break;
    }
  }
  if (deciding) {
    options.keyedOnly = DECIDING.keyedOnly;
    if (!given.has('--runs')) options.runs = DECIDING.runs;
    if (!given.has('--stage2')) options.stage2Runs = DECIDING.stage2Runs;
  }
  if (!options.baseline) throw new UsageError('--baseline <sha> is missing');
  if (!options.candidate) throw new UsageError('--candidate <sha> is missing');
  // The self-comparison checks the noise between runs: it is never staged,
  // and has no other side to reuse.
  if (options.baseline === options.candidate && options.stage2Runs > 0) throw new UsageError('--stage2 compares two commits; the baseline against itself is run in one stage');
  if (options.baseline === options.candidate && options.reuseBaseline) throw new UsageError('--reuse-baseline compares two commits, not the baseline against itself');
  // Every stage pins the model in the manifest or checks it against the
  // pinned one, so every stage of a real run names it.
  if (!options.dryRun && !isFullModelId(options.model)) {
    throw new UsageError(`--model must be a model's full id, such as claude-sonnet-5-5, not an alias (${JSON.stringify(options.model)})`);
  }
  return options;
}

// The SCCG version each commit must report through af-mcp's `status`. One
// commit compared with itself (the self-comparison that checks the margins
// against the noise) expects the baseline's on both sides.
export function expectedSccg(options) {
  if (options.expectSccg) return options.expectSccg;
  if (options.baseline === options.candidate) return { baseline: DEFAULT_SCCG.baseline, candidate: DEFAULT_SCCG.baseline };
  return DEFAULT_SCCG;
}

// Whether a reported SCCG version is the one expected: the same, or, for an
// expected version ending in `.x`, any release of that minor version.
export function sccgMatches(reported, expected) {
  if (typeof reported !== 'string' || typeof expected !== 'string') return false;
  if (expected.endsWith('.x')) return reported.startsWith(expected.slice(0, -1)) && /^\d+$/.test(reported.slice(expected.length - 1));
  return reported === expected;
}

// Each failed pin, as a sentence; none means the two sides may be compared.
// `builds` is { baseline, candidate }, each with the `sccgVersion` its
// af-mcp reported; `sessions` the model and Claude Code version each
// session's transcript gave.
//
// `reused` ({ side, claudeCodeVersion }) when that side's reviews are
// reused from an earlier run: its sessions must all be on the Claude Code
// version that run pinned, and the others on this run's; the two may
// differ, and the report says so.
export function pinFailures({ expected, builds, model, claudeVersions, sessions = [], reused = null }) {
  const failures = [];
  for (const side of ['baseline', 'candidate']) {
    const reported = builds[side].sccgVersion;
    if (!sccgMatches(reported, expected[side])) failures.push(`the ${side} reports SCCG ${reported ?? 'nothing'}, not ${expected[side]}`);
  }
  const versions = [...new Set(claudeVersions.filter((version) => version !== undefined))];
  if (versions.length !== 1 || !versions[0]) failures.push(`claude --version differs or is unknown over the run: ${JSON.stringify(versions)}`);
  const models = new Set();
  const codeVersions = new Set();
  const reusedVersions = new Set();
  for (const session of sessions) {
    // A dry run's scripted sessions, and a session stopped before its init
    // event, say no model or version: they pin nothing.
    if (session.dryRun || (session.model == null && session.claudeCodeVersion == null)) continue;
    models.add(session.model);
    if (reused && session.side === reused.side) reusedVersions.add(session.claudeCodeVersion);
    else codeVersions.add(session.claudeCodeVersion);
  }
  if (reused) {
    // The version itself, as `claude --version` and a session's init event
    // both give it first ("2.1.322 (Claude Code)", "2.1.322"): never a
    // prefix, which would take 2.1.32 for 2.1.322.
    const version = (value) => String(value ?? '').trim().split(/\s+/)[0];
    const pinned = String(reused.claudeCodeVersion ?? '');
    for (const seen of reusedVersions) if (!seen || version(seen) !== version(pinned)) failures.push(`a reused ${reused.side} session ran on Claude Code ${seen}, and the run it is reused from pins ${pinned || 'none'}`);
  }
  for (const seen of models) {
    if (seen !== model) failures.push(`a session ran on model ${JSON.stringify(seen)}, not ${JSON.stringify(model)}`);
  }
  // The Claude plan only: every session that reached its init event said
  // apiKeySource none.
  const billed = new Set();
  for (const session of sessions) {
    if (session.dryRun) continue;
    const why = billingFailure(session);
    if (why) billed.add(why);
  }
  failures.push(...billed);
  if (codeVersions.size > 1) failures.push(`the sessions ran on several Claude Code versions: ${JSON.stringify([...codeVersions])}`);
  if (codeVersions.size === 1 && versions.length === 1 && versions[0]) {
    const [only] = codeVersions;
    if (only && !versions[0].startsWith(only)) failures.push(`the sessions ran on Claude Code ${only}, but claude --version says ${versions[0]}`);
  }
  return failures;
}

// A small seeded generator (mulberry32), so an order can be made again from
// the seed the manifest records.
export function random(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function shuffle(items, next) {
  const copy = [...items];
  for (let at = copy.length - 1; at > 0; at -= 1) {
    const other = Math.floor(next() * (at + 1));
    [copy[at], copy[other]] = [copy[other], copy[at]];
  }
  return copy;
}

// The units of work, each one node's review on one commit in one run, in the
// order they run: each side shuffled, then the two alternating, the first
// side drawn too. Drift in the model over a night then falls on both alike.
export function schedule(units, seed) {
  const next = random(seed);
  const baseline = shuffle(
    units.filter((unit) => unit.side === 'baseline'),
    next,
  );
  const candidate = shuffle(
    units.filter((unit) => unit.side === 'candidate'),
    next,
  );
  const [first, second] = next() < 0.5 ? [baseline, candidate] : [candidate, baseline];
  const order = [];
  for (let at = 0; at < Math.max(first.length, second.length); at += 1) {
    if (at < first.length) order.push(first[at]);
    if (at < second.length) order.push(second[at]);
  }
  return order;
}

// An agent definition's front matter (name, description, tools, model) and
// its body, as Claude Code reads distribution/claude-code/agents/*.md.
export function parseAgentDefinition(text) {
  const match = /^---\r?\n([\s\S]*?)\r?\n---\r?\n([\s\S]*)$/.exec(text);
  if (!match) throw new Error('the agent definition has no front matter');
  const fields = {};
  for (const line of match[1].split(/\r?\n/)) {
    const at = line.indexOf(':');
    if (at > 0) fields[line.slice(0, at).trim()] = line.slice(at + 1).trim();
  }
  if (!fields.name || !fields.description || !fields.tools) throw new Error('the agent definition lacks its name, description or tools');
  const tools = fields.tools
    .split(',')
    .map((tool) => tool.trim())
    .filter(Boolean);
  const body = match[2].trim();
  if (tools.length === 0 || body === '') throw new Error('the agent definition names no tools or has no prompt');
  return { name: fields.name, description: fields.description, model: fields.model, tools, body };
}

// The pass reviewer's tools as this eval's af-mcp names them, with the two
// the session needs around a pass: opening the scratch case and saving the
// review beside it. The plugin's own names (mcp__plugin_…) are left out.
export function sessionTools(definition, server = 'assurance-forge') {
  const prefix = `mcp__${server}__`;
  const own = definition.tools.filter((tool) => tool.startsWith(prefix));
  for (const needed of ['open_case', 'save_review']) {
    if (!own.includes(`${prefix}${needed}`)) own.push(`${prefix}${needed}`);
  }
  return own;
}

// The prompt of one pass's session: the case to open, then what the review
// skill gives a pass reviewer (the node's SACM id and identifier, the pass),
// then the save. Its template is hashed into the manifest.
export const PROMPT_TEMPLATE = `One safety case file, {case}, is in the folder this server was allowed.
1. Call open_case with {case}.
2. Review node {identifier} (SACM id {sacmId}), pass: {pass}, as your instructions say.
3. Call save_review.
4. End with your report, as your instructions say.`;

export function passPrompt({ caseName, identifier, sacmId, pass }) {
  return PROMPT_TEMPLATE.replaceAll('{case}', caseName)
    .replaceAll('{identifier}', identifier)
    .replaceAll('{sacmId}', sacmId)
    .replaceAll('{pass}', pass ?? 'the one pass');
}

// A folder name for a pass id or a node identifier: letters, digits, '.',
// '_' and '-' kept, anything else '_'.
export const safeName = (text) => String(text ?? 'one').replace(/[^A-Za-z0-9._-]/g, '_');

// A folder name for a case path, a node identifier or a pass id: its safe
// form, cut to 40 characters, and the first 8 hexadecimal digits of the
// SHA-256 of the name as given, so two names never share a folder (G 1 and
// G_1, G1å and G1ä).
export const folderName = (text) => `${safeName(text).slice(0, 40)}-${createHash('sha256').update(String(text ?? '')).digest('hex').slice(0, 8)}`;

// How a pass session ended: completed when the review saved holds a finding
// or a nothing-found mark of that node in that pass. cannot-judge when it
// holds neither and the reviewer's answer says a guideline of the pass
// could not be judged on the data supplied (`cannotJudge`, from
// cannotJudgeStated in ../lib/assessments.mjs): SCCG 0.12's cannot_judge, which Assurance Forge does
// not yet record, so its pass reviewer leaves such a pass unmarked (#1397,
// L6a). Without that word the pass is incomplete: the reviewer slipped. `check-failed` is the
// harness's own failure after the session (its client, or the report
// reader): not the reviewer's, so it is tried again.
// A session stopped before its init event (`initSeen` false) never began
// reviewing: it is not-started, and tried again.
export function passOutcome({ dryRun = false, exitCode, timedOut, spawnError, final, initSeen = true, checkFailed = false, saved, covered, cannotJudge = false }) {
  if (spawnError) return 'not-started';
  if (timedOut) return dryRun || initSeen ? 'timed-out' : 'not-started';
  if (!dryRun) {
    if (!final) return 'no-result';
    if (final.subtype === 'error_max_budget_usd') return 'over-budget';
    if (final.subtype === 'error_max_turns') return 'over-turns';
    if (final.is_error || exitCode !== 0) return 'error';
  }
  if (checkFailed) return 'check-failed';
  if (!saved) return 'not-saved';
  if (covered) return 'completed';
  return cannotJudge ? 'cannot-judge' : 'incomplete';
}

// Whether a dry run's scripted reviewer files a finding in a pass: about
// half the passes, the same each time for one seed, side, case, node, pass
// and run, and differing between runs, so that a dry run carries findings
// to judge and runs that do not all agree (stage 2). It checks the harness,
// never a review.
export function dryFiles({ seed, side, casePath, node, pass, run }) {
  const digest = createHash('sha256').update([seed, side, casePath, node, pass ?? '', run].join('\n')).digest();
  return digest[0] % 2 === 0;
}

// cannotJudgeStated, shared with the nightly's agent check.
export { cannotJudgeStated, recordsAssessments, stoppingPackages } from '../lib/assessments.mjs';

// The outcomes of a session that gave no result to compare: it did not
// start, claude ended in an error of its own (the plan's limit, the
// network), the harness failed to check it, or the review it saved neither
// files a finding nor marks nothing found for the pass (incomplete: the
// reviewer slipped, as when it called a tool by a name it does not have,
// #1428). A unit with one is run again when the run goes on, once in each
// run; one still incomplete then fails the run and the report, never read
// as "nothing found". Any other outcome is a result of the review, and
// kept.
export const RETRIED_OUTCOMES = ['not-started', 'no-result', 'error', 'check-failed', 'incomplete'];

// The outcomes that are a review's result the score reads: completed, and
// cannot-judge, a pass the reviewer left unmarked because a guideline of it
// could not be judged on the data supplied, and said which (#1397, L6a).
// A cannot-judge pass is not closed (M5) and is listed in the report; it is
// not run again, and does not block the verdict as a failed session does.
// Every other outcome is a session that did not complete.
export const RESULT_OUTCOMES = ['completed', 'cannot-judge'];

// review_packet's refusals for a node that has no review here, as af-mcp
// gives them on the samples: AF-REVIEW-021, no SCCG profile (a neutral
// node, a choice, an away element, a module or contract reference), and
// AF-REVIEW-040, an ACP's description. Any other refusal is an error.
export const NO_PACKET_CODES = ['AF-REVIEW-021', 'AF-REVIEW-040'];

// What the candidate's catalogue changed in a pass of a review profile,
// from the two catalogues (each side's dist/sccg.full.json), the profile
// named by its id as the node's packet gives it (claim_review,
// challenge_review, ...): never guessed from the node's kind, since a
// counter goal is a goal reviewed under challenge_review. The guidelines
// the candidate added to the pass and those it removed. A profile without
// review_passes is one pass, with no id. Null for a profile or a pass one
// of the catalogues lacks: there, nothing may differ.
export function catalogueChange(baseline, candidate) {
  const passes = (catalogue, profileId) => {
    const profile = typeof profileId === 'string' ? catalogue.review_profiles.find((one) => one.id === profileId) : null;
    if (!profile) return null;
    return profile.review_passes?.length ? new Map(profile.review_passes.map((pass) => [pass.id, pass.guideline_ids])) : new Map([[null, profile.guideline_ids]]);
  };
  return (profileId, passId) => {
    const before = passes(baseline, profileId)?.get(passId);
    const after = passes(candidate, profileId)?.get(passId);
    if (!before || !after) return null;
    return { added: after.filter((id) => !before.includes(id)), removed: before.filter((id) => !after.includes(id)) };
  };
}

// Where the two sides' plans of the cases differ, as sentences; none when
// they agree. Both sides review the same nodes, by identifier and SACM id,
// in the same passes in the same order. With one catalogue, each pass
// reviews the same guidelines. Across two (`change`, from
// catalogueChange), a candidate's pass reviews the baseline's guidelines
// less those its catalogue removed from that pass of that kind's profile,
// and each it added, once (one the baseline already reviews included):
// any other difference is refused, and on a node of a kind or in a pass
// the change does not cover, none is allowed.
export function planFailures(plans, { change = null } = {}) {
  const failures = [];
  const byCase = new Map();
  for (const { side, spec, plan } of plans) {
    if (!byCase.has(spec.path)) byCase.set(spec.path, {});
    byCase.get(spec.path)[side] = new Map(plan.nodes.map((node) => [node.identifier, node]));
  }
  const passName = (pass) => (pass.id === null ? '(the one pass)' : pass.id);
  const passKey = (pass) => `${passName(pass)}[${pass.guidelines.join(',')}]`;
  const sorted = (list) => [...list].sort().join(',');
  for (const [path, sides] of byCase) {
    if (!sides.baseline || !sides.candidate) {
      failures.push(`${path}: planned on one side only`);
      continue;
    }
    for (const identifier of new Set([...sides.baseline.keys(), ...sides.candidate.keys()])) {
      const baseline = sides.baseline.get(identifier);
      const candidate = sides.candidate.get(identifier);
      if (!baseline || !candidate) {
        failures.push(`${path} ${identifier}: planned on the ${baseline ? 'baseline' : 'candidate'} only`);
        continue;
      }
      if (baseline.sacmId !== candidate.sacmId) failures.push(`${path} ${identifier}: SACM id ${baseline.sacmId} on the baseline, ${candidate.sacmId} on the candidate`);
      const before = baseline.passes.map(passKey).join(' ');
      const after = candidate.passes.map(passKey).join(' ');
      // A pass never reviews a guideline twice, on either side.
      for (const [side, node] of [['baseline', baseline], ['candidate', candidate]]) {
        for (const pass of node.passes) {
          const twice = pass.guidelines.filter((id, at) => pass.guidelines.indexOf(id) !== at);
          if (twice.length) failures.push(`${path} ${identifier}: pass ${passName(pass)} on the ${side} reviews ${[...new Set(twice)].join(',')} twice`);
        }
      }
      if (!change) {
        if (before !== after) failures.push(`${path} ${identifier}: passes ${before} on the baseline, ${after} on the candidate`);
        continue;
      }
      // Both sides review the node under one profile, as its packets name it.
      if ((baseline.profile ?? null) !== (candidate.profile ?? null)) {
        failures.push(`${path} ${identifier}: reviewed under ${baseline.profile ?? 'no profile'} on the baseline and ${candidate.profile ?? 'no profile'} on the candidate`);
        continue;
      }
      if (baseline.passes.map(passName).join(' ') !== candidate.passes.map(passName).join(' ')) {
        failures.push(`${path} ${identifier}: passes ${before} on the baseline, ${after} on the candidate`);
        continue;
      }
      for (const [at, pass] of baseline.passes.entries()) {
        const other = candidate.passes[at];
        const changed = change(baseline.profile ?? null, pass.id);
        // A release may review a guideline before its catalogue lists it
        // in the profile (Forge 0.4 added SU.1 to the Context, Assumption
        // and Justification reviews itself, #1040; SCCG 0.12 lists it): an
        // added guideline the baseline already reviews is no difference.
        // Where the catalogues changed the pass, the candidate's guidelines
        // are compared as a set (a release may order them anew); where they
        // changed nothing, exactly, in order.
        const moved = changed && (changed.added.length > 0 || changed.removed.length > 0);
        const wanted = moved ? [...new Set([...pass.guidelines.filter((id) => !changed.removed.includes(id)), ...changed.added])] : pass.guidelines;
        if (moved ? sorted(other.guidelines) !== sorted(wanted) : other.guidelines.join(',') !== wanted.join(',')) {
          failures.push(`${path} ${identifier}: pass ${passName(pass)} reviews ${pass.guidelines.join(',')} on the baseline and ${other.guidelines.join(',')} on the candidate, and the two catalogues ${changed ? `add ${changed.added.join(',') || 'none'} and remove ${changed.removed.join(',') || 'none'}` : `change nothing there in ${baseline.profile ?? 'no profile'}`}`);
        }
      }
    }
  }
  return failures;
}

// One case's nodes to review, from its tree's rows and each node's packet
// (`packet(sacmId)` answers review_packet with passes_only). Fails closed:
// a packet without a non-empty `passes` array, a pass without its
// guidelines, or an id-less pass beside others is refused, never planned as
// a default. Skip explicit non-performance and refusals in NO_PACKET_CODES.
export async function planNodes({ path, wanted, rows, packet }) {
  const byIdentifier = new Map();
  for (const row of rows) {
    if (row.reference || row.away || row.names) continue;
    if (typeof row.node.identifier !== 'string' || row.node.identifier === '') throw new Error(`${path}: node ${row.node.id} has no identifier`);
    if (!byIdentifier.has(row.node.identifier)) byIdentifier.set(row.node.identifier, row.node);
  }
  const nodes = [];
  const skipped = [];
  for (const identifier of wanted.length ? wanted : [...byIdentifier.keys()]) {
    const node = byIdentifier.get(identifier);
    if (!node) throw new Error(`${path} has no node ${identifier}`);
    let answer;
    try {
      answer = await packet(node.id);
    } catch (error) {
      if (wanted.length || !NO_PACKET_CODES.includes(error.code)) throw new Error(`${path} ${identifier}: ${error.message}`);
      skipped.push({ identifier, why: error.code });
      continue;
    }
    const passes = answer?.packet?.passes;
    if (answer?.packet?.status === 'not_performed') {
      const { reason } = answer.packet;
      if (typeof reason !== 'string' || !reason.trim() || !Array.isArray(passes) || passes.length) {
        throw new Error(`${path} ${identifier}: invalid not_performed packet`);
      }
      skipped.push({ identifier, why: 'not_performed', reason });
      continue;
    }
    if (!Array.isArray(passes) || passes.length === 0) throw new Error(`${path} ${identifier}: the packet has no passes`);
    // The profile the node is reviewed under, as af-mcp names it: what the
    // two catalogues are compared by.
    const profile = answer?.packet?.profile?.id;
    if (typeof profile !== 'string' || profile === '') throw new Error(`${path} ${identifier}: the packet names no profile`);
    const planned = passes.map((pass) => {
      if (pass?.id !== null && (typeof pass?.id !== 'string' || pass.id === '')) throw new Error(`${path} ${identifier}: a pass's id is ${JSON.stringify(pass?.id)}`);
      if (!Array.isArray(pass.guideline_ids) || pass.guideline_ids.length === 0 || !pass.guideline_ids.every((id) => typeof id === 'string')) {
        throw new Error(`${path} ${identifier}: pass ${pass.id ?? '(the one pass)'} names no guidelines`);
      }
      return { id: pass.id, guidelines: [...pass.guideline_ids] };
    });
    if (planned.length > 1 && planned.some((pass) => pass.id === null)) throw new Error(`${path} ${identifier}: a pass with no id beside others`);
    // `kind` is shown, never compared: absent is said as null.
    nodes.push({ identifier, sacmId: node.id, kind: node.kind ?? null, profile, passes: planned });
  }
  return { nodes, skipped };
}

// The pins the arguments decide, known before anything is built or run:
// the commits by full id, the cases asked for, the runs, the model, the
// limits and the prompt. Every stage compares them with the manifest's and
// refuses a difference before it writes anything.
export function argumentPins(options, shas, promptTemplateSha256) {
  return {
    baseline: shas.baseline,
    candidate: shas.candidate,
    expectedSccg: expectedSccg(options),
    cases: options.cases.map((spec) => ({ path: spec.path, nodes: spec.nodes })),
    runs: options.runs,
    model: options.dryRun ? null : options.model,
    dryRun: options.dryRun,
    concurrency: options.concurrency,
    budgetUsdPerSession: options.budgetUsd,
    timeoutMinutesPerSession: options.timeoutMinutes,
    seed: options.seed,
    promptTemplateSha256,
    keyedOnly: options.keyedOnly,
    stage2Runs: options.stage2Runs,
    reuseBaseline: options.reuseBaseline,
  };
}

// Pins added since the first manifests, with the value a manifest written
// before them had: an older output folder still reads with its own.
export const LATER_PINS = { keyedOnly: false, stage2Runs: 0, reuseBaseline: null };

// The names of the pins that differ. A seed not asked for (null) takes the
// pinned one.
export function pinDifferences(pinned, asked) {
  const differ = [];
  for (const name of Object.keys(asked)) {
    if (name === 'seed' && asked.seed === null) continue;
    const held = pinned && !(name in pinned) && name in LATER_PINS ? LATER_PINS[name] : pinned?.[name];
    if (JSON.stringify(held) !== JSON.stringify(asked[name])) differ.push(name);
  }
  return differ;
}

// Every field a pass's entry in a record has, as checkPass writes it and
// failedPasses fills it in: a record lacking one is damaged, never read
// with a default.
export const PASS_FIELDS = [
  'pass', 'outcome', 'seconds', 'turns', 'costUsd', 'model', 'modelsUsed', 'claudeCodeVersion', 'billingSource', 'exitCode', 'timedOut', 'spawnError',
  'resultSubtype', 'caseChanged', 'toolsCalled', 'refusals', 'coverage', 'report', 'reportError', 'shape', 'findings', 'withdrawn', 'marks',
];

// An attempt of a pass set aside to run it again, as earlierAttempts
// writes it.
const validAttempt = (attempt) =>
  attempt !== null &&
  typeof attempt === 'object' &&
  typeof attempt.outcome === 'string' &&
  ['seconds', 'turns', 'costUsd'].every((name) => name in attempt && (attempt[name] === null || typeof attempt[name] === 'number'));

const validPass = (pass) =>
  pass !== null &&
  typeof pass === 'object' &&
  PASS_FIELDS.every((name) => name in pass) &&
  // Absent in a record written before #1428: then no attempt of the pass
  // was incomplete and run again, since the runner kept every incomplete
  // pass.
  (!('earlier' in pass) || (Array.isArray(pass.earlier) && pass.earlier.every(validAttempt))) &&
  (pass.pass === null || typeof pass.pass === 'string') &&
  typeof pass.outcome === 'string' &&
  Array.isArray(pass.findings) &&
  Array.isArray(pass.refusals) &&
  Array.isArray(pass.marks) &&
  Array.isArray(pass.modelsUsed) &&
  pass.toolsCalled !== null &&
  typeof pass.toolsCalled === 'object' &&
  typeof pass.timedOut === 'boolean';

// A unit's record as the run writes it: anything else is damaged.
export function validRecord(record, version = record?.sccgVersion) {
  return (
    record !== null &&
    typeof record === 'object' &&
    typeof record.node === 'string' &&
    typeof record.side === 'string' &&
    typeof record.casePath === 'string' &&
    typeof record.case === 'string' &&
    Number.isInteger(record.run) &&
    typeof record.dryRun === 'boolean' &&
    Array.isArray(record.passes) &&
    record.passes.every(validPass) &&
    packetProblem(record.passes, version) === null
  );
}

// A record under the right name can still belong to another build, or
// reuse a node identifier for another SACM element. An interrupted unit
// may have only some passes, but each must be planned and occur once.
export function recordMismatch(record, build, dryRun, node) {
  if (!build || !node) return 'has no build or node in the plan';
  if (record.sha !== build.sha) return `ran on commit ${record.sha}, and the manifest pins ${build.sha}`;
  if (record.sccgVersion !== build.sccgVersion) return `ran on SCCG ${record.sccgVersion}, and the manifest pins ${build.sccgVersion}`;
  if (record.dryRun !== dryRun) return `is ${record.dryRun ? 'a dry run' : 'a real run'}, and the manifest pins ${dryRun ? 'a dry run' : 'a real run'}`;
  if (record.sacmId !== node.sacmId) return `reviewed ${record.sacmId}, and the plan names ${node.sacmId}`;
  const left = new Map(node.passes.map((pass) => [pass.id, pass]));
  for (const { pass, coverage } of record.passes) {
    const planned = left.get(pass);
    if (!left.delete(pass)) return `records a duplicate or unplanned pass: ${pass}`;
    // A count passCoverage could have made: null where it was given no
    // guidelines, or how many of the pass's were assessed.
    const assessed = coverage?.assessed ?? null;
    if (assessed !== null && !(Number.isInteger(assessed) && assessed >= 0 && assessed <= (planned.guidelines?.length ?? 0))) return `says ${JSON.stringify(assessed)} of pass ${pass}'s ${planned.guidelines?.length ?? 0} guideline(s) were assessed`;
  }
  return null;
}

// What is wrong with a record taken from an earlier run, by the SHA-256s of
// the one here, of the one this run pinned when it took it, and of its source
// (null where that is not there). Not pinned yet, it must be the source's: the
// output folder may have held a record already (#1902).
export function reusedFault({ taken, pinned, source }) {
  if (pinned !== undefined) return pinned === taken ? null : 'changed since this run took it';
  return source === taken ? null : 'was in the output folder already, and is not the one of the run it is reused from';
}

// Whether a pass recorded as completed by a reviewer with `assess` left a
// guideline of the plan open. Until #1872 one finding closed its pass.
export const leftOpen = (pass, guidelines) =>
  pass.outcome === 'completed' &&
  pass.shape === 'per-guideline' &&
  pass.coverage?.marked !== true &&
  Array.isArray(guidelines) &&
  !((pass.coverage?.assessed ?? 0) >= guidelines.length);

// How many of a record's passes were counted complete that way.
export const passesLeftOpen = (plannedPasses, record) =>
  plannedPasses.filter((pass) => record.passes.some((entry) => samePassId(entry.pass, pass.id) && leftOpen(entry, pass.guidelines))).length;

// What a run going on does with a pass recorded before: keep its result,
// check its saved review again with the session kept (check-failed: the
// harness failed, not the session), or run the session again.
// `guidelines` are the pass's in the plan: a pass counted complete by an
// earlier rule is checked again, with no new session (#1872).
export function resumeAction(before, guidelines = null) {
  if (!before) return 'run';
  if (leftOpen(before, guidelines)) return 'recheck';
  if (!RETRIED_OUTCOMES.includes(before.outcome)) return 'keep';
  return before.outcome === 'check-failed' ? 'recheck' : 'run';
}

// The attempts of a pass set aside before the one now recorded, oldest
// first: those `before` carried, then `before` itself, each with its
// outcome, time, turns and cost. Kept on the pass that replaces them, so
// the report counts a reviewer's slips (incomplete) and what they cost,
// never only the attempt that closed the pass (#1428).
export function earlierAttempts(before) {
  if (!before) return [];
  const { outcome, seconds, turns, costUsd } = before;
  return [...(before.earlier ?? []), { outcome, seconds, turns, costUsd }];
}

// A pass's earlier attempts that were the reviewer's own slips: incomplete.
export const slips = (pass) => (pass.earlier ?? []).filter((attempt) => attempt.outcome === 'incomplete');

// Every row of an argument tree, however deep. `tree(args)` answers
// argument_tree: `{ rows, next }`, each row with `node.id` and `level` (1
// at the start), and rows deeper than `depth` below the start left out
// without a word. Each row at the deepest level listed may have more under
// it, so the walk asks again from it. References are not walked: what is
// under one is listed where it stands.
export async function allTreeRows(tree, maxDepth) {
  const page = async (args) => {
    const rows = [];
    let cursor;
    do {
      const answer = await tree(cursor ? { ...args, cursor } : args);
      if (!Array.isArray(answer?.rows)) throw new Error('argument_tree answered no rows');
      for (const row of answer.rows) {
        if (typeof row?.node?.id !== 'string' || typeof row.level !== 'number') throw new Error(`argument_tree answered a row without a node id or level: ${JSON.stringify(row).slice(0, 200)}`);
      }
      rows.push(...answer.rows);
      // No `next` (absent or null) is the last page.
      cursor = typeof answer.next === 'string' ? answer.next : undefined;
    } while (cursor);
    return rows;
  };
  const rows = [];
  const walk = async (args, offset) => {
    const listed = await page(args);
    const start = args.from ? 1 : 0;
    for (const row of listed.slice(start)) {
      const level = row.level + offset;
      rows.push({ ...row, level });
      if (row.level === maxDepth + 1 && !row.reference && !row.away && !row.names) await walk({ from: row.node.id, depth: maxDepth }, level - 1);
    }
  };
  await walk({ depth: maxDepth }, 0);
  return rows;
}

const samePassId = (a, b) => a === b;

// What `onlyDigest` gives for a pass whose review used several packets.
export const MANY_PACKETS = 'several';

// The digest of the one packet a pass's saved review used of `node`, null
// for a build that records none, or MANY_PACKETS where its data changed
// while the pass was reviewed.
export function onlyDigest(snapshots, node) {
  const digests = new Set((snapshots ?? []).filter((snapshot) => snapshot.node === node).map((snapshot) => snapshot.digest));
  return digests.size > 1 ? MANY_PACKETS : ([...digests][0] ?? null);
}

// Use the same rule for live sessions and records read back from disk.
export function packetProblem(passes, version) {
  const required = version !== undefined && !beforeContractFive(version);
  let digest;
  for (const { outcome, packetDigest } of passes) {
    if (packetDigest === MANY_PACKETS) return 'packet data changed within a pass';
    if (required && RESULT_OUTCOMES.includes(outcome) && (typeof packetDigest !== 'string' || !/^[0-9a-f]{64}$/.test(packetDigest))) {
      return 'a completed pass has no valid packet digest';
    }
    if (!packetDigest) continue;
    if (digest && packetDigest !== digest) return 'packet data changed between passes';
    digest = packetDigest;
  }
  return null;
}

// Whether a unit is done: every pass it plans has a result that a run going
// on keeps. A record written part way through (after each pass) is not.
export function unitDone(plannedPasses, record) {
  if (!record) return false;
  return plannedPasses.every((pass) => {
    const entry = record.passes.find((recorded) => samePassId(recorded.pass, pass.id));
    return entry !== undefined && resumeAction(entry, pass.guidelines) === 'keep';
  });
}

// A unit's passes as recorded so far: the passes finished in this attempt,
// then for each other planned pass what an earlier attempt recorded, in the
// planned order. A pass with neither is left out, and a run going on runs it.
export function mergedPasses(plannedPasses, finished, earlier) {
  const merged = [];
  for (const pass of plannedPasses) {
    const entry = finished.find((done) => samePassId(done.pass, pass.id)) ?? earlier.find((done) => samePassId(done.pass, pass.id));
    if (entry) merged.push(entry);
  }
  return merged;
}

// The passes of a unit the harness failed part way through: those it
// finished kept as they are, and each other an `error`, which a run going
// on runs again.
export function failedPasses(plannedPasses, recorded) {
  return plannedPasses.map(
    (pass) =>
      recorded.find((done) => samePassId(done.pass, pass.id)) ?? {
        pass: pass.id,
        outcome: 'error',
        seconds: null,
        turns: null,
        costUsd: null,
        model: null,
        modelsUsed: [],
        claudeCodeVersion: null,
        billingSource: null,
        exitCode: null,
        timedOut: false,
        spawnError: null,
        resultSubtype: null,
        caseChanged: false,
        toolsCalled: {},
        refusals: [],
        coverage: null,
        report: null,
        reportError: null,
        shape: null,
        findings: [],
        withdrawn: 0,
        marks: [],
      },
  );
}

// ===== only the keyed nodes =====

// The nodes of a keyed case the verdict uses, by SACM id: every node a
// planted defect may be counted on (countOn) and every clean node. A
// finding anywhere else counts for no deciding measure.
export function keyedNodes(key) {
  return new Set([...(key.clean ?? []), ...(key.defects ?? []).flatMap((defect) => defect.countOn ?? [])]);
}

// The nodes stage 2 runs again for its picks on one case: a clean node
// itself; a defect, each planned node that can credit it, its countOn and
// the nodes above them (`above(countOn)`, the case's tree) other than a
// clean node, since M1 counts a finding above a defect. Given only its
// countOn, a defect found above it in stage 1 could not be found there in
// stage 2, which would pull its rate down on the side that ran stage 2.
// Ids are the plan's identifiers, each once, in the order met.
export function stageTwoNodes({ picks, key, plan, above }) {
  const clean = new Set(key.clean ?? []);
  const nodes = [];
  for (const id of picks) {
    let identifiers;
    if (id.includes('#')) {
      const defect = (key.defects ?? []).find((one) => one.id === id.slice(id.indexOf('#') + 1));
      if (!defect) throw new Error(`stage 2 picks ${id}, which the key has no defect of`);
      const credit = new Set([...defect.countOn, ...above(defect.countOn).filter((node) => !clean.has(node))]);
      identifiers = plan.nodes.filter((node) => credit.has(node.sacmId)).map((node) => node.identifier);
    } else identifiers = [id.slice(id.indexOf('@') + 1)];
    for (const identifier of identifiers) if (!nodes.includes(identifier)) nodes.push(identifier);
  }
  return nodes;
}

// A case's plan cut to its keyed nodes, failing closed: each keyed node
// must be planned (each has a packet), and is kept in the plan's order.
export function keyedPlan(plan, key) {
  const keyed = keyedNodes(key);
  const missing = [...keyed].filter((id) => !plan.nodes.some((node) => node.sacmId === id));
  if (missing.length) throw new Error(`${plan.casePath ?? key.case}: the keyed node(s) ${missing.join(', ')} are not planned`);
  return { ...plan, nodes: plan.nodes.filter((node) => keyed.has(node.sacmId)) };
}

// ===== reusing the baseline =====

// Why an earlier output folder's baseline may not be reused here; none
// when it may. `reused` is its manifest; `asked` this run's argument pins;
// `cases` and `keys` this run's manifest entries. Every pin that bears on
// the baseline's reviews must be the same: its commit, the model, the
// expected SCCG, a dry run or not, the limits per session, the prompt, the
// concurrency and the seed, and each case by its file's and its folder's
// hash. Only Claude Code's version may differ (the report names both). The
// answer keys are not among them: no reviewer ever reads a key (a case
// folder holding one is refused), and this run scores both sides with the
// keys it pins itself, frozen and checked as any run's (keysChanged lists
// the cases whose key changed since, for the report). The earlier run must
// have finished with no pin failed and its billing checked; that it holds
// every node this run plans is reusedUnits'.
export function reuseProblems({ reused, asked, cases, sccgBaseline }) {
  const why = [];
  if (reused === null || typeof reused !== 'object' || !reused.pins || !Array.isArray(reused.units) || !Array.isArray(reused.plan) || !reused.sides?.baseline) return ['it is not a run whose stage has run: its manifest plans no units'];
  if (!reused.finished) why.push('its run stage did not finish');
  if ((reused.pinFailures ?? []).length) why.push(`its pins failed: ${reused.pinFailures.join('; ')}`);
  if (!reused.dryRun && !reused.pins.dryRun && !reused.billing) why.push('its billing was never checked');
  for (const name of ['baseline', 'model', 'dryRun', 'budgetUsdPerSession', 'timeoutMinutesPerSession', 'promptTemplateSha256', 'concurrency']) {
    if (JSON.stringify(reused.pins[name]) !== JSON.stringify(asked[name])) why.push(`its ${name} is ${JSON.stringify(reused.pins[name])}, and this run's ${JSON.stringify(asked[name])}`);
  }
  if (asked.seed !== null && asked.seed !== reused.pins.seed) why.push(`its seed is ${reused.pins.seed}, and this run's ${asked.seed}`);
  if (reused.pins.expectedSccg?.baseline !== asked.expectedSccg?.baseline) why.push(`it expected the baseline on SCCG ${reused.pins.expectedSccg?.baseline}, and this run ${asked.expectedSccg?.baseline}`);
  if (sccgBaseline && reused.sides.baseline.sccgVersion !== undefined && !sccgBaseline(reused.sides.baseline.sccgVersion)) why.push(`its baseline reported SCCG ${reused.sides.baseline.sccgVersion}`);
  for (const entry of cases) {
    const theirs = reused.cases.find((one) => one.path === entry.path);
    if (!theirs) why.push(`it did not run ${entry.path}`);
    else if (theirs.sha256 !== entry.sha256 || theirs.folderSha256 !== entry.folderSha256) why.push(`its ${entry.path} is not this run's: another case file or folder`);
  }
  return why;
}

// The cases whose answer key the earlier run pinned with another hash than
// this run's: said in the report, never a reason to refuse (reuseProblems).
export function keysChanged(reused, keys) {
  return keys.filter((key) => (reused.keys ?? []).find((one) => one.case === key.case)?.sha256 !== key.sha256).map((key) => key.case);
}

// The baseline's units to take from a reused run: each of its baseline
// units on a node this run plans, every run it has, with that node's plan
// entry. Throws when a planned node has no unit there.
export function reusedUnits(reused, plans) {
  const units = [];
  for (const { case: path, nodes } of plans) {
    for (const node of nodes) {
      const own = reused.units.filter((unit) => unit.side === 'baseline' && unit.case === path && unit.node === node.identifier);
      if (!own.length) throw new Error(`the reused run has no baseline review of ${path} ${node.identifier}`);
      units.push(...own);
    }
  }
  return units;
}
