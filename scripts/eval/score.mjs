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
// Matching, from the challenge trial's scorer (ui/scripts/challenge-score.mjs):
// a finding states a defect when it sits on a node of the defect's
// `countOn`, or above one (aboveOf), and its problem or repair holds a word
// of the defect's `match` (as written, ignoring case). Of the defects it
// could state, it goes to those whose words it uses most, then whose nodes
// it names, then those it is on before those it is above. A finding on a
// clean node is never about a defect: it is a false finding (M3).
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
// Every finding that states no defect is listed as unjudged: the judging
// (L9's fourth PR) rules on them. M3 counts the findings on clean nodes;
// the share judged refuted waits on the judging.

import { aboveOf, namedIn, wordsIn } from '../../ui/scripts/challenge-score.mjs';
import { caseParents } from './keys.mjs';
import { slips } from './eval-lib.mjs';

export const SCORE_FORMAT = 'assurance-forge-review-eval-score';
export const SCORE_VERSION = 1;

// The bootstrap: this many resamples, a 90 % interval.
export const BOOTSTRAP_ITERATIONS = 10000;
export const INTERVAL = 0.9;

// The margins decided (#1397): M1 and M4 no more than 5 points lower, M3
// no more than 0.10 more false findings per clean node.
export const MARGINS = { M1: 0.05, M3: 0.1, M4: 0.05 };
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

