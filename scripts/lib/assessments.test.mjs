import assert from 'node:assert/strict';
import { test } from 'node:test';
import { recordsAssessments, reportAssessments, stoppingPackages } from './assessments.mjs';

const at = { node: 'n1', pass: 'wording', guidelines: ['CL.1', 'CL.2', 'CL.3', 'CL.5'] };
const finding = (guideline, state = 'open', more = {}) => ({ node: 'n1', pass: 'wording', guidelines: [guideline], status: { state }, ...more });
const assessed = (guideline, code, more = {}) => ({ node: 'n1', pass: 'wording', guideline, code, ...more });

test('each guideline stands by its finding, its assessment, or the mark, in that order', () => {
  const report = {
    findings: [finding('CL.1'), finding('CL.2', 'closed'), finding('CL.3', 'open', { node: 'n2' })],
    assessments: [assessed('CL.1', 'no_finding'), assessed('CL.2', 'cannot_judge', { cannotJudge: { package: 'DIRECT_CONTEXT', state: 'partial' } }), assessed('CL.3', 'not_applicable', { pass: 'structure' })],
    marks: [],
  };
  const stands = reportAssessments(report, at);
  assert.deepEqual([...stands.codes], [['CL.1', 'finding'], ['CL.2', 'cannot_judge']]);
  assert.deepEqual(stands.cannotJudge, [{ guideline: 'CL.2', package: 'DIRECT_CONTEXT', state: 'partial' }]);
  assert.deepEqual(stands.left, ['CL.3', 'CL.5']);
  assert.equal(stands.findings, 1);
  // A mark is no_finding for those not assessed otherwise.
  const marked = reportAssessments({ ...report, marks: [{ node: 'n1', pass: 'wording' }] }, at);
  assert.deepEqual([...marked.codes.values()], ['finding', 'cannot_judge', 'no_finding', 'no_finding']);
  assert.deepEqual(marked.left, []);
});

test('no report leaves every guideline, and a pass with no id is only itself', () => {
  assert.deepEqual(reportAssessments(null, at).left, at.guidelines);
  const report = { marks: [{ node: 'n1' }] };
  assert.deepEqual(reportAssessments(report, at).left, at.guidelines);
  assert.deepEqual(reportAssessments(report, { ...at, pass: null }).left, []);
});

test('a reviewer records assessments when it has assess, under any server', () => {
  assert.ok(recordsAssessments(['mcp__assurance-forge__assess']));
  assert.ok(recordsAssessments(['assess']));
  assert.ok(!recordsAssessments(['mcp__assurance-forge__mark_nothing_found']));
  assert.ok(!recordsAssessments(undefined));
});

test('available supporting data can still prevent judgment', () => {
  assert.deepEqual(stoppingPackages([{ id: 'SELECTED_CLAIM', state: 'available' }, { id: 'EVIDENCE_PATH', state: 'available' }, { id: 'USER_REVIEW_INTENT', state: 'available' }]), ['EVIDENCE_PATH']);
  const cannotJudge = { package: 'EVIDENCE_PATH', reason: 'The cited module is missing.' };
  assert.deepEqual(reportAssessments({ assessments: [assessed('CL.2', 'cannot_judge', { cannotJudge })] }, at).cannotJudge, [{ guideline: 'CL.2', ...cannotJudge }]);
});

test('a blocker of an earlier release keeps its state and its reason', () => {
  const cannotJudge = { package: 'DIRECT_CONTEXT', state: 'partial', reason: 'Cut.' };
  const report = { sccgVersion: '0.12.2', assessments: [assessed('CL.2', 'cannot_judge', { cannotJudge })] };
  assert.deepEqual(reportAssessments(report, at).cannotJudge, [{ guideline: 'CL.2', ...cannotJudge }]);
});

test('before recorded assessments only partial or required unavailable data can stop a judgment', () => {
  const packages = [
    { id: 'PARENT', state: 'available', required: true },
    { id: 'DIRECT_CONTEXT', state: 'partial', required: false },
    { id: 'EVIDENCE_ITEM', state: 'not_implemented', required: false },
    { id: 'CHILDREN', state: 'withheld', required: true },
    { id: 'STRATEGY', state: 'not_implemented', required: true },
    { id: 'CHANGE_HISTORY', state: 'empty', required: true },
  ];
  assert.deepEqual(stoppingPackages(packages, '0.11.0'), ['DIRECT_CONTEXT', 'CHILDREN', 'STRATEGY']);
  assert.deepEqual(stoppingPackages(packages, '0.14.0'), packages.map(({ id }) => id));
});

test('nightly refuses malformed assessments even beside a pass mark', () => {
  const read = (...assessments) => reportAssessments({ sccgVersion: '0.15.0', assessments, marks: [{ node: 'n1', pass: 'wording' }] }, at);
  for (const code of ['unknown', 'finding']) assert.throws(() => read(assessed('CL.1', code)), /does not know/);
  assert.throws(() => reportAssessments({ assessments: null }, at), /list of assessments/);
  const one = assessed('CL.1', 'no_finding');
  assert.throws(() => read(one, one), /repeated assessment/);
  assert.throws(() => read(one, { ...one, pass: 'other' }), /repeated assessment/);
  for (const cannotJudge of [undefined, {}, { package: ' ', reason: 'Missing' }, { package: 'PARENT' }]) {
    assert.throws(() => read(assessed('CL.1', 'cannot_judge', { cannotJudge })), /cannot_judge/);
  }
  assert.doesNotThrow(() => read(one, { ...one, node: 'n2' }));
});

test('nightly follows the guideline into its current pass, without counting an old pass twice', () => {
  const report = { findings: [{ node: 'n1', guideline: 'CL.1', pass: 'structure', status: { state: 'open' } }, finding('CL.2', 'open', { pass: null, node: 'n2' })] };
  const now = reportAssessments(report, at);
  assert.equal(now.codes.get('CL.1'), 'finding');
  assert.equal(now.findings, 1);
  assert.equal(reportAssessments(report, { ...at, pass: 'structure', guidelines: ['SU.1'] }).findings, 0);
});

test('a nightly pass without guidelines cannot pass even with a mark', () => {
  const report = { marks: [{ node: at.node, pass: at.pass }] };
  for (const guidelines of [[], null, 'CL.1', ['']]) {
    assert.throws(() => reportAssessments(report, { ...at, guidelines }), /wording.*no guidelines/);
  }
});
