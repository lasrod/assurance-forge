// node --test scripts/eval/eval-lib.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { mcpClient } from '../lib/claude-session.mjs';
import {
  stageTwoNodes,
  allTreeRows,
  keyedNodes,
  keyedPlan,
  keysChanged,
  recordMismatch,
  reuseProblems,
  reusedFault,
  reusedUnits,
  argumentPins,
  expectedSccg,
  failedPasses,
  folderName,
  mergedPasses,
  MANY_PACKETS,
  onlyDigest,
  isFullModelId,
  parseAgentDefinition,
  parseArguments,
  parseCaseSpec,
  passOutcome,
  cannotJudgeStated,
  RESULT_OUTCOMES,
  passPrompt,
  NO_PACKET_CODES,
  PASS_FIELDS,
  pinDifferences,
  pinFailures,
  catalogueChange,
  sccgMatches,
  planFailures,
  planNodes,
  passesLeftOpen,
  resumeAction,
  earlierAttempts,
  slips,
  RETRIED_OUTCOMES,
  schedule,
  sessionTools,
  unitDone,
  UsageError,
  validRecord,
} from './eval-lib.mjs';

const A = 'aaaaaaa1111';
const B = 'bbbbbbb2222';
const base = ['run', 'out', '--baseline', A, '--candidate', B];

test('the arguments read with their defaults', () => {
  const options = parseArguments([...base, '--model', 'claude-sonnet-5-5']);
  assert.equal(options.stage, 'run');
  assert.equal(options.out, 'out');
  assert.equal(options.baseline, A);
  assert.equal(options.candidate, B);
  assert.deepEqual(options.cases, [{ path: 'testdata/sacm/sacm_example_core_argument.sacm.xmi', nodes: [] }]);
  assert.equal(options.runs, 1);
  assert.equal(options.concurrency, 2);
  assert.equal(options.budgetUsd, 1);
  assert.equal(options.dryRun, false);
});

test('every option reads', () => {
  const options = parseArguments([
    ...base,
    '--cases',
    'a.sacm.xmi#G1+G2,b.sacm.xmi',
    '--runs',
    '5',
    '--model',
    'claude-opus-5-5',
    '--concurrency',
    '1',
    '--budget-usd',
    '0.5',
    '--timeout-minutes',
    '10',
    '--seed',
    '42',
    '--expect-sccg',
    '0.11.0,0.11.0',
    '--claude',
    'claude.exe',
  ]);
  assert.deepEqual(options.cases, [
    { path: 'a.sacm.xmi', nodes: ['G1', 'G2'] },
    { path: 'b.sacm.xmi', nodes: [] },
  ]);
  assert.equal(options.runs, 5);
  assert.equal(options.model, 'claude-opus-5-5');
  assert.equal(options.concurrency, 1);
  assert.equal(options.budgetUsd, 0.5);
  assert.equal(options.timeoutMinutes, 10);
  assert.equal(options.seed, 42);
  assert.deepEqual(options.expectSccg, { baseline: '0.11.0', candidate: '0.11.0' });
  assert.equal(options.claude, 'claude.exe');
});

test('wrong arguments are refused as usage errors', () => {
  const refused = (argv, pattern) => assert.throws(() => parseArguments(argv), (error) => error instanceof UsageError && pattern.test(error.message));
  refused(['go', 'out', '--baseline', A, '--candidate', B], /stage/);
  refused(['run'], /output folder/);
  refused(['run', '--baseline', A], /output folder/);
  refused(['build', 'out', '--candidate', B], /--baseline/);
  refused(['build', 'out', '--baseline', A], /--candidate/);
  refused(['build', 'out', '--baseline', 'main', '--candidate', B], /commit id/);
  refused([...base, '--dry-run', '--runs', '0'], /whole number/);
  refused([...base, '--dry-run', '--runs', '2.5'], /whole number/);
  refused([...base, '--dry-run', '--concurrency', '9'], /at most 4/);
  refused([...base, '--dry-run', '--budget-usd', '0'], /above 0/);
  refused([...base, '--dry-run', '--runs'], /needs a value/);
  refused([...base, '--dry-run', '--frobnicate'], /unknown option/);
  refused([...base, '--dry-run', '--cases', 'a.xmi#'], /names no node/);
  refused([...base, '--dry-run', '--expect-sccg', '0.11.0'], /--expect-sccg/);
});

test('a session runs only on a model named by its full id', () => {
  assert.throws(() => parseArguments(base), /full id/);
  assert.throws(() => parseArguments([...base, '--model', 'sonnet']), /full id/);
  assert.throws(() => parseArguments([...base, '--model', 'claude-sonnet']), /full id/);
  assert.throws(() => parseArguments(['all', 'out', '--baseline', A, '--candidate', B, '--model', 'opus']), /full id/);
  // Every stage pins the model or checks it against the pin: a build and a
  // report name it too. A dry run reaches no model.
  assert.throws(() => parseArguments(['build', 'out', '--baseline', A, '--candidate', B]), /full id/);
  assert.throws(() => parseArguments(['report', 'out', '--baseline', A, '--candidate', B]), /full id/);
  assert.doesNotThrow(() => parseArguments(['build', 'out', '--baseline', A, '--candidate', B, '--model', 'claude-sonnet-5-5']));
  assert.doesNotThrow(() => parseArguments([...base, '--dry-run']));
  assert.ok(isFullModelId('claude-sonnet-5-5'));
  assert.ok(isFullModelId('claude-sonnet-4-5-20250929'));
  assert.ok(!isFullModelId('claude-sonnet-latest'));
  assert.ok(!isFullModelId('sonnet'));
  assert.ok(!isFullModelId(null));
});

test('a case names its nodes after #', () => {
  assert.deepEqual(parseCaseSpec('x/y.sacm.xmi'), { path: 'x/y.sacm.xmi', nodes: [] });
  assert.deepEqual(parseCaseSpec('x/y.sacm.xmi#G1'), { path: 'x/y.sacm.xmi', nodes: ['G1'] });
});

test('the SCCG expected: 0.11 against 0.12, or the baseline twice against itself', () => {
  assert.deepEqual(expectedSccg({ baseline: A, candidate: B, expectSccg: null }), { baseline: '0.11.0', candidate: '0.12.x' });
  assert.deepEqual(expectedSccg({ baseline: A, candidate: A, expectSccg: null }), { baseline: '0.11.0', candidate: '0.11.0' });
  assert.deepEqual(expectedSccg({ baseline: A, candidate: B, expectSccg: { baseline: '1', candidate: '2' } }), { baseline: '1', candidate: '2' });
});

const builds = { baseline: { sccgVersion: '0.11.0' }, candidate: { sccgVersion: '0.12.2' } };
const expected = { baseline: '0.11.0', candidate: '0.12.x' };
const model = 'claude-sonnet-5-5';
const version = '2.1.322 (Claude Code)';
const session = { model, claudeCodeVersion: '2.1.322', billingSource: 'none' };

test('the pins hold when the versions, the model and Claude Code all match', () => {
  assert.deepEqual(pinFailures({ expected, builds, model, claudeVersions: [version, version], sessions: [session, session] }), []);
});

test('a candidate may report any 0.12.x release; an exact version is matched exactly', () => {
  for (const reported of ['0.12.0', '0.12.1', '0.12.2', '0.12.10']) assert.equal(sccgMatches(reported, '0.12.x'), true, reported);
  for (const reported of ['0.11.0', '0.13.0', '0.120.0', '0.12', '0.12.', '0.12.2-rc.1', null]) assert.equal(sccgMatches(reported, '0.12.x'), false, String(reported));
  assert.equal(sccgMatches('0.11.0', '0.11.0'), true);
  assert.equal(sccgMatches('0.11.1', '0.11.0'), false);
  for (const reported of ['0.12.0', '0.12.1', '0.12.2']) {
    assert.deepEqual(pinFailures({ expected, builds: { ...builds, candidate: { sccgVersion: reported } }, model, claudeVersions: [version] }), [], reported);
  }
});

test('a commit reporting another SCCG is refused', () => {
  const failures = pinFailures({ expected, builds: { ...builds, candidate: { sccgVersion: '0.11.0' } }, model, claudeVersions: [version] });
  assert.deepEqual(failures, ['the candidate reports SCCG 0.11.0, not 0.12.x']);
  assert.match(pinFailures({ expected, builds: { baseline: {}, candidate: builds.candidate }, model, claudeVersions: [version] })[0], /baseline reports SCCG nothing/);
});

