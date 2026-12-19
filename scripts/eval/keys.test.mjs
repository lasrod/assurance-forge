// node --test scripts/eval/keys.test.mjs
// The review eval's answer keys (L9, T1): each names nodes of its case and
// guidelines of the submodule's SCCG, with `since` and `sinceBy` right
// against the baseline's profiles; its match words name the defect, never
// the words of a node it counts on or of a clean node; together they cover
// every guideline; and they and their cases are what frozen.json froze.
// The catalogue comes from the SCCG submodule:
// git submodule update --init external/safety-case-core-guidelines
import assert from 'node:assert/strict';
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative } from 'node:path';
import { test } from 'node:test';
import { createHash } from 'node:crypto';
import { CASES_FOLDER, FROZEN, JUDGING, WRITTEN_PROFILES, caseNodes, addedSince, caseTexts, catalogueThere, fileSha256, frozenFiles, frozenProblems, frozenScope, genericAlone, judgeFlags, judgingProblems, keyProblems, keysInFolder, matchForm, matchProblems, readBaseline, readWritten, readCase, readCaseTexts, readCatalogue, readKeys, repo, repoPath, uncovered } from './keys.mjs';

const fileSha256Of = (file) => createHash('sha256').update(readFileSync(file)).digest('hex');
const catalogue = catalogueThere() ? readCatalogue() : null;
const baseline = readBaseline();
const written = readWritten();
const needsCatalogue = { skip: catalogue === null && 'the SCCG submodule is not checked out' };

test('each key names nodes of its case and guidelines of the catalogue, with since and sinceBy right', needsCatalogue, () => {
  const keys = readKeys();
  assert.ok(keys.length >= 8, `${keys.length} keys`);
  const wrong = [];
  for (const { path, key } of keys) {
    assert.ok(key.case.startsWith(`${CASES_FOLDER}/`), `${path}: ${key.case} is not under ${CASES_FOLDER}`);
    for (const problem of keyProblems(key, readCase(key.case), catalogue, baseline, written)) wrong.push(`${path}: ${problem}`);
  }
  assert.deepEqual(wrong, []);
});

// A finding scores on a node when it names the defect's words; words the
// node itself says would score a finding that only quotes it.
test("no key's match words are found in what a node it counts on, or a clean node, says", () => {
  const wrong = [];
  for (const { path, key } of readKeys()) for (const problem of matchProblems(key, readCaseTexts(key.case))) wrong.push(`${path}: ${problem}`);
  assert.deepEqual(wrong, []);
});

test('the keys together plant a defect under every guideline of the release they were written against', () => {
  assert.deepEqual(uncovered(readKeys().map(({ key }) => key), written), []);
});

// A later release in the submodule may add guidelines: the eval cannot
// measure one until a planted defect for it is written, judged and frozen.
// Shown here, never a failure, so the bump itself is not blocked.
test('guidelines the submodule adds since the keys were written', needsCatalogue, (t) => {
  const added = addedSince(written, catalogue);
  if (added.length) t.todo(`SCCG ${catalogue.sccg_version} adds ${added.join(', ')}, which no key plants yet: write a defect for each, judge and freeze it`);
  t.diagnostic(added.length ? `not yet measured: ${added.join(', ')}` : `SCCG ${catalogue.sccg_version} adds no guideline to ${written.sccg_version}'s`);
});

test('a guideline a later release adds is listed apart, and coverage stays that of the written release', () => {
  const later = { ...written, sccg_version: '0.12.2', guidelines: [...written.guidelines, { id: 'EV.11' }] };
  assert.deepEqual(addedSince(written, later), ['EV.11']);
  assert.deepEqual(addedSince(written, written), []);
  const keys = readKeys().map(({ key }) => key);
  assert.deepEqual(uncovered(keys, written), []);
  assert.deepEqual(uncovered(keys, later), ['EV.11']);
});

test('the cases and keys are what frozen.json froze', () => {
  const frozen = JSON.parse(readFileSync(join(repo, FROZEN), 'utf8')).files;
  const files = frozenFiles(readKeys());
  assert.deepEqual(Object.keys(frozen).sort(), files, 'frozen.json lists other files than the keys and their cases');
  for (const path of files) assert.equal(fileSha256(path), frozen[path], `${path} is not the file frozen.json froze: a change to it is reviewed, then frozen again (node scripts/eval/freeze-keys.mjs)`);
});

