// The review eval's runs in two stages (decided by the maintainer on 19
// December 2026, "a cheaper deciding eval"; docs/testing/review-eval.md,
// "Runs only where needed"): each keyed node gets STAGE_ONE runs; when the
// verdict after them is inconclusive, the defects and clean nodes that can
// still move an undecided measure get more runs, and the measures stage 1
// left undecided are decided again on all the runs, at a stricter
// interval.
//
// The rule, and why it keeps the error rate:
// - A measure stage 1 decides (better, as good or worse at its 90 %
//   interval) keeps that verdict. Stage 2 runs only when no deciding
//   measure is worse and at least one is inconclusive.
// - Stage 2 gives more runs to the items of each measure inconclusive at
//   stage 1 whose stage-1 runs are not all alike: a defect found in some
//   runs and missed in others, or found on one side and missed on the
//   other; a clean node whose count of refuted findings differs between runs. An
//   item whose runs all agree, on both sides, adds no spread to the
//   bootstrap, and a few more runs would most likely agree again.
// - A measure decided at stage 2 is decided at a 95 % interval
//   (FINAL_INTERVAL), not 90 %. Looking twice gives a second chance to
//   call a false "as good" or "better": with each look at 5 % one-sided,
//   the error could reach up to 7.5 % (5 % + 2.5 % by Bonferroni) at
//   worst, and the two looks share most of their data, so the true rate is
//   far lower. simulate() measures it; the doc gives the result.
// - Inconclusive after stage 2 stays inconclusive: never a pass.
//
// Pure: the scorer (score.mjs) and the runner (review-eval.mjs) use it,
// and simulate() checks the rule on synthetic runs.

import { pathToFileURL } from 'node:url';
import { M3_FLOOR, generator, pairedBootstrap, ratioBootstrap, ratioVerdict, verdictOf } from './score.mjs';

export const STAGE_ONE_INTERVAL = 0.9;
export const FINAL_INTERVAL = 0.95;

// Whether an item's runs all agree, on both sides: the same value in every
// run of each side, and the same on both.
export function settledItem(item) {
  const values = [...item.baseline, ...item.candidate];
  return values.every((value) => value === values[0]);
}

// The items stage 2 runs again: for each measure inconclusive at stage 1,
// the items whose runs do not all agree. `measures` is { name: { verdict,
// items: [{ id, baseline: number[], candidate: number[] }] } } for the
// deciding measures; returns the ids, each once, in the order met. None
// when the stage-1 verdict is not inconclusive (`overall`).
export function stageTwoPicks(measures, overall) {
  if (overall !== 'inconclusive') return [];
  const picked = [];
  for (const { verdict, items } of Object.values(measures)) {
    if (verdict !== 'inconclusive') continue;
    for (const item of items) if (!settledItem(item) && !picked.includes(item.id)) picked.push(item.id);
  }
  return picked;
}

// ===== the simulation =====

// A binomial draw of one run (found or not) or, for a count, a Poisson.
const bernoulli = (draw, p) => (draw() < p ? 1 : 0);
const poisson = (draw, lambda) => {
  const limit = Math.exp(-lambda);
  let k = 0;
  let product = draw();
  while (product > limit) {
    k += 1;
    product *= draw();
  }
  return k;
};

// The error rate of the two-stage rule on synthetic runs, against the one
// stage alone and against two stages decided at 90 % twice. Each trial
// draws `items` items, each with its own true rate (`rate(draw)`: a
// share found per run, or a mean count for `kind: 'count'`), and the
// candidate's rate shifted by `shift`. The baseline has `baselineRuns`
// runs and, when `baselineReused`, never more (its runs are reused); the
// candidate STAGE_ONE runs, and stage 2 adds `more` to the picked items
// (to the baseline's too when it is not reused). `better` says which
// direction is better ('higher' for M1 and M4, 'lower' for M3).
// `relative` decides by the ratio of new over old (M3: ratioBootstrap and
// ratioVerdict, the old floored at M3_FLOOR), and `scale` multiplies the
// candidate's rate (a candidate worse by a relative margin).
// Returns, per rule, how often each verdict came out.
export function simulate({ trials = 1000, items = 46, rate, shift = 0, scale = 1, kind = 'share', margin, better = 'higher', relative = false, baselineRuns = 2, baselineReused = true, stageOne = 3, more = 2, iterations = 1000, seed = 1 }) {
  const decide = (drawn, bootstrapSeed, interval) =>
    relative ? ratioVerdict(ratioBootstrap(drawn, { iterations, seed: bootstrapSeed, interval, floor: M3_FLOOR }), margin) : verdictOf(pairedBootstrap(drawn, { iterations, seed: bootstrapSeed, interval }).interval, margin, better);
  const draw = generator(seed);
  const run = kind === 'count' ? (value) => poisson(draw, Math.max(0, value)) : (value) => bernoulli(draw, Math.min(1, Math.max(0, value)));
  const rules = { 'one stage, 90 %': {}, 'two stages, 90 % then 90 %': {}, 'two stages, 90 % then 95 %': {} };
  const count = (rule, verdict) => (rules[rule][verdict] = (rules[rule][verdict] ?? 0) + 1);
  let stageTwoTrials = 0;
  let picked = 0;
  for (let trial = 0; trial < trials; trial += 1) {
    const truth = Array.from({ length: items }, () => {
      const base = rate(draw);
      return { base, candidate: base * scale + shift };
    });
    const first = truth.map((one, at) => ({
      id: at,
      baseline: Array.from({ length: baselineRuns }, () => run(one.base)),
      candidate: Array.from({ length: stageOne }, () => run(one.candidate)),
    }));
    const bootstrapSeed = Math.floor(draw() * 2 ** 31);
    const verdict1 = decide(first, bootstrapSeed, 0.9);
    count('one stage, 90 %', verdict1);
    if (verdict1 !== 'inconclusive') {
      count('two stages, 90 % then 90 %', verdict1);
      count('two stages, 90 % then 95 %', verdict1);
      continue;
    }
    stageTwoTrials += 1;
    const picks = new Set(stageTwoPicks({ only: { verdict: verdict1, items: first } }, verdict1));
    picked += picks.size;
    const second = first.map((item) =>
      picks.has(item.id)
        ? {
            id: item.id,
            baseline: baselineReused ? item.baseline : [...item.baseline, ...Array.from({ length: more }, () => run(truth[item.id].base))],
            candidate: [...item.candidate, ...Array.from({ length: more }, () => run(truth[item.id].candidate))],
          }
        : item,
    );
    const finalSeed = Math.floor(draw() * 2 ** 31);
    for (const [rule, interval] of [['two stages, 90 % then 90 %', 0.9], ['two stages, 90 % then 95 %', FINAL_INTERVAL]]) {
      count(rule, decide(second, finalSeed, interval));
    }
  }
  const rates = Object.fromEntries(Object.entries(rules).map(([rule, verdicts]) => [rule, Object.fromEntries(['better', 'as good', 'inconclusive', 'worse'].map((verdict) => [verdict, (verdicts[verdict] ?? 0) / trials]))]));
  return { trials, items, shift, rates, stageTwoShare: stageTwoTrials / trials, picksPerStageTwo: stageTwoTrials ? picked / stageTwoTrials : 0 };
}

