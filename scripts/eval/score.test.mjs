// node --test scripts/eval/score.test.mjs
// The review eval's scorer (score.mjs): matching, sinceBy, D5 kept apart,
// the bootstrap's determinism, a verdict of each kind on synthetic runs,
// the A/A check, and the refusals.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { caseParents } from './keys.mjs';
import { JUDGING_FORMAT, JUDGING_VERSION, judgingItems } from './judging.mjs';
import { agreement, creditOf, M3_FLOOR, MARGINS, overallVerdict, pairedBootstrap, ratioBootstrap, ratioVerdict, ScoreRefusal, cleanSample, scoreEval, verdictMarkdown, verdictOf } from './score.mjs';

const CASE = 'testdata/review-eval/synthetic/synthetic.sacm.xmi';
const KEY_PATH = 'testdata/review-eval-answers/synthetic.answers.json';
const SHA = { a: 'a'.repeat(40), b: 'b'.repeat(40) };

// A case: G1, its context C1, strategy S1 to G2, and under G2 the planted
// Solutions Sn1..Snn and the clean ones K1..Km.
function caseXmi(planted, clean) {
  const solutions = [...Array.from({ length: planted }, (_, at) => `Sn${at + 1}`), ...Array.from({ length: clean }, (_, at) => `K${at + 1}`)];
  return [
    '<argumentElement xmi:type="sacm:Claim" xmi:id="G1"/>',
    '<argumentElement xmi:type="sacm:Claim" xmi:id="G2"/>',
    '<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"/>',
    '<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"/>',
    ...solutions.map((id) => `<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="${id}"/>`),
    '<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" reasoning="S1" source="G2" target="G1"/>',
    `<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="${solutions.join(' ')}" target="G2"/>`,
    '<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"/>',
  ].join('\n');
}

const defectOn = (at, extra = {}) => ({
  id: `D${at}`,
  title: `defect ${at}`,
  node: `Sn${at}`,
  kind: 'Solution',
  guideline: 'EV.4',
  also: ['EV.7'],
  countOn: [`Sn${at}`],
  match: '\\b(?:whole|fragment)\\b',
  since: '0.11',
  sinceBy: [
    { node: `Sn${at}`, guideline: 'EV.4', since: '0.11' },
    { node: `Sn${at}`, guideline: 'EV.7', since: '0.11' },
  ],
  reading: 'unchanged',
  ...extra,
});

const passesOf = (id) => (id.startsWith('Sn') || id.startsWith('K') ? [{ id: 'evidence', guidelines: ['EV.4', 'EV.7'] }] : [{ id: 'wording', guidelines: ['CL.1', 'SU.7'] }]);

// A whole eval: `planted` defects and `clean` clean nodes, `runs` runs; on
// each side and run, `finds(side, at, run)` says whether defect `at` is
// stated (a finding on its node with a match word), `falseOn(side, at, run)`
// how many findings the clean node K<at> draws, and `extra(side, run)` any
// other findings.
function evalOf({ planted = 10, clean = 4, runs = 5, finds = () => false, falseOn = () => 0, extra = () => [], same = false, defects = null, outcome = () => 'completed', versions = ['0.11.0', '0.12.0'], problem = 'It cites the whole report.', judge = () => null } = {}) {
  const key = { case: CASE, sccg: '0.12.0', planted, defects: defects ?? Array.from({ length: planted }, (_, at) => defectOn(at + 1)), clean: Array.from({ length: clean }, (_, at) => `K${at + 1}`) };
  const ids = ['G1', 'G2', 'S1', 'C1', ...key.defects.map((defect) => defect.node), ...key.clean];
  const sides = { baseline: { sha: SHA.a, sccgVersion: versions[0] }, candidate: { sha: same ? SHA.a : SHA.b, sccgVersion: same ? versions[0] : versions[1] } };
  const plan = ['baseline', 'candidate'].map((side) => ({ side, case: CASE, nodes: ids.map((id) => ({ identifier: id, sacmId: id, passes: passesOf(id) })), skipped: [] }));
  const units = [];
  const records = [];
  let serial = 0;
  for (const side of ['baseline', 'candidate']) {
    for (const id of ids) {
      for (let run = 1; run <= runs; run += 1) {
        const unit = { dir: `runs/x/${id}/${side}/run${run}`, side, case: CASE, node: id, run };
        units.push(unit);
        const findings = [];
        const finding = (node, problem, guidelines = ['EV.4']) => ({ id: `F${(serial += 1)}`, node, identifier: node, pass: passesOf(node)[0].id, guidelines, guideline: guidelines.length === 1 ? guidelines[0] : null, problem, repair: null, state: 'open' });
        const planted = key.defects.findIndex((defect) => defect.node === id);
        if (planted >= 0 && finds(side, planted + 1, run)) findings.push(finding(id, problem));
        const cleanAt = key.clean.indexOf(id);
        if (cleanAt >= 0) for (let count = 0; count < falseOn(side, cleanAt + 1, run); count += 1) findings.push(finding(id, 'It cites the whole report.'));
        if (id === 'G1') findings.push(...extra(side, run).map(([node, problem, guidelines]) => finding(node, problem, guidelines)));
        records.push({
          unit,
          record: {
            case: 'synthetic.sacm.xmi',
            casePath: CASE,
            node: id,
            sacmId: id,
            side,
            sha: sides[side].sha,
            sccgVersion: sides[side].sccgVersion,
            run,
            dryRun: false,
            passes: passesOf(id).map((pass) => ({ pass: pass.id, outcome: outcome(side, id, run), seconds: 10, turns: 5, costUsd: 0.05, coverage: { findings: findings.length, marked: findings.length === 0, assessed: null, covered: true }, shape: 'pass-marks', findings })),
          },
        });
      }
    }
  }
  const manifest = {
    pins: { seed: 7, runs, dryRun: false, model: 'claude-sonnet-5-5' },
    sides,
    plan,
    units,
    cases: [{ path: CASE, sha256: 'case-sha', copy: 'cases/x' }],
    keys: [{ case: CASE, path: KEY_PATH, sha256: 'key-sha' }],
    claudeCodeVersion: '2.1.322',
    finished: '2026-12-19T03:00:00Z',
  };
  const keys = [{ path: KEY_PATH, sha256: 'key-sha', key }];
  const cases = new Map([[CASE, { sha256: 'case-sha', xmi: caseXmi(key.defects.length, clean) }]]);
  return { manifest, records, keys, cases, judging: judgingOf({ records, keys, cases, judge }), iterations: 2000 };
}

