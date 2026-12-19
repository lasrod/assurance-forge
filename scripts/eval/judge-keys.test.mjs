// node --test scripts/eval/judge-keys.test.mjs
// The judges' records vouch for the bytes each judge was given: the hashes
// are of the key and case the prompt was built from, taken as it was built.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { judgeMaterial, judgeRecord, outFolder } from './judge-keys.mjs';

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex');
const CATALOGUE = Buffer.from(JSON.stringify({ sccg_version: '0.12.0', guidelines: [{ id: 'CL.1', title: 'Claims are propositions', statement: 's', examples: {} }] }));
const CASE = Buffer.from(`<argumentPackage>
  <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
    <name />
    <description xmi:id="d"><content><value lang="en" content="The brake holds its rated load." /></content></description>
  </argumentElement>
</argumentPackage>`);
const KEY = Buffer.from(JSON.stringify({ about: 'kept apart', sccg: '0.12.0', case: 'testdata/review-eval/x/x.sacm.xmi', defects: [{ id: 'D1', node: 'G1', guideline: 'CL.1' }] }));

test("a judge's hashes are of the very bytes its prompt was built from", () => {
  const material = judgeMaterial({ keyPath: 'testdata/review-eval-answers/x.answers.json', keyBytes: KEY, caseBytes: CASE, catalogueBytes: CATALOGUE });
  assert.equal(material.answersSha256, sha(KEY));
  assert.equal(material.caseSha256, sha(CASE));
  assert.match(material.prompt, /G1 \(Goal\): The brake holds its rated load\./);
  assert.match(material.prompt, /"guideline": "CL\.1"/);
  assert.doesNotMatch(material.prompt, /kept apart/);
  // Other bytes, another prompt and other hashes: a record never vouches
  // for a file the judge did not see.
  const edited = Buffer.from(CASE.toString('utf8').replace('rated load', 'test load'));
  const other = judgeMaterial({ keyPath: 'k', keyBytes: KEY, caseBytes: edited, catalogueBytes: CATALOGUE });
  assert.notEqual(other.caseSha256, material.caseSha256);
  assert.match(other.prompt, /test load/);
});

test('the judges read the kept catalogue of the release the key was written against, and record it', () => {
  const material = judgeMaterial({ keyPath: 'k', keyBytes: KEY, caseBytes: CASE, catalogueBytes: CATALOGUE });
  assert.equal(material.catalogueVersion, '0.12.0');
  assert.equal(material.catalogueSha256, sha(CATALOGUE));
  assert.match(material.prompt, /## SCCG 0\.12\.0: the guidelines\n### CL\.1 Claims are propositions/);
  const record = judgeRecord({ key: material.key, path: 'k', judge: 1, material, summary: {}, ran: { exitCode: 0 }, verdict: { defects: [], otherNodes: [], verdict: 'pass' }, text: '' });
  assert.equal(record.catalogueVersion, '0.12.0');
  assert.equal(record.catalogueSha256, sha(CATALOGUE));
  // A key written against another release is refused, never judged
  // against guidelines it was not written to.
  const later = Buffer.from(JSON.stringify({ ...JSON.parse(KEY), sccg: '0.13.0' }));
  assert.throws(() => judgeMaterial({ keyPath: 'k', keyBytes: later, caseBytes: CASE, catalogueBytes: CATALOGUE }), /written against SCCG 0\.13\.0, and the kept catalogue the judges read is 0\.12\.0/);
  // Never the submodule.
  const source = readFileSync(new URL('./judge-keys.mjs', import.meta.url), 'utf8');
  assert.doesNotMatch(source, /readCatalogue|safety-case-core-guidelines/);
  assert.match(source, /readFileSync\(join\(repo, WRITTEN_PROFILES\)\)/);
});

test('the record takes its hashes from the material, never from the files after the session', () => {
  const source = readFileSync(new URL('./judge-keys.mjs', import.meta.url), 'utf8');
  assert.doesNotMatch(source, /fileSha256\(/);
  assert.match(source, /answersSha256: material\.answersSha256/);
  assert.match(source, /caseSha256: material\.caseSha256/);
});

test('the judges write into a new round folder, never over earlier records', () => {
  const judging = mkdtempSync(join(tmpdir(), 'review-eval-judging-'));
  try {
    assert.equal(outFolder(judging), join(judging, 'round-1'));
    for (const round of ['round-2', 'round-10', 'notes']) mkdirSync(join(judging, round));
    assert.equal(outFolder(judging), join(judging, 'round-11'));
    // A given folder: new, or empty of records, is taken.
    assert.equal(outFolder(judging, join(judging, 'round-2')), join(judging, 'round-2'));
    assert.equal(outFolder(judging, join(judging, 'other')), join(judging, 'other'));
    // One holding a judgement or a summary is refused.
    writeFileSync(join(judging, 'round-2', 'tram-braking.judge1.json'), '{}');
    assert.throws(() => outFolder(judging, join(judging, 'round-2')), /already holds tram-braking\.judge1\.json/);
    writeFileSync(join(judging, 'round-10', 'summary.json'), '{}');
    assert.throws(() => outFolder(judging, join(judging, 'round-10')), /already holds summary\.json/);
  } finally {
    rmSync(judging, { recursive: true, force: true });
  }
});

test('a session that gave no judgement is recorded as none, without prompt-time hashes', () => {
  const material = judgeMaterial({ keyPath: 'k', keyBytes: KEY, caseBytes: CASE, catalogueBytes: CATALOGUE });
  const base = { key: material.key, path: 'k', judge: 1, material, summary: { model: 'claude-opus-5-5', billingSource: 'none' }, text: '' };
  const yes = { id: 'D1', present: 'yes', guidelineProblem: 'yes', wouldFlag: 'yes', matchOk: 'yes' };
  for (const [ran, stopped, reason] of [
    [{ exitCode: null, timedOut: false }, 'a judge ran on claude-sonnet-5-5', 'stopped: a judge ran on claude-sonnet-5-5'],
    [{ exitCode: null, timedOut: true }, null, 'timed out'],
    [{ exitCode: null, timedOut: false, spawnError: 'ENOENT' }, null, 'did not start: ENOENT'],
    [{ exitCode: 1, timedOut: false }, null, 'exited 1'],
    [{ exitCode: 0, timedOut: false }, null, 'no JSON answer'],
  ]) {
    const record = judgeRecord({ ...base, ran, stopped, verdict: null });
    assert.equal(record.outcome, 'no-judgement', reason);
    assert.equal(record.reason, reason);
    assert.equal(record.hashedAt, undefined, reason);
  }
  const judged = judgeRecord({ ...base, ran: { exitCode: 0, timedOut: false }, verdict: { defects: [{ ...yes, present: 'no' }], otherNodes: [], verdict: 'fail' } });
  assert.equal(judged.hashedAt, 'prompt');
  assert.equal(judged.outcome, 'judged');
  assert.deepEqual(judged.flags, ['D1 present=no']);
});