test('Claude Code changing over the run, or unknown, is refused', () => {
  assert.match(pinFailures({ expected, builds, model, claudeVersions: [version, '2.1.400 (Claude Code)'] })[0], /differs/);
  assert.match(pinFailures({ expected, builds, model, claudeVersions: [null] })[0], /unknown/);
  assert.match(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [session, { model, claudeCodeVersion: '2.1.400', billingSource: 'none' }] })[0], /several Claude Code versions/);
  assert.match(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [{ model, claudeCodeVersion: '2.1.400', billingSource: 'none' }] })[0], /but claude --version says/);
});

test('a session on another model is refused', () => {
  const failures = pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [session, { ...session, model: 'claude-opus-5-5' }] });
  assert.deepEqual(failures, ['a session ran on model "claude-opus-5-5", not "claude-sonnet-5-5"']);
  // A session with no init event says no model: that is refused too.
  assert.equal(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [{ model: null, claudeCodeVersion: '2.1.322', billingSource: 'none' }] }).length, 1);
  // A dry run's scripted sessions have none, and are not counted.
  assert.deepEqual(pinFailures({ expected, builds, model: null, claudeVersions: ['dry-run'], sessions: [{ dryRun: true }] }), []);
});

test('the order alternates the two commits, shuffled, and is made again from its seed', () => {
  const units = [];
  for (const side of ['baseline', 'candidate']) for (let at = 0; at < 6; at += 1) units.push({ side, key: `${side}-${at}` });
  const order = schedule(units, 7);
  assert.equal(order.length, 12);
  assert.deepEqual(new Set(order.map((unit) => unit.key)), new Set(units.map((unit) => unit.key)));
  for (let at = 1; at < order.length; at += 1) assert.notEqual(order[at].side, order[at - 1].side);
  assert.deepEqual(schedule(units, 7), order);
  const others = [1, 2, 3, 4, 5].map((seed) => schedule(units, seed).map((unit) => unit.key).join());
  assert.ok(others.some((keys) => keys !== order.map((unit) => unit.key).join()));
  // Uneven sides: the longer one's rest comes at the end.
  const uneven = schedule([...units, { side: 'baseline', key: 'extra' }], 3);
  assert.equal(uneven.length, 13);
});

const definition = `---
name: pass-reviewer
description: Reviews one pass.
tools: mcp__plugin_assurance-forge_assurance-forge__status, mcp__assurance-forge__status, mcp__assurance-forge__review_packet
model: inherit
---

You review one pass.
`;

test("the pass reviewer's definition reads, and its session gets af-mcp's names with open_case and save_review", () => {
  const agent = parseAgentDefinition(definition);
  assert.equal(agent.name, 'pass-reviewer');
  assert.equal(agent.description, 'Reviews one pass.');
  assert.equal(agent.body, 'You review one pass.');
  assert.deepEqual(sessionTools(agent), ['mcp__assurance-forge__status', 'mcp__assurance-forge__review_packet', 'mcp__assurance-forge__open_case', 'mcp__assurance-forge__save_review']);
  assert.throws(() => parseAgentDefinition('no front matter'), /front matter/);
  // Fail closed: no name, description, tools or prompt is refused.
  for (const line of ['name: pass-reviewer', 'description: Reviews one pass.', 'tools: ']) {
    const start = definition.indexOf(line.split(':')[0]);
    const end = definition.indexOf('\n', start);
    assert.throws(() => parseAgentDefinition(definition.slice(0, start) + definition.slice(end + 1)), /lacks its name, description or tools/, line);
  }
  assert.throws(() => parseAgentDefinition(definition.replace('You review one pass.', '')), /no prompt/);
  assert.ok(parseAgentDefinition(definition.replaceAll('\n', '\r\n')).body.startsWith('You review'));
});

test("a pass's prompt names the case, the node by both ids, and the pass", () => {
  const prompt = passPrompt({ caseName: 'c.sacm.xmi', identifier: 'G1', sacmId: 'g_1', pass: 'wording' });
  assert.match(prompt, /open_case with c\.sacm\.xmi/);
  assert.match(prompt, /node G1 \(SACM id g_1\), pass: wording/);
  assert.match(passPrompt({ caseName: 'c', identifier: 'S1', sacmId: 's', pass: null }), /pass: the one pass/);
});

test("a pass's outcome", () => {
  const ok = { exitCode: 0, timedOut: false, spawnError: null, final: { subtype: 'success', is_error: false }, saved: true, covered: true };
  assert.equal(passOutcome(ok), 'completed');
  assert.equal(passOutcome({ ...ok, covered: false }), 'incomplete');
  assert.equal(passOutcome({ ...ok, saved: false }), 'not-saved');
  assert.equal(passOutcome({ ...ok, spawnError: 'ENOENT' }), 'not-started');
  assert.equal(passOutcome({ ...ok, timedOut: true }), 'timed-out');
  assert.equal(passOutcome({ ...ok, final: null }), 'no-result');
  assert.equal(passOutcome({ ...ok, final: { subtype: 'error_max_budget_usd', is_error: true } }), 'over-budget');
  assert.equal(passOutcome({ ...ok, final: { subtype: 'error_max_turns', is_error: true } }), 'over-turns');
  assert.equal(passOutcome({ ...ok, exitCode: 1 }), 'error');
  assert.equal(passOutcome({ ...ok, dryRun: true, final: null }), 'completed');
  // A pass left unmarked whose reviewer said a guideline could not be
  // judged (#1397, L6a); a covered pass is completed whatever it said.
  assert.equal(passOutcome({ ...ok, covered: false, cannotJudge: true }), 'cannot-judge');
  assert.equal(passOutcome({ ...ok, cannotJudge: true }), 'completed');
  assert.equal(passOutcome({ ...ok, saved: false, cannotJudge: true }), 'not-saved');
});

// SCCG 0.12's cannot_judge, which Assurance Forge does not record yet: the
// pass reviewer leaves the pass unmarked and says so in its report (#1397,
// L6a). The run reads it there, so the pass is neither a slip run again nor
// a failed session that blocks the verdict.
test('a pass left unmarked as cannot_judge is a result, kept and never run again', () => {
  const report = [
    'Node G2, pass sufficiency.',
    '- EV.1: no_finding',
    '- EV.10: cannot_judge (EVIDENCE_ITEM, not_implemented)',
    '| SU.2 | cannot judge | CHANGE_HISTORY partial |',
    'Nothing found; the pass was not marked.',
  ].join('\n');
  const stopping = ['EVIDENCE_ITEM', 'CHANGE_HISTORY'];
  assert.deepEqual(cannotJudgeStated(report, ['EV.1', 'EV.10', 'SU.2', 'SU.7'], stopping), ['EV.10', 'SU.2']);
  // Without a package the packet sent unavailable, nothing is stated.
  assert.deepEqual(cannotJudgeStated(report, ['EV.1', 'EV.10', 'SU.2', 'SU.7'], []), []);
  assert.deepEqual(cannotJudgeStated('- CL.1, CL.2: no_finding (none cannot_judge)', ['CL.1', 'CL.2'], stopping), []);
  assert.deepEqual(cannotJudgeStated(null, ['CL.1'], stopping), []);
  assert.ok(RESULT_OUTCOMES.includes('cannot-judge') && !RETRIED_OUTCOMES.includes('cannot-judge'));
  assert.ok(!RESULT_OUTCOMES.includes('incomplete'));
  assert.equal(resumeAction({ outcome: 'cannot-judge' }), 'keep');
  assert.equal(unitDone([{ id: 'sufficiency' }], { passes: [{ pass: 'sufficiency', outcome: 'cannot-judge' }] }), true);
});

test('only a session that gave no result to compare is tried again', () => {
  assert.deepEqual(RETRIED_OUTCOMES, ['not-started', 'no-result', 'error', 'check-failed', 'incomplete']);
  for (const kept of ['completed', 'not-saved', 'timed-out', 'over-budget', 'over-turns']) assert.ok(!RETRIED_OUTCOMES.includes(kept));
});

