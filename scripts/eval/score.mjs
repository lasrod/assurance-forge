// The review eval's scorer and its statistics (L9's third PR, #1397;
// docs/testing/review-eval.md, "The score and the verdict"): the findings
// of every unit against the answer keys of the seeded cases, the measures
// M1 to M7, and the verdict "as good or better" by non-inferiority, as
// the maintainer decided it on 18 December 2026.
//
// Pure: the runner's report stage (review-eval.mjs) reads the manifest,
// the records, the keys and the frozen cases, and hands them here. It
// fails closed, as the runner does: a unit not recorded, a pass that did
// not complete, a key or case that is not the one the manifest pins, a
// finding on a node the case does not have, and any pin that failed are
// refused, never scored with a default. A failed session is never scored
// as a miss.
//
// Matching (#1429, decided on 19 December 2026): two blind Opus judges
// decide which planted defect, if any, each finding states (judging.mjs);
// the match words only shortlist the defects they are asked about. Where
// the two split, a third judge breaks the tie and the majority of the three
// is the ruling; with no majority the finding is unresolved, never counted
// as found. A split without its third record refuses the score. A finding on a clean node is
// never about a defect: it is a false finding (M3), and the judges say
// whether it is upheld or refuted, as they do for every finding that states
// no defect.
//
// sinceBy: on a node of countOn, a finding counts as on the node only where
// that side's release reviews the defect there under some guideline (a
// pair of sinceBy with `since` no later than the side's release); a finding
// above counts where the defect is found at all on that side (`since`), and
// a node of countOn that is no route on a side but is above another of them
// (a goal over its Solution) counts there as above. For M2,
// the guideline the finding cites must be such a pair's on its node, or,
// above, the defect's guideline or one of `also` that the side's own plan
// reviews on that node. So the baseline is never penalised for a guideline
// its release lacked. A defect that only one side's release can find at
// all is scored apart, as is a defect whose `reading` is D5-changed: they
// count neither for nor against either side.
//
// M3 counts the findings on clean nodes the judges refuted (decided on 19
// December 2026, #1441: a finding they upheld is not false), per clean
// node, and its margin is relative: the candidate's rate at most 10 % above
// the baseline's, the baseline's floored at M3_FLOOR. A clean-node finding
// the judges left unresolved leaves M3 with no verdict. The findings of a case with no key (tier T3) are listed
// as unjudged.

import { aboveOf } from '../../ui/scripts/challenge-score.mjs';
import { itemId, judgingItems, pinOf, ruling, validJudgingManifest } from './judging.mjs';
import { caseParents } from './keys.mjs';
import { RESULT_OUTCOMES, leftOpen, passesLeftOpen, recordMismatch, slips } from './eval-lib.mjs';
import { FINAL_INTERVAL, STAGE_ONE_INTERVAL, stageTwoPicks } from './stages.mjs';

export const SCORE_FORMAT = 'assurance-forge-review-eval-score';
export const SCORE_VERSION = 3;

// The bootstrap: this many resamples, a 90 % interval.
export const BOOTSTRAP_ITERATIONS = 10000;
export const INTERVAL = 0.9;

// The margins decided (#1397): M1 and M4 no more than 5 points lower; M3
// (#1441) no more than 10 % more refuted findings per clean node than the
// baseline, a ratio of new over old.
export const MARGINS = { M1: 0.05, M3: 0.1, M4: 0.05 };
// M3's ratio divides by the baseline's rate, or this where the baseline's
// is lower: refuted findings per clean node. Without it a baseline near 0
// makes any candidate finding an unbounded ratio; with it, a baseline that
// almost never errs lets the candidate reach 0.11 per clean node (about 3
// refuted findings a run over 25 clean nodes) before it is "worse". The
// quick run's baseline had about 1.4.
export const M3_FLOOR = 0.1;
// The measures that decide the verdict, each as good or better.
export const DECIDING = ['M1', 'M3', 'M4'];
// M7: flagged when the candidate's mean is more than this times the baseline's.
export const COST_FLAG = 1.25;
// A defect found in at least this share of one side's runs and at most
// FLIP_LOW of the other's is always listed: 4 or 5 of 5, and 0 or 1 of 5.
export const FLIP_HIGH = 0.8;
export const FLIP_LOW = 0.2;

export const SIDES = ['baseline', 'candidate'];

// A score that may not be made: every reason, never a partial score.
export class ScoreRefusal extends Error {
  constructor(reasons) {
    super(reasons.join('; '));
    this.reasons = reasons;
  }
}

// A release by its major.minor ("0.12.1" is "0.12"), and whether one is no
// later than another.
export const release = (version) => {
  if (typeof version !== 'string' || !/^\d+\.\d+/.test(version)) throw new ScoreRefusal([`${JSON.stringify(version)} is not an SCCG version`]);
  return version.split('.').slice(0, 2).join('.');
};
export const notAfter = (a, b) => a.localeCompare(b, 'en', { numeric: true }) <= 0;

// ===== the statistics =====