// The judges' records of every finding, as judge-findings.mjs writes them:
// judges 1 and 2, and the third where they split (unless `third` is
// false). By default a judge says a finding states the shortlisted defect
// whose own node it is on, and one that states none is upheld, or refuted
// on a clean node; `judge(item, judge)` may answer otherwise (a partial
// answer, or null for the default).
const SYSTEM = { sha256: 'system-sha', catalogueSha256: 'catalogue-sha', catalogueVersion: '0.12.0', titles: new Map() };
function judgingOf({ records, keys, cases, judge = () => null, third = true }) {
  const manifest = { format: JUDGING_FORMAT, version: JUDGING_VERSION, model: 'claude-opus-5-5', systemSha256: SYSTEM.sha256, catalogueSha256: SYSTEM.catalogueSha256, catalogueVersion: SYSTEM.catalogueVersion };
  const byKey = new Map(keys.map(({ key }) => [key.case, key]));
  const out = new Map();
  for (const item of judgingItems({ records, keys, cases })) {
    const key = byKey.get(item.case);
    const own = item.shortlist.find((id) => key.defects.find((defect) => defect.id === id).countOn.includes(item.node));
    const all = {};
    for (const number of [1, 2, 3]) {
      const answer = { defect: own ?? 'none', verdict: own ? null : item.question === 'real' ? 'refuted' : 'upheld', confidence: 'high', reason: 'synthetic', ...(judge(item, number) ?? {}) };
      if (answer.defect !== 'none') answer.verdict = null;
      if (number === 3 && (!third || (all[1].answer.defect === all[2].answer.defect && all[1].answer.verdict === all[2].answer.verdict))) continue;
      all[number] = { item: item.id, judge: number, outcome: 'judged', promptSha256: item.promptSha256, systemSha256: SYSTEM.sha256, catalogueSha256: SYSTEM.catalogueSha256, model: manifest.model, billingSource: 'none', answer };
    }
    out.set(item.id, all);
  }
  return { manifest, records: out, system: SYSTEM };
}

const finding = (node, problem, guidelines = ['EV.4']) => ({ id: 'F', node, problem, repair: null, guidelines });

// ===== matching =====

test('the case tree: a premise under its strategy, the strategy under the conclusion, a Solution and a Context under their claims', () => {
  const { parents } = caseParents(caseXmi(2, 1));
  assert.deepEqual([...parents.get('G2')], ['S1']);
  assert.deepEqual([...parents.get('S1')], ['G1']);
  assert.deepEqual([...parents.get('Sn1')], ['G2']);
  assert.deepEqual([...parents.get('C1')], ['G1']);
  assert.deepEqual([...parents.get('G1')], []);
  assert.throws(() => caseParents(`${caseXmi(1, 0)}\n<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E9" source="Sn1" target="G9"/>`), /G9, which is not a node/);
});

test('a finding the judges say states a defect counts on its node, with the right guideline only for its guideline or also', () => {
  const d1 = { ...defectOn(1), above: ['G2', 'S1', 'G1'] };
  const context = { release: '0.11', reviews: new Map([['G2', new Set(['CL.1'])]]) };
  assert.deepEqual(creditOf(finding('Sn1', 'anything'), d1, context), { on: true, right: true });
  assert.deepEqual(creditOf(finding('Sn1', 'anything', ['EV.2']), d1, context), { on: true, right: false }, 'EV.2 is not the guideline or in also');
  assert.equal(creditOf(finding('Sn2', 'anything'), d1, context), null, 'not on its node or above it');
});

test('a finding above a defect counts as above, with the right guideline only where its side reviews it there', () => {
  const d1 = { ...defectOn(1), above: ['G2', 'S1', 'G1'] };
  const reviews = new Map([['G2', new Set(['CL.1', 'EV.4'])]]);
  assert.deepEqual(creditOf(finding('G2', 'x'), d1, { release: '0.11', reviews }), { on: false, right: true });
  assert.deepEqual(creditOf(finding('G1', 'x'), d1, { release: '0.11', reviews }), { on: false, right: false }, 'G1 is not reviewed under EV.4 here');
});

test('sinceBy: a route only 0.12 reviews counts on 0.12, never against 0.11', () => {
  const d6 = {
    ...defectOn(6),
    countOn: ['G2', 'Sn6'],
    guideline: 'SU.7',
    also: ['EV.5'],
    sinceBy: [
      { node: 'G2', guideline: 'SU.7', since: '0.12' },
      { node: 'Sn6', guideline: 'SU.7', since: '0.11' },
      { node: 'Sn6', guideline: 'EV.5', since: '0.11' },
    ],
    above: ['S1', 'G1'],
    ownAbove: ['G2'],
  };
  const context = (release) => ({ release, reviews: new Map() });
  // G2 is no route on 0.11: there it is only above Sn6, never on the node,
  // and SU.7 is not a guideline 0.11 reviews on it.
  assert.deepEqual(creditOf(finding('G2', 'x', ['SU.7']), d6, context('0.11')), { on: false, right: false });
  assert.equal(creditOf(finding('G2', 'x', ['SU.7']), { ...d6, ownAbove: [] }, context('0.11')), null);
  assert.deepEqual(creditOf(finding('G2', 'x', ['SU.7']), d6, context('0.12')), { on: true, right: true });
  assert.deepEqual(creditOf(finding('Sn6', 'x', ['EV.5']), d6, context('0.11')), { on: true, right: true });
  // A defect no route of 0.11 finds is never counted for or against 0.11.
  const late = { ...d6, since: '0.12', sinceBy: d6.sinceBy.map((pair) => ({ ...pair, since: '0.12' })) };
  assert.equal(creditOf(finding('Sn6', 'x', ['EV.5']), late, context('0.11')), null);
  const score = scoreEval(evalOf({ planted: 3, defects: [defectOn(1), defectOn(2), { ...defectOn(3), since: '0.12', sinceBy: defectOn(3).sinceBy.map((pair) => ({ ...pair, since: '0.12' })) }], finds: (side, at) => side === 'candidate' || at !== 3 }));
  assert.equal(score.defects.find((defect) => defect.id === 'D3').group, 'one side');
  assert.equal(score.measures.M1.items, 2);
  assert.equal(score.measures.M1.difference, 0);
});

// ===== the judges (#1429) =====