// Each case and key as frozen passed two independent judges (judge-keys.mjs),
// on the Claude plan, in one round, with nothing flagged: every judgement of
// these very bytes is kept, with the hashes of the bytes its prompt was
// built from, and none of them may fail.
test('two judges of one round passed each case and key as frozen, and none failed it', () => {
  const frozen = JSON.parse(readFileSync(join(repo, FROZEN), 'utf8')).files;
  const judged = readdirSync(join(repo, JUDGING), { recursive: true })
    .filter((name) => /\.judge\d+\.json$/.test(name))
    .map((name) => ({ ...JSON.parse(readFileSync(join(repo, JUDGING, name), 'utf8')), round: dirname(name.replaceAll('\\', '/')) }));
  const wrong = [];
  for (const { path, key } of readKeys()) {
    const asFrozen = (file) => frozen[file] === fileSha256(file) && frozen[file];
    wrong.push(...judgingProblems(judged, { path, key, answersSha256: asFrozen(path), caseSha256: asFrozen(key.case), catalogueSha256: asFrozen(WRITTEN_PROFILES) }));
  }
  assert.deepEqual(wrong, []);
});

test("a judge's flags: every defect yes on all four, no clear node, and a pass", () => {
  const keyOf = { defects: [{ id: 'D1' }, { id: 'D2' }], clean: ['G1'] };
  const yes = { present: 'yes', guidelineProblem: 'yes', wouldFlag: 'yes', matchOk: 'yes' };
  const verdict = (fields = {}) => ({ defects: [{ id: 'D1', ...yes }, { id: 'D2', ...yes }], otherNodes: [{ node: 'G1', severity: 'minor', guidelines: ['CL.5'] }], verdict: 'pass', ...fields });
  assert.deepEqual(judgeFlags(verdict(), keyOf), []);
  assert.deepEqual(judgeFlags(verdict({ defects: [{ id: 'D1', ...yes, matchOk: 'no' }, { id: 'D2', ...yes }] }), keyOf), ['D1 matchOk=no']);
  assert.deepEqual(judgeFlags(verdict({ defects: [{ id: 'D1', ...yes, wouldFlag: 'unsure' }, { id: 'D2', ...yes }] }), keyOf), ['D1 wouldFlag=unsure']);
  assert.deepEqual(judgeFlags(verdict({ defects: [{ id: 'D1', ...yes }] }), keyOf), ['D2 not judged']);
  assert.deepEqual(judgeFlags(verdict({ otherNodes: [{ node: 'G1', severity: 'clear', guidelines: ['CL.5'] }] }), keyOf), ['G1 clear CL.5']);
  // #1429: with the key, only a clean node clearly defective counts, and
  // the judge's verdict word is not read; without it, both are.
  assert.deepEqual(judgeFlags(verdict({ otherNodes: [{ node: 'G2', severity: 'clear', guidelines: ['CL.5'] }], verdict: 'fail' }), keyOf), []);
  assert.deepEqual(judgeFlags(verdict({ otherNodes: [{ node: 'G2', severity: 'clear', guidelines: ['CL.5'] }], verdict: 'fail' })), ['G2 clear CL.5', 'verdict fail']);
  assert.deepEqual(judgeFlags(null, keyOf), ['no JSON answer']);
});

