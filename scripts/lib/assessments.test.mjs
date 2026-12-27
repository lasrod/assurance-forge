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