test('the judges, not the match words, decide which defect a finding states', () => {
  // Every planted finding uses the match words; the judges say it states
  // nothing on run 1 of the candidate, and D1 is missed there.
  const judge = (item) => (item.unitDir.includes('/candidate/run1') ? { defect: 'none', verdict: 'upheld' } : null);
  const score = scoreEval(evalOf({ planted: 3, runs: 2, finds: () => true, judge }));
  assert.deepEqual(score.defects.find((defect) => defect.id === 'D1').found, { baseline: 2, candidate: 1 });
  // A finding with none of the words, which the judges say states D2, finds it.
  const quiet = scoreEval(evalOf({ planted: 3, runs: 2, finds: () => true, problem: 'Nothing says which part supports the claim.', judge: (item) => ({ defect: item.shortlist[0], verdict: null }) }));
  assert.deepEqual(quiet.defects.find((defect) => defect.id === 'D2').found, { baseline: 2, candidate: 2 });
});

test('with no defect shortlisted by its words, the judges are asked about every defect the finding is on or above', () => {
  const { records, keys, cases } = evalOf({ planted: 3, runs: 1, extra: () => [['G2', 'Its support cites a whole report.', ['CL.9']], ['G2', 'Nothing is said of it.', ['CL.9']], ['K1', 'It cites the whole report.', ['CL.9']]] });
  const items = judgingItems({ records, keys, cases });
  const on = (node, problem) => items.find((item) => item.node === node && item.prompt.includes(problem));
  // On G2, above all three: by its words every one, and with none of
  // them, every one too.
  assert.deepEqual(on('G2', 'Its support cites').shortlist, ['D1', 'D2', 'D3']);
  assert.equal(on('G2', 'Its support cites').shortlistBy, 'words');
  assert.deepEqual(on('G2', 'Nothing is said').shortlist, ['D1', 'D2', 'D3']);
  assert.equal(on('G2', 'Nothing is said').shortlistBy, 'reach');
  // On a clean node, none: the judges say only upheld or refuted.
  assert.deepEqual(on('K1', 'whole report').shortlist, []);
  assert.equal(on('K1', 'whole report').question, 'real');
  // A clean node above a defect is still asked only upheld or refuted.
  const above = judgingItems({ records, keys: [{ key: { ...keys[0].key, clean: ['G2'] } }], cases }).find((one) => one.node === 'G2');
  assert.deepEqual([above.question, above.shortlist], ['real', []]);
  // The prompt names no side, run, finding id or guideline cited.
  for (const item of items) {
    assert.doesNotMatch(item.prompt, /baseline|candidate|run\d|CL\.9|\bF\d+\b/);
  }
});

test('a split the third judge settles counts as the majority rules; one with no majority is never found, never false', () => {
  const judge2 = (item, judgeNumber) => (item.unitDir.includes('Sn1') && judgeNumber === 2 ? { defect: 'none', verdict: 'refuted' } : null);
  // The third agrees with judge 1: the finding states D1, and is found.
  const settled = scoreEval(evalOf({ planted: 3, runs: 2, finds: () => true, judge: judge2 }));
  assert.deepEqual(settled.defects.find((defect) => defect.id === 'D1').found, { baseline: 2, candidate: 2 });
  assert.deepEqual([settled.counts.unresolved.baseline, settled.judging.sides.baseline.tieBroken], [0, 2]);
  assert.equal(settled.judged.filter((one) => one.state === 'settled').every((one) => one.splitOn === 'defect' && one.answers.length === 3), true);
  assert.equal(settled.judging.agreement.defect.agreed, settled.judging.agreement.defect.asked - 4, 'agreement is of judges 1 and 2');
  assert.deepEqual(settled.judging.tieBreaks, { splits: 4, settled: 4 });
  // The third agrees with judge 2: none, refuted; D1 is not found there.
  const against = scoreEval(evalOf({ planted: 3, runs: 2, finds: () => true, judge: (item, n) => (n === 3 && item.unitDir.includes('Sn1') ? { defect: 'none', verdict: 'refuted' } : judge2(item, n)) }));
  assert.deepEqual(against.defects.find((defect) => defect.id === 'D1').found, { baseline: 0, candidate: 0 });
  // The third says none and upheld: none by two to one, but no majority on
  // upheld or refuted. Unresolved: never found.
  const tied = scoreEval(evalOf({ planted: 3, runs: 2, finds: () => true, judge: (item, n) => (n === 3 && item.unitDir.includes('Sn1') ? { defect: 'none', verdict: 'upheld' } : judge2(item, n)) }));
  assert.deepEqual(tied.defects.find((defect) => defect.id === 'D1').found, { baseline: 0, candidate: 0 });
  assert.equal(tied.counts.unresolved.baseline, 2);
});

test('M3 counts only the findings on clean nodes the judges refuted, and gives the share refuted', () => {
  // Run 1 both refute; runs 2 and 3 split, and the third refutes run 2's
  // and upholds run 3's.
  const judge = (item, judgeNumber) => (item.question === 'real' ? { defect: 'none', verdict: item.run === 1 ? 'refuted' : judgeNumber === 1 ? 'upheld' : judgeNumber === 2 ? 'refuted' : item.run === 2 ? 'refuted' : 'upheld' } : null);
  const score = scoreEval(evalOf({ planted: 3, clean: 2, runs: 3, finds: () => true, falseOn: () => 1, judge }));
  // Each clean node: one finding a run, refuted in runs 1 and 2 only.
  assert.equal(score.measures.M3.baseline, 2 / 3);
  assert.deepEqual(score.clean[0].baseline, [1, 1, 0]);
  assert.deepEqual(score.measures.M3.judged.baseline, { findings: 6, upheld: 2, refuted: 4, unresolved: 0 });
  assert.equal(score.measures.M3.refutedShare.baseline, 4 / 6);
  // Every one upheld: nothing counts, however many there are.
  const upheld = scoreEval(evalOf({ planted: 3, clean: 2, runs: 3, finds: () => true, falseOn: () => 4, judge: (item) => (item.question === 'real' ? { defect: 'none', verdict: 'upheld' } : null) }));
  assert.equal(upheld.measures.M3.baseline, 0);
  assert.equal(upheld.measures.M3.verdict, 'as good');
});

