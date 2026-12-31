// node --test scripts/eval/judging.test.mjs
// The review eval's judging (judging.mjs, judge-findings.mjs,
// spot-check.mjs): what a judge is given and may answer, when a record
// counts, the judges' ruling with the third breaking a tie, resuming, and
// the spot-check pack.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { failedPasses } from './eval-lib.mjs';
import { judgeBatch, judgingManifest, loadEval, manifestDifference, parseJudgeArguments, readJudging } from './judge-findings.mjs';
import { batchAnswers, batchesOf, batchPrompt, caseOutline, findingPrompt, inNightlyWindow, isOpus, itemId, judgeAnswer, judgeRecord, judgeSystem, majorityOf, pendingJobs, recordProblem, ruling } from './judging.mjs';
import { spotCheckHtml, spotCheckIndex, spotCheckPicks } from './spot-check.mjs';

const item = { id: 'abc', question: 'defect', shortlist: ['D1', 'D2'], promptSha256: 'P' };
const pin = { model: 'claude-opus-5-5', systemSha256: 'S', catalogueSha256: 'C' };
const record = (judge, answer, fields = {}) => ({ item: 'abc', judge, outcome: 'judged', promptSha256: 'P', systemSha256: 'S', catalogueSha256: 'C', model: 'claude-opus-5-5', billingSource: 'none', answer, ...fields });
const d1 = { defect: 'D1', verdict: null, confidence: 'high', reason: 'r' };
const d2 = { ...d1, defect: 'D2' };
const none = (verdict, confidence = 'high') => ({ defect: 'none', verdict, confidence, reason: 'r' });

test('an answer names a shortlisted defect or none, with a verdict only for none', () => {
  assert.deepEqual(judgeAnswer('Here: {"defect":"D2","verdict":"upheld","confidence":"high","reason":"x"}', item), { defect: 'D2', verdict: null, confidence: 'high', reason: 'x' });
  assert.deepEqual(judgeAnswer('{"defect":"none","verdict":"refuted","confidence":"low","reason":"x"}', item), { defect: 'none', verdict: 'refuted', confidence: 'low', reason: 'x' });
  assert.equal(judgeAnswer('{"defect":"D3","verdict":null,"confidence":"high"}', item), null, 'not shortlisted');
  assert.equal(judgeAnswer('{"defect":"none","verdict":null,"confidence":"high"}', item), null, 'none needs a verdict');
  assert.equal(judgeAnswer('{"defect":"D1","verdict":null,"confidence":"very"}', item), null, 'a confidence of the two');
  assert.equal(judgeAnswer('no JSON', item), null);
  assert.equal(judgeAnswer('{"defect":"D1","verdict":null,"confidence":"high"}', { ...item, shortlist: [], question: 'real' }), null, 'with nothing listed, only none');
});

test('a record counts only for its item, judge, prompt, system prompt, Opus model and the plan', () => {
  assert.equal(recordProblem(record(1, d1), item, 1, pin), null);
  assert.match(recordProblem(record(1, d1), item, 2, pin), /another item's or judge's/);
  assert.match(recordProblem(record(1, d1, { promptSha256: 'Q' }), item, 1, pin), /another prompt/);
  assert.match(recordProblem(record(1, d1, { systemSha256: 'T' }), item, 1, pin), /another system prompt/);
  assert.match(recordProblem(record(1, d1, { model: 'claude-sonnet-5-5' }), item, 1, { ...pin, model: 'claude-sonnet-5-5' }), /judged on claude-sonnet-5-5/);
  assert.match(recordProblem(record(1, d1, { billingSource: 'ANTHROPIC_API_KEY' }), item, 1, pin), /billed/);
  assert.match(recordProblem(record(1, null, { outcome: 'no-judgement', reason: 'timed out' }), item, 1, pin), /no judgement \(timed out\)/);
  assert.match(recordProblem(record(1, { ...d1, defect: 'D9' }), item, 1, pin), /not in the form asked/);
  assert.equal(isOpus('claude-opus-5-5'), true);
  assert.equal(isOpus('claude-opus'), false, 'an alias');
  assert.equal(isOpus('claude-sonnet-5-5'), false);
});