test('the judges of the frozen bytes pass only as a pair of one round, and any failure of them blocks', () => {
  const keyOf = { sccg: '0.12.0', defects: [{ id: 'D1' }] };
  const yes = { id: 'D1', present: 'yes', guidelineProblem: 'yes', wouldFlag: 'yes', matchOk: 'yes' };
  const record = (round, judge, fields = {}) => ({ answers: 'k.answers.json', round, judge, hashedAt: 'prompt', answersSha256: 'K', caseSha256: 'C', catalogueVersion: '0.12.0', catalogueSha256: 'S', billingSource: 'none', model: 'claude-opus-5-5', verdict: { defects: [yes], otherNodes: [], verdict: 'pass' }, ...fields });
  const of = (records) => judgingProblems(records, { path: 'k.answers.json', key: keyOf, answersSha256: 'K', caseSha256: 'C', catalogueSha256: 'S' });
  assert.deepEqual(of([record('r1', 1), record('r1', 2)]), []);
  // Judges of two rounds never pair.
  assert.match(of([record('r1', 1), record('r2', 2)]).join(), /no round in which judges 1 and 2 both passed/);
  // A failing judgement of the same bytes blocks, even beside a passing pair.
  assert.match(of([record('r1', 1), record('r1', 2), record('r2', 1, { verdict: { defects: [{ ...yes, present: 'no' }], otherNodes: [], verdict: 'fail' } })]).join(), /judge 1 of r2 did not pass it as frozen \(D1 present=no\)/);
  // A pass that answers matchOk no, or wouldFlag unsure, is no pass.
  assert.match(of([record('r1', 1), record('r1', 2, { verdict: { defects: [{ ...yes, matchOk: 'no' }], otherNodes: [], verdict: 'pass' } })]).join(), /D1 matchOk=no/);
  assert.match(of([record('r1', 1), record('r1', 2, { verdict: { defects: [{ ...yes, wouldFlag: 'unsure' }], otherNodes: [], verdict: 'pass' } })]).join(), /D1 wouldFlag=unsure/);
  // A session that gave no judgement (stopped, timed out, crashed) is no
  // record of a pass or a failure; a real fail still blocks.
  const none = { outcome: 'no-judgement', reason: 'timed out', hashedAt: undefined, verdict: null };
  assert.deepEqual(of([record('r1', 1), record('r1', 2), record('r2', 1, none), record('r2', 2, { ...none, reason: 'stopped: billing' })]), []);
  // Marked no-judgement, it is ignored whatever else it carries.
  assert.deepEqual(of([record('r1', 1), record('r1', 2), record('r2', 1, { ...none, hashedAt: 'prompt' })]), []);
  assert.match(of([record('r1', 1), record('r1', 2), record('r2', 1, none), record('r2', 2, { verdict: { defects: [{ ...yes, present: 'no' }], otherNodes: [], verdict: 'fail' } })]).join(), /judge 2 of r2 did not pass/);
  assert.match(of([record('r1', 1), record('r1', 2, none)]).join(), /no round in which judges 1 and 2 both passed/);
  // Records of other bytes, hashed after the session, or off the plan.
  assert.deepEqual(of([record('r1', 1), record('r1', 2), record('r0', 1, { answersSha256: 'old', verdict: null })]), []);
  assert.match(of([record('r1', 1), record('r1', 2, { hashedAt: undefined })]).join(), /no round/);
  assert.match(of([record('r1', 1), record('r1', 2, { billingSource: 'api' })]).join(), /billing api/);
  // Judged against another kept catalogue, or none recorded: no pass.
  assert.match(of([record('r1', 1), record('r1', 2, { catalogueSha256: 'other' })]).join(), /no round/);
  assert.match(of([record('r1', 1), record('r1', 2, { catalogueSha256: undefined, catalogueVersion: undefined })]).join(), /no round/);
  assert.match(of([record('r1', 1), record('r1', 2, { catalogueVersion: '0.11.0' })]).join(), /no round/);
});

test('no case folder holds a key', () => {
  assert.deepEqual(keysInFolder(join(repo, CASES_FOLDER)), []);
});