// One reviewer's slip in 1,536 sessions blocked the verdict for good
// (#1428): an incomplete pass was kept, and the report refuses it.
test('an incomplete pass is run again when the run goes on, never kept as nothing found', () => {
  assert.ok(RETRIED_OUTCOMES.includes('incomplete'));
  assert.equal(resumeAction({ outcome: 'incomplete' }), 'run');
  // Its unit is not done, so the run goes into it again.
  assert.equal(unitDone([{ id: 'sufficiency' }], { passes: [{ pass: 'sufficiency', outcome: 'incomplete' }] }), false);
  // Run again and still incomplete: the outcome is incomplete, never
  // completed, so the run and the report fail with it.
  assert.equal(passOutcome({ exitCode: 0, timedOut: false, spawnError: null, final: { subtype: 'success', is_error: false }, saved: true, covered: false }), 'incomplete');
});

test('a pass one finding closed before every guideline had to be assessed is checked again, with no new session (#1872)', () => {
  const guidelines = ['CL.5', 'CL.6'];
  const old = { pass: 'wording', outcome: 'completed', shape: 'per-guideline', coverage: { findings: 1, marked: false, assessed: 1, covered: true } };
  assert.equal(resumeAction(old, guidelines), 'recheck');
  assert.equal(unitDone([{ id: 'wording', guidelines }], { passes: [old] }), false);
  // The run and the report count it, so neither passes over it.
  const planned = [{ id: 'wording', guidelines }, { id: 'scope', guidelines }];
  assert.equal(passesLeftOpen(planned, { passes: [old] }), 1);
  assert.equal(passesLeftOpen(planned, { passes: [old, { ...old, pass: 'scope', coverage: { ...old.coverage, assessed: 2 } }] }), 1);
  for (const whole of [
    { ...old, coverage: { ...old.coverage, assessed: 2 } },
    { ...old, coverage: { ...old.coverage, marked: true, assessed: 0 } },
    { ...old, shape: 'pass-marks' },
  ]) assert.equal(resumeAction(whole, guidelines), 'keep');
});

test('the attempts set aside are kept on the pass that replaces them, oldest first', () => {
  assert.deepEqual(earlierAttempts(null), []);
  const first = { outcome: 'incomplete', seconds: 9, turns: 4, costUsd: 0.04, findings: [] };
  assert.deepEqual(earlierAttempts(first), [{ outcome: 'incomplete', seconds: 9, turns: 4, costUsd: 0.04 }]);
  const second = { outcome: 'error', seconds: null, turns: null, costUsd: null, earlier: earlierAttempts(first) };
  assert.deepEqual(
    earlierAttempts(second).map((attempt) => attempt.outcome),
    ['incomplete', 'error'],
  );
  assert.deepEqual(slips({ earlier: earlierAttempts(second) }), [{ outcome: 'incomplete', seconds: 9, turns: 4, costUsd: 0.04 }]);
  assert.deepEqual(slips({}), []);
});

// Another candidate on a finished <out> (#1415, fifth review): every stage
// compares the arguments with the manifest's pins before it writes.
test('a stage goes on only with the arguments the manifest pins', () => {
  const options = parseArguments([...base, '--model', 'claude-sonnet-5-5', '--seed', '7']);
  const shas = { baseline: 'a'.repeat(40), candidate: 'b'.repeat(40) };
  const pinned = argumentPins(options, shas, 'p');
  assert.deepEqual(pinned, {
    baseline: shas.baseline,
    candidate: shas.candidate,
    expectedSccg: { baseline: '0.11.0', candidate: '0.12.x' },
    cases: [{ path: 'testdata/sacm/sacm_example_core_argument.sacm.xmi', nodes: [] }],
    runs: 1,
    model: 'claude-sonnet-5-5',
    dryRun: false,
    concurrency: 2,
    budgetUsdPerSession: 1,
    timeoutMinutesPerSession: 15,
    seed: 7,
    promptTemplateSha256: 'p',
    keyedOnly: false,
    stage2Runs: 0,
    reuseBaseline: null,
  });
  assert.deepEqual(pinDifferences(pinned, argumentPins(options, shas, 'p')), []);
  assert.deepEqual(pinDifferences(pinned, argumentPins(options, { ...shas, candidate: 'c'.repeat(40) }, 'p')), ['candidate']);
  assert.deepEqual(pinDifferences(pinned, argumentPins(options, shas, 'q')), ['promptTemplateSha256']);
  for (const [extra, name] of [
    [['--runs', '3'], 'runs'],
    [['--model', 'claude-opus-5-5'], 'model'],
    [['--cases', 'testdata/sacm/sacm_example_core_argument.sacm.xmi#G1'], 'cases'],
    [['--concurrency', '1'], 'concurrency'],
    [['--budget-usd', '0.3'], 'budgetUsdPerSession'],
    [['--timeout-minutes', '10'], 'timeoutMinutesPerSession'],
    [['--seed', '8'], 'seed'],
    [['--expect-sccg', '0.11.0,0.11.0'], 'expectedSccg'],
    [['--keyed-only'], 'keyedOnly'],
    [['--stage2', '2'], 'stage2Runs'],
    [['--reuse-baseline', 'C:/tmp/earlier'], 'reuseBaseline'],
  ]) {
    const other = parseArguments([...base, '--model', 'claude-sonnet-5-5', '--seed', '7', ...extra]);
    assert.deepEqual(pinDifferences(pinned, argumentPins(other, shas, 'p')), [name], name);
  }
  // A dry run is another run.
  assert.ok(pinDifferences(pinned, argumentPins(parseArguments([...base, '--dry-run', '--seed', '7']), shas, 'p')).includes('dryRun'));
  // A seed not given takes the pinned one.
  assert.deepEqual(pinDifferences(pinned, argumentPins(parseArguments([...base, '--model', 'claude-sonnet-5-5']), shas, 'p')), []);
  // A manifest missing a pin differs in it.
  const { runs, ...withoutRuns } = pinned;
  assert.equal(runs, 1);
  assert.deepEqual(pinDifferences(withoutRuns, pinned), ['runs']);
  // A manifest from before the deciding run's pins holds their defaults.
  const { keyedOnly, stage2Runs, reuseBaseline, ...older } = pinned;
  assert.deepEqual([keyedOnly, stage2Runs, reuseBaseline], [false, 0, null]);
  assert.deepEqual(pinDifferences(older, pinned), []);
  assert.deepEqual(pinDifferences(older, argumentPins(parseArguments([...base, '--model', 'claude-sonnet-5-5', '--seed', '7', '--keyed-only']), shas, 'p')), ['keyedOnly']);
});

test("the harness's own failure after a session is check-failed, tried again; a review not saved is the reviewer's", () => {
  const ok = { exitCode: 0, timedOut: false, spawnError: null, final: { subtype: 'success', is_error: false }, saved: false, covered: false };
  assert.equal(passOutcome({ ...ok, checkFailed: true }), 'check-failed');
  assert.equal(passOutcome(ok), 'not-saved');
  assert.ok(RETRIED_OUTCOMES.includes('check-failed'));
  assert.ok(!RETRIED_OUTCOMES.includes('not-saved'));
  // claude's own error comes first: it is tried again either way.
  assert.equal(passOutcome({ ...ok, exitCode: 1, checkFailed: true }), 'error');
});

test('only a node with no packet is skipped', () => {
  assert.deepEqual(NO_PACKET_CODES, ['AF-REVIEW-021', 'AF-REVIEW-040']);
});

const node = (identifier, passes = [['wording', ['CL.1']]], sacmId = identifier.toLowerCase()) => ({ identifier, sacmId, passes: passes.map(([id, guidelines]) => ({ id, guidelines })) });
const sidePlan = (side, path, nodes) => ({ side, spec: { path }, plan: { nodes } });

