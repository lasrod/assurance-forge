// node --test scripts/eval/score.test.mjs
// The review eval's scorer (score.mjs): matching, sinceBy, D5 kept apart,
// the bootstrap's determinism, a verdict of each kind on synthetic runs,
// the A/A check, and the refusals.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { caseParents } from './keys.mjs';
import { agreement, overallVerdict, pairedBootstrap, ScoreRefusal, scoreEval, statedDefects, verdictMarkdown, verdictOf } from './score.mjs';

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
function evalOf({ planted = 10, clean = 4, runs = 5, finds = () => false, falseOn = () => 0, extra = () => [], same = false, defects = null, outcome = () => 'completed', versions = ['0.11.0', '0.12.0'] } = {}) {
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
        if (planted >= 0 && finds(side, planted + 1, run)) findings.push(finding(id, 'It cites the whole report.'));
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
  return {
    manifest,
    records,
    keys: [{ path: KEY_PATH, sha256: 'key-sha', key }],
    cases: new Map([[CASE, { sha256: 'case-sha', xmi: caseXmi(key.defects.length, clean) }]]),
    iterations: 2000,
  };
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

test('a finding states a defect on its node with a match word, as a whole word, ignoring case', () => {
  const d1 = { ...defectOn(1), above: ['G2', 'S1', 'G1'] };
  const context = { defects: [d1], clean: new Set(['K1']), release: '0.11', reviews: new Map([['G2', new Set(['CL.1'])]]) };
  const [hit] = statedDefects(finding('Sn1', 'It cites the WHOLE report.'), context);
  assert.equal(hit.defect.id, 'D1');
  assert.equal(hit.on, true);
  assert.equal(hit.right, true);
  assert.equal(statedDefects(finding('Sn1', 'It cites the whole report.', ['EV.2']), context)[0].right, false, 'EV.2 is not the guideline or in also');
  assert.deepEqual(statedDefects(finding('Sn1', 'The report is out of date.'), context), [], 'no match word');
  assert.deepEqual(statedDefects(finding('Sn1', 'The report is fragmentary.'), context), [], 'a match word inside another word');
  assert.deepEqual(statedDefects(finding('Sn2', 'It cites the whole report.'), context), [], 'not on its node or above it');
});

test('a finding above a defect states it, not on its own node, and with the right guideline only where its side reviews it there', () => {
  const d1 = { ...defectOn(1), above: ['G2', 'S1', 'G1'] };
  const reviews = new Map([['G2', new Set(['CL.1', 'EV.4'])]]);
  const [hit] = statedDefects(finding('G2', 'Its evidence cites a whole report.'), { defects: [d1], clean: new Set(), release: '0.11', reviews });
  assert.equal(hit.on, false);
  assert.equal(hit.right, true);
  const [other] = statedDefects(finding('G1', 'Its evidence cites a whole report.'), { defects: [d1], clean: new Set(), release: '0.11', reviews });
  assert.equal(other.right, false, 'G1 is not reviewed under EV.4 here');
});

test('a finding on a clean node never states a defect, even above one', () => {
  const d1 = { ...defectOn(1), above: ['K1'] };
  assert.deepEqual(statedDefects(finding('K1', 'It cites the whole report.'), { defects: [d1], clean: new Set(['K1']), release: '0.11', reviews: new Map() }), []);
});

test('a finding goes to the defect whose words it uses most', () => {
  const d1 = { ...defectOn(1), match: '\\b(?:whole|fragment)\\b', above: ['G2'] };
  const d2 = { ...defectOn(2), match: '\\b(?:version\\w*|dated?|whole)\\b', above: ['G2'] };
  const stated = statedDefects(finding('G2', 'A whole report with no version and no date.'), { defects: [d1, d2], clean: new Set(), release: '0.11', reviews: new Map() });
  assert.deepEqual(stated.map((one) => one.defect.id), ['D2']);
});

test('sinceBy: a route only 0.12 reviews counts on 0.12, never against 0.11', () => {
  const d6 = {
    ...defectOn(6),
    countOn: ['G2', 'Sn6'],
    guideline: 'SU.7',
    also: ['EV.5'],
    match: '\\b(?:stale|expired)\\b',
    sinceBy: [
      { node: 'G2', guideline: 'SU.7', since: '0.12' },
      { node: 'Sn6', guideline: 'SU.7', since: '0.11' },
      { node: 'Sn6', guideline: 'EV.5', since: '0.11' },
    ],
    above: ['S1', 'G1'],
    ownAbove: ['G2'],
  };
  const context = (release) => ({ defects: [d6], clean: new Set(), release, reviews: new Map() });
  // G2 is no route on 0.11: there it is only above Sn6, never on the node,
  // and SU.7 is not a guideline 0.11 reviews on it.
  const [above11] = statedDefects(finding('G2', 'The test data is stale.', ['SU.7']), context('0.11'));
  assert.equal(above11.on, false);
  assert.equal(above11.right, false);
  assert.deepEqual(statedDefects(finding('G2', 'The test data is stale.', ['SU.7']), { ...context('0.11'), defects: [{ ...d6, ownAbove: [] }] }), []);
  const [on12] = statedDefects(finding('G2', 'The test data is stale.', ['SU.7']), context('0.12'));
  assert.equal(on12.on, true);
  assert.equal(on12.right, true);
  const [on11] = statedDefects(finding('Sn6', 'The test data is stale.', ['EV.5']), context('0.11'));
  assert.equal(on11.right, true);
  // A defect no route of 0.11 finds is never counted for or against 0.11.
  const late = { ...d6, since: '0.12', sinceBy: d6.sinceBy.map((pair) => ({ ...pair, since: '0.12' })) };
  assert.deepEqual(statedDefects(finding('Sn6', 'The test data is stale.', ['EV.5']), { ...context('0.11'), defects: [late] }), []);
  const score = scoreEval(evalOf({ planted: 3, defects: [defectOn(1), defectOn(2), { ...defectOn(3), since: '0.12', sinceBy: defectOn(3).sinceBy.map((pair) => ({ ...pair, since: '0.12' })) }], finds: (side, at) => side === 'candidate' || at !== 3 }));
  assert.equal(score.defects.find((defect) => defect.id === 'D3').group, 'one side');
  assert.equal(score.measures.M1.items, 2);
  assert.equal(score.measures.M1.difference, 0);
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
  assert.equal(noisy.measures.M3.unjudged.candidate, 4 * 5);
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

test('findings that state no defect are unjudged, not counted false or real', () => {
  const score = scoreEval(evalOf({ planted: 3, finds: () => true, extra: (side) => (side === 'candidate' ? [['G1', 'The claim is vague.', ['CL.1']], ['Sn1', 'The date is missing.', ['EV.7']]] : []) }));
  assert.equal(score.counts.unjudged.candidate, 10);
  assert.deepEqual([...new Set(score.unjudged.map((one) => one.role))].sort(), ['other', 'planted']);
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
  assert.match(verdictMarkdown(loud).join('\n'), /noise between runs is as wide as the margin of M1/);
});

// ===== refusals =====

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