test('M3\'s margin is relative: the candidate at most 10 % above the baseline, the baseline floored', () => {
  assert.equal(M3_FLOOR, 0.1);
  const at = (interval, differenceInterval) => ratioVerdict({ interval, differenceInterval }, MARGINS.M3);
  assert.equal(at([0.95, 1.1], [-0.1, 0.1]), 'as good', 'the upper bound on 1.10');
  assert.equal(at([0.95, 1.11], [-0.1, 0.1]), 'inconclusive');
  assert.equal(at([1.11, 1.5], [0.1, 0.5]), 'worse');
  assert.equal(at([0.5, 0.9], [-0.5, -0.1]), 'better');
  assert.equal(ratioVerdict(null, MARGINS.M3), 'not measured');
  // Ten times the refuted findings of a baseline of 1 a node: worse.
  const many = Array.from({ length: 20 }, () => ({ baseline: [1, 1], candidate: [10, 10, 10] }));
  assert.equal(ratioVerdict(ratioBootstrap(many, { seed: 1, iterations: 500 }), MARGINS.M3), 'worse');
  // A baseline of 0: the floor divides, so a candidate of 0.05 a node is
  // as good, and 0.5 a node worse, never an infinite ratio.
  const zero = (value) => Array.from({ length: 20 }, () => ({ baseline: [0, 0], candidate: [value, value, value] }));
  const low = ratioBootstrap(zero(0.05), { seed: 1, iterations: 500 });
  assert.ok(Math.abs(low.ratio - 0.5) < 1e-9);
  assert.equal(ratioVerdict(low, MARGINS.M3), 'as good');
  assert.equal(ratioVerdict(ratioBootstrap(zero(0.5), { seed: 1, iterations: 500 }), MARGINS.M3), 'worse');
  assert.equal(ratioVerdict(ratioBootstrap(zero(0), { seed: 1, iterations: 500 }), MARGINS.M3), 'as good', 'both 0');
  // The same rate on both sides with no noise: as good, not better.
  assert.equal(ratioVerdict(ratioBootstrap(Array.from({ length: 20 }, () => ({ baseline: [2, 2], candidate: [2, 2, 2] })), { seed: 1, iterations: 500 }), MARGINS.M3), 'as good');
});