test('the two sides must plan the same nodes, passes and guidelines of each case', () => {
  assert.deepEqual(planFailures([sidePlan('baseline', 'a', [node('G1'), node('S1')]), sidePlan('candidate', 'a', [node('S1'), node('G1')])]), []);
  assert.deepEqual(planFailures([sidePlan('baseline', 'a', [node('G1'), node('S1')]), sidePlan('candidate', 'a', [node('G1'), node('D1')])]), [
    'a S1: planned on the baseline only',
    'a D1: planned on the candidate only',
  ]);
  assert.equal(planFailures([sidePlan('baseline', 'a', [node('G1')]), sidePlan('candidate', 'a', [node('G1')]), sidePlan('baseline', 'b', [node('G2')]), sidePlan('candidate', 'b', [])]).length, 1);
  // The same node with another pass, another guideline, another order or another SACM id.
  const two = [['wording', ['CL.1']], ['structure', ['AR.2']]];
  for (const [other, why] of [
    [node('G1', [['wording', ['CL.1']]]), /passes wording\[CL.1\] structure\[AR.2\] on the baseline, wording\[CL.1\] on the candidate/],
    [node('G1', [['wording', ['CL.1', 'CL.2']], ['structure', ['AR.2']]]), /CL.1,CL.2/],
    [node('G1', [['structure', ['AR.2']], ['wording', ['CL.1']]]), /passes/],
    [node('G1', [[null, ['CL.1']]]), /the one pass/],
    [node('G1', two, 'other'), /SACM id g1 on the baseline, other on the candidate/],
  ]) {
    const failures = planFailures([sidePlan('baseline', 'a', [node('G1', two)]), sidePlan('candidate', 'a', [other])]);
    assert.equal(failures.length, 1, String(why));
    assert.match(failures[0], why);
  }
  assert.deepEqual(planFailures([sidePlan('baseline', 'a', [node('G1')])]), ['a: planned on one side only']);
});

// Two catalogues: 0.12 adds EV.10 to claim_review's structure pass and
// SU.1 to context_review's one pass, and leaves challenge_review, which a
// counter goal (a goal by kind) is reviewed under, as it was.
const CHALLENGE = { id: 'challenge_review', applies_to: ['GSN Counter Claim'], guideline_ids: ['CL.1', 'SU.11'] };
const OLD = {
  review_profiles: [
    { id: 'claim_review', applies_to: ['GSN Goal'], guideline_ids: ['CL.1', 'AR.1'], review_passes: [{ id: 'wording', guideline_ids: ['CL.1'] }, { id: 'structure', guideline_ids: ['AR.1'] }] },
    { id: 'context_review', applies_to: ['GSN Context'], guideline_ids: ['CL.5'] },
    CHALLENGE,
  ],
};
const NEW = {
  review_profiles: [
    { id: 'claim_review', applies_to: ['GSN Goal'], guideline_ids: ['CL.1', 'AR.1', 'EV.10'], review_passes: [{ id: 'wording', guideline_ids: ['CL.1'] }, { id: 'structure', guideline_ids: ['AR.1', 'EV.10'] }] },
    { id: 'context_review', applies_to: ['GSN Context'], guideline_ids: ['CL.5', 'SU.1'] },
    CHALLENGE,
  ],
};

test("the catalogues' change is computed per profile, as the packet names it, and pass, and nothing outside them", () => {
  const change = catalogueChange(OLD, NEW);
  assert.deepEqual(change('claim_review', 'structure'), { added: ['EV.10'], removed: [] });
  assert.deepEqual(change('claim_review', 'wording'), { added: [], removed: [] });
  assert.deepEqual(change('context_review', null), { added: ['SU.1'], removed: [] });
  assert.deepEqual(change('challenge_review', null), { added: [], removed: [] });
  assert.deepEqual(catalogueChange(NEW, OLD)('claim_review', 'structure'), { added: [], removed: ['EV.10'] });
  assert.equal(change('claim_review', 'reasoning'), null);
  assert.equal(change('strategy_review', null), null);
  assert.equal(change(null, 'structure'), null);
  // Never by kind: a kind is no profile id.
  assert.equal(change('goal', 'structure'), null);
});

test('across two catalogues a pass reviews exactly what the candidate added or removed, and never another pass', () => {
  const across = { change: catalogueChange(OLD, NEW) };
  const PROFILE_OF = { goal: 'claim_review', context: 'context_review', strategy: 'strategy_review' };
  const kinded = (kind, ...rest) => ({ ...node(...rest), kind, profile: PROFILE_OF[kind] ?? null });
  const before = kinded('goal', 'G1', [['wording', ['CL.1']], ['structure', ['AR.1']]]);
  const added = kinded('goal', 'G1', [['wording', ['CL.1']], ['structure', ['EV.10', 'AR.1']]]);
  const plans = (a, b, options) => planFailures([sidePlan('baseline', 'a', [a]), sidePlan('candidate', 'a', [b])], options);
  assert.deepEqual(plans(before, added, across), []);
  assert.deepEqual(plans(kinded('context', 'C1', [[null, ['CL.5']]]), kinded('context', 'C1', [[null, ['CL.5', 'SU.1']]]), across), []);
  // The baseline may review an added guideline already (Forge 0.4 reviews
  // SU.1 on a Context on SCCG 0.11): no difference, and never twice.
  assert.deepEqual(plans(kinded('context', 'C1', [[null, ['CL.5', 'SU.1']]]), kinded('context', 'C1', [[null, ['CL.5', 'SU.1']]]), across), []);
  assert.match(plans(kinded('context', 'C1', [[null, ['CL.5', 'SU.1']]]), kinded('context', 'C1', [[null, ['CL.5', 'SU.1', 'SU.1']]]), across).join('; '), /on the candidate reviews SU.1 twice/);
  // With one catalogue, or none given, nothing may differ.
  assert.equal(plans(before, added).length, 1);
  assert.equal(plans(before, added, { change: catalogueChange(OLD, OLD) }).length, 1);
  for (const [other, why] of [
    // A guideline the catalogues did not add, or one they added twice, or
    // in another pass, or the added one left out.
    [kinded('goal', 'G1', [['wording', ['CL.1', 'CL.2']], ['structure', ['AR.1', 'EV.10']]]), /pass wording reviews CL.1 on the baseline and CL.1,CL.2 on the candidate, and the two catalogues add none and remove none/],
    [kinded('goal', 'G1', [['wording', ['CL.1']], ['structure', ['AR.1', 'EV.10', 'EV.10']]]), /pass structure .* add EV.10 and remove none/],
    [kinded('goal', 'G1', [['wording', ['CL.1', 'EV.10']], ['structure', ['AR.1']]]), /pass wording/],
    [kinded('goal', 'G1', [['wording', ['CL.1']], ['structure', ['AR.1']]]), /pass structure reviews AR.1 on the baseline and AR.1 on the candidate, and the two catalogues add EV.10/],
    // Another pass, another order, or another SACM id.
    [kinded('goal', 'G1', [['wording', ['CL.1']]]), /passes wording\[CL.1\] structure\[AR.1\] on the baseline/],
    [kinded('goal', 'G1', [['structure', ['AR.1', 'EV.10']], ['wording', ['CL.1']]]), /passes/],
    [kinded('goal', 'G1', [[null, ['CL.1']]]), /the one pass/],
    [kinded('goal', 'G1', [['wording', ['CL.1']], ['structure', ['AR.1', 'EV.10']]], 'other'), /SACM id g1 on the baseline, other on the candidate/],
  ]) {
    const failures = plans(before, other, across);
    assert.ok(failures.length >= 1, String(why));
    assert.match(failures.join('; '), why);
  }
  // Where the catalogues changed nothing in a pass, its guidelines are
  // compared in order; where they did, as a set. A duplicate is refused on
  // either side, whatever the catalogues did.
  const wording = (list) => kinded('goal', 'G1', [['wording', list], ['structure', ['AR.1']]]);
  const twoWording = (list) => kinded('goal', 'G1', [['wording', list], ['structure', ['AR.1', 'EV.10']]]);
  assert.deepEqual(plans(kinded('goal', 'G1', [['wording', ['CL.1', 'CL.2']], ['structure', ['AR.1']]]), twoWording(['CL.1', 'CL.2']), across), []);
  assert.match(plans(kinded('goal', 'G1', [['wording', ['CL.1', 'CL.2']], ['structure', ['AR.1']]]), twoWording(['CL.2', 'CL.1']), across).join('; '), /pass wording reviews CL.1,CL.2 on the baseline and CL.2,CL.1 on the candidate/);
  assert.deepEqual(plans(before, kinded('goal', 'G1', [['wording', ['CL.1']], ['structure', ['EV.10', 'AR.1']]]), across), []);
  assert.match(plans(wording(['CL.1', 'CL.1']), twoWording(['CL.1', 'CL.1']), across).join('; '), /pass wording on the baseline reviews CL.1 twice/);
  assert.match(plans(wording(['CL.1', 'CL.1']), wording(['CL.1', 'CL.1'])).join('; '), /twice/);
  assert.match(plans(before, kinded('goal', 'G1', [['wording', ['CL.1']], ['structure', ['AR.1', 'EV.10', 'EV.10']]]), across).join('; '), /pass structure on the candidate reviews EV.10 twice/);
  // A counter goal is a goal reviewed under challenge_review: what
  // claim_review gained is not its to gain, and nothing may differ.
  const counter = (passes) => ({ ...node('CG1', passes), kind: 'goal', profile: 'challenge_review' });
  assert.deepEqual(plans(counter([[null, ['CL.1', 'SU.11']]]), counter([[null, ['CL.1', 'SU.11']]]), across), []);
  assert.match(plans(counter([[null, ['CL.1', 'SU.11']]]), counter([[null, ['CL.1', 'SU.11', 'EV.10']]]), across).join('; '), /add none and remove none/);
  // The two sides must review a node under one profile.
  assert.match(plans(before, { ...added, profile: 'challenge_review' }, across).join('; '), /reviewed under claim_review on the baseline and challenge_review on the candidate/);
  // A node of a kind the catalogues give no profile, or of no kind, may
  // not differ at all.
  for (const kind of ['strategy', null]) {
    const failures = plans(kinded(kind, 'S1', [[null, ['AR.2']]]), kinded(kind, 'S1', [[null, ['AR.2', 'EV.10']]]), across);
    assert.equal(failures.length, 1);
    assert.match(failures[0], /change nothing there|add none and remove none/);
  }
});