// For one finding on one side: the defects of its case it states, each with
// whether it sits on a node of countOn (`on`) and cites a guideline that
// counts (`right`). Empty when it states none, and always on a clean node.
export function statedDefects(finding, { defects, clean, release: side, reviews, identifiers = new Map() }) {
  const node = finding.node;
  if (clean.has(node)) return [];
  const reach = [];
  for (const defect of defects) {
    if (!notAfter(defect.since, side)) continue;
    const counted = defect.countOn.includes(node);
    const routes = counted ? defect.sinceBy.filter((pair) => pair.node === node && notAfter(pair.since, side)) : [];
    const on = routes.length > 0;
    const above = counted ? !on && (defect.ownAbove ?? []).includes(node) : defect.above.includes(node);
    if (!on && !above) continue;
    const words = wordsIn(defect.match, finding);
    if (words < 1) continue;
    const accepted = [defect.guideline, ...defect.also];
    const right = on
      ? finding.guidelines.some((guideline) => routes.some((pair) => pair.guideline === guideline))
      : finding.guidelines.some((guideline) => accepted.includes(guideline) && (reviews.get(node)?.has(guideline) ?? false));
    const named = namedIn([...new Set(defect.countOn.map((id) => identifiers.get(id) ?? id))], finding);
    reach.push({ defect, on, right, words, named });
  }
  let best = reach;
  for (const better of [(one) => one.words, (one) => one.named, (one) => Number(one.on)]) {
    const most = Math.max(0, ...best.map(better));
    best = best.filter((one) => better(one) === most);
  }
  return best;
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
function refusals({ manifest, records, keys, cases, failures }) {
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
    if (record.sccgVersion !== manifest.sides[unit.side].sccgVersion) why.push(`${unit.dir} ran on SCCG ${record.sccgVersion}, and the manifest pins ${manifest.sides[unit.side].sccgVersion} for the ${unit.side}`);
    if (record.dryRun !== manifest.pins.dryRun) why.push(`${unit.dir} is ${record.dryRun ? 'a dry run' : 'a real run'}, and the manifest pins ${manifest.pins.dryRun ? 'a dry run' : 'a real run'}`);
    const planned = manifest.plan.find((entry) => entry.side === unit.side && entry.case === unit.case)?.nodes.find((node) => node.identifier === unit.node);
    if (!planned) {
      why.push(`the manifest plans unit ${unit.dir} and no node for it`);
      continue;
    }
    if (record.sacmId !== planned.sacmId) why.push(`${unit.dir} reviewed ${record.sacmId}, and the plan names ${planned.sacmId}`);
    for (const pass of planned.passes) {
      const entries = record.passes.filter((entry) => entry.pass === pass.id);
      if (entries.length !== 1) notCompleted += 1;
      else if (entries[0].outcome !== 'completed') notCompleted += 1;
    }
    const unplanned = record.passes.filter((entry) => !planned.passes.some((pass) => pass.id === entry.pass));
    if (unplanned.length) why.push(`${unit.dir} records a pass the plan does not hold`);
  }
  if (records.length !== byDir.size) why.push('a unit is given twice');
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
// sides may not be compared. Throws ScoreRefusal with every reason it may
// not be made.
export function scoreEval({ manifest, records, keys, cases, failures = [], iterations = BOOTSTRAP_ITERATIONS }) {
  const refused = refusals({ manifest, records, keys, cases, failures });
  if (refused.length) throw new ScoreRefusal(refused);
  const { pins } = manifest;
  const seed = pins.seed;
  const runs = pins.runs;
  const releases = Object.fromEntries(SIDES.map((side) => [side, release(manifest.sides[side].sccgVersion)]));
  const mode = manifest.sides.baseline.sha === manifest.sides.candidate.sha ? 'aa' : 'compare';
  const problems = [];

  const defects = [];
  const cleanItems = [];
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

    // Each side's findings in each run of the case, every unit of the run
    // together: run k of the case is run k of each of its nodes.
    const tally = new Map(own.map((defect) => [defect.id, Object.fromEntries(SIDES.map((side) => [side, Array.from({ length: runs }, () => ({ found: false, right: false, on: false, findings: [] }))]))]));
    const cleanTally = new Map([...clean].filter((id) => planned.baseline.has(id)).map((id) => [id, Object.fromEntries(SIDES.map((side) => [side, Array(runs).fill(0)]))]));
    for (const { unit, record } of records) {
      if (unit.case !== key.case) continue;
      if (!Number.isInteger(unit.run) || unit.run < 1 || unit.run > runs) {
        problems.push(`${unit.dir} is run ${unit.run} of ${runs}`);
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
          const stated = statedDefects(finding, { defects: own, clean, release: releases[unit.side], reviews: reviews[unit.side], identifiers });
          for (const { defect, on, right } of stated) {
            const one = tally.get(defect.id)[unit.side][unit.run - 1];
            one.found = true;
            one.on ||= on;
            one.right ||= right;
            one.findings.push(finding.id);
          }
          if (stated.length === 0) {
            const role = clean.has(finding.node) ? 'clean' : own.some((defect) => defect.node === finding.node) ? 'planted' : 'other';
            if (role === 'clean' && cleanTally.has(finding.node)) cleanTally.get(finding.node)[unit.side][unit.run - 1] += 1;
            unjudged.push({ side: unit.side, case: key.case, run: unit.run, node: finding.node, identifier: finding.identifier ?? identifiers.get(finding.node) ?? null, pass: pass.pass, id: finding.id, guidelines: finding.guidelines, problem: finding.problem, repair: finding.repair ?? null, role });
          }
        }
      }
    }

    for (const defect of own) {
      const reviewed = defect.countOn.some((id) => planned.baseline.has(id));
      const findable = Object.fromEntries(SIDES.map((side) => [side, notAfter(defect.since, releases[side])]));
      const group = !reviewed ? 'not reviewed' : defect.reading === 'D5-changed' ? 'D5' : findable.baseline && findable.candidate ? 'compared' : 'one side';
      const sides = tally.get(defect.id);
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
        n: Object.fromEntries(SIDES.map((side) => [side, runs])),
        found: Object.fromEntries(SIDES.map((side) => [side, sides[side].filter((one) => one.found).length])),
        right: Object.fromEntries(SIDES.map((side) => [side, sides[side].filter((one) => one.right).length])),
        onNode: Object.fromEntries(SIDES.map((side) => [side, sides[side].filter((one) => one.on).length])),
        runs: Object.fromEntries(SIDES.map((side) => [side, sides[side].map((one) => ({ found: one.found, right: one.right, on: one.on, findings: one.findings }))])),
      };
      const high = (side) => entry.found[side] >= FLIP_HIGH * runs - EPSILON;
      const low = (side) => entry.found[side] <= FLIP_LOW * runs + EPSILON;
      entry.flip = group === 'not reviewed' ? null : high('baseline') && low('candidate') ? 'lost' : high('candidate') && low('baseline') ? 'gained' : null;
      if (group === 'not reviewed') notReviewed.push(entry);
      defects.push(entry);
    }
    for (const [id, counts] of cleanTally) cleanItems.push({ case: key.case, node: identifiers.get(id) ?? id, ...counts });
  }
  if (problems.length) throw new ScoreRefusal(problems);

  const compared = defects.filter((defect) => defect.group === 'compared');
  const as = (field) => compared.map((defect) => Object.fromEntries(SIDES.map((side) => [side, defect.runs[side].map((one) => Number(one[field]))])));
  const bootstrap = (name, items) => pairedBootstrap(items, { iterations, seed: streamSeed(seed, name) });
  const measure = (name, items, margin, better) => {
    const result = bootstrap(name, items);
    return { ...(result ?? { baseline: null, candidate: null, difference: null, interval: null, items: 0 }), margin, verdict: verdictOf(result?.interval ?? null, margin ?? 0, better), decides: DECIDING.includes(name) };
  };
  const measures = {
    M1: measure('M1', as('found'), MARGINS.M1, 'higher'),
    // No margin was decided for M2: its verdict says only which side of 0.
    M2: (() => {
      const result = measure('M2', as('right'), null, 'higher');
      result.verdict = !result.interval ? 'not measured' : result.interval[0] > EPSILON ? 'better' : result.interval[1] < -EPSILON ? 'worse' : 'no difference shown';
      return result;
    })(),
    M3: {
      ...measure('M3', cleanItems.map((item) => ({ baseline: item.baseline, candidate: item.candidate })), MARGINS.M3, 'lower'),
      // The share of these findings judged refuted waits on the judging.
      refutedShare: null,
      unjudged: Object.fromEntries(SIDES.map((side) => [side, unjudged.filter((one) => one.side === side && one.role === 'clean').length])),
    },
    M4: measure('M4', as('on'), MARGINS.M4, 'higher'),
    M5: coverage(manifest, records),
    M6: Object.fromEntries(SIDES.map((side) => {
      const values = compared.map((defect) => agreement(defect.runs[side].map((one) => one.found))).filter((value) => value !== null);
      return [side, values.length ? mean(values) : null];
    })),
    M7: costs(records),
  };
  const verdict = mode === 'aa' ? null : overallVerdict(Object.fromEntries(DECIDING.map((name) => [name, measures[name].verdict])));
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
  const change = (defect) => defect.found.candidate / defect.n.candidate - defect.found.baseline / defect.n.baseline;
  const order = (a, b) => change(a) - change(b) || a.case.localeCompare(b.case) || a.id.localeCompare(b.id, 'en', { numeric: true });
  return {
    format: SCORE_FORMAT,
    version: SCORE_VERSION,
    mode,
    dryRun: pins.dryRun,
    bootstrap: { method: 'paired over defects (or clean nodes), then runs within each', iterations, interval: INTERVAL, seed, streams: 'each measure seeded from the seed and its name' },
    margins: MARGINS,
    pins: {
      baseline: { sha: manifest.sides.baseline.sha, sccgVersion: manifest.sides.baseline.sccgVersion },
      candidate: { sha: manifest.sides.candidate.sha, sccgVersion: manifest.sides.candidate.sccgVersion },
      model: pins.model,
      claudeCodeVersion: manifest.claudeCodeVersion,
      runs,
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
    },
    flips: defects.filter((defect) => defect.flip !== null).sort(order).map(({ runs: _, ...rest }) => rest),
    categories,
    defects: [...defects].sort(order),
    clean: cleanItems,
    unjudged,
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
const signed = (value, places = 2) => (value === null ? '-' : `${value >= 0 ? '+' : ''}${value.toFixed(places)}`);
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
  if (score.dryRun) lines.push('A dry run: a scripted client marked every pass as having found nothing, so every measure is degenerate. It checks the scorer, not a review.', '');
  if (score.mode === 'aa') {
    const wide = DECIDING.filter((name) => !score.aa[name].marginWiderThanNoise);
    lines.push(
      `**The baseline against itself (A/A).** ${wide.length === 0 ? 'Each margin is wider than the noise between runs: every 90 % interval lies within its margin.' : `The noise between runs is as wide as the margin of ${wide.join(', ')}: an interval reaches its margin, so a comparison at this number of runs could not show "as good". Run more before comparing.`}`,
      '',
      '| Measure | Interval | Width | Margin | Margin wider than the noise |',
      '|---|---|---|---|---|',
      ...DECIDING.map((name) => {
        const one = score.aa[name];
        const scale = name === 'M3' ? (value) => plain(value) : (value) => points(value);
        return `| ${name} | ${one.interval ? `${scale(one.interval[0])} to ${scale(one.interval[1])}` : '-'} | ${one.width === null ? '-' : scale(one.width)} | ±${name === 'M3' ? plain(one.margin) : points(one.margin)} | ${one.marginWiderThanNoise ? 'yes' : 'no'} |`;
      }),
      '',
    );
  } else {
    lines.push(VERDICT_LINE[score.verdict], '');
  }
  const interval = (one, scale) => (one.interval ? `${scale(one.interval[0])} to ${scale(one.interval[1])}` : '-');
  lines.push(
    `Old is the baseline (\`${score.pins.baseline.sha.slice(0, 12)}\`, SCCG ${score.pins.baseline.sccgVersion}), new the candidate (\`${score.pins.candidate.sha.slice(0, 12)}\`, SCCG ${score.pins.candidate.sccgVersion}). ${score.counts.compared} defect(s) compared and ${score.counts.cleanNodes} clean node(s), ${score.pins.runs} run(s) each; the interval is of new minus old, from a paired bootstrap of ${score.bootstrap.iterations} resamples, seed ${score.bootstrap.seed}.`,
    '',
    '| Measure | Old | New | Difference | 90 % interval | Margin | Verdict |',
    '|---|---|---|---|---|---|---|',
    `| M1 Defects found, % | ${points(m.M1.baseline)} | ${points(m.M1.candidate)} | ${signedPoints(m.M1.difference)} | ${interval(m.M1, signedPoints)} | -${points(m.M1.margin)} | ${m.M1.verdict} |`,
    `| M2 Found citing the right guideline, % | ${points(m.M2.baseline)} | ${points(m.M2.candidate)} | ${signedPoints(m.M2.difference)} | ${interval(m.M2, signedPoints)} | none decided | ${m.M2.verdict} |`,
    `| M3 False findings per clean node | ${plain(m.M3.baseline)} | ${plain(m.M3.candidate)} | ${signed(m.M3.difference)} | ${interval(m.M3, signed)} | +${plain(m.M3.margin)} | ${m.M3.verdict} |`,
    `| M4 Found on the defect's own node, % | ${points(m.M4.baseline)} | ${points(m.M4.candidate)} | ${signedPoints(m.M4.difference)} | ${interval(m.M4, signedPoints)} | -${points(m.M4.margin)} | ${m.M4.verdict} |`,
    `| M5 Passes closed, % | ${points(m.M5.baseline.closedShare)} | ${points(m.M5.candidate.closedShare)} | | | closure only | not compared |`,
    `| M5 Guidelines assessed (D3), % | ${points(m.M5.baseline.guidelinesAssessedShare)} | ${points(m.M5.candidate.guidelinesAssessedShare)} | | | | not compared |`,
    `| M6 Run-to-run agreement, % | ${points(m.M6.baseline)} | ${points(m.M6.candidate)} | | | | secondary |`,
    `| M7 Seconds per pass | ${plain(m.M7.seconds.baseline, 1)} | ${plain(m.M7.seconds.candidate, 1)} | ${m.M7.seconds.ratio === null ? '-' : `x${m.M7.seconds.ratio.toFixed(2)}`} | | x${COST_FLAG} | ${m.M7.seconds.flagged ? 'flagged' : m.M7.seconds.ratio === null ? 'not known' : 'within'} |`,
    `| M7 Turns per pass | ${plain(m.M7.turns.baseline, 1)} | ${plain(m.M7.turns.candidate, 1)} | ${m.M7.turns.ratio === null ? '-' : `x${m.M7.turns.ratio.toFixed(2)}`} | | x${COST_FLAG} | ${m.M7.turns.flagged ? 'flagged' : m.M7.turns.ratio === null ? 'not known' : 'within'} |`,
    `| M7 Notional USD per pass | ${plain(m.M7.costUsd.baseline, 4)} | ${plain(m.M7.costUsd.candidate, 4)} | ${m.M7.costUsd.ratio === null ? '-' : `x${m.M7.costUsd.ratio.toFixed(2)}`} | | x${COST_FLAG} | ${m.M7.costUsd.flagged ? 'flagged' : m.M7.costUsd.ratio === null ? 'not known' : 'within'} |`,
    '',
    `M3 counts every finding on a clean node; the share judged refuted waits on the judging (${m.M3.unjudged.baseline} old, ${m.M3.unjudged.candidate} new, unjudged). In all, ${score.counts.unjudged.baseline} old and ${score.counts.unjudged.candidate} new finding(s) state no planted defect and are listed in score.json as unjudged.`,
    '',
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
    `- Model \`${score.pins.model ?? '-'}\`, Claude Code ${score.pins.claudeCodeVersion}; ${score.pins.runs} run(s) per node.`,
    `- Bootstrap: ${score.bootstrap.method}; ${score.bootstrap.iterations} resamples, ${score.bootstrap.interval * 100} % interval, seed ${score.bootstrap.seed} (${score.bootstrap.streams}).`,
    `- Margins: M1 ${points(MARGINS.M1)} points, M3 ${plain(MARGINS.M3)} per clean node, M4 ${points(MARGINS.M4)} points.`,
    ...score.pins.keys.map((one) => `- Key \`${one.path}\`, SHA-256 \`${one.sha256}\``),
    '',
  );
  return lines;
}

// The section when no score may be made: why, and that nothing is a verdict.
export function refusedMarkdown(reasons) {
  return ['## The verdict', '', '**No verdict.** The score was refused, and no score.json was written:', '', ...reasons.map((reason) => `- ${reason}`), ''];
}