test('the score fails closed on a finding not judged, or judged on other inputs', () => {
  const run = evalOf({ planted: 3, runs: 2, finds: () => true });
  const [first] = run.judging.records.keys();
  const missing = { ...run, judging: { ...run.judging, records: new Map([...run.judging.records].filter(([id]) => id !== first)) } };
  assert.throws(() => scoreEval(missing), (error) => error instanceof ScoreRefusal && /1 finding\(s\) on a keyed case lack a judge's record/.test(error.message));
  const one = (change) => ({ ...run, judging: { ...run.judging, records: new Map([...run.judging.records].map(([id, both]) => [id, id === first ? { ...both, 2: { ...both[2], ...change } } : both])) } });
  assert.throws(() => scoreEval(one({ promptSha256: 'other' })), /judged on another prompt/);
  assert.throws(() => scoreEval(one({ model: 'claude-sonnet-5-5' })), /judged on claude-sonnet-5-5/);
  assert.throws(() => scoreEval(one({ billingSource: 'ANTHROPIC_API_KEY' })), /billed ANTHROPIC_API_KEY/);
  assert.throws(() => scoreEval(one({ outcome: 'no-judgement', reason: 'timed out' })), /no judgement \(timed out\)/);
  assert.throws(() => scoreEval(one({ answer: { defect: 'D9', verdict: null, confidence: 'high' } })), /not in the form asked/);
  assert.throws(() => scoreEval({ ...run, judging: null }), /lack a judge's record/);
  // A split without its third record refuses the score.
  const split = (item, n) => (item.unitDir.includes('Sn1') && n === 2 ? { defect: 'none', verdict: 'refuted' } : null);
  const noThird = evalOf({ planted: 3, runs: 2, finds: () => true, judge: split });
  noThird.judging = judgingOf({ records: noThird.records, keys: noThird.keys, cases: noThird.cases, judge: split, third: false });
  assert.throws(() => scoreEval(noThird), (error) => error instanceof ScoreRefusal && /4 finding\(s\) on a keyed case lack a judge's record.*judge 3 has no record: judges 1 and 2 split/.test(error.message));
  assert.throws(() => scoreEval({ ...run, judging: { ...run.judging, system: { ...run.judging.system, sha256: 'new' } } }), /system prompt or catalogue is not the one/);
  // With no finding on a keyed case there is nothing to judge.
  assert.doesNotThrow(() => scoreEval({ ...evalOf({ planted: 3, runs: 2 }), judging: null }));
});

test('a D5-changed defect is scored apart, never for or against either side', () => {
  const defects = [...Array.from({ length: 5 }, (_, at) => defectOn(at + 1)), defectOn(6, { reading: 'D5-changed' })];
  const score = scoreEval(evalOf({ planted: 6, defects, finds: (side, at) => at !== 6 || side === 'baseline' }));
  const d6 = score.defects.find((defect) => defect.id === 'D6');
  assert.equal(d6.group, 'D5');
  assert.deepEqual(d6.found, { baseline: 5, candidate: 0 });
  assert.equal(score.counts.compared, 5);
  assert.equal(score.measures.M1.difference, 0);
  assert.equal(score.measures.M1.verdict, 'as good');
  assert.equal(score.verdict, 'as good or better');
});

// ===== the statistics =====

test('the bootstrap is the same with the same seed', () => {
  const items = Array.from({ length: 12 }, (_, at) => ({ baseline: [1, 0, at % 2, 1, 0], candidate: [at % 3 ? 1 : 0, 1, 0, 1, at % 2] }));
  const one = pairedBootstrap(items, { seed: 42, iterations: 3000 });
  assert.deepEqual(pairedBootstrap(items, { seed: 42, iterations: 3000 }), one);
  assert.notDeepEqual(pairedBootstrap(items, { seed: 43, iterations: 3000 }).interval, one.interval);
  assert.throws(() => pairedBootstrap(items, { iterations: 10 }), ScoreRefusal);
  const a = scoreEval(evalOf({ finds: (side, at, run) => (at + run) % (side === 'baseline' ? 2 : 3) === 0 }));
  const b = scoreEval(evalOf({ finds: (side, at, run) => (at + run) % (side === 'baseline' ? 2 : 3) === 0 }));
  assert.deepEqual(a.measures, b.measures);
  assert.equal(a.bootstrap.seed, 7);
});

test('the verdict rule at its bounds, higher better and lower better', () => {
  assert.equal(verdictOf([0.01, 0.2], 0.05), 'better');
  assert.equal(verdictOf([0, 0], 0.05), 'as good');
  assert.equal(verdictOf([-0.05, 0.1], 0.05), 'as good');
  assert.equal(verdictOf([-0.0501, 0.1], 0.05), 'inconclusive');
  assert.equal(verdictOf([-0.3, -0.06], 0.05), 'worse');
  assert.equal(verdictOf([-0.3, -0.05], 0.05), 'inconclusive');
  assert.equal(verdictOf([-0.3, -0.01], 0.1, 'lower'), 'better');
  assert.equal(verdictOf([0, 0.1], 0.1, 'lower'), 'as good');
  assert.equal(verdictOf([0.05, 0.2], 0.1, 'lower'), 'inconclusive');
  assert.equal(verdictOf([0.11, 0.3], 0.1, 'lower'), 'worse');
  assert.equal(verdictOf(null, 0.05), 'not measured');
  assert.equal(overallVerdict({ M1: 'better', M3: 'as good', M4: 'as good' }), 'as good or better');
  assert.equal(overallVerdict({ M1: 'better', M3: 'inconclusive', M4: 'as good' }), 'inconclusive');
  assert.equal(overallVerdict({ M1: 'better', M3: 'not measured', M4: 'as good' }), 'inconclusive');
  assert.equal(overallVerdict({ M1: 'worse', M3: 'inconclusive', M4: 'as good' }), 'worse');
  assert.equal(agreement([true, true, true, true, false]), 0.6);
  assert.equal(agreement([true]), null);
});

test('a verdict of each kind on synthetic runs', () => {
  const better = scoreEval(evalOf({ planted: 20, finds: (side, at, run) => side === 'candidate' || run === 1 }));
  assert.equal(better.measures.M1.verdict, 'better');
  assert.equal(better.measures.M4.verdict, 'better');
  assert.equal(better.measures.M3.verdict, 'as good');
  assert.equal(better.verdict, 'as good or better');

  const same = scoreEval(evalOf({ planted: 20, finds: () => true }));
  assert.deepEqual(same.measures.M1.interval, [0, 0]);
  assert.equal(same.measures.M1.verdict, 'as good');
  assert.equal(same.verdict, 'as good or better');

  const worse = scoreEval(evalOf({ planted: 20, finds: (side) => side === 'baseline' }));
  assert.equal(worse.measures.M1.verdict, 'worse');
  assert.equal(worse.verdict, 'worse');
  assert.equal(worse.flips.length, 20);
  assert.ok(worse.flips.every((defect) => defect.flip === 'lost'));

  // Few defects that vary run to run: the interval spans the margin.
  const pattern = { baseline: [[1, 1, 0, 1, 0], [1, 0, 1, 1, 1], [0, 1, 1, 0, 1], [1, 1, 1, 0, 0]], candidate: [[1, 0, 0, 1, 0], [0, 1, 1, 0, 1], [0, 1, 0, 0, 1], [1, 0, 1, 0, 0]] };
  const unsure = scoreEval(evalOf({ planted: 4, finds: (side, at, run) => pattern[side][at - 1][run - 1] === 1 }));
  assert.equal(unsure.measures.M1.verdict, 'inconclusive', JSON.stringify(unsure.measures.M1));
  assert.equal(unsure.verdict, 'inconclusive');

  const noisy = scoreEval(evalOf({ planted: 20, finds: () => true, falseOn: (side) => (side === 'candidate' ? 1 : 0) }));
  assert.equal(noisy.measures.M3.verdict, 'worse');
  assert.equal(noisy.measures.M3.judged.candidate.refuted, 4 * 5);
  assert.equal(noisy.verdict, 'worse');
});

test('a defect found 4 of 5 on one side and at most 1 of 5 on the other is listed, whatever the verdict', () => {
  const score = scoreEval(evalOf({ planted: 20, finds: (side, at, run) => (at === 1 ? (side === 'baseline' ? run <= 4 : run === 1) : at === 2 ? (side === 'baseline' ? run <= 3 : run === 1) : true) }));
  assert.notEqual(score.verdict, 'worse');
  assert.deepEqual(score.flips.map((defect) => `${defect.id} ${defect.flip}`), ['D1 lost']);
  assert.equal(score.defects[0].id, 'D1', 'regressions first');
  const lines = verdictMarkdown(score).join('\n');
  assert.match(lines, /### Defects that flipped[\s\S]*\| D1 \|/);
});

test('findings that state no defect are judged upheld or refuted, and only those on clean nodes count as false', () => {
  const judge = (item) => (item.prompt.includes('The date is missing.') ? { defect: 'none', verdict: 'upheld' } : null);
  const score = scoreEval(evalOf({ planted: 3, finds: () => true, judge, extra: (side) => (side === 'candidate' ? [['G1', 'The claim is vague.', ['CL.1']], ['Sn1', 'The date is missing.', ['EV.7']]] : []) }));
  assert.equal(score.judging.sides.candidate.upheld, 10);
  assert.equal(score.counts.unjudged.candidate, 0);
  assert.deepEqual([...new Set(score.judged.filter((one) => one.verdict === 'upheld').map((one) => one.role))].sort(), ['other', 'planted']);
  assert.equal(score.measures.M3.difference, 0);
});

test('A/A: the baseline against itself reports whether each margin is wider than the noise', () => {
  const quiet = scoreEval(evalOf({ planted: 20, same: true, finds: () => true }));
  assert.equal(quiet.mode, 'aa');
  assert.equal(quiet.verdict, null);
  assert.ok(Object.values(quiet.aa).every((one) => one.marginWiderThanNoise));
  const pattern = [[1, 0, 1, 0, 1], [0, 1, 0, 1, 1]];
  const loud = scoreEval(evalOf({ planted: 3, same: true, finds: (side, at, run) => pattern[side === 'baseline' ? 0 : 1][(run + at) % 5] === 1 }));
  assert.equal(loud.aa.M1.marginWiderThanNoise, false);
  const text = verdictMarkdown(loud).join('\n');
  assert.match(text, /noise between runs is as wide as the margin of M1/);
  // The width in points, as the interval and margin beside it.
  const row = text.split('\n').find((line) => line.startsWith('| M1 |'));
  assert.equal(row.split('|')[3].trim(), (loud.aa.M1.width * 100).toFixed(1));
});

// ===== refusals =====

test('the score refuses a record from another commit of the same SCCG version', () => {
  const evaluation = evalOf();
  evaluation.records[0].record.sha = 'c'.repeat(40);
  assert.throws(() => scoreEval(evaluation), /commit/);
});

test('the score refuses a record of a unit the manifest does not plan (#1902)', () => {
  const evaluation = evalOf();
  const [{ unit, record }] = evaluation.records;
  evaluation.records.push({ unit: { ...unit, dir: 'units/not-planned' }, record });
  assert.throws(() => scoreEval(evaluation), /units\/not-planned is given, and the manifest plans no such unit/);
});

test('the score refuses a planned folder given as the unit of another side (#1902)', () => {
  const evaluation = evalOf();
  const [first] = evaluation.records;
  first.unit = { ...first.unit, side: first.unit.side === 'baseline' ? 'candidate' : 'baseline' };
  assert.throws(() => scoreEval(evaluation), /is given as another unit than the manifest plans there/);
});

test('the score refuses a pass that one finding closed with a guideline left open (#1872)', () => {
  const evaluation = evalOf();
  Object.assign(evaluation.records[0].record.passes[0], { shape: 'per-guideline', coverage: { findings: 1, marked: false, assessed: 1, covered: true } });
  assert.throws(() => scoreEval(evaluation), /1 planned pass\(es\) did not complete/);
});

test('the score refuses while any unit is not completed, never scoring a failed session as a miss', () => {
  assert.throws(() => scoreEval(evalOf({ outcome: (side, id, run) => (side === 'candidate' && id === 'Sn1' && run === 2 ? 'timed-out' : 'completed') })), (error) => error instanceof ScoreRefusal && /1 planned pass\(es\) did not complete/.test(error.message));
  const missing = evalOf();
  missing.records = missing.records.slice(1);
  assert.throws(() => scoreEval(missing), /1 of \d+ planned unit\(s\) have no record/);
  const unfinished = evalOf();
  unfinished.manifest.finished = null;
  assert.throws(() => scoreEval(unfinished), /has not finished/);
  assert.throws(() => scoreEval({ ...evalOf(), failures: ['a session ran on claude-other'] }), /claude-other/);
});

// A pass left unmarked because a guideline of it could not be judged, as
// the reviewer said (cannot-judge, #1397 L6a), is a result: it does not
// block the score as a failed session does, and it counts as not closed in
// M5.
test('a cannot-judge pass is scored, and counts as not closed in M5', () => {
  const clean = scoreEval(evalOf({ planted: 4 }));
  const judged = evalOf({ planted: 4 });
  const one = judged.records.find(({ unit, record }) => unit.side === 'candidate' && record.passes[0].findings.length === 0);
  one.record.passes[0].outcome = 'cannot-judge';
  one.record.passes[0].coverage = { ...one.record.passes[0].coverage, marked: false, covered: false };
  const score = scoreEval(judged);
  assert.equal(score.measures.M5.candidate.passes, clean.measures.M5.candidate.passes);
  assert.equal(score.measures.M5.candidate.closed, clean.measures.M5.candidate.closed - 1);
  assert.equal(score.measures.M5.baseline.closedShare, 1);
  // Any other unmarked outcome still refuses the score.
  one.record.passes[0].outcome = 'incomplete';
  assert.throws(() => scoreEval(judged), (error) => error instanceof ScoreRefusal && /1 planned pass\(es\) did not complete/.test(error.message));
});

// A slip run again until it closes is never hidden (#1428): the attempt
// set aside counts as a pass not closed in M5, and what it took in M7.
test('an incomplete attempt run again counts against M5 and in M7', () => {
  const clean = scoreEval(evalOf({ planted: 4 }));
  const slipped = evalOf({ planted: 4 });
  const one = slipped.records.find(({ unit }) => unit.side === 'candidate');
  one.record.passes[0].earlier = [{ outcome: 'incomplete', seconds: 10, turns: 5, costUsd: 0.05 }];
  // A harness error run again is not the reviewer's: neither counts it.
  slipped.records.find(({ unit }) => unit.side === 'baseline').record.passes[0].earlier = [{ outcome: 'error', seconds: null, turns: null, costUsd: null }];
  const score = scoreEval(slipped);
  assert.equal(score.measures.M5.candidate.passes, clean.measures.M5.candidate.passes + 1);
  assert.equal(score.measures.M5.candidate.closed, clean.measures.M5.candidate.closed);
  assert.ok(score.measures.M5.candidate.closedShare < 1);
  assert.equal(score.measures.M5.baseline.closedShare, 1);
  const passes = clean.measures.M5.candidate.passes;
  assert.ok(Math.abs(score.measures.M7.costUsd.candidate - (0.05 * passes + 0.05) / passes) < 1e-12);
  assert.ok(Math.abs(score.measures.M7.costUsd.baseline - 0.05) < 1e-12);
  assert.equal(score.measures.M7.seconds.candidate, (10 * passes + 10) / passes);
});

test('the score refuses a key it cannot read whole, never reading one with a default', () => {
  const broken = evalOf();
  delete broken.keys[0].key.defects[0].countOn;
  assert.throws(() => scoreEval(broken), (error) => error instanceof ScoreRefusal && /D1 has no countOn/.test(error.message));
  const none = evalOf();
  delete none.keys[0].key.defects;
  assert.throws(() => scoreEval(none), /lists no defect/);
});

test('a goal of countOn above the planted Solution, which the baseline does not review it on, still finds it there as above', () => {
  const d1 = defectOn(1, { countOn: ['Sn1', 'G2'], sinceBy: [...defectOn(1).sinceBy, { node: 'G2', guideline: 'SU.7', since: '0.12' }] });
  const run = evalOf({ planted: 1, clean: 1, defects: [d1], extra: () => [['G2', 'Its evidence cites the whole report.', ['SU.7']]] });
  const [defect] = scoreEval(run).defects;
  assert.deepEqual(defect.found, { baseline: 5, candidate: 5 });
  assert.deepEqual(defect.onNode, { baseline: 0, candidate: 5 });
});

test('the score refuses a key or a case other than the manifest pins', () => {
  const key = evalOf();
  key.keys[0].sha256 = 'other';
  assert.throws(() => scoreEval(key), /is not the key the manifest pins/);
  const frozen = evalOf();
  frozen.cases.get(CASE).sha256 = 'other';
  assert.throws(() => scoreEval(frozen), /is not the case the manifest pins/);
  const stray = evalOf({ extra: () => [['G9', 'It cites the whole report.']] });
  assert.throws(() => scoreEval(stray), /G9, which is not a node/);
});

test('every seeded case reads as a tree, with each node its key names in it', async () => {
  const { readKeys } = await import('./keys.mjs');
  const { readFileSync } = await import('node:fs');
  const { join } = await import('node:path');
  const { repo } = await import('./keys.mjs');
  for (const { path, key } of readKeys()) {
    const { kinds, parents } = caseParents(readFileSync(join(repo, key.case), 'utf8'));
    for (const id of [...key.defects.flatMap((defect) => defect.countOn), ...(key.clean ?? [])]) assert.ok(kinds.has(id), `${path}: ${id}`);
    // One top goal: every other node has a parent.
    assert.equal([...parents.values()].filter((above) => above.size === 0).length, 1, key.case);
  }
});

// ===== the deciding run: keyed nodes, two stages, a reused baseline =====

test('runs per item: a defect has the runs every node it counts on has, and a run some of its nodes lack is not its run', () => {
  // D1 counts on Sn1 and G2; stage 2 gave G2 runs 4 and 5 for another item.
  const one = evalOf({ planted: 2, clean: 1, runs: 3, finds: () => true, defects: [{ ...defectOn(1), countOn: ['Sn1', 'G2'], sinceBy: [...defectOn(1).sinceBy, { node: 'G2', guideline: 'CL.1', since: '0.11' }] }, defectOn(2)] });
  const extra = [];
  for (const side of ['baseline', 'candidate']) for (const run of [4, 5]) for (const node of ['G2', 'Sn2']) {
    const unit = { dir: `runs/x/${node}/${side}/run${run}`, side, case: CASE, node, run };
    extra.push(unit);
    const like = one.records.find((entry) => entry.unit.node === node && entry.unit.side === side && entry.unit.run === 1).record;
    one.records.push({ unit, record: { ...like, run, passes: like.passes.map((pass) => ({ ...pass, findings: pass.findings.map((f) => ({ ...f, id: `${f.id}-r${run}` })) })) } });
  }
  one.manifest.units.push(...extra);
  one.judging = judgingOf(one);
  const score = scoreEval(one);
  const d1 = score.defects.find((defect) => defect.id === 'D1');
  const d2 = score.defects.find((defect) => defect.id === 'D2');
  assert.deepEqual([d1.n.baseline, d1.n.candidate], [3, 3], 'Sn1 has no run 4 or 5');
  assert.deepEqual([d2.n.baseline, d2.n.candidate], [5, 5]);
  assert.deepEqual(d2.runs.candidate.map((run) => run.run), [1, 2, 3, 4, 5]);
});

// A staged eval: `runs` stage-1 runs, then with `stage2` the units of the
// picked items' nodes for runs runs+1 to runs+2.
function stagedEval({ runs = 3, finds, falseOn = () => 0, planted = 6, clean = 3, stage2 = null, reused = false }) {
  const all = evalOf({ planted, clean, runs: runs + 2, finds, falseOn });
  all.manifest.pins.runs = runs;
  all.manifest.pins.stage2Runs = 2;
  if (reused) all.manifest.baselineFrom = { out: 'C:/tmp/earlier', manifestSha256: 'm'.repeat(64), claudeCodeVersion: '2.1.300', records: [] };
  const keepUnit = (unit) => {
    if (reused && unit.side === 'baseline') return unit.run <= 2;
    if (unit.run <= runs) return true;
    return stage2 !== null && stage2.nodes.includes(unit.node);
  };
  all.manifest.units = all.manifest.units.filter(keepUnit);
  all.records = all.records.filter(({ unit }) => keepUnit(unit));
  if (stage2) all.manifest.stage2 = { needed: stage2.picks.length > 0, picks: stage2.picks, nodes: stage2.nodes };
  all.judging = judgingOf(all);
  return all;
}

test('stage 2 picks only the items of an undecided measure whose runs do not all agree, and the verdict waits for it', () => {
  // D1 and D2 are found in some runs only on the candidate; the others
  // always, on both sides. The clean nodes draw no finding.
  const finds = (side, at, run) => !(side === 'candidate' && at <= 2 && run % 2 === 1);
  const first = scoreEval(stagedEval({ finds }));
  assert.equal(first.stages.stageOneVerdict, 'inconclusive');
  assert.equal(first.stages.stageOne.M3.verdict, 'as good', 'no finding on a clean node: M3 is decided');
  assert.deepEqual(first.stages.picks, [`${CASE}#D1`, `${CASE}#D2`], 'D3 to D6 agree in every run, and no clean node is picked for a decided M3');
  assert.equal(first.stages.stageTwo, 'needed');
  assert.equal(first.verdict, 'inconclusive', 'never a pass while stage 2 is to run');
  assert.match(verdictMarkdown(first).join('\n'), /Stage 2 is still to run\*\* on 2 item\(s\)/);
});

test('no stage 2 when stage 1 decides: as good, or worse', () => {
  const same = scoreEval(stagedEval({ finds: () => true }));
  assert.deepEqual([same.stages.stageOneVerdict, same.stages.picks, same.stages.stageTwo, same.verdict], ['as good or better', [], 'not needed', 'as good or better']);
  const lost = scoreEval(stagedEval({ finds: (side) => side === 'baseline' }));
  assert.deepEqual([lost.stages.stageOneVerdict, lost.stages.picks, lost.verdict], ['worse', [], 'worse']);
});

test('after stage 2, a measure stage 1 decided keeps its verdict, and an undecided one is decided on all runs at 95 %', () => {
  // Stage 1: D1 and D2 missed on the candidate in runs 1 and 3; in stage 2
  // (runs 4 and 5) found on both sides.
  const finds = (side, at, run) => !(side === 'candidate' && at <= 2 && (run === 1 || run === 3));
  const picks = [`${CASE}#D1`, `${CASE}#D2`];
  const score = scoreEval(stagedEval({ finds, stage2: { picks, nodes: ['Sn1', 'Sn2'] } }));
  assert.equal(score.stages.stageTwo, 'ran');
  assert.equal(score.measures.M3.stage, 1, 'M3 was decided at stage 1');
  assert.equal(score.measures.M3.level, 0.9);
  for (const name of ['M1', 'M4']) {
    assert.equal(score.measures[name].stage, 2);
    assert.equal(score.measures[name].level, 0.95, 'the stricter interval once stage 2 ran');
  }
  // The same runs at 90 % give a narrower interval than the verdict used.
  const d1 = score.defects.find((defect) => defect.id === 'D1');
  assert.deepEqual([d1.n.baseline, d1.n.candidate, d1.found.candidate], [5, 5, 3]);
  assert.match(verdictMarkdown(score).join('\n'), /Stage 2 gave 2 more run\(s\) to 2 item\(s\)/);
  assert.match(verdictMarkdown(score).join('\n'), /\(95 %\)/);
});

test('stage 2 run on other items than stage 1 picks refuses the score', () => {
  const finds = (side, at, run) => !(side === 'candidate' && at <= 2 && run % 2 === 1);
  assert.throws(() => scoreEval(stagedEval({ finds, stage2: { picks: [`${CASE}#D1`, `${CASE}#D3`], nodes: ['Sn1', 'Sn3'] } })), (error) => error instanceof ScoreRefusal && /stage 2 ran on other items/.test(error.message));
  assert.throws(() => scoreEval(stagedEval({ finds, stage2: { picks: [`${CASE}#D1`, `${CASE}#D2`], nodes: ['Sn1'] } })), (error) => error instanceof ScoreRefusal && /D2 was picked for stage 2 and has no run of it on the baseline/.test(error.message));
});

test('a reused baseline: its own runs count in stage 1, it gets no stage-2 runs, and the report names both Claude Code versions', () => {
  const finds = (side, at, run) => !(side === 'candidate' && at <= 2 && run % 2 === 1);
  const first = scoreEval(stagedEval({ finds, reused: true }));
  const d3 = first.defects.find((defect) => defect.id === 'D3');
  assert.deepEqual([d3.n.baseline, d3.n.candidate], [2, 3]);
  assert.deepEqual(first.stages.picks, [`${CASE}#D1`, `${CASE}#D2`]);
  const after = scoreEval(stagedEval({ finds, reused: true, stage2: { picks: first.stages.picks, nodes: ['Sn1', 'Sn2'] } }));
  assert.deepEqual([after.defects.find((defect) => defect.id === 'D1').n.baseline, after.defects.find((defect) => defect.id === 'D1').n.candidate], [2, 5]);
  const text = verdictMarkdown(after).join('\n');
  assert.match(text, /The baseline's reviews are reused\*\* from `C:\/tmp\/earlier`/);
  assert.match(text, /different Claude Code versions: the baseline on 2\.1\.300, the candidate on 2\.1\.322/);
});

test("a dry run's judging never scores a real eval, nor a judge's a dry run", () => {
  const real = evalOf({ planted: 2, clean: 1, runs: 2, finds: () => true });
  real.judging.manifest.dryRun = true;
  assert.throws(() => scoreEval(real), /the judging is a dry run's, and the eval is real/);
});

test('the first judging sample takes only findings on explicitly clean nodes, keeping the blind prompts (#1614)', () => {
  const evaluation = evalOf({
    runs: 1, planted: 1, clean: 1, finds: () => true, falseOn: () => 1,
    extra: () => [['C1', 'A context with no planted defect.', ['CL.9']]],
  });
  const all = judgingItems(evaluation);
  assert.ok(all.some((item) => item.role === 'other' && item.question === 'real'));
  const sample = judgingItems({ ...evaluation, cleanOnly: true });
  assert.deepEqual(sample.map((item) => item.node), ['K1', 'K1']);
  assert.deepEqual(sample, all.filter((item) => item.role === 'clean'));
});

test('the clean sample gives the same counts and uncertainty as M3 without judging the planted defects (#1614)', () => {
  const run = evalOf({ planted: 3, clean: 2, runs: 3, finds: () => true, falseOn: (side) => side === 'baseline' ? 2 : 1,
    judge: (item) => item.role === 'clean' && item.run === 1 ? { verdict: 'upheld' } : null });
  const full = scoreEval(run).measures.M3;
  for (const item of judgingItems(run)) if (item.role !== 'clean') run.judging.records.delete(item.id);
  assert.throws(() => scoreEval(run), ScoreRefusal);
  const sample = cleanSample(run);
  assert.deepEqual(sample.counts, full.judged);
  assert.deepEqual(sample.refutedShare, full.refutedShare);
  assert.deepEqual(sample.perCleanNode.differenceInterval, full.differenceInterval);
  assert.equal(sample.judged.length, 18);
  assert.ok(sample.judged.every((item) => item.role === 'clean'));
  assert.ok(!('verdict' in sample));
  assert.throws(() => scoreEval(run), ScoreRefusal);
});

test('the sample still needs a complete run, the same pins and every clean ruling, even a tie breaker', () => {
  const run = evalOf({ runs: 1, falseOn: () => 1, judge: (_, number) => ({ verdict: number === 1 ? 'upheld' : 'refuted' }) });
  assert.throws(() => cleanSample({ ...run, records: run.records.slice(1) }), ScoreRefusal);
  assert.throws(() => cleanSample({ ...run, failures: ['pin changed'] }), ScoreRefusal);
  const first = run.judging.records.values().next().value;
  delete first[3];
  assert.throws(() => cleanSample(run), /lack a judge/);
  first[1].promptSha256 = 'another prompt';
  assert.throws(() => cleanSample(run), /another prompt/);
});

test('the clean sample reads an older pass with a guideline left open, and says how many', () => {
  const run = evalOf({ runs: 1, falseOn: () => 1 });
  assert.equal(cleanSample(run).passesLeftOpen, 0);
  const whole = cleanSample(run);
  const leave = (node) => {
    for (const { unit, record } of run.records) if (unit.node === node) Object.assign(record.passes[0], { shape: 'per-guideline', coverage: { findings: 1, marked: false, assessed: 1, covered: true } });
  };
  // A node that is not clean has no part in the rate.
  leave('G1');
  assert.equal(cleanSample(run).passesLeftOpen, 0);
  // One on each side, and their findings still count.
  leave('K1');
  const sample = cleanSample(run);
  assert.equal(sample.passesLeftOpen, 2);
  assert.deepEqual(sample.counts, whole.counts);
  assert.throws(() => scoreEval(run), ScoreRefusal);
});

test('no findings gives an unknown refuted share, distinct from zero', () => {
  const sample = cleanSample(evalOf({ runs: 1, falseOn: () => 0 }));
  assert.deepEqual(sample.refutedShare, { baseline: null, candidate: null });
  assert.equal(sample.counts.baseline.findings, 0);
});

test('the sample refuses staged runs and runs without a clean node', () => {
  const staged = evalOf();
  staged.manifest.pins.stage2Runs = 2;
  assert.throws(() => cleanSample(staged), /one-stage/);
  assert.throws(() => cleanSample(evalOf({ clean: 0 })), /no clean nodes/);
});