// The checks themselves, on a case and a catalogue made up here, so a
// check that could not fail is seen to fail.
const XMI = `<argumentPackage>
  <argumentElement xmi:type="sacm:Claim" xmi:id="G1"></argumentElement>
  <argumentElement xmi:type="sacm:Claim" xmi:id="G2"></argumentElement>
  <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"></argumentElement>
  <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"></argumentElement>
  <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"></argumentElement>
  <argumentElement xmi:type="sacm:Claim" xmi:id="A1" assertionDeclaration="assumed"></argumentElement>
  <argumentElement xmi:type="sacm:Claim" xmi:id="J1" assertionDeclaration="axiomatic"></argumentElement>
  <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" reasoning="S1"></argumentElement>
  <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G2"></argumentElement>
  <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"></argumentElement>
  <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X2" source="A1" target="G1"></argumentElement>
  <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X3" source="J1" target="S1"></argumentElement>
</argumentPackage>`;
const CATALOGUE = {
  sccg_version: '0.12.0',
  guidelines: ['CL.1', 'EV.4', 'EV.10', 'SU.7', 'SU.1', 'AR.2'].map((id) => ({ id })),
  review_profiles: [
    { applies_to: ['GSN Goal'], guideline_ids: ['CL.1', 'EV.10', 'SU.7', 'SU.1'] },
    { applies_to: ['GSN Strategy'], guideline_ids: ['AR.2', 'EV.10', 'SU.1'] },
    { applies_to: ['GSN Solution'], guideline_ids: ['EV.4', 'EV.10', 'SU.7', 'SU.1'] },
    { applies_to: ['GSN Context'], guideline_ids: ['SU.1'] },
    { applies_to: ['GSN Assumption'], guideline_ids: ['SU.1'] },
    { applies_to: ['GSN Justification'], guideline_ids: ['SU.1', 'SU.7'] },
  ],
};
const BASELINE = {
  sccg_version: '0.11.0',
  review_profiles: [
    { applies_to: ['GSN Goal'], guideline_ids: ['CL.1'] },
    { applies_to: ['GSN Strategy'], guideline_ids: ['AR.2'] },
    { applies_to: ['GSN Solution'], guideline_ids: ['EV.4', 'SU.7'] },
    { applies_to: ['GSN Justification'], guideline_ids: ['SU.7'] },
  ],
};
const defect = (fields) => ({ id: 'D1', title: 't', node: 'G2', kind: 'Goal', guideline: 'CL.1', also: [], countOn: ['G2'], match: '\\b(?:word)\\b', since: '0.11', sinceBy: [{ node: 'G2', guideline: 'CL.1', since: '0.11' }], reading: 'unchanged', say: 's', source: 'CL.1 examples.bad', ...fields });
const key = (defects, rest = {}) => ({ sccg: '0.12.0', planted: defects.length, defects, clean: ['G1'], cleanFrom: { G1: 'CL.1 examples.good' }, others: ['S1', 'Sn1', 'C1', 'A1', 'J1'], ...rest });

test('a case is read as Assurance Forge reads its constructs', () => {
  assert.deepEqual(Object.fromEntries(caseNodes(XMI)), { G1: 'Goal', G2: 'Goal', S1: 'Strategy', Sn1: 'Solution', C1: 'Context', A1: 'Assumption', J1: 'Justification' });
});

