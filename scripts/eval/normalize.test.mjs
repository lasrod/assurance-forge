// node --test scripts/eval/normalize.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { normalizeReport, passCoverage, READERS } from './normalize.mjs';

const against = (identifier) => ({ role: 'claim', identifier, statement: [{ lang: 'en', text: `${identifier} holds.` }] });

// As af-mcp saves it before SCCG 0.12 (report version 5, testdata and the
// pilot): findings citing several guidelines, and pass marks.
const before = {
  format: 'assurance-forge-review',
  version: 5,
  sccgVersion: '0.11.0',
  findings: [
    { id: 'F1', node: 'n1', guidelines: ['EV.7', 'EV.8'], pass: null, problem: 'No version.', repair: 'Name it.', filedAgainst: against('E1'), status: { state: 'open' }, sccgVersion: '0.11.0' },
    { id: 'F2', node: 'n2', guidelines: ['CL.5'], pass: 'wording', problem: 'Vague.', repair: null, filedAgainst: against('G1'), status: { state: 'open' }, sccgVersion: '0.11.0' },
  ],
  marks: [{ node: 'n2', pass: 'structure', filedAgainst: against('G1'), sccgVersion: '0.11.0' }],
};

// As L6c saves it: a finding citing one guideline, and
// guidelines assessed one by one, a cannot_judge with the package that
// stopped it and its state.
const after = {
  format: 'assurance-forge-review',
  version: 14,
  sccgVersion: '0.12.0',
  findings: [
    { id: 'F1', node: 'n2', guideline: 'CL.5', pass: 'wording', problem: 'Vague.', filedAgainst: against('G1'), status: { state: 'open' } },
    // Saved before 0.12 and read as it is (D2).
    { id: 'F0', node: 'n2', guidelines: ['CL.1', 'CL.2'], pass: 'wording', problem: 'Two claims.', filedAgainst: against('G1'), status: { state: 'open' } },
  ],
  assessments: [
    { node: 'n2', pass: 'wording', guideline: 'CL.4', code: 'not_applicable' },
    { node: 'n2', pass: 'wording', guideline: 'CL.1', code: 'no_finding' },
    { node: 'n2', pass: 'wording', guideline: 'CL.3', code: 'cannot_judge', cannotJudge: { package: 'DIRECT_CONTEXT', state: 'partial', reason: 'Cut.' } },
  ],
  marks: [{ node: 'n2', pass: 'structure' }],
};

test('a report from before 0.12 reads with its guideline lists and pass marks', () => {
  const read = normalizeReport(before);
  assert.equal(read.shape, 'pass-marks');
  assert.equal(read.sccgVersion, '0.11.0');
  assert.deepEqual(
    read.findings.map((finding) => [finding.id, finding.node, finding.identifier, finding.pass, finding.guidelines, finding.guideline]),
    [
      ['F1', 'n1', 'E1', null, ['EV.7', 'EV.8'], null],
      ['F2', 'n2', 'G1', 'wording', ['CL.5'], 'CL.5'],
    ],
  );
  assert.deepEqual(read.coverage, [{ node: 'n2', identifier: 'G1', pass: 'structure', guideline: null, assessment: 'no_finding', via: 'mark' }]);
});

test('a report with one guideline per finding and assessments reads per guideline', () => {
  const read = normalizeReport(after);
  assert.equal(read.shape, 'per-guideline');
  assert.deepEqual(
    read.findings.map((finding) => [finding.id, finding.guidelines, finding.guideline]),
    [
      ['F1', ['CL.5'], 'CL.5'],
      ['F0', ['CL.1', 'CL.2'], null],
    ],
  );
  assert.deepEqual(
    read.coverage.map((entry) => [entry.pass, entry.guideline, entry.assessment, entry.via]),
    [
      ['wording', 'CL.4', 'not_applicable', 'assessment'],
      ['wording', 'CL.1', 'no_finding', 'assessment'],
      ['wording', 'CL.3', 'cannot_judge', 'assessment'],
      ['structure', null, 'no_finding', 'mark'],
    ],
  );
});

test('the per-guideline reader is tried first, and either can be replaced', () => {
  assert.deepEqual(
    READERS.map((reader) => reader.shape),
    ['per-guideline', 'pass-marks'],
  );
  const own = { shape: 'mine', reads: () => true, read: () => ({ findings: [], coverage: [] }) };
  assert.equal(normalizeReport(before, [own]).shape, 'mine');
});

