// node --test scripts/eval/scratch.test.mjs
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { copyCaseFolder, readSavedReview, runPool } from './scratch.mjs';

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