test('a sound key passes, and each kind of fault in one is found', () => {
  const nodes = caseNodes(XMI);
  assert.deepEqual(keyProblems(key([defect()]), nodes, CATALOGUE, BASELINE, CATALOGUE), []);
  const found = (bad) => keyProblems(bad, nodes, CATALOGUE, BASELINE, CATALOGUE).join('\n');
  assert.match(found(key([defect({ node: 'G9', countOn: ['G9'] })])), /G9 is not in the case/);
  assert.match(found(key([defect({ guideline: 'CL.9' })])), /CL\.9 is not in SCCG/);
  assert.match(found(key([defect({ guideline: 'EV.4' })])), /EV\.4 is not reviewed on a Goal/);
  assert.match(found(key([defect({ kind: 'Strategy' })])), /is a Goal, not a Strategy/);
  assert.match(found(key([defect({ also: ['XX.1'] })])), /XX\.1, in also/);
  // since and sinceBy come from the two catalogues, for every node and
  // guideline a finding may count under.
  const ev10 = { guideline: 'EV.10', sinceBy: [{ node: 'G2', guideline: 'EV.10', since: '0.12' }] };
  assert.match(found(key([defect(ev10)])), /since is 0\.11, and the earliest release that reviews it where it counts is 0\.12/);
  assert.deepEqual(keyProblems(key([defect({ ...ev10, since: '0.12' })]), nodes, CATALOGUE, BASELINE, CATALOGUE), []);
  assert.match(found(key([defect({ guideline: 'EV.10', since: '0.12' })])), /sinceBy is \[G2 CL\.1 0\.11\], and the two catalogues give \[G2 EV\.10 0\.12\]/);
  // An also, or a node counted on, that a baseline reviewer reviews makes
  // the defect findable from 0.11: SU.7 on the Solution as well as the Goal.
  const bothKey = (fields) => key([defect({ guideline: 'SU.7', countOn: ['G2', 'Sn1'], ...fields })]);
  const bothSinceBy = [{ node: 'G2', guideline: 'SU.7', since: '0.12' }, { node: 'Sn1', guideline: 'SU.7', since: '0.11' }];
  assert.deepEqual(keyProblems(bothKey({ since: '0.11', sinceBy: bothSinceBy }), nodes, CATALOGUE, BASELINE, CATALOGUE), []);
  assert.match(keyProblems(bothKey({ since: '0.12', sinceBy: bothSinceBy }), nodes, CATALOGUE, BASELINE, CATALOGUE).join('\n'), /since is 0\.12, and the earliest .* is 0\.11/);
  assert.match(found(key([defect({ also: ['EV.10'] })])), /sinceBy is \[G2 CL\.1 0\.11\], and the two catalogues give \[G2 CL\.1 0\.11, G2 EV\.10 0\.12\]/);
  assert.match(found(key([defect({ reading: 'D5-changed' })])), /only EV\.4 and EV\.1/);
  assert.match(found(key([defect({ countOn: ['G1'] })])), /countOn does not hold its node|clean node G1 is one a defect is counted on/);
  assert.match(found(key([defect({ match: '(' })])), /not a regular expression/);
  assert.match(found(key([defect({ match: 'word' })])), /match is not of the form/);
  assert.match(found(key([defect()], { others: ['S1', 'Sn1', 'C1', 'A1'] })), /J1 is neither planted, clean nor other/);
  assert.match(found(key([defect()], { others: ['S1', 'Sn1', 'C1', 'A1', 'J1', 'G1'] })), /G1 is listed in more than one/);
  assert.match(found(key([defect()], { planted: 2 })), /says 2 are planted and lists 1/);
  assert.match(found(key([defect(), defect({ id: 'D2' })])), /G2 carries another planted defect/);
  assert.match(found(key([defect()], { cleanFrom: {} })), /G1 has no cleanFrom/);
  assert.deepEqual(uncovered([key([defect()])], CATALOGUE), ['EV.4', 'EV.10', 'SU.7', 'SU.1', 'AR.2']);
  assert.match(found(key([defect()], { sccg: '0.12.1' })), /written against SCCG 0\.12\.1, and the profiles kept for the keys are 0\.12\.0's/);
});

// A submodule on a later release, 0.12.1 or 0.13.0, adds guidelines to the
// profiles: since and sinceBy stay as the release the keys were written
// against gives them.
test('a submodule on a later release leaves since and sinceBy unchanged', () => {
  const nodes = caseNodes(XMI);
  const later = (version) => ({
    ...CATALOGUE,
    sccg_version: version,
    guidelines: [...CATALOGUE.guidelines, { id: 'XX.1' }],
    review_profiles: CATALOGUE.review_profiles.map((profile) => ({ ...profile, guideline_ids: [...profile.guideline_ids, 'XX.1', 'EV.4'] })),
  });
  const ev10 = key([defect({ guideline: 'EV.10', since: '0.12', sinceBy: [{ node: 'G2', guideline: 'EV.10', since: '0.12' }] })]);
  const plain = key([defect()]);
  for (const version of ['0.12.1', '0.13.0']) {
    assert.deepEqual(keyProblems(ev10, nodes, later(version), BASELINE, CATALOGUE), [], version);
    assert.deepEqual(keyProblems(plain, nodes, later(version), BASELINE, CATALOGUE), [], version);
  }
  // A guideline the later release retired still shows.
  const retired = { ...later('0.13.0'), guidelines: CATALOGUE.guidelines.filter(({ id }) => id !== 'CL.1') };
  assert.match(keyProblems(plain, nodes, retired, BASELINE, CATALOGUE).join(), /CL\.1 is not in SCCG 0\.13\.0/);
});

// What a node says, as Forge writes a Solution's evidence section: its
// description, and its artifact's name, version and date and its location.
const WRITTEN = `<argumentPackage>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name />
      <description xmi:id="d_G1"><content><value lang="en" content="The brake holds &quot;rated&quot; load." /></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="artifact_1 resource_1">
      <name />
      <description xmi:id="d_Sn1"><content><value lang="en" content="Brake test report BTR-1, section 2." /></content></description>
    </argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="p">
    <name lang="en" content="Evidence" />
    <artifactElement xmi:type="sacm:Artifact" xmi:id="artifact_1" version="rev B" date="2026-01-02">
      <name lang="en" content="Brake test report BTR-1" />
    </artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="resource_1">
      <name />
      <location><value lang="en" content="evidence/BTR-1.pdf#section-2" /></location>
    </artifactElement>
  </artifactPackage>`;

test('a node says its description, and a Solution its evidence section too', () => {
  const texts = caseTexts(WRITTEN);
  assert.equal(texts.get('G1'), 'The brake holds "rated" load.');
  assert.equal(texts.get('Sn1'), 'Brake test report BTR-1, section 2.\nBrake test report BTR-1\nrev B\n2026-01-02\nevidence/BTR-1.pdf#section-2');
});

test("match words found in a node's own words, its evidence section's included, are reported", () => {
  const texts = caseTexts(WRITTEN);
  const one = (match, countOn = ['Sn1'], clean = ['G1']) => matchProblems({ defects: [{ id: 'D1', match, countOn }], clean }, texts);
  assert.deepEqual(one('\\b(?:whole report|imprecise)\\b'), []);
  assert.match(one('\\b(?:section)\\b').join(), /D1: its match finds "section" in what Sn1 says/);
  assert.match(one('\\b(?:rev)\\b').join(), /"rev" in what Sn1 says/);
  assert.match(one('\\b(?:pdf)\\b').join(), /"pdf" in what Sn1 says/);
  assert.match(one('\\b(?:rated)\\b').join(), /"rated" in what G1 says/);
  assert.deepEqual(one('\\b(?:rated)\\b', ['Sn1'], []), []);
});

test('a key anywhere in a folder is found', () => {
  const root = mkdtempSync(join(tmpdir(), 'review-eval-answers-'));
  try {
    mkdirSync(join(root, 'a', 'b'), { recursive: true });
    writeFileSync(join(root, 'a', 'case.sacm.xmi'), '');
    assert.deepEqual(keysInFolder(root), []);
    writeFileSync(join(root, 'a', 'b', 'case.answers.json'), '{}');
    assert.deepEqual(keysInFolder(root), [join(root, 'a', 'b', 'case.answers.json')]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('a case path is named as the keys name it, however it was written', () => {
  const root = join(tmpdir(), 'repo');
  for (const written of ['testdata/review-eval/a/a.sacm.xmi', './testdata/review-eval/a/a.sacm.xmi', 'testdata\\review-eval\\a\\a.sacm.xmi', join(root, 'testdata', 'review-eval', 'a', 'a.sacm.xmi'), 'testdata/x/../review-eval/a/a.sacm.xmi']) {
    assert.equal(repoPath(written, root), 'testdata/review-eval/a/a.sacm.xmi', written);
  }
});

test('a match is one word-bounded group, so it never hits inside another word', () => {
  // As the scorer applies it: as written, ignoring case.
  const scores = (match, text) => new RegExp(match, 'i').test(text);
  assert.equal(scores('van|who', 'the relevant whole'), true);
  assert.equal(matchForm('van|who'), 'is not of the form \\b(?:...)\\b');
  assert.equal(scores('\\b(?:van|who)\\b', 'the relevant whole'), false);
  assert.equal(scores('\\b(?:rain|date)\\b', 'training to validate'), false);
  assert.equal(scores('\\b(?:simulat\\w*)\\b', 'Simulation results'), true);
  assert.equal(matchForm('\\b(?:van|who|simulat\\w*)\\b'), null);
  assert.equal(matchForm('\\b(?:a[)|]b)\\b'), null);
  // The bounds must hold every alternative, and none may be empty.
  assert.match(matchForm('\\b(?:van)\\b|who'), /not of the form/);
  assert.match(matchForm('\\b(?:van)|(?:who)\\b'), /closes before its end/);
  assert.match(matchForm('\\b(?:van|)\\b'), /empty alternative/);
  assert.match(matchForm('\\b(?:(van)\\b'), /not balanced|form/);
  assert.match(matchForm(undefined), /not of the form/);
});

test('keyProblems refuses a match not in the word-bounded form', () => {
  const key = JSON.parse(readFileSync(join(repo, readKeys()[0].path), 'utf8'));
  key.defects[0].match = key.defects[0].match.slice(5, -3);
  const problems = keyProblems(key, readCase(key.case), readCatalogue(), readBaseline(), readWritten());
  assert.ok(problems.some((problem) => /match is not of the form/.test(problem)), problems.join('; '));
});

test('frozenProblems names a file frozen.json does not list and one that differs, and passes the rest', () => {
  const frozen = { 'a.json': 'aa', 'b.json': 'bb' };
  const hash = (path) => ({ 'a.json': 'aa', 'b.json': 'changed', 'c.pdf': 'cc' })[path];
  assert.deepEqual(frozenProblems(['a.json'], frozen, hash), []);
  assert.deepEqual(frozenProblems(['a.json', 'b.json', 'c.pdf'], frozen, hash), [`b.json is not the file ${FROZEN} froze`, `c.pdf is not in ${FROZEN}`]);
});

test('the runner refuses a seeded case or key that is not as frozen, before it writes its manifest', () => {
  const source = readFileSync(join(repo, 'scripts/eval/review-eval.mjs'), 'utf8');
  const body = source.slice(source.indexOf('function createManifest('), source.indexOf('function freezeCases('));
  const check = body.indexOf('frozenProblems(frozenFiles(pinned), readFrozen(), fileSha256, frozenScope(pinned))');
  assert.ok(check > 0, 'createManifest checks the pinned keys, their case folders and the profiles against frozen.json');
  assert.ok(check < body.indexOf('writeJson(MANIFEST'), 'the check comes before the manifest is written');
  // What it checks covers the profiles, each key and every file of its case's folder.
  const files = frozenFiles(readKeys());
  for (const path of [readKeys()[0].path, readKeys()[0].key.case, 'testdata/review-eval-answers/sccg-written-profiles.json', 'testdata/review-eval-answers/sccg-baseline-profiles.json']) assert.ok(files.includes(path), path);
});

test('a frozen file deleted from a case folder, or a deleted profile file, is reported', () => {
  // A temporary copy of one case folder, its paths kept as in the repository.
  const { path, key } = readKeys()[0];
  const folder = dirname(key.case);
  const root = mkdtempSync(join(tmpdir(), 'review-eval-frozen-'));
  try {
    cpSync(join(repo, folder), join(root, folder), { recursive: true });
    const frozen = JSON.parse(readFileSync(join(repo, FROZEN), 'utf8')).files;
    const onDisk = (base) => readdirSync(join(root, base), { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile()).map((entry) => relative(root, join(entry.parentPath, entry.name)).replaceAll('\\', '/')).sort();
    // The repository's own files outside the copy hash as they are; the copy's from the copy.
    const hash = (file) => (file.startsWith(`${folder}/`) ? fileSha256Of(join(root, file)) : fileSha256(file));
    const scope = frozenScope([{ path, key }]);
    const files = () => [...scope.files, ...onDisk(folder)];
    assert.deepEqual(frozenProblems(files(), frozen, hash, scope), []);
    const pdf = onDisk(folder).find((file) => file.endsWith('.pdf'));
    assert.ok(pdf, 'the case cites a PDF');
    rmSync(join(root, pdf));
    assert.deepEqual(frozenProblems(files(), frozen, hash, scope), [`${pdf}, which ${FROZEN} froze, is not there`]);
    // A profile file that is gone is reported, not thrown.
    const noProfile = (file) => (file === scope.files[0] ? (() => { throw new Error('ENOENT'); })() : hash(file));
    assert.ok(frozenProblems(files(), frozen, noProfile, scope).includes(`${scope.files[0]}, which ${FROZEN} froze, is not there`));
    // Without the scope, a deleted file goes unseen: the scope is what finds it.
    assert.deepEqual(frozenProblems(files(), frozen, hash), []);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

// #1429: a match only shortlists, so a generic word never stands alone in
// one; it may be part of a phrase.
test('a generic word standing alone in a match is found, and one inside a phrase is not', () => {
  assert.deepEqual(genericAlone('\\b(?:scope|evidence path|narrow\\w*|reach\\w*|thresholds?|numbers?|trace\\w*)\\b'), ['scope', 'narrow\\w*', 'reach\\w*', 'thresholds?', 'numbers?']);
  assert.deepEqual(genericAlone('\\b(?:narrow (?:sample|evidence)|scope (?:is )?unclear|no threshold)\\b'), []);
  assert.deepEqual(genericAlone('not a match'), []);
  const key = { defects: [{ id: 'D1', match: '\\b(?:conditions|weather conditions)\\b' }] };
  assert.ok(keyProblems({ ...key, sccg: '0.12.0', planted: 1 }, new Map(), { guidelines: [] }, { review_profiles: [], sccg_version: '0.11.0' }, { review_profiles: [], sccg_version: '0.12.0' }).some((one) => /generic word stand alone \(conditions\)/.test(one)));
});