const rows = [
  { node: { id: 'g1', identifier: 'G1', kind: 'goal' }, level: 1 },
  { node: { id: 's1', identifier: 'S1', kind: 'strategy' }, level: 2 },
  { node: { id: 'g1', identifier: 'G1' }, level: 3, reference: true },
];
const packetOf = (answers) => async (id) => {
  const answer = answers[id];
  if (answer instanceof Error) throw answer;
  return answer;
};
const refusal = (code) => Object.assign(new Error(`review_packet refused: ${code}`), { code });

test('a node is planned with the passes its packet gives, and only a node with no packet is skipped', async () => {
  const plan = await planNodes({
    path: 'c',
    wanted: [],
    rows,
    packet: packetOf({ g1: { packet: { profile: { id: 'claim_review' }, passes: [{ id: null, guideline_ids: ['CL.1'] }] } }, s1: refusal('AF-REVIEW-021') }),
  });
  assert.deepEqual(plan, { nodes: [{ identifier: 'G1', sacmId: 'g1', kind: 'goal', profile: 'claim_review', passes: [{ id: null, guidelines: ['CL.1'] }] }], skipped: [{ identifier: 'S1', why: 'AF-REVIEW-021' }] });
  // Named in --cases, a node with no packet stops the plan.
  await assert.rejects(planNodes({ path: 'c', wanted: ['S1'], rows, packet: packetOf({ s1: refusal('AF-REVIEW-021') }) }), /c S1: review_packet refused/);
  await assert.rejects(planNodes({ path: 'c', wanted: ['X9'], rows, packet: packetOf({}) }), /c has no node X9/);
});

test('an unavailable selection schedules no reviewer and keeps the reason', async () => {
  const reason = 'SELECTED_CLAIM (withheld)';
  const plan = (passes) => planNodes({ path: 'c', wanted: ['G1'], rows,
    packet: packetOf({ g1: { packet: { status: 'not_performed', reason, passes } } }) });
  assert.deepEqual(await plan([]), { nodes: [], skipped: [{ identifier: 'G1', why: 'not_performed', reason }] });
  await assert.rejects(plan([{ id: null, guideline_ids: ['CL.1'] }]), /invalid not_performed/);
});

// A packet with no passes (#1415, fifth review): refused, never planned as
// "the one pass".
test('a packet without passes, or a pass without guidelines, is refused, never planned with a default', async () => {
  const plan = (answer) => planNodes({ path: 'c', wanted: ['G1'], rows, packet: packetOf({ g1: answer }) });
  for (const [answer, why] of [
    [{}, /the packet has no passes/],
    [{ packet: {} }, /the packet has no passes/],
    [{ packet: { passes: [{ id: null, guideline_ids: ['CL.1'] }] } }, /the packet names no profile/],
    [{ packet: { profile: {}, passes: [{ id: null, guideline_ids: ['CL.1'] }] } }, /the packet names no profile/],
    [{ packet: { profile: { id: 'claim_review' }, passes: [] } }, /the packet has no passes/],
    [{ packet: { profile: { id: 'claim_review' }, passes: [{ id: 'wording' }] } }, /names no guidelines/],
    [{ packet: { profile: { id: 'claim_review' }, passes: [{ id: 'wording', guideline_ids: [] }] } }, /names no guidelines/],
    [{ packet: { profile: { id: 'claim_review' }, passes: [{ guideline_ids: ['CL.1'] }] } }, /a pass's id is undefined/],
    [{ packet: { profile: { id: 'claim_review' }, passes: [{ id: '', guideline_ids: ['CL.1'] }] } }, /a pass's id is ""/],
    [{ packet: { profile: { id: 'claim_review' }, passes: [{ id: null, guideline_ids: ['CL.1'] }, { id: 'wording', guideline_ids: ['CL.2'] }] } }, /no id beside others/],
  ]) {
    await assert.rejects(plan(answer), why, JSON.stringify(answer));
  }
  // Another refusal than "no packet", or an error with no code, stops it too.
  await assert.rejects(planNodes({ path: 'c', wanted: [], rows, packet: packetOf({ g1: refusal('AF-MCP-011') }) }), /AF-MCP-011/);
  await assert.rejects(planNodes({ path: 'c', wanted: [], rows, packet: packetOf({ g1: new Error('boom') }) }), /boom/);
  // A row whose node has no identifier.
  await assert.rejects(planNodes({ path: 'c', wanted: [], rows: [{ node: { id: 'x' }, level: 1 }], packet: packetOf({}) }), /node x has no identifier/);
});

// A JSON-RPC error on review_packet (#1415, fifth review): thrown by the
// client, and the plan stops; it was read as a packet with no passes.
test('a JSON-RPC error on review_packet stops the plan', async () => {
  const folder = mkdtempSync(join(tmpdir(), 'fake-mcp-'));
  const script = join(folder, 'server.mjs');
  writeFileSync(
    script,
    `import { createInterface } from 'node:readline';
createInterface({ input: process.stdin }).on('line', (line) => {
  const message = JSON.parse(line);
  if (message.id === undefined) return;
  if (message.method === 'initialize') return console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, result: {} }));
  console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, error: { code: -32602, message: 'AF-MCP-011', data: {} } }));
});
`,
  );
  const client = mcpClient({ command: process.execPath, args: [script] });
  try {
    await client.start();
    await assert.rejects(client.tool('review_packet', { node: 'g1', passes_only: true }), (error) => error.code === undefined && error.rpc.code === -32602 && /JSON-RPC error -32602: AF-MCP-011/.test(error.message));
    await assert.rejects(planNodes({ path: 'c', wanted: [], rows, packet: (id) => client.tool('review_packet', { node: id, passes_only: true }) }), /c G1: review_packet: JSON-RPC error/);
  } finally {
    client.stop();
    rmSync(folder, { recursive: true, force: true });
  }
});

test('a session stopped before its init event pins nothing, and is tried again', () => {
  const stopped = { model: null, claudeCodeVersion: null, outcome: 'not-started' };
  assert.deepEqual(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [session, stopped] }), []);
  const ok = { exitCode: null, timedOut: true, spawnError: null, final: null, saved: false, covered: false };
  assert.equal(passOutcome({ ...ok, initSeen: false }), 'not-started');
  assert.equal(passOutcome({ ...ok, initSeen: true }), 'timed-out');
  assert.ok(RETRIED_OUTCOMES.includes('not-started'));
  assert.ok(!RETRIED_OUTCOMES.includes('timed-out'));
  // One that started on another model still fails the pin.
  assert.equal(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [{ model: 'claude-opus-5-5', claudeCodeVersion: null, billingSource: 'none' }] }).length, 1);
});