// A seeded generator (mulberry32): the same seed gives the same draws.
export function generator(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// Each measure draws from a stream of its own, so adding one never moves
// another's interval.
const streamSeed = (seed, name) => {
  let hash = seed >>> 0;
  for (const char of name) hash = Math.imul(hash ^ char.charCodeAt(0), 0x01000193) >>> 0;
  return hash;
};

const mean = (values) => values.reduce((sum, value) => sum + value, 0) / values.length;

// The paired bootstrap over items (defects, or clean nodes), then runs
// within each: each resample draws the items with replacement, and for
// each item drawn its runs on each side with replacement; the statistic is
// the mean over the items drawn of (the candidate's mean - the baseline's).
// `items` are [{ baseline: number[], candidate: number[] }], each side with
// at least one run. Null when there is no item.
export function pairedBootstrap(items, { iterations = BOOTSTRAP_ITERATIONS, seed, interval = INTERVAL }) {
  if (!Number.isInteger(seed)) throw new ScoreRefusal(['the bootstrap has no seed']);
  if (items.length === 0) return null;
  for (const item of items) for (const side of SIDES) if (!Array.isArray(item[side]) || item[side].length === 0) throw new ScoreRefusal(['an item of the bootstrap has no run on a side']);
  const draw = generator(seed);
  const pick = (length) => Math.floor(draw() * length);
  const resampledMean = (values) => {
    let sum = 0;
    for (let at = 0; at < values.length; at += 1) sum += values[pick(values.length)];
    return sum / values.length;
  };
  const differences = new Float64Array(iterations);
  for (let round = 0; round < iterations; round += 1) {
    let total = 0;
    for (let at = 0; at < items.length; at += 1) {
      const item = items[pick(items.length)];
      total += resampledMean(item.candidate) - resampledMean(item.baseline);
    }
    differences[round] = total / items.length;
  }
  differences.sort();
  const tail = (1 - interval) / 2;
  const at = (share) => differences[Math.min(iterations - 1, Math.max(0, Math.round(share * (iterations - 1))))];
  const baseline = mean(items.map((item) => mean(item.baseline)));
  const candidate = mean(items.map((item) => mean(item.candidate)));
  return { baseline, candidate, difference: candidate - baseline, interval: [at(tail), at(1 - tail)], items: items.length };
}

// Within this of a bound is on it: the means of runs are sums of small
// fractions.
const EPSILON = 1e-9;

// The verdict of one measure from its interval of new minus old and its
// margin: higher is better for M1 and M4, lower for M3 (the signs flipped).
//   better: the interval lies wholly on the better side of 0;
//   as good: it reaches no further to the worse side than the margin;
//   worse: it lies wholly beyond the margin on the worse side;
//   inconclusive otherwise, which is never a pass.
export function verdictOf(interval, margin, better = 'higher') {
  if (!interval) return 'not measured';
  const [low, high] = better === 'higher' ? interval : [-interval[1], -interval[0]];
  if (low > EPSILON) return 'better';
  if (low >= -margin - EPSILON) return 'as good';
  if (high < -margin - EPSILON) return 'worse';
  return 'inconclusive';
}

// The paired bootstrap of a ratio: the same draws as pairedBootstrap
// (items with replacement, then each item's runs), the statistic the mean
// over the items drawn of the candidate's means over the baseline's, the
// baseline's mean floored at `floor`. Also the interval of the
// difference, from the same draws, for "better". Null with no item.
export function ratioBootstrap(items, { iterations = BOOTSTRAP_ITERATIONS, seed, interval = INTERVAL, floor = M3_FLOOR }) {
  if (!Number.isInteger(seed)) throw new ScoreRefusal(['the bootstrap has no seed']);
  if (!(floor > 0)) throw new ScoreRefusal(['the ratio has no floor above 0']);
  if (items.length === 0) return null;
  for (const item of items) for (const side of SIDES) if (!Array.isArray(item[side]) || item[side].length === 0) throw new ScoreRefusal(['an item of the bootstrap has no run on a side']);
  const draw = generator(seed);
  const pick = (length) => Math.floor(draw() * length);
  const resampledMean = (values) => {
    let sum = 0;
    for (let at = 0; at < values.length; at += 1) sum += values[pick(values.length)];
    return sum / values.length;
  };
  const ratios = new Float64Array(iterations);
  const differences = new Float64Array(iterations);
  for (let round = 0; round < iterations; round += 1) {
    let old = 0;
    let fresh = 0;
    for (let at = 0; at < items.length; at += 1) {
      const item = items[pick(items.length)];
      fresh += resampledMean(item.candidate);
      old += resampledMean(item.baseline);
    }
    ratios[round] = fresh / items.length / Math.max(old / items.length, floor);
    differences[round] = (fresh - old) / items.length;
  }
  ratios.sort();
  differences.sort();
  const tail = (1 - interval) / 2;
  const at = (values, share) => values[Math.min(iterations - 1, Math.max(0, Math.round(share * (iterations - 1))))];
  const baseline = mean(items.map((item) => mean(item.baseline)));
  const candidate = mean(items.map((item) => mean(item.candidate)));
  return { baseline, candidate, difference: candidate - baseline, ratio: candidate / Math.max(baseline, floor), interval: [at(ratios, tail), at(ratios, 1 - tail)], differenceInterval: [at(differences, tail), at(differences, 1 - tail)], floor, items: items.length };
}

// The verdict of a measure where lower is better and the margin is
// relative (M3): better when the difference's interval lies wholly below
// 0; as good when the ratio's upper bound is at most 1 + margin; worse
// when its lower bound is above 1 + margin; inconclusive otherwise.
export function ratioVerdict(result, margin) {
  if (!result?.interval) return 'not measured';
  if (result.differenceInterval[1] < -EPSILON) return 'better';
  if (result.interval[1] <= 1 + margin + EPSILON) return 'as good';
  if (result.interval[0] > 1 + margin + EPSILON) return 'worse';
  return 'inconclusive';
}

// The verdict of the whole: as good or better only when each deciding
// measure is; worse when any is worse; inconclusive otherwise.
export function overallVerdict(verdicts) {
  const deciding = DECIDING.map((name) => verdicts[name]);
  if (deciding.every((verdict) => verdict === 'better' || verdict === 'as good')) return 'as good or better';
  if (deciding.some((verdict) => verdict === 'worse')) return 'worse';
  return 'inconclusive';
}

// The A/A check: the baseline against itself. Each deciding measure's
// interval should lie within its margin on both sides of 0; where it does
// not, the noise between runs is as wide as the margin, and a comparison
// with that margin cannot be trusted at this number of runs.
export function noiseCheck(measures) {
  const out = {};
  for (const name of DECIDING) {
    const measure = measures[name];
    const margin = MARGINS[name];
    if (!measure.interval) {
      out[name] = { interval: null, margin, width: null, marginWiderThanNoise: false };
      continue;
    }
    const [low, high] = measure.interval;
    // M3's margin is relative: its difference within the margin times the
    // baseline's rate, floored (two sides at 0 are no noise).
    if (measure.relative) {
      const bound = margin * Math.max(measure.baseline, measure.floor);
      const [dLow, dHigh] = measure.differenceInterval;
      out[name] = { interval: measure.interval, margin, relative: true, width: high - low, marginWiderThanNoise: dLow > -bound + EPSILON && dHigh < bound - EPSILON };
      continue;
    }
    out[name] = { interval: measure.interval, margin, width: high - low, marginWiderThanNoise: low > -margin + EPSILON && high < margin - EPSILON };
  }
  return out;
}

// How often the runs of one defect agree: the share of pairs of runs that
// both found it or both missed it. Null with fewer than two runs.
export function agreement(found) {
  const n = found.length;
  if (n < 2) return null;
  const k = found.filter(Boolean).length;
  const pairs = (m) => (m * (m - 1)) / 2;
  return (pairs(k) + pairs(n - k)) / pairs(n);
}

// ===== matching =====

const identifierOf = (plan, id) => plan.get(id)?.identifier ?? id;

// How a finding the judges say states `defect` counts for one side: on
// its node (`on`) when the side's release reviews the defect there under
// some guideline of sinceBy, else above it where the side can find it at
// all; and whether it cites a guideline that counts (`right`). Null when
// the side cannot count the defect on that node: its release does not
// review it there, or the node is neither the defect's nor above it.
export function creditOf(finding, defect, { release: side, reviews }) {
  const node = finding.node;
  if (!notAfter(defect.since, side)) return null;
  const counted = defect.countOn.includes(node);
  const routes = counted ? defect.sinceBy.filter((pair) => pair.node === node && notAfter(pair.since, side)) : [];
  const on = routes.length > 0;
  const above = counted ? !on && (defect.ownAbove ?? []).includes(node) : defect.above.includes(node);
  if (!on && !above) return null;
  const accepted = [defect.guideline, ...defect.also];
  const right = on
    ? finding.guidelines.some((guideline) => routes.some((pair) => pair.guideline === guideline))
    : finding.guidelines.some((guideline) => accepted.includes(guideline) && (reviews.get(node)?.has(guideline) ?? false));
  return { on, right };
}

// ===== the score =====

// What is wrong with a key's shape, as the scorer reads it; none when it
// holds.
function keyShape(key, path) {
  const problems = [];
  if (!Array.isArray(key.defects) || key.defects.length === 0) return [`${path} lists no defect`];
  if (!Array.isArray(key.clean)) problems.push(`${path} has no clean list`);
  for (const defect of key.defects) {
    const at = `${path}: ${defect?.id ?? '?'}`;
    for (const field of ['id', 'node', 'guideline', 'since', 'match', 'reading']) if (typeof defect?.[field] !== 'string') problems.push(`${at} has no ${field}`);
    if (!Array.isArray(defect?.countOn) || defect.countOn.length === 0) problems.push(`${at} has no countOn`);
    if (!Array.isArray(defect?.also)) problems.push(`${at} has no also`);
    if (!Array.isArray(defect?.sinceBy) || !defect.sinceBy.every((pair) => typeof pair?.node === 'string' && typeof pair.guideline === 'string' && typeof pair.since === 'string')) problems.push(`${at} has no sinceBy of node, guideline and since`);
  }
  return problems;
}

const category = (guideline) => guideline.split('.')[0];

// The refusals before anything is scored: the runner's own failures, and
// every unit, pass, key and case checked against the manifest.
// The clean sample alone reads a pass that an earlier rule closed with a
// guideline left open (#1872): it rules on what was filed, and counts them.
function refusals({ manifest, records, keys, cases, failures }, cleanOnly) {
  const why = [...failures];
  if (!manifest.plan || !manifest.units || !manifest.sides) return [...why, 'the manifest pins no plan: the run stage has not run'];
  if (manifest.finished === null) why.push('the run stage has not finished');
  const byDir = new Map(records.map((entry) => [entry.unit.dir, entry.record]));
  let missing = 0;
  let notCompleted = 0;
  for (const unit of manifest.units) {
    const record = byDir.get(unit.dir);
    if (!record) {
      missing += 1;
      continue;
    }
    if (record.side !== unit.side || record.casePath !== unit.case || record.node !== unit.node || record.run !== unit.run) {
      why.push(`${unit.dir} holds another unit's record`);
      continue;
    }
    const planned = manifest.plan.find((entry) => entry.side === unit.side && entry.case === unit.case)?.nodes.find((node) => node.identifier === unit.node);
    const mismatch = recordMismatch(record, manifest.sides[unit.side], manifest.pins.dryRun, planned);
    if (mismatch) {
      why.push(`${unit.dir} ${mismatch}`);
      continue;
    }
    for (const pass of planned.passes) {
      const entries = record.passes.filter((entry) => entry.pass === pass.id);
      if (entries.length !== 1) notCompleted += 1;
      else if (!RESULT_OUTCOMES.includes(entries[0].outcome) || (!cleanOnly && leftOpen(entries[0], pass.guidelines))) notCompleted += 1;
    }
  }
  if (records.length !== byDir.size) why.push('a unit is given twice');
  const planned = new Map(manifest.units.map((unit) => [unit.dir, unit]));
  for (const { unit } of records) {
    const known = planned.get(unit.dir);
    if (!known) why.push(`${unit.dir} is given, and the manifest plans no such unit`);
    else if (['side', 'case', 'node', 'run'].some((field) => unit[field] !== known[field])) why.push(`${unit.dir} is given as another unit than the manifest plans there`);
  }
  if (missing) why.push(`${missing} of ${manifest.units.length} planned unit(s) have no record`);
  if (notCompleted) why.push(`${notCompleted} planned pass(es) did not complete: a failed session is never scored as a miss; run the rest first`);
  const keyed = new Map(keys.map((entry) => [entry.path, entry]));
  for (const pinned of manifest.keys ?? []) {
    const given = keyed.get(pinned.path);
    if (!given) why.push(`the key ${pinned.path} the manifest pins was not read`);
    else if (given.sha256 !== pinned.sha256) why.push(`${pinned.path} is not the key the manifest pins`);
    else if (given.key.case !== pinned.case) why.push(`${pinned.path} is the key of ${given.key.case}, and the manifest pins it for ${pinned.case}`);
    const entry = manifest.cases.find((one) => one.path === pinned.case);
    if (!entry) why.push(`the manifest pins a key for ${pinned.case} and does not run that case`);
    else {
      const frozen = cases.get(pinned.case);
      if (!frozen) why.push(`the frozen copy of ${pinned.case} was not read`);
      else if (frozen.sha256 !== entry.sha256) why.push(`the frozen copy of ${pinned.case} is not the case the manifest pins`);
    }
  }
  for (const entry of keys) if (!(manifest.keys ?? []).some((pinned) => pinned.path === entry.path)) why.push(`${entry.path} is not a key the manifest pins`);
  return why;
}

// The score of an eval's output. `records` are [{ unit, record }] for the
// units the manifest plans; `keys` [{ path, sha256, key }], the keys the
// manifest pins as read now; `cases` a Map of each keyed case's path to its
// frozen copy, { sha256, xmi }; `failures` the runner's own reasons the two
// sides may not be compared; `judging` the judges' rulings (judging.mjs):
// { manifest, records: Map of item id to { 1: record, 2: record, 3: record
// on a split }, system: judgeSystem() of the kept catalogue as read now },
// or null when nothing was judged. Every finding on a keyed case must be
// judged by judges 1 and 2 as pinned, and a split by the third: one that is
// not refuses the score. Throws ScoreRefusal with
// every reason it may not be made.
export function scoreEval(input) {
  return measureEval(input, false);
}

// #1614: a descriptive sample from a one-stage run. Keep the entry point
// separate so no option passed to the full scorer can relax its requirements.
export function cleanSample(input) {
  return measureEval(input, true);
}

function measureEval({ manifest, records, keys, cases, failures = [], judging = null, iterations = BOOTSTRAP_ITERATIONS }, cleanOnly) {
  const refused = refusals({ manifest, records, keys, cases, failures }, cleanOnly);
  if (judging !== null) {
    if (!validJudgingManifest(judging.manifest)) refused.push('the judging manifest is damaged or not of this version');
    else if ((judging.manifest.dryRun === true) !== (manifest.pins.dryRun === true)) refused.push(judging.manifest.dryRun ? "the judging is a dry run's, and the eval is real" : 'the eval is a dry run, and its judging is real')
    else if (judging.manifest.systemSha256 !== judging.system.sha256 || judging.manifest.catalogueSha256 !== judging.system.catalogueSha256) refused.push("the judges' system prompt or catalogue is not the one the kept catalogue makes now: judge again into a new judging folder");
  }
  if (refused.length) throw new ScoreRefusal(refused);
  const pin = judging === null ? null : pinOf(judging.manifest);
  // Each finding's ruling, by its item id; and the faults that refuse the
  // score: a finding not judged, or judged on other inputs.
  const rulings = new Map();
  const judged = [];
  const faults = { missing: 0, damaged: 0, examples: [] };
  const { pins } = manifest;
  const seed = pins.seed;
  // The runs of each node on each side, from the units the manifest plans:
  // run 1 to `runs` on every node, and with stage 2 (stages.mjs) more on
  // the nodes it picked; a reused baseline has the runs it was reused with.
  const runsAt = new Map();
  for (const unit of manifest.units) {
    const at = `${unit.side}\n${unit.case}\n${unit.node}`;
    if (!runsAt.has(at)) runsAt.set(at, new Set());
    runsAt.get(at).add(unit.run);
  }
  const staged = (pins.stage2Runs ?? 0) > 0;
  if (cleanOnly && staged) throw new ScoreRefusal(['the clean sample needs a one-stage run']);
  const reusedSide = manifest.baselineFrom ? 'baseline' : null;
  // The runs of stage 1: run 1 to `runs`, and every run of a reused side.
  const stageOne = (side, run) => side === reusedSide || run <= pins.runs;
  const releases = Object.fromEntries(SIDES.map((side) => [side, release(manifest.sides[side].sccgVersion)]));
  const mode = manifest.sides.baseline.sha === manifest.sides.candidate.sha ? 'aa' : 'compare';
  const problems = [];

  const defects = [];
  const cleanItems = [];
  // Findings on clean nodes the judges left unresolved: M3 has no verdict.
  let cleanUnresolved = 0;
  const unjudged = [];
  const notReviewed = [];
  // Each finding of a case with no key is unjudged: the judging rules on
  // it (tier T3).
  const keyedCases = new Set(keys.map(({ key }) => key.case));
  for (const { unit, record } of records) {
    if (keyedCases.has(unit.case)) continue;
    for (const pass of record.passes) for (const finding of pass.findings) unjudged.push({ side: unit.side, case: unit.case, run: unit.run, node: finding.node, identifier: finding.identifier, pass: pass.pass, id: finding.id, guidelines: finding.guidelines, problem: finding.problem, repair: finding.repair, role: 'unkeyed' });
  }

  for (const { path, key } of [...keys].sort((a, b) => a.key.case.localeCompare(b.key.case))) {
    let tree;
    try {
      tree = caseParents(cases.get(key.case).xmi);
    } catch (error) {
      problems.push(`${key.case}: ${error.message}`);
      continue;
    }
    const plans = Object.fromEntries(SIDES.map((side) => [side, manifest.plan.find((entry) => entry.side === side && entry.case === key.case)]));
    if (SIDES.some((side) => !plans[side])) {
      problems.push(`the manifest plans ${key.case} on one side only`);
      continue;
    }
    const planned = Object.fromEntries(SIDES.map((side) => [side, new Map(plans[side].nodes.map((node) => [node.sacmId, node]))]));
    if ([...planned.baseline.keys()].sort().join() !== [...planned.candidate.keys()].sort().join()) {
      problems.push(`the two sides plan other nodes of ${key.case}`);
      continue;
    }
    const identifiers = new Map([...planned.baseline.values()].map((node) => [node.sacmId, node.identifier]));
    // The runs a node has on a side, and those an item has: the runs every
    // node it is reviewed on has, so that run k of it is run k of each.
    const nodeRuns = (side, sacmId) => runsAt.get(`${side}\n${key.case}\n${identifiers.get(sacmId)}`) ?? new Set();
    const itemRuns = (side, nodes) => {
      const sets = nodes.filter((id) => planned.baseline.has(id)).map((id) => nodeRuns(side, id));
      if (!sets.length) return [];
      return [...sets[0]].filter((run) => sets.every((set) => set.has(run))).sort((a, b) => a - b);
    };
    // What each side's plan reviews on each node: for M2 above a defect.
    const reviews = Object.fromEntries(SIDES.map((side) => [side, new Map(plans[side].nodes.map((node) => [node.sacmId, new Set(node.passes.flatMap((pass) => pass.guidelines))]))]));
    // The key's shape, before anything reads it: keys.test.mjs checks
    // the frozen keys, and the scorer still never reads one with a default.
    const shape = keyShape(key, path);
    if (shape.length) {
      problems.push(...shape);
      continue;
    }
    const clean = new Set(key.clean);
    for (const id of [...clean, ...key.defects.flatMap((defect) => defect.countOn)]) if (!tree.kinds.has(id)) problems.push(`${path}: ${id} is not a node of ${key.case}`);
    for (const id of planned.baseline.keys()) if (!tree.kinds.has(id)) problems.push(`${key.case}: the plan names ${id}, which is not a node of the case`);
    if (problems.length) continue;
    // Above: the nodes above the defect's own; and of its own, those above
    // another of them (a goal above its Solution), where a side whose
    // release does not review the defect on the goal itself still finds it
    // as it would above.
    const own = key.defects.map((defect) => ({
      ...defect,
      above: aboveOf(defect.countOn, tree.parents),
      ownAbove: defect.countOn.filter((id) => defect.countOn.some((other) => other !== id && aboveOf([other], tree.parents).includes(id))),
    }));
    // The judges' ruling on each finding of the case.
    const items = new Map(judgingItems({ records, keys: [{ key }], cases, titles: judging?.system.titles, cleanOnly }).map((item) => [item.id, item]));
    for (const item of items.values()) {
      const one = judging === null ? { state: 'missing', why: 'nothing was judged' } : ruling(item, judging.records.get(item.id), pin);
      if (one.state === 'missing' || one.state === 'damaged') {
        faults[one.state] += 1;
        if (faults.examples.length < 5) faults.examples.push(`${item.unitDir} ${item.pass ?? 'one'} ${item.finding}: ${one.why}`);
      }
      rulings.set(item.id, { item, ...one });
    }

    // Each side's findings in each run of the case, every unit of the run
    // together: run k of the case is run k of each of its nodes.
    const tally = new Map(own.map((defect) => [defect.id, Object.fromEntries(SIDES.map((side) => [side, new Map(itemRuns(side, defect.countOn).map((run) => [run, { run, found: false, right: false, on: false, findings: [] }]))]))]));
    const cleanTally = new Map([...clean].filter((id) => planned.baseline.has(id)).map((id) => [id, Object.fromEntries(SIDES.map((side) => [side, new Map([...nodeRuns(side, id)].sort((a, b) => a - b).map((run) => [run, 0]))]))]));
    for (const { unit, record } of records) {
      if (unit.case !== key.case) continue;
      if (!Number.isInteger(unit.run) || unit.run < 1) {
        problems.push(`${unit.dir} is run ${unit.run}`);
        continue;
      }
      for (const pass of record.passes) {
        for (const finding of pass.findings) {
          if (!tree.kinds.has(finding.node)) {
            problems.push(`${unit.dir}: finding ${finding.id} is on ${finding.node}, which is not a node of ${key.case}`);
            continue;
          }
          if (!Array.isArray(finding.guidelines) || typeof finding.problem !== 'string') {
            problems.push(`${unit.dir}: finding ${finding.id} has no guidelines or problem`);
            continue;
          }
          const role = clean.has(finding.node) ? 'clean' : own.some((defect) => defect.node === finding.node) ? 'planted' : 'other';
          if (cleanOnly && role !== 'clean') continue;
          const ruled = rulings.get(itemId(unit.dir, pass.pass, finding.id));
          if (!ruled || ruled.state === 'missing' || ruled.state === 'damaged') continue;
          // M3 counts a finding on a clean node only when the judges ruled
          // it refuted. One left unresolved would leave M3 with no verdict:
          // a guard, since a clean-node finding is asked only upheld or
          // refuted, and three judges always have a majority on that.
          if (role === 'clean' && cleanTally.has(finding.node)) {
            const counts = cleanTally.get(finding.node)[unit.side];
            if (ruled.state === 'unresolved') cleanUnresolved += 1;
            else if (isRuled(ruled) && ruled.defect === null && ruled.verdict === 'refuted' && counts.has(unit.run)) counts.set(unit.run, counts.get(unit.run) + 1);
          }
          const entry = {
            item: ruled.item.id,
            side: unit.side,
            case: key.case,
            run: unit.run,
            node: finding.node,
            identifier: finding.identifier ?? identifiers.get(finding.node) ?? null,
            pass: pass.pass,
            id: finding.id,
            guidelines: finding.guidelines,
            problem: finding.problem,
            repair: finding.repair ?? null,
            role,
            question: ruled.item.question,
            shortlist: ruled.item.shortlist,
            shortlistBy: ruled.item.shortlistBy,
            state: ruled.state,
            // For a split: on which question the judges differ.
            splitOn: ruled.on ?? null,
            defect: ruled.defect ?? null,
            verdict: ruled.verdict ?? null,
            lowConfidence: ruled.lowConfidence,
            answers: ruled.answers,
            counted: null,
          };
          judged.push(entry);
          // Counted as found only once settled: the two agreed, or the
          // third broke their tie.
          if (!isRuled(ruled) || ruled.defect === null) continue;
          const defect = own.find((one) => one.id === ruled.defect);
          const credit = creditOf(finding, defect, { release: releases[unit.side], reviews: reviews[unit.side] });
          // A defect the side's release does not review where the finding
          // is: stated, but counted neither for nor against the side.
          entry.counted = credit !== null;
          if (!credit) continue;
          // A run the defect does not have on every node it is reviewed on
          // (a node stage 2 ran again for another item) is not its run.
          const one = tally.get(defect.id)[unit.side].get(unit.run);
          if (!one) continue;
          one.found = true;
          one.on ||= credit.on;
          one.right ||= credit.right;
          one.findings.push(finding.id);
        }
      }
    }

    for (const defect of own) {
      const reviewed = defect.countOn.some((id) => planned.baseline.has(id));
      const findable = Object.fromEntries(SIDES.map((side) => [side, notAfter(defect.since, releases[side])]));
      const group = !reviewed ? 'not reviewed' : defect.reading === 'D5-changed' ? 'D5' : findable.baseline && findable.candidate ? 'compared' : 'one side';
      const sides = Object.fromEntries(SIDES.map((side) => [side, [...tally.get(defect.id)[side].values()]]));
      const entry = {
        case: key.case,
        id: defect.id,
        title: defect.title,
        node: identifiers.get(defect.node) ?? defect.node,
        guideline: defect.guideline,
        category: category(defect.guideline),
        reading: defect.reading,
        since: defect.since,
        group,
        findable,
        n: Object.fromEntries(SIDES.map((side) => [side, sides[side].length])),
        found: Object.fromEntries(SIDES.map((side) => [side, sides[side].filter((one) => one.found).length])),
        right: Object.fromEntries(SIDES.map((side) => [side, sides[side].filter((one) => one.right).length])),
        onNode: Object.fromEntries(SIDES.map((side) => [side, sides[side].filter((one) => one.on).length])),
        runs: Object.fromEntries(SIDES.map((side) => [side, sides[side].map((one) => ({ run: one.run, found: one.found, right: one.right, on: one.on, findings: one.findings }))])),
      };
      const high = (side) => entry.n[side] > 0 && entry.found[side] >= FLIP_HIGH * entry.n[side] - EPSILON;
      const low = (side) => entry.n[side] > 0 && entry.found[side] <= FLIP_LOW * entry.n[side] + EPSILON;
      entry.flip = group === 'not reviewed' ? null : high('baseline') && low('candidate') ? 'lost' : high('candidate') && low('baseline') ? 'gained' : null;
      if (group === 'compared' && SIDES.some((side) => entry.n[side] === 0)) problems.push(`${key.case} ${defect.id}: no run on the ${SIDES.find((side) => entry.n[side] === 0)} reviews every node it counts on`);
      if (group === 'not reviewed') notReviewed.push(entry);
      defects.push(entry);
    }
    for (const [id, counts] of cleanTally) cleanItems.push({ case: key.case, node: identifiers.get(id) ?? id, sacmId: id, ...Object.fromEntries(SIDES.map((side) => [side, [...counts[side].values()]])), runs: Object.fromEntries(SIDES.map((side) => [side, [...counts[side].keys()]])) });
  }
  if (faults.missing) problems.push(`${faults.missing} finding(s) on a keyed case lack a judge's record (judges 1 and 2 always, the third where they split): run node scripts/eval/judge-findings.mjs <out> --model <Opus full id>, which goes on where it stopped (${faults.examples.join('; ')})`);
  if (faults.damaged) problems.push(`${faults.damaged} finding(s) have a judge's record that is not a judgement of the finding as it is now: judge them again (${faults.examples.join('; ')})`);
  if (problems.length) throw new ScoreRefusal(problems);

  const cleanRate = (items, interval) => ratioBootstrap(items, { iterations, seed: streamSeed(seed, 'M3'), interval, floor: M3_FLOOR });
  if (cleanOnly) {
    if (!cleanItems.length) throw new ScoreRefusal(['the pinned keys and plan have no clean nodes in common']);
    const { judged: counts, refutedShare } = cleanVerdicts(judged);
    // The interval is for the difference in counts per node, not for
    // either share of findings. Nodes with no findings count too.
    const planned = (unit) => manifest.plan.find((entry) => entry.side === unit.side && entry.case === unit.case).nodes.find((node) => node.identifier === unit.node).passes;
    // Only a clean node's: another node's count for nothing here.
    const clean = new Set(cleanItems.map((item) => `${item.case}@${item.node}`));
    const open = records.reduce((sum, { unit, record }) => sum + (clean.has(`${unit.case}@${unit.node}`) ? passesLeftOpen(planned(unit), record) : 0), 0);
    return { counts, refutedShare, perCleanNode: cleanRate(cleanItems, INTERVAL), level: INTERVAL, judged, passesLeftOpen: open };
  }

  const compared = defects.filter((defect) => defect.group === 'compared');
  const bootstrap = (name, items, interval) => pairedBootstrap(items, { iterations, seed: streamSeed(seed, name), interval });
  // The deciding measures and M2 over the runs `keep(side, run)` keeps, at
  // an interval: each with the items it drew from, by an id of their own,
  // for stage 2's picks.
  const over = (keep, interval) => {
    const items = (field) => compared.map((defect) => ({ id: `${defect.case}#${defect.id}`, ...Object.fromEntries(SIDES.map((side) => [side, defect.runs[side].filter((one) => keep(side, one.run)).map((one) => Number(one[field]))])) }));
    const cleanRuns = cleanItems.map((item) => ({ id: `${item.case}@${item.node}`, ...Object.fromEntries(SIDES.map((side) => [side, item[side].filter((_, at) => keep(side, item.runs[side][at]))])) }));
    const measure = (name, drawn, margin, better) => {
      const result = bootstrap(name, drawn, interval);
      return { ...(result ?? { baseline: null, candidate: null, difference: null, interval: null, items: 0 }), level: interval, margin, verdict: verdictOf(result?.interval ?? null, margin ?? 0, better), decides: DECIDING.includes(name), drawn };
    };
    const m2 = measure('M2', items('right'), null, 'higher');
    m2.verdict = !m2.interval ? 'not measured' : m2.interval[0] > EPSILON ? 'better' : m2.interval[1] < -EPSILON ? 'worse' : 'no difference shown';
    const m3result = cleanRate(cleanRuns, interval);
    const m3 = {
      ...(m3result ?? { baseline: null, candidate: null, difference: null, ratio: null, interval: null, differenceInterval: null, floor: M3_FLOOR, items: 0 }),
      level: interval,
      margin: MARGINS.M3,
      relative: true,
      verdict: cleanUnresolved ? 'not measured' : ratioVerdict(m3result, MARGINS.M3),
      unresolved: cleanUnresolved,
      decides: true,
      drawn: cleanRuns,
    };
    return { M1: measure('M1', items('found'), MARGINS.M1, 'higher'), M2: m2, M3: m3, M4: measure('M4', items('on'), MARGINS.M4, 'higher') };
  };
  const verdicts = (set) => Object.fromEntries(DECIDING.map((name) => [name, set[name].verdict]));
  // Without stages, every run at the 90 % interval. With them (stages.mjs):
  // stage 1's runs at 90 %; a measure stage 1 decides keeps its verdict,
  // and, once stage 2 ran, each other is decided on all the runs at 95 %.
  let decided;
  let stages = null;
  if (!staged || mode === 'aa') decided = over(() => true, INTERVAL);
  else {
    const first = over(stageOne, STAGE_ONE_INTERVAL);
    const verdict1 = overallVerdict(verdicts(first));
    const picks = stageTwoPicks(Object.fromEntries(DECIDING.map((name) => [name, { verdict: first[name].verdict, items: first[name].drawn }])), verdict1);
    const pinned = manifest.stage2 ?? null;
    stages = { stageOneRuns: pins.runs, stageTwoRuns: pins.stage2Runs, stageOneVerdict: verdict1, stageOne: Object.fromEntries(DECIDING.map((name) => [name, { interval: first[name].interval, verdict: first[name].verdict }])), picks, stageTwo: pinned === null ? (picks.length ? 'needed' : 'not needed') : pinned.needed ? 'ran' : 'not needed' };
    if (pinned !== null) {
      const sorted = (list) => JSON.stringify([...list].sort());
      if (sorted(pinned.picks ?? []) !== sorted(picks)) problems.push(`stage 2 ran on other items (${(pinned.picks ?? []).join(', ') || 'none'}) than stage 1's runs pick now (${picks.join(', ') || 'none'})`);
      // Each item picked has stage 2's runs on every side not reused.
      for (const id of picks) {
        const defect = compared.find((one) => `${one.case}#${one.id}` === id);
        const cleanNode = cleanItems.find((one) => `${one.case}@${one.node}` === id);
        const runsOn = (side) => (defect ? defect.runs[side].map((one) => one.run) : (cleanNode?.runs[side] ?? []));
        for (const side of SIDES) if (side !== reusedSide && !runsOn(side).some((run) => run > pins.runs)) problems.push(`${id} was picked for stage 2 and has no run of it on the ${side}`);
      }
    }
    if (pinned?.needed) {
      const all = over(() => true, FINAL_INTERVAL);
      decided = { M2: all.M2 };
      for (const name of DECIDING) decided[name] = first[name].verdict === 'inconclusive' ? { ...all[name], stage: 2 } : { ...first[name], stage: 1 };
    } else {
      decided = first;
      for (const name of DECIDING) decided[name].stage = 1;
    }
  }
  if (problems.length) throw new ScoreRefusal(problems);
  const strip = ({ drawn: _, ...rest }) => rest;
  const measures = {
    M1: strip(decided.M1),
    M2: strip(decided.M2),
    M3: {
      ...strip(decided.M3),
      // Of the findings on clean nodes, the share the judges refuted, of
      // those they agree on; and how many they upheld, refuted or split on.
      ...cleanVerdicts(judged),
    },
    M4: strip(decided.M4),
    M5: coverage(manifest, records),
    M6: Object.fromEntries(SIDES.map((side) => {
      const values = compared.map((defect) => agreement(defect.runs[side].map((one) => one.found))).filter((value) => value !== null);
      return [side, values.length ? mean(values) : null];
    })),
    M7: costs(records),
  };
  const verdict = mode === 'aa' ? null : stages?.stageTwo === 'needed' ? 'inconclusive' : overallVerdict(verdicts(measures));
  const aa = mode === 'aa' ? noiseCheck(measures) : null;

  const categories = {};
  for (const defect of compared) {
    const at = (categories[defect.category] ??= { defects: 0, baseline: { found: 0, runs: 0 }, candidate: { found: 0, runs: 0 } });
    at.defects += 1;
    for (const side of SIDES) {
      at[side].found += defect.found[side];
      at[side].runs += defect.n[side];
    }
  }
  const change = (defect) => (defect.n.candidate ? defect.found.candidate / defect.n.candidate : 0) - (defect.n.baseline ? defect.found.baseline / defect.n.baseline : 0);
  const order = (a, b) => change(a) - change(b) || a.case.localeCompare(b.case) || a.id.localeCompare(b.id, 'en', { numeric: true });
  return {
    format: SCORE_FORMAT,
    version: SCORE_VERSION,
    mode,
    dryRun: pins.dryRun,
    bootstrap: { method: 'paired over defects (or clean nodes), then runs within each', iterations, interval: INTERVAL, seed, streams: 'each measure seeded from the seed and its name' },
    stages,
    margins: MARGINS,
    pins: {
      baseline: { sha: manifest.sides.baseline.sha, sccgVersion: manifest.sides.baseline.sccgVersion },
      candidate: { sha: manifest.sides.candidate.sha, sccgVersion: manifest.sides.candidate.sccgVersion },
      model: pins.model,
      claudeCodeVersion: manifest.claudeCodeVersion,
      claudeCodeVersions: { baseline: manifest.baselineFrom?.claudeCodeVersion ?? manifest.claudeCodeVersion, candidate: manifest.claudeCodeVersion },
      baselineFrom: manifest.baselineFrom ? { out: manifest.baselineFrom.out, manifestSha256: manifest.baselineFrom.manifestSha256, units: manifest.baselineFrom.records.length } : null,
      keyedOnly: pins.keyedOnly === true,
      runs: pins.runs,
      stage2Runs: pins.stage2Runs ?? 0,
      seed,
      keys: (manifest.keys ?? []).map(({ path, sha256 }) => ({ path, sha256 })),
    },
    verdict,
    aa,
    measures,
    counts: {
      defects: defects.length,
      compared: compared.length,
      d5: defects.filter((defect) => defect.group === 'D5').length,
      oneSide: defects.filter((defect) => defect.group === 'one side').length,
      notReviewed: notReviewed.length,
      cleanNodes: cleanItems.length,
      unjudged: Object.fromEntries(SIDES.map((side) => [side, unjudged.filter((one) => one.side === side).length])),
      unresolved: Object.fromEntries(SIDES.map((side) => [side, judged.filter((one) => one.side === side && one.state === 'unresolved').length])),
    },
    flips: defects.filter((defect) => defect.flip !== null).sort(order).map(({ runs: _, ...rest }) => rest),
    categories,
    defects: [...defects].sort(order),
    clean: cleanItems,
    judging: judgingSummary(judged, judging),
    judged,
    unjudged,
  };
}

// A ruling that stands: judges 1 and 2 agreed, or the third broke their tie.
function isRuled(one) {
  return one.state === 'agreed' || one.state === 'settled';
}

// M3's judged part: of each side's findings on clean nodes, how many the
// judges upheld, refuted or left unresolved, and the refuted share of those
// ruled (null with none).
function cleanVerdicts(judged) {
  const out = { judged: {}, refutedShare: {} };
  for (const side of SIDES) {
    const own = judged.filter((one) => one.side === side && one.role === 'clean');
    const upheld = own.filter((one) => isRuled(one) && one.verdict === 'upheld').length;
    const refuted = own.filter((one) => isRuled(one) && one.verdict === 'refuted').length;
    out.judged[side] = { findings: own.length, upheld, refuted, unresolved: own.filter((one) => one.state === 'unresolved').length };
    out.refutedShare[side] = upheld + refuted ? refuted / (upheld + refuted) : null;
  }
  return out;
}

// What the judges did: their model and pins, how often they agreed on each
// question (judges 1 and 2, who judge every finding), and what they ruled
// on each side's findings.
function judgingSummary(judged, judging) {
  const share = (agreed, asked) => ({ asked, agreed, share: asked ? agreed / asked : null });
  const defectAsked = judged.filter((one) => one.question === 'defect');
  const defectAgreed = defectAsked.filter((one) => one.answers[0].defect === one.answers[1].defect);
  // The verdict is asked when judges 1 and 2 both said the finding states no defect.
  const verdictAsked = judged.filter((one) => one.answers[0].defect === 'none' && one.answers[1].defect === 'none');
  const verdictAgreed = verdictAsked.filter((one) => one.answers[0].verdict === one.answers[1].verdict);
  const sides = Object.fromEntries(SIDES.map((side) => {
    const own = judged.filter((one) => one.side === side);
    const count = (test) => own.filter(test).length;
    return [side, {
      findings: own.length,
      statesDefect: count((one) => isRuled(one) && one.defect !== null),
      statedNotCounted: count((one) => one.counted === false),
      upheld: count((one) => isRuled(one) && one.verdict === 'upheld'),
      refuted: count((one) => isRuled(one) && one.verdict === 'refuted'),
      tieBroken: count((one) => one.state === 'settled'),
      unresolved: count((one) => one.state === 'unresolved'),
      lowConfidence: count((one) => one.lowConfidence),
    }];
  }));
  return {
    model: judging?.manifest.model ?? null,
    systemSha256: judging?.manifest.systemSha256 ?? null,
    catalogueVersion: judging?.manifest.catalogueVersion ?? null,
    catalogueSha256: judging?.manifest.catalogueSha256 ?? null,
    findings: judged.length,
    agreement: {
      defect: share(defectAgreed.length, defectAsked.length),
      verdict: share(verdictAgreed.length, verdictAsked.length),
      all: share(judged.filter((one) => one.state === 'agreed').length, judged.length),
    },
    // Of the splits, how many the third judge settled.
    tieBreaks: { splits: judged.filter((one) => one.state !== 'agreed').length, settled: judged.filter((one) => one.state === 'settled').length },
    sides,
  };
}

// M5: each side's passes closed, and where the report gives an assessment
// per guideline (D3), the share of the planned guidelines assessed. An
// attempt that ended incomplete and was run again counts as a pass not
// closed (#1428): a retry never hides a reviewer's slip.
function coverage(manifest, records) {
  const out = {};
  for (const side of SIDES) {
    let passes = 0;
    let closed = 0;
    let guidelines = 0;
    let assessed = 0;
    for (const { unit, record } of records) {
      if (unit.side !== side) continue;
      const planned = manifest.plan.find((entry) => entry.side === side && entry.case === unit.case).nodes.find((node) => node.identifier === unit.node);
      for (const pass of record.passes) {
        passes += 1 + slips(pass).length;
        if (pass.coverage?.covered === true) closed += 1;
        if (pass.shape === 'per-guideline' && typeof pass.coverage?.assessed === 'number') {
          guidelines += planned.passes.find((one) => one.id === pass.pass).guidelines.length;
          assessed += pass.coverage.assessed;
        }
      }
    }
    out[side] = { passes, closed, closedShare: passes ? closed / passes : null, guidelinesAssessedShare: guidelines ? assessed / guidelines : null };
  }
  return out;
}

// M7: time, turns and notional cost per pass, each side's mean of those
// known, and the candidate's flagged when over COST_FLAG times the
// baseline's. A pass's own includes what its attempts that ended
// incomplete and were run again took (#1428): what closing it cost.
function costs(records) {
  const out = {};
  const known = (value) => typeof value === 'number';
  for (const field of ['seconds', 'turns', 'costUsd']) {
    const means = {};
    for (const side of SIDES) {
      const values = records
        .filter(({ unit }) => unit.side === side)
        .flatMap(({ record }) => record.passes.filter((pass) => known(pass[field])).map((pass) => slips(pass).reduce((sum, attempt) => sum + (known(attempt[field]) ? attempt[field] : 0), pass[field])));
      means[side] = values.length ? mean(values) : null;
    }
    const ratio = means.baseline && means.candidate !== null ? means.candidate / means.baseline : null;
    out[field] = { ...means, ratio, flagged: ratio !== null && ratio > COST_FLAG };
  }
  return out;
}

// ===== the report's verdict section =====

const points = (value) => (value === null ? '-' : `${(value * 100).toFixed(1)}`);
const signedPoints = (value) => (value === null ? '-' : `${value >= 0 ? '+' : ''}${(value * 100).toFixed(1)}`);
const plain = (value, places = 2) => (value === null ? '-' : value.toFixed(places));
const times = (value) => (value === null || value === undefined ? '-' : `x${value.toFixed(2)}`);
const cell = (text) => String(text ?? '').replace(/\\/g, '\\\\').replace(/\|/g, '\\|').replace(/\s+/g, ' ').trim();

const VERDICT_LINE = {
  'as good or better': '**As good or better.** M1, M3 and M4 are each as good as the baseline or better, at 90 % confidence.',
  worse: '**Worse.** At least one of M1, M3 and M4 is worse than the baseline beyond its margin. This blocks calling SCCG 0.12 done and reopens D1, D2 or D5.',
  inconclusive: '**Inconclusive: more runs, never a pass.** At least one of M1, M3 and M4 is neither shown as good nor shown worse. This blocks calling SCCG 0.12 done.',
};

// The verdict section of report.md: the verdict table, the defects that
// flipped, each defect's k of n (regressions first), recall by category,
// what is scored apart, and the pins.
export function verdictMarkdown(score) {
  const { measures: m } = score;
  const lines = ['## The verdict', ''];
  if (score.dryRun) lines.push("A dry run: a scripted client marked each pass as having found nothing or filed one scripted finding, and a scripted judge ruled on them, so every measure is made up. It checks the harness and the scorer, not a review.", '');
  if (score.mode === 'aa') {
    const wide = DECIDING.filter((name) => !score.aa[name].marginWiderThanNoise);
    lines.push(
      `**The baseline against itself (A/A).** ${wide.length === 0 ? 'Each margin is wider than the noise between runs: every 90 % interval lies within its margin.' : `The noise between runs is as wide as the margin of ${wide.join(', ')}: an interval reaches its margin, so a comparison at this number of runs could not show "as good". Run more before comparing.`}`,
      '',
      '| Measure | Interval | Width | Margin | Margin wider than the noise |',
      '|---|---|---|---|---|',
      ...DECIDING.map((name) => {
        const one = score.aa[name];
        const scale = name === 'M3' ? (value) => times(value) : (value) => points(value);
        return `| ${name} | ${one.interval ? `${scale(one.interval[0])} to ${scale(one.interval[1])}` : '-'} | ${one.width === null ? '-' : name === 'M3' ? plain(one.width) : points(one.width)} | ${name === 'M3' ? `x${plain(1 - one.margin)} to x${plain(1 + one.margin)}` : `±${points(one.margin)}`} | ${one.marginWiderThanNoise ? 'yes' : 'no'} |`;
      }),
      '',
    );
  } else {
    lines.push(VERDICT_LINE[score.verdict], '');
  }
  const levels = [...new Set(['M1', 'M2', 'M3', 'M4'].map((name) => m[name].level ?? score.bootstrap.interval))];
  const level = (one) => `${Math.round((one.level ?? score.bootstrap.interval) * 100)} %`;
  const interval = (one, scale) => (one.interval ? `${scale(one.interval[0])} to ${scale(one.interval[1])}${levels.length > 1 ? ` (${level(one)})` : ''}` : '-');
  const runsSaid = score.stages ? `${score.pins.runs} run(s) each in stage 1${score.stages.stageTwo === 'ran' ? `, ${score.pins.stage2Runs} more in stage 2 for ${score.stages.picks.length} of them` : ''}` : `${score.pins.runs} run(s) each`;
  lines.push(
    ...(score.pins.keyedOnly ? ['**Only the keyed nodes** were reviewed and judged: each planted defect\'s `countOn` nodes and each clean node. M2 and M5 to M7 are computed over those nodes too, and M1 counts a finding above a defect only where that node is itself keyed.', ''] : []),
    ...(score.pins.baselineFrom ? [`**The baseline's reviews are reused** from \`${score.pins.baselineFrom.out}\` (its manifest's SHA-256 \`${score.pins.baselineFrom.manifestSha256.slice(0, 12)}\`, ${score.pins.baselineFrom.units} unit(s)); only the candidate was reviewed in this run. ${score.pins.claudeCodeVersions.baseline === score.pins.claudeCodeVersions.candidate ? `Both sides ran on Claude Code ${score.pins.claudeCodeVersions.candidate}.` : `**The two sides ran on different Claude Code versions: the baseline on ${score.pins.claudeCodeVersions.baseline}, the candidate on ${score.pins.claudeCodeVersions.candidate}.** A difference between them may come from Claude Code as well as from SCCG.`}`, ''] : []),
    ...stagesMarkdown(score),
    `Old is the baseline (\`${score.pins.baseline.sha.slice(0, 12)}\`, SCCG ${score.pins.baseline.sccgVersion}), new the candidate (\`${score.pins.candidate.sha.slice(0, 12)}\`, SCCG ${score.pins.candidate.sccgVersion}). ${score.counts.compared} defect(s) compared and ${score.counts.cleanNodes} clean node(s), ${runsSaid}; the interval is of new minus old (for M3, of new over old, the old floored at ${plain(m.M3.floor ?? M3_FLOOR)}), from a paired bootstrap of ${score.bootstrap.iterations} resamples, seed ${score.bootstrap.seed}.`,
    '',
    `| Measure | Old | New | Difference | ${levels.length > 1 ? 'Interval' : `${Math.round(levels[0] * 100)} % interval`} | Margin | Verdict |`,
    '|---|---|---|---|---|---|---|',
    `| M1 Defects found, % | ${points(m.M1.baseline)} | ${points(m.M1.candidate)} | ${signedPoints(m.M1.difference)} | ${interval(m.M1, signedPoints)} | -${points(m.M1.margin)} | ${m.M1.verdict} |`,
    `| M2 Found citing the right guideline, % | ${points(m.M2.baseline)} | ${points(m.M2.candidate)} | ${signedPoints(m.M2.difference)} | ${interval(m.M2, signedPoints)} | none decided | ${m.M2.verdict} |`,
    `| M3 Refuted findings per clean node | ${plain(m.M3.baseline)} | ${plain(m.M3.candidate)} | ${m.M3.ratio === null || m.M3.ratio === undefined ? '-' : times(m.M3.ratio)} | ${interval(m.M3, times)} | ${times(1 + m.M3.margin)} | ${m.M3.verdict} |`,
    `| M3 Of the clean-node findings ruled, refuted, % | ${points(m.M3.refutedShare.baseline)} | ${points(m.M3.refutedShare.candidate)} | | | | reported |`,
    `| M4 Found on the defect's own node, % | ${points(m.M4.baseline)} | ${points(m.M4.candidate)} | ${signedPoints(m.M4.difference)} | ${interval(m.M4, signedPoints)} | -${points(m.M4.margin)} | ${m.M4.verdict} |`,
    `| M5 Passes closed, % | ${points(m.M5.baseline.closedShare)} | ${points(m.M5.candidate.closedShare)} | | | closure only | not compared |`,
    `| M5 Guidelines assessed (D3), % | ${points(m.M5.baseline.guidelinesAssessedShare)} | ${points(m.M5.candidate.guidelinesAssessedShare)} | | | | not compared |`,
    `| M6 Run-to-run agreement, % | ${points(m.M6.baseline)} | ${points(m.M6.candidate)} | | | | secondary |`,
    `| M7 Seconds per pass | ${plain(m.M7.seconds.baseline, 1)} | ${plain(m.M7.seconds.candidate, 1)} | ${m.M7.seconds.ratio === null ? '-' : `x${m.M7.seconds.ratio.toFixed(2)}`} | | x${COST_FLAG} | ${m.M7.seconds.flagged ? 'flagged' : m.M7.seconds.ratio === null ? 'not known' : 'within'} |`,
    `| M7 Turns per pass | ${plain(m.M7.turns.baseline, 1)} | ${plain(m.M7.turns.candidate, 1)} | ${m.M7.turns.ratio === null ? '-' : `x${m.M7.turns.ratio.toFixed(2)}`} | | x${COST_FLAG} | ${m.M7.turns.flagged ? 'flagged' : m.M7.turns.ratio === null ? 'not known' : 'within'} |`,
    `| M7 Notional USD per pass | ${plain(m.M7.costUsd.baseline, 4)} | ${plain(m.M7.costUsd.candidate, 4)} | ${m.M7.costUsd.ratio === null ? '-' : `x${m.M7.costUsd.ratio.toFixed(2)}`} | | x${COST_FLAG} | ${m.M7.costUsd.flagged ? 'flagged' : m.M7.costUsd.ratio === null ? 'not known' : 'within'} |`,
    '',
    `M3 counts the findings on clean nodes the judges refuted: of the ${m.M3.judged.baseline.findings} old and ${m.M3.judged.candidate.findings} new findings on clean nodes, they refuted ${m.M3.judged.baseline.refuted} old and ${m.M3.judged.candidate.refuted} new, upheld ${m.M3.judged.baseline.upheld} old and ${m.M3.judged.candidate.upheld} new, and left ${m.M3.judged.baseline.unresolved} old and ${m.M3.judged.candidate.unresolved} new unresolved.${m.M3.unresolved ? ' **An unresolved finding on a clean node leaves M3 with no verdict**, and the verdict inconclusive.' : ''} Its margin is relative: new at most ${times(1 + m.M3.margin)} old, the old floored at ${plain(m.M3.floor ?? M3_FLOOR)} per clean node.`,
    '',
    ...judgesMarkdown(score),
    '### Defects that flipped',
    '',
  );
  const row = (defect) => `| ${cell(defect.case.split('/').pop().replace(/\.sacm\.xmi$/, ''))} | ${defect.id} | ${cell(defect.node)} | ${defect.guideline} | ${cell(defect.title)} | ${defect.found.baseline}/${defect.n.baseline} | ${defect.found.candidate}/${defect.n.candidate} | ${defect.right.baseline}/${defect.right.candidate} | ${defect.onNode.baseline}/${defect.onNode.candidate} | ${defect.group}${defect.flip ? `, ${defect.flip}` : ''} |`;
  const head = ['| Case | Defect | Node | Guideline | Title | Old found | New found | Right guideline, old/new | Own node, old/new | |', '|---|---|---|---|---|---|---|---|---|---|'];
  lines.push(
    ...(score.flips.length
      ? [`Found in at least ${FLIP_HIGH * 100} % of the runs on one side and at most ${FLIP_LOW * 100} % on the other, whatever the verdict:`, '', ...head, ...score.flips.map(row)]
      : ['None: no defect was found in at least 80 % of the runs on one side and at most 20 % on the other.']),
    '',
    '### Each defect',
    '',
    'Regressions first. D5 marks a defect resting on a reading of EV.4 or EV.1 that SCCG 0.12 changed: scored apart, never for or against either side.',
    '',
    ...head,
    ...score.defects.map(row),
    '',
    '### Recall by category',
    '',
    '| Category | Defects | Old | New |',
    '|---|---|---|---|',
    ...Object.entries(score.categories)
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([name, at]) => `| ${name} | ${at.defects} | ${at.baseline.found}/${at.baseline.runs} (${points(at.baseline.runs ? at.baseline.found / at.baseline.runs : null)} %) | ${at.candidate.found}/${at.candidate.runs} (${points(at.candidate.runs ? at.candidate.found / at.candidate.runs : null)} %) |`),
    '',
    `Scored apart: ${score.counts.d5} D5 defect(s), ${score.counts.oneSide} that only one side's release can find at all, and ${score.counts.notReviewed} whose nodes this run did not review.`,
    '',
    '### The pins',
    '',
    `- Baseline \`${score.pins.baseline.sha}\`, SCCG ${score.pins.baseline.sccgVersion}; candidate \`${score.pins.candidate.sha}\`, SCCG ${score.pins.candidate.sccgVersion}.`,
    `- Model \`${score.pins.model ?? '-'}\`, Claude Code ${score.pins.claudeCodeVersions.baseline === score.pins.claudeCodeVersions.candidate ? score.pins.claudeCodeVersion : `${score.pins.claudeCodeVersions.baseline} (baseline, reused) and ${score.pins.claudeCodeVersions.candidate} (candidate)`}; ${score.pins.runs} run(s) per node${score.pins.stage2Runs ? `, and ${score.pins.stage2Runs} more in stage 2 where needed` : ''}${score.pins.keyedOnly ? ', keyed nodes only' : ''}.`,
    `- Bootstrap: ${score.bootstrap.method}; ${score.bootstrap.iterations} resamples, ${score.bootstrap.interval * 100} % interval, seed ${score.bootstrap.seed} (${score.bootstrap.streams}).`,
    `- Margins: M1 ${points(MARGINS.M1)} points, M3 ${points(MARGINS.M3)} % more refuted findings per clean node (the baseline's rate floored at ${plain(M3_FLOOR)}), M4 ${points(MARGINS.M4)} points.`,
    ...score.pins.keys.map((one) => `- Key \`${one.path}\`, SHA-256 \`${one.sha256}\``),
    '',
  );
  return lines;
}