test('the ruling: judges 1 and 2 agreed on a defect, or on none and a verdict', () => {
  const both = ruling(item, { 1: record(1, d1), 2: record(2, d1) }, pin);
  assert.deepEqual([both.state, both.defect, both.answers.length], ['agreed', 'D1', 2]);
  const nothing = ruling(item, { 1: record(1, none('refuted')), 2: record(2, none('refuted', 'low')) }, pin);
  assert.deepEqual([nothing.state, nothing.defect, nothing.verdict, nothing.lowConfidence], ['agreed', null, 'refuted', true]);
  assert.equal(ruling(item, { 1: record(1, d1), 2: record(2, d1), 3: record(3, d2) }, pin).defect, 'D1', 'a third record where they agree changes nothing');
  assert.equal(ruling(item, { 1: record(1, d1) }, pin).state, 'missing');
  assert.equal(ruling(item, undefined, pin).state, 'missing');
  assert.equal(ruling(item, { 1: record(1, d1), 2: record(2, d1, { promptSha256: 'old' }) }, pin).state, 'damaged');
});

test('the ruling: a split goes to the third judge, and the majority of three is the ruling', () => {
  const settled = ruling(item, { 1: record(1, d1), 2: record(2, none('upheld')), 3: record(3, d1) }, pin);
  assert.deepEqual([settled.state, settled.on, settled.defect, settled.verdict, settled.answers.length], ['settled', 'defect', 'D1', null, 3]);
  const toNone = ruling(item, { 1: record(1, d1), 2: record(2, none('refuted')), 3: record(3, none('refuted', 'low')) }, pin);
  assert.deepEqual([toNone.state, toNone.defect, toNone.verdict, toNone.lowConfidence], ['settled', null, 'refuted', true]);
  const verdict = ruling(item, { 1: record(1, none('upheld')), 2: record(2, none('refuted')), 3: record(3, none('refuted')) }, pin);
  assert.deepEqual([verdict.state, verdict.on, verdict.defect, verdict.verdict], ['settled', 'verdict', null, 'refuted']);
  // A defect named by two of three wins even where the third says none.
  assert.equal(ruling(item, { 1: record(1, none('upheld')), 2: record(2, d2), 3: record(3, d2) }, pin).defect, 'D2');
  // All three differ on the defect: unresolved, never found.
  const apart = ruling(item, { 1: record(1, d1), 2: record(2, d2), 3: record(3, none('upheld')) }, pin);
  assert.deepEqual([apart.state, apart.on, apart.defect], ['unresolved', 'defect', undefined]);
  // None by two, but they differ on upheld or refuted: unresolved.
  assert.equal(ruling(item, { 1: record(1, d1), 2: record(2, none('upheld')), 3: record(3, none('refuted')) }, pin).state, 'unresolved');
  // A split without its third record, or with a bad one, is no ruling.
  const missing = ruling(item, { 1: record(1, d1), 2: record(2, d2) }, pin);
  assert.deepEqual([missing.state, missing.why], ['missing', 'judge 3 has no record: judges 1 and 2 split']);
  assert.match(ruling(item, { 1: record(1, d1), 2: record(2, d2), 3: record(3, d1, { model: 'claude-sonnet-5-5' }) }, pin).why, /judge 3: judged on claude-sonnet-5-5/);
  assert.equal(ruling(item, { 1: record(1, d1), 2: record(2, d2), 3: record(2, d1) }, pin).state, 'damaged', "judge 2's record filed as the third's");
  assert.equal(majorityOf([d1, d2, none('upheld')]), null);
});

test('resuming: a finding judged on the same inputs is never judged again; one whose inputs changed is', () => {
  const items = [item, { ...item, id: 'def' }];
  const held = { abc: { 1: record(1, d1), 2: record(2, d1) }, def: { 1: { ...record(1, d1), item: 'def', promptSha256: 'old' } } };
  const jobs = pendingJobs(items, (id, judge) => held[id]?.[judge], pin);
  assert.deepEqual(jobs.map(({ item: one, judge }) => `${one.id}/${judge}`), ['def/1', 'def/2']);
  assert.equal(pendingJobs(items, () => undefined, { ...pin, model: 'claude-opus-6' }).length, 4);
  // The third judge is a job only once judges 1 and 2 both judged a split.
  const split = { abc: { 1: record(1, d1), 2: record(2, d2) }, def: { 1: { ...record(1, d1), item: 'def' } } };
  assert.deepEqual(pendingJobs(items, (id, judge) => split[id]?.[judge], pin).map(({ item: one, judge }) => `${one.id}/${judge}`), ['abc/3', 'def/2']);
  split.abc[3] = record(3, d1);
  assert.deepEqual(pendingJobs([item], (id, judge) => split[id]?.[judge], pin), [], 'never judged again');
  const agreed = { abc: { 1: record(1, d1), 2: record(2, d1) } };
  assert.deepEqual(pendingJobs([item], (id, judge) => agreed[id]?.[judge], pin), [], 'no third where they agree');
});