test('a run going on keeps results, checks again what the harness failed to check, and reruns the rest', () => {
  assert.equal(resumeAction(null), 'run');
  assert.equal(resumeAction({ outcome: 'completed' }), 'keep');
  assert.equal(resumeAction({ outcome: 'not-saved' }), 'keep');
  assert.equal(resumeAction({ outcome: 'timed-out' }), 'keep');
  assert.equal(resumeAction({ outcome: 'incomplete' }), 'run');
  assert.equal(resumeAction({ outcome: 'check-failed' }), 'recheck');
  assert.equal(resumeAction({ outcome: 'error' }), 'run');
  assert.equal(resumeAction({ outcome: 'not-started' }), 'run');
});

test('two names never share a folder', () => {
  const names = ['G 1', 'G_1', 'G1\u00e5', 'G1\u00e4', 'testdata/a.sacm.xmi', 'testdata_a.sacm.xmi', 'x'.repeat(60), `${'x'.repeat(60)}y`];
  const folders = names.map(folderName);
  assert.equal(new Set(folders).size, names.length);
  for (const folder of folders) assert.match(folder, /^[A-Za-z0-9._-]{1,40}-[0-9a-f]{8}$/);
  assert.equal(folderName('G1'), folderName('G1'));
});

// A tree as argument_tree gives it: rows `depth` levels below the start
// at most, the rest left out without a word, two rows a page.
function fakeTree(parents) {
  const children = new Map();
  for (const [id, parent] of Object.entries(parents)) {
    if (!children.has(parent)) children.set(parent, []);
    children.get(parent).push(id);
  }
  const outline = [];
  const visit = (id, level) => {
    outline.push({ node: { id }, level });
    for (const child of children.get(id) ?? []) visit(child, level + 1);
  };
  for (const root of children.get(null) ?? []) visit(root, 1);
  const calls = [];
  const tree = async ({ from, depth = 3, cursor }) => {
    calls.push({ from, depth });
    let rows;
    if (from === undefined) rows = outline.filter((row) => row.level <= 1 + depth);
    else {
      const start = outline.findIndex((row) => row.node.id === from);
      const base = outline[start].level - 1;
      rows = [];
      for (let at = start; at < outline.length; at += 1) {
        if (at > start && outline[at].level <= base + 1) break;
        if (outline[at].level <= base + 1 + depth) rows.push({ ...outline[at], level: outline[at].level - base });
      }
    }
    const offset = cursor ? Number(cursor) : 0;
    return { rows: rows.slice(offset, offset + 2), next: offset + 2 < rows.length ? String(offset + 2) : null };
  };
  return { tree, outline, calls };
}

test('every node of a tree deeper than argument_tree lists is found, in order and at its level', async () => {
  // A chain 15 deep with a branch at level 9, and a second root.
  const parents = { n1: null, r2: null };
  for (let at = 2; at <= 15; at += 1) parents[`n${at}`] = `n${at - 1}`;
  parents.b9 = 'n8';
  parents.b10 = 'b9';
  const { tree, outline } = fakeTree(parents);
  const rows = await allTreeRows(tree, 6);
  assert.deepEqual(
    rows.map((row) => [row.node.id, row.level]),
    outline.map((row) => [row.node.id, row.level]),
  );
  assert.equal(Math.max(...rows.map((row) => row.level)), 15);
  // Asked at depth 3, as before this fix, the deep nodes were missing.
  const shallow = (await tree({ depth: 3 })).rows.length;
  assert.ok(shallow < outline.length);
});

const planned = [{ id: 'wording' }, { id: 'structure' }, { id: 'sufficiency' }];
const done = (pass, outcome = 'completed') => ({ pass, outcome, findings: [] });

test('a unit is done only when every planned pass has a kept result', () => {
  assert.equal(unitDone(planned, null), false);
  // Written after its second pass, then interrupted.
  assert.equal(unitDone(planned, { passes: [done('wording'), done('structure')] }), false);
  assert.equal(unitDone(planned, { passes: [done('wording'), done('structure'), done('sufficiency', 'error')] }), false);
  assert.equal(unitDone(planned, { passes: [done('wording'), done('structure'), done('sufficiency', 'incomplete')] }), false);
  assert.equal(unitDone(planned, { passes: [done('wording'), done('structure'), done('sufficiency', 'timed-out')] }), true);
  assert.equal(unitDone([{ id: null }], { passes: [done(null)] }), true);
});

test("a unit's record keeps the passes finished before, in the planned order", () => {
  const earlier = [done('wording'), done('structure', 'error')];
  const now = [done('structure')];
  assert.deepEqual(mergedPasses(planned, now, earlier), [done('wording'), done('structure')]);
  assert.deepEqual(mergedPasses(planned, [done('sufficiency'), done('wording', 'incomplete')], []), [done('wording', 'incomplete'), done('sufficiency')]);
  assert.deepEqual(mergedPasses(planned, [], []), []);
});

test('a unit the harness failed keeps its finished passes, and marks only the others as errors', () => {
  const passes = failedPasses(planned, [done('wording'), done('structure', 'incomplete')]);
  assert.deepEqual(
    passes.map((pass) => [pass.pass, pass.outcome]),
    [
      ['wording', 'completed'],
      ['structure', 'incomplete'],
      ['sufficiency', 'error'],
    ],
  );
  assert.deepEqual(
    failedPasses(planned, []).map((pass) => pass.outcome),
    ['error', 'error', 'error'],
  );
  // A run going on keeps the completed one, and runs the incomplete one and
  // the third again.
  assert.deepEqual(
    passes.map((pass) => resumeAction(pass)),
    ['keep', 'run', 'run'],
  );
});

// A truncated or edited record.json (#1415, fifth review): damaged, never
// read with a default.
test("a record lacking a field a pass's entry has is damaged", () => {
  const pass = Object.fromEntries(PASS_FIELDS.map((name) => [name, null]));
  Object.assign(pass, { pass: 'wording', outcome: 'completed', findings: [], refusals: [], marks: [], modelsUsed: [], toolsCalled: {}, timedOut: false });
  const record = { case: 'c.sacm.xmi', casePath: 'testdata/c.sacm.xmi', node: 'G1', side: 'baseline', run: 1, dryRun: false, passes: [pass] };
  assert.ok(validRecord(record));
  // failedPasses writes the same fields.
  assert.ok(validRecord({ ...record, passes: failedPasses([{ id: 'wording' }, { id: null }], []) }));
  for (const name of PASS_FIELDS) {
    const { [name]: _, ...without } = pass;
    assert.ok(!validRecord({ ...record, passes: [without] }), name);
  }
  for (const name of ['case', 'casePath', 'node', 'side', 'run', 'dryRun', 'passes']) {
    const { [name]: _, ...without } = record;
    assert.ok(!validRecord(without), name);
  }
  assert.ok(!validRecord({ ...record, passes: [{ ...pass, pass: undefined }] }));
  assert.ok(!validRecord({ ...record, passes: [{ ...pass, findings: null }] }));
  assert.ok(!validRecord(null));
  // The attempts set aside: absent (a record from before #1428) or a list,
  // each with its outcome, time, turns and cost.
  assert.ok(validRecord({ ...record, passes: [{ ...pass, earlier: [] }] }));
  assert.ok(validRecord({ ...record, passes: [{ ...pass, earlier: [{ outcome: 'incomplete', seconds: 9, turns: 4, costUsd: null }] }] }));
  assert.ok(!validRecord({ ...record, passes: [{ ...pass, earlier: null }] }));
  assert.ok(!validRecord({ ...record, passes: [{ ...pass, earlier: [{ outcome: 'incomplete', seconds: 9, turns: 4 }] }] }));
  assert.ok(!validRecord({ ...record, passes: [{ ...pass, earlier: [{ seconds: 9, turns: 4, costUsd: 0 }] }] }));
});

test('a tree answer without rows, or a row without its node or level, is refused', async () => {
  await assert.rejects(allTreeRows(async () => ({}), 6), /answered no rows/);
  await assert.rejects(allTreeRows(async () => ({ rows: [{ level: 1 }] }), 6), /without a node id or level/);
  await assert.rejects(allTreeRows(async () => ({ rows: [{ node: { id: 'a' } }] }), 6), /without a node id or level/);
  // No next, or a null one, is the last page.
  assert.equal((await allTreeRows(async () => ({ rows: [{ node: { id: 'a' }, level: 1 }], next: null }), 6)).length, 1);
});