// The stages' part of the verdict section (stages.mjs): stage 1's verdict
// per measure, and what stage 2 did or is still to do.
function stagesMarkdown(score) {
  const st = score.stages;
  if (!st) return [];
  const said = DECIDING.map((name) => `${name} ${st.stageOne[name].verdict}`).join(', ');
  const head = `**Runs in two stages.** After stage 1 (${st.stageOneRuns} run(s) per node, 90 % intervals): ${said}; overall ${st.stageOneVerdict}.`;
  if (st.stageTwo === 'needed') return [`${head} **Stage 2 is still to run** on ${st.picks.length} item(s) whose runs do not all agree (${st.picks.join(', ')}): \`review-eval.mjs stage2\`, then the judges, then the report. Until then the verdict is inconclusive.`, ''];
  if (st.stageTwo === 'not needed') return [`${head} Stage 2 was not needed.`, ''];
  return [`${head} Stage 2 gave ${st.stageTwoRuns} more run(s) to ${st.picks.length} item(s) whose runs did not all agree. A measure stage 1 decided keeps that verdict; each other was decided on all the runs at a 95 % interval, so that looking twice does not raise the chance of a false "as good".`, ''];
}

// The judges' part of the verdict section: who judged, how often the two
// agreed, and what they ruled on each side's findings.
function judgesMarkdown(score) {
  const j = score.judging;
  const share = (one) => (one.share === null ? '-' : `${(one.share * 100).toFixed(1)} % (${one.agreed} of ${one.asked})`);
  const row = (label, field) => `| ${label} | ${j.sides.baseline[field]} | ${j.sides.candidate[field]} |`;
  return [
    '### The judges',
    '',
    j.findings === 0
      ? 'No finding on a keyed case: nothing was judged.'
      : `Two blind judges (\`${j.model}\`, SCCG ${j.catalogueVersion}'s guidelines) ruled on ${j.findings} finding(s) on the keyed cases: which planted defect each states, of those its match words or its node shortlist, and whether one that states none is upheld or refuted. They agreed on the defect ${share(j.agreement.defect)}, on upheld or refuted ${share(j.agreement.verdict)}, and on the whole ruling ${share(j.agreement.all)}. A third blind judge, with the same prompt, broke each of their ${j.tieBreaks.splits} split(s), and the majority of the three is the ruling: ${j.tieBreaks.settled} settled; with no majority a finding is unresolved, never counted as found. The maintainer's spot check is \`judging/spot-check.html\`.`,
    '',
    ...(j.findings === 0
      ? []
      : [
          '| | Old | New |',
          '|---|---|---|',
          row('Findings judged', 'findings'),
          row('State a planted defect', 'statesDefect'),
          row('Of them, a defect the side does not review there', 'statedNotCounted'),
          row('State none: upheld', 'upheld'),
          row('State none: refuted', 'refuted'),
          row('Settled by the third judge', 'tieBroken'),
          row('Unresolved (no majority of three)', 'unresolved'),
          row('A judge unsure', 'lowConfidence'),
          '',
        ]),
  ];
}

// The section when no score may be made: why, and that nothing is a verdict.
export function refusedMarkdown(reasons) {
  return ['## The verdict', '', '**No verdict.** The score was refused, and no score.json was written:', '', ...reasons.map((reason) => `- ${reason}`), ''];
}
