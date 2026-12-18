// node --test scripts/eval/eval-lib.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  allTreeRows,
  expectedSccg,
  failedPasses,
  folderName,
  mergedPasses,
  isFullModelId,
  parseAgentDefinition,
  parseArguments,
  parseCaseSpec,
  passOutcome,
  passPrompt,
  NO_PACKET_CODES,
  pinFailures,
  planFailures,
  resumeAction,
  RETRIED_OUTCOMES,
  sameRunSettings,
  schedule,
  sessionTools,
  unitDone,
  UsageError,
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
  // Neither a build, a report nor a dry run reaches a model.
  assert.doesNotThrow(() => parseArguments(['build', 'out', '--baseline', A, '--candidate', B]));
  assert.doesNotThrow(() => parseArguments(['report', 'out', '--baseline', A, '--candidate', B]));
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
  assert.deepEqual(expectedSccg({ baseline: A, candidate: B, expectSccg: null }), { baseline: '0.11.0', candidate: '0.12.0' });
  assert.deepEqual(expectedSccg({ baseline: A, candidate: A, expectSccg: null }), { baseline: '0.11.0', candidate: '0.11.0' });
  assert.deepEqual(expectedSccg({ baseline: A, candidate: B, expectSccg: { baseline: '1', candidate: '2' } }), { baseline: '1', candidate: '2' });
});

const builds = { baseline: { sccgVersion: '0.11.0' }, candidate: { sccgVersion: '0.12.0' } };
const expected = { baseline: '0.11.0', candidate: '0.12.0' };
const model = 'claude-sonnet-5-5';
const version = '2.1.322 (Claude Code)';
const session = { model, claudeCodeVersion: '2.1.322' };

test('the pins hold when the versions, the model and Claude Code all match', () => {
  assert.deepEqual(pinFailures({ expected, builds, model, claudeVersions: [version, version], sessions: [session, session] }), []);
});

test('a commit reporting another SCCG is refused', () => {
  const failures = pinFailures({ expected, builds: { ...builds, candidate: { sccgVersion: '0.11.0' } }, model, claudeVersions: [version] });
  assert.deepEqual(failures, ['the candidate reports SCCG 0.11.0, not 0.12.0']);
  assert.match(pinFailures({ expected, builds: { baseline: {}, candidate: builds.candidate }, model, claudeVersions: [version] })[0], /baseline reports SCCG nothing/);
});

test('Claude Code changing over the run, or unknown, is refused', () => {
  assert.match(pinFailures({ expected, builds, model, claudeVersions: [version, '2.1.400 (Claude Code)'] })[0], /differs/);
  assert.match(pinFailures({ expected, builds, model, claudeVersions: [null] })[0], /unknown/);
  assert.match(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [session, { model, claudeCodeVersion: '2.1.400' }] })[0], /several Claude Code versions/);
  assert.match(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [{ model, claudeCodeVersion: '2.1.400' }] })[0], /but claude --version says/);
});

test('a session on another model is refused', () => {
  const failures = pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [session, { ...session, model: 'claude-opus-5-5' }] });
  assert.deepEqual(failures, ['a session ran on model "claude-opus-5-5", not "claude-sonnet-5-5"']);
  // A session with no init event says no model: that is refused too.
  assert.equal(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [{ model: null, claudeCodeVersion: '2.1.322' }] }).length, 1);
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
});

test('only a session that did not run as a review is tried again', () => {
  assert.deepEqual(RETRIED_OUTCOMES, ['not-started', 'no-result', 'error', 'check-failed']);
  for (const kept of ['completed', 'incomplete', 'not-saved', 'timed-out', 'over-budget', 'over-turns']) assert.ok(!RETRIED_OUTCOMES.includes(kept));
});

test('a run goes on only with the same commits, cases, runs, model, prompt and limits', () => {
  const manifest = {
    sides: { baseline: { sha: 'a' }, candidate: { sha: 'b' } },
    cases: [{ path: 'c', nodes: ['G1'], sha256: 'h' }],
    runs: 5,
    model: 'claude-sonnet-5-5',
    dryRun: false,
    promptTemplateSha256: 'p',
    budgetUsdPerSession: 1,
    timeoutMinutesPerSession: 15,
    concurrency: 2,
    date: 'then',
    seed: 1,
  };
  assert.ok(sameRunSettings(manifest, { ...manifest, date: 'now', seed: 2 }));
  for (const [field, value] of [
    ['sides', { baseline: { sha: 'a' }, candidate: { sha: 'c' } }],
    ['cases', [{ path: 'c', nodes: ['G1', 'G2'], sha256: 'h' }]],
    ['runs', 3],
    ['model', 'claude-opus-5-5'],
    ['dryRun', true],
    ['promptTemplateSha256', 'q'],
    ['budgetUsdPerSession', 0.3],
    ['timeoutMinutesPerSession', 10],
    ['concurrency', 1],
  ]) {
    assert.ok(!sameRunSettings(manifest, { ...manifest, [field]: value }), field);
  }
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

test('the two sides must plan the same nodes of each case', () => {
  const plan = (side, path, identifiers) => ({ side, spec: { path }, plan: { nodes: identifiers.map((identifier) => ({ identifier })) } });
  assert.deepEqual(planFailures([plan('baseline', 'a', ['G1', 'S1']), plan('candidate', 'a', ['S1', 'G1'])]), []);
  assert.deepEqual(planFailures([plan('baseline', 'a', ['G1', 'S1']), plan('candidate', 'a', ['G1', 'D1'])]), [
    'a: the two sides plan other nodes (baseline only: S1; candidate only: D1)',
  ]);
  assert.equal(planFailures([plan('baseline', 'a', ['G1']), plan('candidate', 'a', ['G1']), plan('baseline', 'b', ['G2']), plan('candidate', 'b', [])]).length, 1);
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
  assert.equal(pinFailures({ expected, builds, model, claudeVersions: [version], sessions: [{ model: 'claude-opus-5-5', claudeCodeVersion: null }] }).length, 1);
});

test('a run going on keeps results, checks again what the harness failed to check, and reruns the rest', () => {
  assert.equal(resumeAction(null), 'run');
  assert.equal(resumeAction({ outcome: 'completed' }), 'keep');
  assert.equal(resumeAction({ outcome: 'incomplete' }), 'keep');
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
  assert.equal(unitDone(planned, { passes: [done('wording'), done('structure'), done('sufficiency', 'incomplete')] }), true);
  assert.equal(unitDone([{ id: null }], { passes: [done(null)] }), true);
});

test("a unit's record keeps the passes finished before, in the planned order", () => {
  const earlier = [done('wording'), done('structure', 'error')];
  const now = [done('structure')];
  assert.deepEqual(mergedPasses(planned, now, earlier), [done('wording'), done('structure')]);
  assert.deepEqual(mergedPasses(planned, [done('sufficiency'), done('wording', 'incomplete')]), [done('wording', 'incomplete'), done('sufficiency')]);
  assert.deepEqual(mergedPasses(planned, []), []);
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
    failedPasses(planned).map((pass) => pass.outcome),
    ['error', 'error', 'error'],
  );
  // A run going on keeps the finished two, and runs the third again.
  assert.deepEqual(
    passes.map((pass) => resumeAction(pass)),
    ['keep', 'keep', 'run'],
  );
});