test('a session billing an API account fails the pins; a dry run has none', () => {
  const billed = { model, claudeCodeVersion: '2.1.322', billingSource: 'ANTHROPIC_API_KEY' };
  const failures = pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [session, billed, billed] });
  assert.equal(failures.length, 1);
  assert.match(failures[0], /apiKeySource "ANTHROPIC_API_KEY"/);
  assert.equal(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [{ model, claudeCodeVersion: '2.1.322' }] }).length, 1);
  assert.deepEqual(pinFailures({ expected, builds, model: null, claudeVersions: ['dry-run'], sessions: [{ dryRun: true, model: null, claudeCodeVersion: null, billingSource: null }] }), []);
});

// A case path named twice in --cases (#1415, sixth review): one case.
test('a case named twice is one case with the nodes of both', () => {
  const cases = (value) => parseArguments([...base, '--dry-run', '--cases', value]).cases;
  assert.deepEqual(cases('a.xmi#G1,b.xmi,a.xmi#G2+G1'), [
    { path: 'a.xmi', nodes: ['G1', 'G2'] },
    { path: 'b.xmi', nodes: [] },
  ]);
  assert.deepEqual(cases('a.xmi,a.xmi'), [{ path: 'a.xmi', nodes: [] }]);
  assert.deepEqual(cases('a.xmi#G1+G1'), [{ path: 'a.xmi', nodes: ['G1'] }]);
  assert.throws(() => cases('a.xmi,a.xmi#G1'), /both whole and by node/);
  assert.throws(() => cases('a.xmi#G1,a.xmi'), /both whole and by node/);
});

// ===== the deciding run (19 December 2026, "a cheaper deciding eval") =====

test('--deciding is keyed nodes only, 3 runs and 2 more in stage 2; what is given beside it wins', () => {
  const options = parseArguments([...base, '--model', 'claude-sonnet-5-5', '--deciding']);
  assert.deepEqual([options.keyedOnly, options.runs, options.stage2Runs, options.reuseBaseline], [true, 3, 2, null]);
  const given = parseArguments([...base, '--model', 'claude-sonnet-5-5', '--deciding', '--runs', '4', '--stage2', '0', '--reuse-baseline', 'C:/tmp/q']);
  assert.deepEqual([given.runs, given.stage2Runs, given.reuseBaseline], [4, 0, 'C:/tmp/q']);
  assert.equal(parseArguments([...base, '--model', 'claude-sonnet-5-5']).stage2Runs, 0, 'one stage by default');
  assert.throws(() => parseArguments(['run', 'out', '--baseline', A, '--candidate', A, '--model', 'claude-sonnet-5-5', '--stage2', '2']), /baseline against itself is run in one stage/);
  assert.throws(() => parseArguments(['run', 'out', '--baseline', A, '--candidate', A, '--model', 'claude-sonnet-5-5', '--reuse-baseline', 'x']), /not the baseline against itself/);
  assert.throws(() => parseArguments([...base, '--model', 'claude-sonnet-5-5', '--stage2', 'two']), UsageError);
  assert.equal(parseArguments(['stage2', 'out', '--baseline', A, '--candidate', B, '--model', 'claude-sonnet-5-5']).stage, 'stage2');
});

const keyOf = { case: 'c.xmi', clean: ['K1', 'K2'], defects: [{ id: 'D1', countOn: ['G2', 'Sn1'] }, { id: 'D2', countOn: ['Sn2'] }] };

test('only the keyed nodes: every countOn node and every clean node, and a keyed node not planned is refused', () => {
  assert.deepEqual([...keyedNodes(keyOf)].sort(), ['G2', 'K1', 'K2', 'Sn1', 'Sn2']);
  const node = (id) => ({ identifier: `I-${id}`, sacmId: id, passes: [] });
  const plan = { casePath: 'c.xmi', nodes: ['G1', 'G2', 'S1', 'Sn1', 'Sn2', 'K1', 'K2', 'Sn9'].map(node) };
  assert.deepEqual(keyedPlan(plan, keyOf).nodes.map((one) => one.sacmId), ['G2', 'Sn1', 'Sn2', 'K1', 'K2'], "in the plan's order");
  assert.throws(() => keyedPlan({ ...plan, nodes: plan.nodes.filter((one) => one.sacmId !== 'K2') }, keyOf), /keyed node\(s\) K2 are not planned/);
});

const reusedManifest = () => ({
  pins: { baseline: 'a'.repeat(40), candidate: 'c'.repeat(40), model: 'claude-sonnet-5-5', dryRun: false, budgetUsdPerSession: 1, timeoutMinutesPerSession: 15, promptTemplateSha256: 'p', concurrency: 2, seed: 1397, expectedSccg: { baseline: '0.11.0', candidate: '0.12.x' }, runs: 2 },
  finished: '2026-12-19T04:00:00Z',
  pinFailures: [],
  billing: 'the Claude plan',
  claudeCodeVersion: '2.1.322 (Claude Code)',
  sides: { baseline: { sha: 'a'.repeat(40), sccgVersion: '0.11.0' } },
  cases: [{ path: 'c.xmi', sha256: 'cs', folderSha256: 'fs' }],
  keys: [{ case: 'c.xmi', sha256: 'ks' }],
  plan: [{ side: 'baseline', case: 'c.xmi', nodes: [] }],
  units: [1, 2].flatMap((run) => ['I-G2', 'I-K1', 'I-G1'].flatMap((node) => ['baseline', 'candidate'].map((side) => ({ dir: `runs/c/${node}/${side}/run${run}`, side, case: 'c.xmi', node, run })))),
});

