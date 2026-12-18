// node --test scripts/eval/scratch.test.mjs
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { copyCaseFolder, folderDigest, freezeCase, readJsonSafe, readSavedReview, runPool, setAside, writeJsonAtomic } from './scratch.mjs';

const scratch = () => mkdtempSync(join(tmpdir(), 'review-eval-test-'));

test("a case's folder is copied with what it cites, and no saved review of any case", () => {
  const root = scratch();
  try {
    const source = join(root, 'cases');
    mkdirSync(join(source, 'evidence'), { recursive: true });
    mkdirSync(join(source, '.git'));
    for (const name of ['x.sacm.xml', 'x.review.json', 'y.sacm.xmi', 'y.review.json', 'z.sacm', 'z.review.json', 'w.xmi', 'w.review.json', 'README.md']) writeFileSync(join(source, name), name);
    writeFileSync(join(source, 'evidence', 'report.md'), 'cited');
    writeFileSync(join(source, 'evidence', 'old.review.json'), '{}');
    const copied = copyCaseFolder(join(source, 'x.sacm.xml'), join(root, 'copy'));
    assert.equal(copied, join(root, 'copy', 'x.sacm.xml'));
    assert.deepEqual(readdirSync(join(root, 'copy')).sort(), ['README.md', 'evidence', 'w.xmi', 'x.sacm.xml', 'y.sacm.xmi', 'z.sacm']);
    assert.deepEqual(readdirSync(join(root, 'copy', 'evidence')), ['report.md']);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("only the review open_case names is read, never a sibling case's", () => {
  const root = scratch();
  try {
    writeFileSync(join(root, 'a.review.json'), JSON.stringify({ format: 'assurance-forge-review', case: 'a' }));
    writeFileSync(join(root, 'b.review.json'), JSON.stringify({ format: 'assurance-forge-review', case: 'b' }));
    writeFileSync(join(root, 'bad.review.json'), '{');
    assert.equal(readSavedReview(root, 'b.review.json').report.case, 'b');
    assert.deepEqual(readSavedReview(root, null), { name: null, report: null, error: null });
    assert.match(readSavedReview(root, 'c.review.json').error, /not there/);
    assert.match(readSavedReview(root, 'bad.review.json').error, /does not read/);
    assert.match(readSavedReview(root, '../a.review.json').error, /not a file name/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('one failing unit does not end the pool: the others finish and are awaited', async () => {
  const finished = [];
  let running = 0;
  let most = 0;
  const results = await runPool([1, 2, 3, 4, 5], 2, async (item) => {
    running += 1;
    most = Math.max(most, running);
    await new Promise((done) => setTimeout(done, item === 2 ? 1 : 20));
    running -= 1;
    if (item === 2) throw new Error('unit 2 failed');
    finished.push(item);
    return item * 10;
  });
  assert.equal(running, 0);
  assert.equal(most, 2);
  assert.deepEqual(finished.sort(), [1, 3, 4, 5]);
  assert.equal(results.length, 5);
  assert.equal(results.find((result) => result.item === 2).error.message, 'unit 2 failed');
  assert.equal(results.find((result) => result.item === 4).value, 40);
});

test('the pool starts nothing more once stopped', async () => {
  const started = [];
  await runPool([1, 2, 3, 4], 1, async (item) => started.push(item), () => started.length >= 2);
  assert.deepEqual(started, [1, 2]);
});

test("a case is frozen once: later edits to the checkout are refused, never used, and a changed copy is refused", () => {
  const root = scratch();
  try {
    const live = join(root, 'live');
    mkdirSync(join(live, 'evidence'), { recursive: true });
    writeFileSync(join(live, 'c.sacm.xmi'), 'version 1');
    writeFileSync(join(live, 'evidence', 'r.md'), 'cited');
    writeFileSync(join(live, 'c.review.json'), '{}');
    const into = join(root, 'out', 'cases', 'c');
    const first = freezeCase(join(live, 'c.sacm.xmi'), into);
    assert.equal(first.source, join(into, 'c.sacm.xmi'));
    assert.ok(!existsSync(join(into, 'c.review.json')));
    // The live folder and its copy hash alike: no saved review counts.
    assert.equal(first.digest, folderDigest(live));
    // The pinned folder again: the same copy.
    assert.equal(freezeCase(join(live, 'c.sacm.xmi'), into, first.digest).digest, first.digest);
    // A branch switch or an edit in the checkout since the run began: refused.
    writeFileSync(join(live, 'c.sacm.xmi'), 'version 2');
    assert.throws(() => freezeCase(join(live, 'c.sacm.xmi'), into, first.digest), /changed since the run began/);
    assert.equal(readFileSync(join(into, 'c.sacm.xmi'), 'utf8'), 'version 1');
    writeFileSync(join(live, 'c.sacm.xmi'), 'version 1');
    // The copy itself changed: refused.
    writeFileSync(join(into, 'evidence', 'r.md'), 'edited');
    assert.throws(() => freezeCase(join(live, 'c.sacm.xmi'), into, first.digest), /not a copy of/);
    // With nothing pinned yet, what an earlier attempt left is frozen afresh.
    writeFileSync(join(live, 'c.sacm.xmi'), 'version 3');
    const fresh = freezeCase(join(live, 'c.sacm.xmi'), into);
    assert.equal(readFileSync(fresh.source, 'utf8'), 'version 3');
    assert.equal(readFileSync(join(into, 'evidence', 'r.md'), 'utf8'), 'cited');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

// A truncated record.json (#1415, fifth review): read as damaged, set aside.
test('a JSON file is written whole, and one cut short reads as damaged and is set aside', () => {
  const root = scratch();
  try {
    const path = join(root, 'run1', 'record.json');
    writeJsonAtomic(path, { node: 'G1', passes: [] });
    assert.deepEqual(readdirSync(join(root, 'run1')), ['record.json']);
    assert.deepEqual(readJsonSafe(path), { state: 'ok', value: { node: 'G1', passes: [] } });
    assert.deepEqual(readJsonSafe(join(root, 'none.json')), { state: 'missing' });
    // A folder where the file should be is damaged, never a crash.
    mkdirSync(join(root, 'folder.json'));
    assert.equal(readJsonSafe(join(root, 'folder.json')).state, 'damaged');
    // Not what the reader accepts.
    assert.equal(readJsonSafe(path, (value) => Array.isArray(value)).state, 'damaged');
    // Cut short, as a kill during a plain write leaves it.
    const text = readFileSync(path, 'utf8');
    writeFileSync(path, text.slice(0, text.length / 2));
    const read = readJsonSafe(path);
    assert.equal(read.state, 'damaged');
    const aside = setAside(path);
    assert.ok(!existsSync(path));
    assert.match(aside, /record\.json\.damaged-\d+$/);
    assert.equal(readFileSync(aside, 'utf8'), text.slice(0, text.length / 2));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a folder's digest changes with any file added, renamed or changed, and only then", () => {
  const root = scratch();
  try {
    mkdirSync(join(root, 'sub'));
    writeFileSync(join(root, 'a'), 'x');
    writeFileSync(join(root, 'sub', 'b'), 'y');
    const digest = folderDigest(root);
    assert.equal(folderDigest(root), digest);
    writeFileSync(join(root, 'sub', 'b'), 'z');
    const changed = folderDigest(root);
    assert.notEqual(changed, digest);
    writeFileSync(join(root, 'c'), '');
    assert.notEqual(folderDigest(root), changed);
    rmSync(join(root, 'c'));
    assert.equal(folderDigest(root), changed);
    rmSync(join(root, 'sub', 'b'));
    writeFileSync(join(root, 'sub', 'b2'), 'z');
    assert.notEqual(folderDigest(root), changed);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('a case folder that holds an answer key is never copied', () => {
  const root = scratch();
  try {
    const source = join(root, 'cases');
    mkdirSync(join(source, 'keys'), { recursive: true });
    writeFileSync(join(source, 'x.sacm.xmi'), 'case');
    writeFileSync(join(source, 'keys', 'x.answers.json'), '{}');
    assert.throws(() => copyCaseFolder(join(source, 'x.sacm.xmi'), join(root, 'copy')), /holds an answer key \(x\.answers\.json\)/);
    assert.equal(existsSync(join(root, 'copy')), false);
    assert.throws(() => freezeCase(join(source, 'x.sacm.xmi'), join(root, 'frozen')), /answer key/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