test('what is not a review report is refused', () => {
  assert.throws(() => normalizeReport({ format: 'something-else' }), /not a review report/);
  assert.throws(() => normalizeReport(null), /not a review report/);
  assert.throws(() => normalizeReport(before, []), /no reader/);
});

test('a pass is covered by a finding, a mark, or every guideline assessed', () => {
  const read = normalizeReport(before);
  assert.deepEqual(passCoverage(read, { node: 'n2', pass: 'wording' }), { findings: 1, marked: false, assessed: null, covered: true, cannotJudge: [] });
  assert.deepEqual(passCoverage(read, { node: 'n2', pass: 'structure' }), { findings: 0, marked: true, assessed: null, covered: true, cannotJudge: [] });
  assert.deepEqual(passCoverage(read, { node: 'n2', pass: 'sufficiency' }), { findings: 0, marked: false, assessed: null, covered: false, cannotJudge: [] });
  // The one pass of a profile without passes has no id.
  assert.equal(passCoverage(read, { node: 'n1', pass: null }).covered, true);
  assert.equal(passCoverage(read, { node: 'n1', pass: 'wording' }).covered, false);

  const assessedOnly = normalizeReport({ ...after, findings: [], marks: [], assessments: after.assessments.slice(1, 3) });
  const stopped = [{ guideline: 'CL.3', package: 'DIRECT_CONTEXT', state: 'partial' }];
  assert.deepEqual(passCoverage(assessedOnly, { node: 'n2', pass: 'wording', guidelines: ['CL.1', 'CL.3'] }), { findings: 0, marked: false, assessed: 2, covered: true, cannotJudge: stopped });
  assert.deepEqual(passCoverage(assessedOnly, { node: 'n2', pass: 'wording', guidelines: ['CL.1', 'CL.3', 'CL.5'] }), { findings: 0, marked: false, assessed: 2, covered: false, cannotJudge: stopped });
});

test('a finding its reviewer withdrew is no finding and covers no pass', () => {
  const withdrawn = {
    ...before,
    version: 11,
    findings: [
      { ...before.findings[1], status: { state: 'withdrawn' } },
      { ...before.findings[0], id: 'F3', status: { state: 'amended' } },
    ],
    marks: [],
  };
  const read = normalizeReport(withdrawn);
  assert.deepEqual(read.findings.map((finding) => finding.id), ['F3']);
  assert.deepEqual(read.withdrawn.map((finding) => finding.id), ['F2']);
  assert.deepEqual(passCoverage(read, { node: 'n2', pass: 'wording' }), { findings: 0, marked: false, assessed: null, covered: false, cannotJudge: [] });
  // Even when handed a normalized report that still holds one.
  const unfiltered = { ...read, findings: [...read.findings, ...read.withdrawn] };
  assert.equal(passCoverage(unfiltered, { node: 'n2', pass: 'wording' }).covered, false);
  // Per guideline too.
  const after11 = normalizeReport({ ...after, findings: [{ ...after.findings[0], status: { state: 'withdrawn' } }] });
  assert.deepEqual(after11.findings, []);
  assert.equal(after11.withdrawn.length, 1);
});