test("the reuse is refused on any pin of the baseline's reviews but Claude Code: commit, model, limits, prompt, seed and cases", () => {
  const asked = { baseline: 'a'.repeat(40), candidate: 'b'.repeat(40), model: 'claude-sonnet-5-5', dryRun: false, budgetUsdPerSession: 1, timeoutMinutesPerSession: 15, promptTemplateSha256: 'p', concurrency: 2, seed: null, expectedSccg: { baseline: '0.11.0', candidate: '0.12.x' }, runs: 3 };
  const cases = [{ path: 'c.xmi', sha256: 'cs', folderSha256: 'fs' }];
  const ok = { reused: reusedManifest(), asked, cases, sccgBaseline: (version) => version === '0.11.0' };
  assert.deepEqual(reuseProblems(ok), [], 'another candidate, runs and Claude Code version are no reason');
  for (const [change, why] of [
    [(m) => (m.pins.baseline = 'd'.repeat(40)), /its baseline is/],
    [(m) => (m.pins.model = 'claude-opus-5-5'), /its model is/],
    [(m) => (m.pins.budgetUsdPerSession = 2), /budgetUsdPerSession/],
    [(m) => (m.pins.timeoutMinutesPerSession = 10), /timeoutMinutesPerSession/],
    [(m) => (m.pins.promptTemplateSha256 = 'q'), /promptTemplateSha256/],
    [(m) => (m.pins.concurrency = 4), /concurrency/],
    [(m) => (m.pins.dryRun = true), /dryRun/],
    [(m) => (m.cases[0].sha256 = 'other'), /c\.xmi is not this run's/],
    [(m) => (m.cases[0].folderSha256 = 'other'), /c\.xmi is not this run's/],
    [(m) => (m.cases = []), /did not run c\.xmi/],
    [(m) => (m.finished = null), /did not finish/],
    [(m) => (m.pinFailures = ['a session ran on another model']), /its pins failed/],
    [(m) => (m.billing = null), /billing was never checked/],
    [(m) => (m.pins.expectedSccg.baseline = '0.10.0'), /expected the baseline on SCCG 0\.10\.0/],
    [(m) => (m.sides.baseline.sccgVersion = '0.11.1'), /reported SCCG 0\.11\.1/],
  ]) {
    const reused = reusedManifest();
    change(reused);
    const problems = reuseProblems({ ...ok, reused });
    assert.equal(problems.length, 1, `${why}: ${problems.join('; ')}`);
    assert.match(problems[0], why);
  }
  assert.match(reuseProblems({ ...ok, asked: { ...asked, seed: 5 } })[0], /its seed is 1397/, 'a seed given must be the reused one');
  // A key no reviewer reads: changed since, it is listed for the report, never refused.
  const rekeyed = reusedManifest();
  rekeyed.keys[0].sha256 = 'older';
  assert.deepEqual(reuseProblems({ ...ok, reused: rekeyed }), []);
  assert.deepEqual(keysChanged(rekeyed, [{ case: 'c.xmi', sha256: 'ks' }]), ['c.xmi']);
  assert.deepEqual(keysChanged(reusedManifest(), [{ case: 'c.xmi', sha256: 'ks' }]), []);
  assert.match(reuseProblems({ ...ok, reused: { pins: {} } })[0], /plans no units/);
});

test("keyed-node selection takes the reused run's baseline units of the planned nodes, every run, and none of the candidate's", () => {
  const units = reusedUnits(reusedManifest(), [{ case: 'c.xmi', nodes: [{ identifier: 'I-G2' }, { identifier: 'I-K1' }] }]);
  assert.deepEqual(units.map((unit) => unit.dir).sort(), ['runs/c/I-G2/baseline/run1', 'runs/c/I-G2/baseline/run2', 'runs/c/I-K1/baseline/run1', 'runs/c/I-K1/baseline/run2']);
  assert.throws(() => reusedUnits(reusedManifest(), [{ case: 'c.xmi', nodes: [{ identifier: 'I-Sn7' }] }]), /no baseline review of c\.xmi I-Sn7/);
});

test("a reused side's sessions are pinned to its own run's Claude Code, and may differ from this run's", () => {
  const builds = { baseline: { sccgVersion: '0.11.0' }, candidate: { sccgVersion: '0.12.2' } };
  const session = (side, claudeCodeVersion) => ({ side, model: 'claude-sonnet-5-5', claudeCodeVersion, billingSource: 'none' });
  const sessions = [session('baseline', '2.1.322'), session('candidate', '2.1.330')];
  const args = { expected: { baseline: '0.11.0', candidate: '0.12.x' }, builds, model: 'claude-sonnet-5-5', claudeVersions: ['2.1.330 (Claude Code)'], sessions };
  assert.match(pinFailures(args).join('; '), /several Claude Code versions/, 'without the reuse, two versions fail');
  assert.deepEqual(pinFailures({ ...args, reused: { side: 'baseline', claudeCodeVersion: '2.1.322 (Claude Code)' } }), []);
  assert.match(pinFailures({ ...args, reused: { side: 'baseline', claudeCodeVersion: '2.1.321 (Claude Code)' } }).join(), /reused baseline session ran on Claude Code 2\.1\.322/);
  assert.match(pinFailures({ ...args, sessions: [...sessions, session('candidate', '2.1.331')], reused: { side: 'baseline', claudeCodeVersion: '2.1.322' } }).join(), /several Claude Code versions/, "this run's side is still one version");
  // The version itself, never a prefix of it.
  assert.match(pinFailures({ ...args, sessions: [session('baseline', '2.1.32'), session('candidate', '2.1.330')], reused: { side: 'baseline', claudeCodeVersion: '2.1.322 (Claude Code)' } }).join(), /reused baseline session ran on Claude Code 2\.1\.32,/);
});

test('stage 2 runs a picked defect on every planned node that can credit it, never a clean one, and a clean node itself', () => {
  const key = { clean: ['K1', 'G1'], defects: [{ id: 'D1', countOn: ['Sn1'] }, { id: 'D2', countOn: ['Sn2', 'G3'] }] };
  const plan = { nodes: ['G1', 'G2', 'G3', 'Sn1', 'Sn2', 'K1'].map((id) => ({ sacmId: id, identifier: `I-${id}` })) };
  // G1 over G2 over Sn1; G3 over Sn2; G9 is not planned.
  const parents = { Sn1: ['G2'], G2: ['G1'], Sn2: ['G3'], G3: ['G9'] };
  const above = (ids) => {
    const out = new Set();
    const walk = (id) => (parents[id] ?? []).forEach((parent) => { if (!out.has(parent)) { out.add(parent); walk(parent); } });
    ids.forEach(walk);
    return [...out];
  };
  assert.deepEqual(stageTwoNodes({ picks: ['c#D1'], key, plan, above }), ['I-G2', 'I-Sn1'], 'G2 above it, G1 clean');
  assert.deepEqual(stageTwoNodes({ picks: ['c#D2', 'c@I-K1', 'c#D1'], key, plan, above }), ['I-G3', 'I-Sn2', 'I-K1', 'I-G2', 'I-Sn1']);
  assert.throws(() => stageTwoNodes({ picks: ['c#D7'], key, plan, above }), /no defect of/);
});

test('a pass is of one packet: its digest, none recorded, or several', () => {
  const of = (digest, node = 'G1') => ({ node, digest });
  assert.equal(onlyDigest([of('a'), of('b', 'G2'), of('a')], 'G1'), 'a');
  assert.equal(onlyDigest(undefined, 'G1'), null);
  assert.equal(onlyDigest([of('a'), of('b')], 'G1'), MANY_PACKETS);
});

test('completed contract 5 passes all need the same packet digest, including saved runs', () => {
  const pass = Object.fromEntries(PASS_FIELDS.map((name) => [name, null]));
  Object.assign(pass, { pass: 'wording', outcome: 'completed', findings: [], refusals: [], marks: [], modelsUsed: [], toolsCalled: {}, timedOut: false });
  const digest = 'a'.repeat(64);
  const record = { case: 'c', casePath: 'c', node: 'G1', side: 'candidate', run: 1, dryRun: false, sccgVersion: '0.15.0' };
  const first = { ...pass, pass: 'structure', packetDigest: digest };
  for (const packetDigest of [undefined, null, '', ' ', 'b'.repeat(64), MANY_PACKETS]) {
    assert.ok(!validRecord({ ...record, passes: [first, { ...pass, packetDigest }] }));
  }
  assert.ok(!validRecord({ ...record, sccgVersion: '0.14.0', passes: [pass] }));
  assert.ok(!validRecord({ ...record, sccgVersion: '0.12.2', passes: [pass] }, '0.15.0'));
  assert.ok(!validRecord({ ...record, passes: [{ ...pass, packetDigest: 'invalid' }] }));
  assert.ok(validRecord({ ...record, sccgVersion: '0.12.2', passes: [pass] }));
  assert.ok(validRecord({ ...record, passes: [first, { ...pass, packetDigest: digest }] }));
  assert.ok(validRecord({ ...record, passes: [first, { ...pass, outcome: 'incomplete' }] }));
});

test('clean-report takes the same arguments as report', () => {
  const args = ['out', '--baseline', A, '--candidate', B, '--dry-run', '--keyed-only'];
  assert.deepEqual(parseArguments(['clean-report', ...args]), { ...parseArguments(['report', ...args]), stage: 'clean-report' });
});

test('a record taken from an earlier run is that run\'s, the first time and after (#1902)', () => {
  assert.equal(reusedFault({ taken: 'a', pinned: undefined, source: 'a' }), null);
  assert.match(reusedFault({ taken: 'a', pinned: undefined, source: 'b' }), /not the one of the run/);
  assert.match(reusedFault({ taken: 'a', pinned: undefined, source: null }), /not the one of the run/);
  // Once pinned, the source is not needed.
  assert.equal(reusedFault({ taken: 'a', pinned: 'a', source: null }), null);
  assert.match(reusedFault({ taken: 'a', pinned: 'b', source: 'a' }), /changed since/);
});

test('the guidelines assessed are a whole number within the pass (#1902)', () => {
  const build = { sha: 's', sccgVersion: '0.12.0' };
  const planned = { sacmId: 'g', passes: [{ id: 'wording', guidelines: ['CL.1', 'CL.2'] }] };
  const why = (coverage) => recordMismatch({ ...build, dryRun: false, sacmId: 'g', passes: [{ pass: 'wording', coverage }] }, build, false, planned);
  for (const assessed of [null, 0, 1, 2]) assert.equal(why({ assessed }), null, String(assessed));
  assert.equal(why(null), null);
  for (const assessed of [-1, 3, 1.5, '2', NaN, true]) assert.match(why({ assessed }), /guideline\(s\) were assessed/, String(assessed));
});