// ===== the doc's simulation =====

// The scenarios docs/testing/review-eval.md reports: a share found per run
// for M1 and M4 (mostly found, as on the seeded cases, or spread out, the
// hard case), and a count of refuted findings per clean node for M3 (a
// mean between 0.4 and 2.6, about the quick run's 1.4 refuted), its margin
// relative; A/A and a candidate worse by exactly the margin; the baseline
// reused with 2 runs, or run 3 times and given stage 2's runs too.
const mostlyFound = (draw) => (draw() < 0.7 ? 0.97 : 0.3 + 0.6 * draw());
const spreadOut = (draw) => 0.2 + 0.75 * draw();
const refutedPerNode = (draw) => 0.4 + 2.2 * draw();
const M3 = { rate: refutedPerNode, kind: 'count', margin: 0.1, better: 'lower', relative: true, items: 25 };
export const SCENARIOS = [
  ['M1/M4 A/A, mostly found, baseline reused (2 runs)', { rate: mostlyFound, margin: 0.05, items: 46 }],
  ['M1/M4 A/A, spread out, baseline reused (2 runs)', { rate: spreadOut, margin: 0.05, items: 46 }],
  ['M1/M4 A/A, spread out, baseline run (3 + 2 runs)', { rate: spreadOut, margin: 0.05, items: 46, baselineRuns: 3, baselineReused: false }],
  ['M3 A/A, refuted counts, baseline reused (2 runs)', M3],
  ['M3 A/A, refuted counts, baseline run (3 + 2 runs)', { ...M3, baselineRuns: 3, baselineReused: false }],
  ['M1/M4 at the margin, mostly found, baseline reused', { rate: mostlyFound, margin: 0.05, shift: -0.05, items: 46 }],
  ['M1/M4 at the margin, spread out, baseline reused', { rate: spreadOut, margin: 0.05, shift: -0.05, items: 46 }],
  ['M1/M4 at the margin, spread out, baseline run', { rate: spreadOut, margin: 0.05, shift: -0.05, items: 46, baselineRuns: 3, baselineReused: false }],
  ['M3 at the margin (x1.10), refuted counts, baseline reused', { ...M3, scale: 1.1 }],
  ['M3 at the margin (x1.10), refuted counts, baseline run', { ...M3, scale: 1.1, baselineRuns: 3, baselineReused: false }],
];

//   node scripts/eval/stages.mjs [trials] [iterations]
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const trials = Number(process.argv[2] ?? 2000);
  const iterations = Number(process.argv[3] ?? 1000);
  console.log(`| Scenario | Rule | Better | As good | Inconclusive | Worse | Stage 2 ran |`);
  console.log('|---|---|---|---|---|---|---|');
  for (const [name, config] of SCENARIOS) {
    const result = simulate({ trials, iterations, seed: 1397, ...config });
    for (const [rule, rates] of Object.entries(result.rates)) {
      const pct = (value) => `${(value * 100).toFixed(1)} %`;
      console.log(`| ${name} | ${rule} | ${pct(rates.better)} | ${pct(rates['as good'])} | ${pct(rates.inconclusive)} | ${pct(rates.worse)} | ${rule.startsWith('two') ? `${pct(result.stageTwoShare)}, ${result.picksPerStageTwo.toFixed(1)} item(s)` : ''} |`);
    }
  }
}