// Fail closed (#1415, fifth review): a field the eval counts by is never
// read with a default.
test('a report missing what the eval counts by is refused, never defaulted', () => {
  const without = (entry, name) => Object.fromEntries(Object.entries(entry).filter(([key]) => key !== name));
  assert.throws(() => normalizeReport(without(before, 'findings')), /no findings list/);
  assert.throws(() => normalizeReport(without(before, 'marks')), /no marks list/);
  assert.throws(() => normalizeReport(without(before, 'version')), /no version/);
  for (const name of ['id', 'node', 'pass', 'guidelines', 'problem', 'status']) {
    assert.throws(() => normalizeReport({ ...before, findings: [without(before.findings[0], name)] }), /the review report has/, name);
  }
  assert.throws(() => normalizeReport({ ...before, findings: [{ ...before.findings[0], guidelines: [] }] }), /citing no guideline/);
  assert.throws(() => normalizeReport({ ...before, findings: [{ ...before.findings[0], status: {} }] }), /without its state/);
  assert.throws(() => normalizeReport({ ...before, marks: [without(before.marks[0], 'pass')] }), /mark without its node or pass/);
  // The per-guideline shape: an unknown assessment code, finding, or none,
  // is refused; a cannot_judge names its package and state, and no other
  // code does.
  assert.throws(() => normalizeReport({ ...after, assessments: [{ node: 'n2', pass: 'wording', guideline: 'CL.9', code: 'something new' }] }), /does not know/);
  assert.throws(() => normalizeReport({ ...after, assessments: [{ node: 'n2', pass: 'wording', guideline: 'CL.9', code: 'finding' }] }), /does not know/);
  assert.throws(() => normalizeReport({ ...after, assessments: [{ node: 'n2', pass: 'wording', guideline: 'CL.9' }] }), /does not know/);
  assert.throws(() => normalizeReport({ ...after, assessments: [{ node: 'n2', pass: 'wording', code: 'no_finding' }] }), /without its node, pass or guideline/);
  assert.throws(() => normalizeReport({ ...after, assessments: [{ node: 'n2', pass: 'wording', guideline: 'CL.9', code: 'cannot_judge' }] }), /without its package/);
  assert.throws(() => normalizeReport({ ...after, assessments: [{ node: 'n2', pass: 'wording', guideline: 'CL.9', code: 'cannot_judge', cannotJudge: { package: 'PARENT' } }] }), /without its package or state/);
  assert.throws(() => normalizeReport({ ...after, assessments: [{ node: 'n2', pass: 'wording', guideline: 'CL.9', code: 'no_finding', cannotJudge: { package: 'PARENT', state: 'partial' } }] }), /package on another code/);
  assert.throws(() => normalizeReport(without(after, 'marks')), /no marks list/);
  assert.throws(() => passCoverage(normalizeReport(before), { node: 'n1', pass: undefined }), /a pass is its id or null/);
});

test('contract 5 blockers retain the explanation and reject duplicate assessments or supplied states', () => {
  const cannotJudge = { package: 'EVIDENCE_PATH', reason: 'The supplier argument is missing.' };
  const blocked = { node: 'n2', pass: 'wording', guideline: 'CL.3', code: 'cannot_judge', cannotJudge };
  const read = (...assessments) => normalizeReport({ ...after, sccgVersion: '0.15.0', assessments });
  assert.deepEqual(read(blocked).coverage[0].cannotJudge, cannotJudge);
  assert.throws(() => read(blocked, blocked), /repeated assessment/);
  for (const change of [{ reason: ' ' }, { state: 'available' }]) {
    assert.throws(() => read({ ...blocked, cannotJudge: { ...cannotJudge, ...change } }), /cannot_judge/);
  }
});

test('the original assessment version determines whether a blocker needs a state', () => {
  const blocked = after.assessments[2];
  const read = (sccgVersion, assessment) => normalizeReport({ ...after, sccgVersion, assessments: [assessment] });
  const reasonOnly = { ...blocked, cannotJudge: { package: 'PARENT', reason: 'Missing' } };
  assert.throws(() => read('0.12.2', reasonOnly), /cannot_judge/);
  assert.throws(() => read('0.15.0', { ...reasonOnly, sccgVersion: '0.12.2' }), /cannot_judge/);
  assert.doesNotThrow(() => read('0.15.0', { ...blocked, sccgVersion: '0.12.2' }));
  assert.doesNotThrow(() => read('0.14.0', reasonOnly));
});

test('a guideline can occur only once per node even across passes', () => {
  const one = after.assessments[0];
  assert.throws(() => normalizeReport({ ...after, assessments: [one, { ...one, pass: 'structure' }] }), /repeated assessment/);
});

test('a reviewer with assess must cover the current guidelines, even if a finding moved passes', () => {
  const read = normalizeReport({ ...after, findings: after.findings.slice(0, 1), assessments: [], marks: [] });
  const pass = { node: 'n2', pass: 'wording', guidelines: ['CL.5', 'CL.6'] };
  assert.deepEqual(passCoverage(read, pass), { findings: 1, marked: false, assessed: 1, covered: false, cannotJudge: [] });
  assert.equal(passCoverage(read, { ...pass, guidelines: ['CL.6'] }).findings, 0);
  assert.equal(passCoverage(read, { ...pass, pass: 'structure', guidelines: ['CL.5'] }).covered, true);
  assert.equal(passCoverage(read, { ...pass, recordsAssessments: false }).covered, true);
  assert.equal(passCoverage(read, { ...pass, guidelines: [] }).covered, false);
  assert.equal(passCoverage(normalizeReport(after), { ...pass, pass: 'structure' }).covered, true);
});
