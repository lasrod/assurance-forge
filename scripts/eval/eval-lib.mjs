// The review-quality eval's pure pieces (docs/testing/review-eval.md): its
// arguments, the pins it refuses to compare without, the order its sessions
// run in, and the pass reviewer's definition read from a commit's own
// distribution/. No I/O here, so node --test checks them alone.

import { createHash } from 'node:crypto';

export const STAGES = ['build', 'run', 'report', 'all'];
export const DEFAULT_CASES = ['testdata/sacm/sacm_example_core_argument.sacm.xmi'];
// SCCG of the parent of #1411's merge, and of 0.12 itself.
export const DEFAULT_SCCG = { baseline: '0.11.0', candidate: '0.12.0' };

export const USAGE = `usage: node scripts/eval/review-eval.mjs <build|run|report|all> <out>
  --baseline <sha> --candidate <sha>
  [--cases <path[#ID+ID],...>] [--runs n] [--model <full model id>]
  [--concurrency 2] [--budget-usd 1] [--timeout-minutes 15] [--seed n]
  [--expect-sccg <baseline>,<candidate>] [--claude claude] [--dry-run]`;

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
  };
  const valued = new Set(['--baseline', '--candidate', '--cases', '--runs', '--model', '--concurrency', '--budget-usd', '--timeout-minutes', '--seed', '--expect-sccg', '--claude']);
  for (let at = 0; at < rest.length; at += 1) {
    const name = rest[at];
    if (name === '--dry-run') {
      options.dryRun = true;
      continue;
    }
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
        options.cases = value.split(',').filter(Boolean).map(parseCaseSpec);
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
        if (!baseline || !candidate) throw new UsageError('--expect-sccg is <baseline>,<candidate>, such as 0.11.0,0.12.0');
        options.expectSccg = { baseline, candidate };
        break;
      }
      case '--claude':
        options.claude = value;
        break;
    }
  }
  if (!options.baseline) throw new UsageError('--baseline <sha> is missing');
  if (!options.candidate) throw new UsageError('--candidate <sha> is missing');
  if (!options.dryRun && ['run', 'all'].includes(stage) && !isFullModelId(options.model)) {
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

// Each failed pin, as a sentence; none means the two sides may be compared.
// `builds` is { baseline, candidate }, each with the `sccgVersion` its
// af-mcp reported; `sessions` the model and Claude Code version each
// session's transcript gave.
export function pinFailures({ expected, builds, model, claudeVersions, sessions = [] }) {
  const failures = [];
  for (const side of ['baseline', 'candidate']) {
    const reported = builds[side]?.sccgVersion ?? null;
    if (reported !== expected[side]) failures.push(`the ${side} reports SCCG ${reported ?? 'nothing'}, not ${expected[side]}`);
  }
  const versions = [...new Set(claudeVersions.filter((version) => version !== undefined))];
  if (versions.length !== 1 || !versions[0]) failures.push(`claude --version differs or is unknown over the run: ${JSON.stringify(versions)}`);
  const models = new Set();
  const codeVersions = new Set();
  for (const session of sessions) {
    // A dry run's scripted sessions, and a session stopped before its init
    // event, say no model or version: they pin nothing.
    if (session.dryRun || (session.model == null && session.claudeCodeVersion == null)) continue;
    models.add(session.model ?? null);
    codeVersions.add(session.claudeCodeVersion ?? null);
  }
  for (const seen of models) {
    if (seen !== model) failures.push(`a session ran on model ${JSON.stringify(seen)}, not ${JSON.stringify(model)}`);
  }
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
  const tools = (fields.tools ?? '')
    .split(',')
    .map((tool) => tool.trim())
    .filter(Boolean);
  return { name: fields.name, description: fields.description, model: fields.model, tools, body: match[2].trim() };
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
// or a nothing-found mark of that node in that pass. `check-failed` is the
// harness's own failure after the session (its client, or the report
// reader): not the reviewer's, so it is tried again.
// A session stopped before its init event (`initSeen` false) never began
// reviewing: it is not-started, and tried again.
export function passOutcome({ dryRun = false, exitCode, timedOut, spawnError, final, initSeen = true, checkFailed = false, saved, covered }) {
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
  return covered ? 'completed' : 'incomplete';
}

// The outcomes of a session that did not run as a review: it did not start,
// claude ended in an error of its own (the plan's limit, the network), or
// the harness failed to check it. A unit with one is run again when the run
// goes on; any other outcome is a result of the review, and kept.
export const RETRIED_OUTCOMES = ['not-started', 'no-result', 'error', 'check-failed'];

// review_packet's refusals for a node that has no review here, as af-mcp
// gives them on the samples: AF-REVIEW-021, no SCCG profile (a neutral
// node, a choice, an away element, a module or contract reference), and
// AF-REVIEW-040, an ACP's description. Any other refusal is an error.
export const NO_PACKET_CODES = ['AF-REVIEW-021', 'AF-REVIEW-040'];

// Each case whose two sides plan other nodes, as a sentence: the two
// commits must review the same nodes to be compared.
export function planFailures(plans) {
  const failures = [];
  const byCase = new Map();
  for (const { side, spec, plan } of plans) {
    if (!byCase.has(spec.path)) byCase.set(spec.path, {});
    byCase.get(spec.path)[side] = plan.nodes.map((node) => node.identifier).sort();
  }
  for (const [path, sides] of byCase) {
    const baseline = sides.baseline ?? [];
    const candidate = sides.candidate ?? [];
    const onlyBaseline = baseline.filter((identifier) => !candidate.includes(identifier));
    const onlyCandidate = candidate.filter((identifier) => !baseline.includes(identifier));
    if (onlyBaseline.length || onlyCandidate.length) {
      failures.push(`${path}: the two sides plan other nodes (baseline only: ${onlyBaseline.join(', ') || 'none'}; candidate only: ${onlyCandidate.join(', ') || 'none'})`);
    }
  }
  return failures;
}

// What a run going on does with a pass recorded before: keep its result,
// check its saved review again with the session kept (check-failed: the
// harness failed, not the session), or run the session again.
export function resumeAction(before) {
  if (!before) return 'run';
  if (!RETRIED_OUTCOMES.includes(before.outcome)) return 'keep';
  return before.outcome === 'check-failed' ? 'recheck' : 'run';
}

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
      rows.push(...(answer.rows ?? []));
      cursor = answer.next ?? undefined;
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

// Whether a run may go on in an output folder whose manifest is `previous`:
// the same commits and builds, cases, runs, model, prompt and limits.
export function sameRunSettings(previous, next) {
  const pinned = (manifest) =>
    JSON.stringify({
      sides: manifest.sides,
      cases: manifest.cases,
      runs: manifest.runs,
      model: manifest.model,
      dryRun: manifest.dryRun,
      promptTemplateSha256: manifest.promptTemplateSha256,
      budgetUsdPerSession: manifest.budgetUsdPerSession,
      timeoutMinutesPerSession: manifest.timeoutMinutesPerSession,
      concurrency: manifest.concurrency,
    });
  return pinned(previous) === pinned(next);
}

const samePassId = (a, b) => (a ?? null) === (b ?? null);

// Whether a unit is done: every pass it plans has a result that a run going
// on keeps. A record written part way through (after each pass) is not.
export function unitDone(plannedPasses, record) {
  if (!record) return false;
  return plannedPasses.every((pass) => {
    const entry = record.passes.find((recorded) => samePassId(recorded.pass, pass.id));
    return entry !== undefined && resumeAction(entry) === 'keep';
  });
}

// A unit's passes as recorded so far: the passes finished in this attempt,
// then for each other planned pass what an earlier attempt recorded, in the
// planned order. A pass with neither is left out, and a run going on runs it.
export function mergedPasses(plannedPasses, finished, earlier = []) {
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
export function failedPasses(plannedPasses, recorded = []) {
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
        toolsCalled: {},
        refusals: [],
        coverage: null,
        findings: [],
        marks: [],
      },
  );
}