test('a record of a session that gave no answer in the form asked is no judgement', () => {
  const summary = { model: 'claude-opus-5-5', claudeCodeVersion: '2.1.322', billingSource: 'none', turns: 1, costUsd: 0.01 };
  const kept = judgeRecord({ item, judge: 1, pin, catalogueVersion: '0.12.0', summary, ran: { exitCode: 0, timedOut: false, seconds: 3 }, answer: null, text: 'I think D1.' });
  assert.deepEqual([kept.outcome, kept.reason, kept.answer, kept.text], ['no-judgement', 'no answer in the form asked', null, 'I think D1.']);
  assert.equal(judgeRecord({ item, judge: 1, pin, catalogueVersion: '0.12.0', summary, ran: { exitCode: null, timedOut: true }, answer: null, text: '' }).reason, 'timed out');
  const judged = judgeRecord({ item, judge: 2, pin, catalogueVersion: '0.12.0', summary, ran: { exitCode: 0, timedOut: false }, answer: d1, text: '' });
  assert.equal(recordProblem(judged, item, 2, pin), null);
});

const XMI = [
  '<argumentElement xmi:type="sacm:Claim" xmi:id="G1"><description><content><value content="Top claim"/></content></description></argumentElement>',
  '<argumentElement xmi:type="sacm:Claim" xmi:id="G2"><description><content><value content="Sub claim"/></content></description></argumentElement>',
  '<argumentElement xmi:type="sacm:Claim" xmi:id="G3"><description><content><value content="Other claim"/></content></description></argumentElement>',
  '<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"/>',
  '<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"/>',
  '<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"/>',
  '<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" reasoning="S1" source="G2 G3" target="G1"/>',
  '<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G2"/>',
  '<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"/>',
].join('\n');

test('the case outline: a tree, the focus marked, and its neighbourhood alone when asked', () => {
  const whole = caseOutline(XMI, { focus: 'G2' });
  assert.match(whole, /^- G1 \(Goal\): Top claim\n {2}- \(in context of\) C1 \(Context\)/);
  assert.match(whole, / {4}- G2 \(Goal\): Sub claim {2}<== the finding is on this node\n {6}- Sn1 \(Solution\)/);
  assert.match(whole, /G3/);
  const near = caseOutline(XMI, { focus: 'Sn1', near: 1 });
  assert.doesNotMatch(near, /G3/, 'a sibling branch is left out');
  assert.match(near, /C1/, 'the context of a node kept stays');
});

test("a judge's prompt says nothing of side, run, id or the guidelines the finding cites", () => {
  const prompt = findingPrompt({ outline: '- G1 (Goal): x', node: 'G1', kind: 'Goal', shortlist: [{ id: 'D1', say: 'Say.', guideline: 'EV.1', countOn: ['G1'] }], problem: 'P.', repair: null, titles: new Map([['EV.1', 'Title']]) });
  assert.match(prompt, /- D1: Say\.\n {2}Its guideline: EV\.1 \(Title\)\. Its nodes: G1\./);
  assert.match(prompt, /Repair: \(none given\)/);
  const system = judgeSystem(Buffer.from(JSON.stringify({ sccg_version: '0.12.0', guidelines: [{ id: 'EV.1', title: 'Title', statement: 'S', examples: {} }] })));
  assert.equal(system.catalogueVersion, '0.12.0');
  assert.match(system.prompt, /### EV\.1 Title/);
  assert.equal(itemId('runs/a/baseline/run1', 'p', 'F1'), itemId('runs/a/baseline/run1', 'p', 'F1'));
  assert.notEqual(itemId('runs/a/baseline/run1', 'p', 'F1'), itemId('runs/a/candidate/run1', 'p', 'F1'));
});

test('no judge starts between 01:30 and 03:00', () => {
  const at = (hours, minutes) => new Date(2026, 11, 19, hours, minutes);
  assert.equal(inNightlyWindow(at(1, 29)), false);
  assert.equal(inNightlyWindow(at(1, 30)), true);
  assert.equal(inNightlyWindow(at(2, 59)), true);
  assert.equal(inNightlyWindow(at(3, 0)), false);
});

test('the arguments: an Opus model by its full id, and an output folder', () => {
  assert.equal(parseJudgeArguments(['out', '--model', 'claude-opus-5-5']).concurrency, 2);
  assert.deepEqual(parseJudgeArguments(['out', '--model', 'claude-opus-5-5', '--cases', 'a,b', '--estimate']).cases, ['a', 'b']);
  assert.throws(() => parseJudgeArguments(['out', '--model', 'opus']), /Opus model by its full id/);
  assert.throws(() => parseJudgeArguments(['out', '--model', 'claude-sonnet-5-5']), /Opus/);
  assert.throws(() => parseJudgeArguments(['--model', 'claude-opus-5-5']), /no output folder/);
});

test('a later start with another model, system prompt or catalogue is refused', () => {
  const system = { sha256: 'S', catalogueSha256: 'C', catalogueVersion: '0.12.0' };
  const pinned = judgingManifest({ model: 'claude-opus-5-5', system, claudeCode: 'x' });
  assert.equal(manifestDifference(pinned, judgingManifest({ model: 'claude-opus-5-5', system, claudeCode: 'y' })), null);
  assert.match(manifestDifference(pinned, judgingManifest({ model: 'claude-opus-6', system, claudeCode: 'x' })), /pins model/);
  assert.match(manifestDifference(pinned, judgingManifest({ model: 'claude-opus-5-5', system: { ...system, sha256: 'T' }, claudeCode: 'x' })), /pins systemSha256/);
  assert.match(manifestDifference({ ...pinned, version: 0 }, pinned), /damaged/);
});

test('the judges read an output only with the keys and frozen cases its manifest pins, and treats a damaged judge record as unjudged', () => {
  const root = mkdtempSync(join(tmpdir(), 'judging-test-'));
  try {
    const out = join(root, 'out');
    mkdirSync(join(out, 'cases', 'x'), { recursive: true });
    mkdirSync(join(root, 'repo'));
    writeFileSync(join(root, 'repo', 'k.json'), '{"case":"c/x.sacm.xmi","defects":[]}');
    writeFileSync(join(out, 'cases', 'x', 'x.sacm.xmi'), XMI);
    const manifest = { units: [], cases: [{ path: 'c/x.sacm.xmi', copy: 'cases/x', sha256: 'wrong' }], keys: [{ case: 'c/x.sacm.xmi', path: 'k.json', sha256: 'wrong' }] };
    writeFileSync(join(out, 'manifest.json'), JSON.stringify(manifest));
    assert.throws(() => loadEval(out, join(root, 'repo')), /k\.json is not the key the manifest pins/);
    assert.equal(readJudging(out), null);
    mkdirSync(join(out, 'judging', 'findings'), { recursive: true });
    writeFileSync(join(out, 'judging', 'manifest.json'), '{"format":1}');
    writeFileSync(join(out, 'judging', 'findings', 'abc.judge1.json'), '{ cut sho');
    writeFileSync(join(out, 'judging', 'findings', 'abc.judge2.json'), JSON.stringify(record(2, d1)));
    const judging = readJudging(out);
    assert.deepEqual(Object.keys(judging.records.get('abc')), ['2']);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

// ===== the spot check =====

const entry = (n, fields = {}) => ({ item: `i${n}`, side: n % 2 ? 'baseline' : 'candidate', case: 'c/x.sacm.xmi', run: 1, node: 'G2', identifier: 'G2', pass: 'p', id: `F${n}`, problem: `Problem <${n}>`, repair: null, shortlist: ['D1'], state: 'agreed', splitOn: null, defect: 'D1', verdict: null, lowConfidence: false, answers: [d1, d1], ...fields });

test('the pack: a sample of the tie-broken rulings, the lost defects, the unsure rulings and random ones, 10 to 15 in all', () => {
  const tieBroken = Array.from({ length: 10 }, (_, n) => entry(50 + n, n % 2 ? { state: 'settled', splitOn: 'defect', answers: [d1, none('upheld'), d1] } : { state: 'unresolved', splitOn: 'verdict', defect: null, answers: [none('upheld'), none('refuted'), d1] }));
  const judged = [...Array.from({ length: 40 }, (_, n) => entry(n)), ...tieBroken, entry(42, { lowConfidence: true }), entry(43, { side: 'baseline', defect: 'D3' })];
  const score = { judged, flips: [{ flip: 'lost', case: 'c/x.sacm.xmi', id: 'D3' }] };
  const picks = spotCheckPicks(score, { seed: 7 });
  assert.equal(picks.length, 12, 'twelve in all, not every split');
  const broken = picks.filter(({ reason }) => /^Judges 1 and 2 split/.test(reason));
  assert.equal(broken.length, 4, 'a sample of the tie-broken');
  assert.ok(broken.every(({ entry: one }) => one.state === 'settled' || one.state === 'unresolved'));
  assert.ok(picks.some(({ entry: one }) => one.state === 'unresolved'));
  assert.ok(picks.some(({ entry: one, reason }) => one.item === 'i43' && /stopped finding D3/.test(reason)));
  assert.ok(picks.some(({ entry: one, reason }) => one.item === 'i42' && /unsure/.test(reason)));
  assert.equal(new Set(picks.map(({ entry: one }) => one.item)).size, picks.length, 'no item twice');
  assert.deepEqual(spotCheckPicks(score, { seed: 7 }), picks, 'the same seed, the same pack');
  // The page's reason for it names no side; the index's does.
  const lost = picks.find(({ entry: one }) => one.item === 'i43');
  const page = spotCheckHtml({ picks: [lost], cases: new Map([['c/x.sacm.xmi', { xmi: XMI }]]), keys: new Map([['c/x.sacm.xmi', { defects: [] }]]), title: 'T' });
  assert.doesNotMatch(page, /new version|old one|baseline|candidate/);
  assert.match(spotCheckIndex([lost])[0].reason, /new version stopped finding D3/);
  // A lost defect's is always the old version's, so it reads as those drawn at random do.
  assert.ok(picks.filter(({ reason }) => reason === 'Drawn at random.').every(({ shown }) => shown === lost.shown));
  // The order tells no side (#1902): those drawn at random do not alternate
  // from the baseline in every pack, nor do the kinds come in one order.
  const packs = Array.from({ length: 20 }, (_, seed) => spotCheckPicks(score, { seed }));
  const alternates = (pack) => pack.filter(({ reason }) => reason === 'Drawn at random.').every(({ entry: one }, at) => one.side === (at % 2 ? 'candidate' : 'baseline'));
  assert.ok(packs.filter(alternates).length < 10);
  assert.ok(new Set(packs.map((pack) => pack.findIndex(({ reason }) => reason === 'Drawn at random.'))).size > 1);
  const sides = picks.filter(({ reason }) => reason === 'Drawn at random.').map(({ entry: one }) => one.side);
  assert.ok(sides.includes('baseline') && sides.includes('candidate'));
});

test('the page shows each item with its tree and every answer, escaped, and names no side', () => {
  const picks = [{ reason: 'Drawn at random.', entry: entry(1) }];
  const html = spotCheckHtml({ picks, cases: new Map([['c/x.sacm.xmi', { xmi: XMI }]]), keys: new Map([['c/x.sacm.xmi', { defects: [{ id: 'D1', say: 'The say.', guideline: 'EV.1', countOn: ['G2'] }] }]]), title: 'T' });
  assert.match(html, /^<!DOCTYPE html>/);
  assert.match(html, /Problem &lt;1&gt;/);
  assert.match(html, /G2 \(Goal\): Sub claim {2}&lt;== the finding is on this node/);
  assert.match(html, /<b>D1<\/b> \(EV\.1, on G2\): The say\./);
  assert.match(html, /Judge 2: D1 \(high\)/);
  assert.doesNotMatch(html, /baseline|candidate|<script/);
  assert.deepEqual(spotCheckIndex(picks)[0].side, 'baseline');
  // An unresolved ruling is no tie the third judge broke (#1902).
  const of = (...states) => spotCheckHtml({ picks: states.map((state, n) => ({ reason: 'Drawn at random.', entry: entry(n, { state }) })), cases: new Map([['c/x.sacm.xmi', { xmi: XMI }]]), keys: new Map([['c/x.sacm.xmi', { defects: [] }]]), title: 'T' });
  assert.match(of('settled', 'settled', 'unresolved', 'agreed'), /4 item\(s\): 2 where the third judge broke a tie, 1 where the three have no majority, 1 where judges 1 and 2 agreed/);
});

// ===== batched judging (19 December 2026, "a cheaper deciding eval") =====

const batchItem = (id, fields = {}) => ({
  id,
  unitDir: 'runs/c/G2/candidate/run3',
  node: 'G2',
  question: 'defect',
  shortlist: ['D1'],
  promptSha256: `P-${id}`,
  ask: { outline: '- G1 (Goal): Top\n  - G2 (Goal): Sub  <== the finding is on this node', kind: 'Goal', shortlist: [{ id: 'D1', say: 'Say one.', guideline: 'CL.5', countOn: ['G2'] }], problem: `Problem of ${id}.`, repair: null },
  ...fields,
});
const ruled = (finding, answer) => ({ finding, ...answer });

test('a batch prompt: the case once, each finding labelled by its place, and nothing of side, run, id or the guidelines cited', () => {
  const items = [batchItem('aaa'), batchItem('bbb', { question: 'real', shortlist: [], ask: { ...batchItem('bbb').ask, shortlist: [], repair: 'Fix it.' } })];
  const prompt = batchPrompt(items, { titles: new Map([['CL.5', 'Bounded qualifiers']]) });
  assert.equal(prompt.split('<== the finding is on this node').length, 2, 'the case once');
  assert.match(prompt, /- D1: Say one\.\n {2}Its guideline: CL\.5 \(Bounded qualifiers\)/);
  assert.match(prompt, /### F1\nIt may name: D1, or "none"\.\nProblem: Problem of aaa\.\nRepair: \(none given\)/);
  assert.match(prompt, /### F2\nNo defect is listed for it: answer "none", with a verdict\.\nProblem: Problem of bbb\.\nRepair: Fix it\./);
  assert.match(prompt, /one ruling for each of F1, F2\.$/);
  for (const hidden of ['candidate', 'run3', 'aaa', 'bbb', 'runs/']) assert.equal(prompt.replaceAll('Problem of aaa', '').replaceAll('Problem of bbb', '').includes(hidden), false, `${hidden} is not in the prompt`);
  assert.throws(() => batchPrompt([batchItem('a'), batchItem('b', { unitDir: 'runs/c/G2/baseline/run1' })]), /one unit's findings/);
  const system = judgeSystem(Buffer.from(JSON.stringify({ sccg_version: '0.12.0', guidelines: [] })), { mode: 'batched' });
  assert.notEqual(system.sha256, judgeSystem(Buffer.from(JSON.stringify({ sccg_version: '0.12.0', guidelines: [] }))).sha256, 'the mode is in the system prompt, so in its pin');
  assert.match(system.prompt, /Judge each finding on its own/);
  assert.throws(() => judgeSystem(Buffer.from('{}'), { mode: 'grouped' }), /mode is one of/);
});

test('a batch answer is read per finding; a malformed one gives no ruling at all', () => {
  const items = [batchItem('aaa'), batchItem('bbb')];
  const whole = batchAnswers(JSON.stringify({ rulings: [ruled('F2', none('refuted')), ruled('F1', d1)] }), items);
  assert.equal(whole.malformed, null);
  assert.deepEqual([whole.answers.get('aaa').defect, whole.answers.get('bbb').verdict, whole.failed], ['D1', 'refuted', []]);
  const partial = batchAnswers(JSON.stringify({ rulings: [ruled('F1', d1), ruled('F2', { ...d1, defect: 'D7' })] }), items);
  assert.deepEqual([[...partial.answers.keys()], partial.failed], [['aaa'], ['bbb']], 'a ruling not in the form asked is failed, the other kept');
  assert.deepEqual(batchAnswers(JSON.stringify({ rulings: [ruled('F1', d1)] }), items).failed, ['bbb'], 'a finding with no ruling');
  for (const [text, why] of [
    ['no JSON here', /no JSON object/],
    ['{"rulings": {"F1": 1}}', /no rulings list/],
    [JSON.stringify({ rulings: [ruled('F1', d1), ruled('F1', d1), ruled('F2', d1)] }), /F1 ruled twice/],
    [JSON.stringify({ rulings: [ruled('F1', d1), ruled('F3', d1)] }), /not a finding of the batch/],
  ]) {
    const read = batchAnswers(text, items);
    assert.match(read.malformed, why);
    assert.equal(read.answers.size, 0);
    assert.deepEqual(read.failed, ['aaa', 'bbb']);
  }
});

test('batches: one per judge and unit, never two units or two judges in one', () => {
  const a = batchItem('a');
  const b = batchItem('b');
  const c = batchItem('c', { unitDir: 'runs/c/G2/baseline/run1' });
  const batches = batchesOf([{ item: a, judge: 1 }, { item: b, judge: 1 }, { item: a, judge: 2 }, { item: c, judge: 1 }]);
  assert.deepEqual(batches.map((batch) => `${batch.judge}:${batch.unitDir}:${batch.items.map((one) => one.id).join('')}`), ['1:runs/c/G2/candidate/run3:ab', '2:runs/c/G2/candidate/run3:a', '1:runs/c/G2/baseline/run1:c']);
});

const session = (text, ran = {}) => ({ ran: { exitCode: 0, timedOut: false, spawnError: null, seconds: 8, ...ran }, summary: { model: 'claude-opus-5-5', claudeCodeVersion: '2.1.322', billingSource: 'none', turns: 1, costUsd: 0.08, final: { result: text } }, text, stopped: null });
const batchPin = { model: 'claude-opus-5-5', systemSha256: 'S', catalogueSha256: 'C' };

test('a batch fails closed: a partial answer is asked again once for what it left, then recorded as no judgement', async () => {
  const items = [batchItem('aaa'), batchItem('bbb'), batchItem('ccc')];
  const asked = [];
  const answers = [
    // F2 ruled out of the form asked, F3 not at all.
    JSON.stringify({ rulings: [ruled('F1', d1), ruled('F2', { ...d1, defect: 'D9' })] }),
    // The retry holds bbb as F1 and ccc as F2; still nothing in the form asked for ccc.
    JSON.stringify({ rulings: [ruled('F1', none('upheld')), ruled('F2', { defect: 'D1', confidence: 'certain' })] }),
  ];
  const judged = await judgeBatch({ batch: { judge: 2, unitDir: items[0].unitDir, items }, pin: batchPin, catalogueVersion: '0.12.0', prompt: (left) => left.map((one) => one.id).join(','), ask: async (left) => (asked.push(left.map((one) => one.id).join(',')), session(answers.shift())) });
  assert.deepEqual(asked, ['aaa,bbb,ccc', 'bbb,ccc'], 'asked again once, for the findings left alone');
  assert.equal(judged.sessions, 2);
  const [a, b, c] = judged.records;
  assert.equal(recordProblem(a, items[0], 2, batchPin), null);
  assert.equal(recordProblem(b, items[1], 2, batchPin), null);
  assert.deepEqual([b.answer.verdict, b.batch.attempt, b.batch.label, b.batch.size], ['upheld', 2, 'F1', 2]);
  assert.equal(c.outcome, 'no-judgement');
  assert.match(c.reason, /no ruling in the form asked for it, after 1 retry/);
  assert.match(recordProblem(c, items[2], 2, batchPin), /no judgement/, 'the score fails closed on it');
  assert.equal(a.notionalCostUsd, 0.08 / 3, "each finding holds its share of the batch's session");
  assert.equal(a.batch.notionalCostUsd, 0.08);
  assert.equal(a.promptSha256, 'P-aaa', "a record holds its own question's hash, as the scorer reads it");
});

test('a malformed batch answer is asked again whole, and never read in part', async () => {
  const items = [batchItem('aaa'), batchItem('bbb')];
  const answers = [JSON.stringify({ rulings: [ruled('F1', d1), ruled('F1', d1)] }), 'Sorry, no JSON.'];
  const judged = await judgeBatch({ batch: { judge: 1, unitDir: items[0].unitDir, items }, pin: batchPin, catalogueVersion: '0.12.0', prompt: () => 'p', ask: async () => session(answers.shift()) });
  assert.equal(judged.sessions, 2);
  for (const record of judged.records) {
    assert.equal(record.outcome, 'no-judgement');
    assert.match(record.reason, /malformed \(no JSON object\), after 1 retry/);
  }
  const good = await judgeBatch({ batch: { judge: 1, unitDir: items[0].unitDir, items }, pin: batchPin, catalogueVersion: '0.12.0', prompt: () => 'p', ask: async () => session(JSON.stringify({ rulings: [ruled('F1', d1), ruled('F2', none('refuted'))] })) });
  assert.deepEqual([good.sessions, ...good.records.map((record) => record.answer.defect)], [1, 'D1', 'none'], 'a whole answer is asked once');
  const timedOut = await judgeBatch({ batch: { judge: 1, unitDir: items[0].unitDir, items }, pin: batchPin, catalogueVersion: '0.12.0', prompt: () => 'p', ask: async () => session('', { timedOut: true, exitCode: null }) });
  assert.equal(timedOut.records[0].reason, 'timed out', "a session's own failure in its own words");
  const stopped = await judgeBatch({ batch: { judge: 1, unitDir: items[0].unitDir, items }, pin: batchPin, catalogueVersion: '0.12.0', prompt: () => 'p', ask: async () => ({ ...session(JSON.stringify({ rulings: [ruled('F1', d1), ruled('F2', d2)] })), stopped: 'billed an API account' }) });
  assert.deepEqual([stopped.sessions, stopped.records[0].reason], [1, 'stopped: billed an API account'], 'a stopped batch is never asked again, nor read');
});

test('the judging pins its mode: a batched start into a per-finding folder is refused', () => {
  const catalogue = Buffer.from(JSON.stringify({ sccg_version: '0.12.0', guidelines: [] }));
  const per = judgingManifest({ model: 'claude-opus-5-5', system: judgeSystem(catalogue), claudeCode: '2.1.322' });
  const batched = judgingManifest({ model: 'claude-opus-5-5', system: judgeSystem(catalogue, { mode: 'batched' }), claudeCode: '2.1.322' });
  assert.equal(batched.mode, 'batched');
  assert.match(manifestDifference(per, batched), /pins the per-finding mode, and this start asks for batched/);
  assert.equal(manifestDifference(batched, batched), null);
  const { mode: _, ...older } = per;
  assert.equal(manifestDifference(older, per), null, 'a manifest from before the modes is per-finding');
  assert.equal(parseJudgeArguments(['out', '--model', 'claude-opus-5-5', '--batched']).batched, true);
});

test('a record under the right name still has to match its pinned build, run mode, node and passes', () => {
  const out = mkdtempSync(join(tmpdir(), 'judging-test-'));
  try {
    mkdirSync(join(out, 'unit'));
    const unit = { dir: 'unit', side: 'candidate', node: 'G1', case: 'case', run: 1 };
    const build = { sha: 'a'.repeat(40), sccgVersion: '0.12.2' };
    const node = { identifier: 'G1', sacmId: 'goal', passes: [{ id: 'wording' }, { id: 'structure' }] };
    const manifest = { units: [unit], sides: { candidate: build }, pins: { dryRun: false }, plan: [{ side: 'candidate', case: 'case', nodes: [node] }] };
    writeFileSync(join(out, 'manifest.json'), JSON.stringify(manifest));
    // The second pass is yet to arrive. An interruption leaves a valid partial record.
    const record = { ...build, case: 'case', casePath: 'case', node: 'G1', sacmId: 'goal', side: 'candidate', run: 1, dryRun: false, passes: failedPasses(node.passes.slice(0, 1), []) };
    const write = (change) => writeFileSync(join(out, 'unit', 'record.json'), JSON.stringify({ ...record, ...change }));
    write({});
    assert.equal(loadEval(out).records.length, 1);
    for (const change of [
      { sha: 'b'.repeat(40) }, { sccgVersion: '0.11.0' }, { dryRun: true }, { sacmId: 'other' },
      { passes: [...record.passes, ...record.passes] }, { passes: failedPasses([{ id: 'other' }], []) },
    ]) {
      write(change);
      assert.throws(() => loadEval(out), /record\.json.*damaged/, JSON.stringify(change));
    }
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});

test('a missing unit can still arrive, but a damaged evaluation record blocks judging', () => {
  const out = mkdtempSync(join(tmpdir(), 'judging-test-'));
  try {
    mkdirSync(join(out, 'unit'));
    writeFileSync(join(out, 'manifest.json'), JSON.stringify({ units: [{ dir: 'unit', side: 'candidate' }] }));
    assert.deepEqual(loadEval(out).records, []);
    const other = { case: 'case', casePath: 'case', node: 'G2', side: 'baseline', run: 1, dryRun: true, passes: [] };
    for (const damaged of ['{', '{}', JSON.stringify(other)]) {
      writeFileSync(join(out, 'unit', 'record.json'), damaged);
      assert.throws(() => loadEval(out), /unit.*record\.json.*damaged/);
    }
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});

test('the clean sample is opt-in and can be estimated before judging (#1614)', () => {
  const args = ['out', '--model', 'claude-opus-5-5'];
  assert.equal(parseJudgeArguments(args).cleanOnly, false);
  const options = parseJudgeArguments([...args, '--cases', 'a', '--clean-only', '--estimate', '--batched']);
  assert.deepEqual(options.cases, ['a']);
  assert.ok(options.cleanOnly && options.estimate && options.batched);
});
