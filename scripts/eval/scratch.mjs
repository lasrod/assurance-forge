// The review eval's scratch folders and its pool of workers: the parts that
// touch the disk or run concurrently, apart from the stages, so node --test
// checks them without af-mcp or a model.

import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import { recordMismatch, validRecord } from './eval-lib.mjs';
import { keysInFolder } from './keys.mjs';

// Judging and reporting must agree on which planned records can be used.
export function readPlannedRecord(out, manifest, unit) {
  const read = readJsonSafe(join(out, unit.dir, 'record.json'), (record) => validRecord(record, manifest.sides?.[unit.side]?.sccgVersion));
  if (read.state !== 'ok') return read;
  const { side, casePath, node, run } = read.value;
  if (side !== unit.side || casePath !== unit.case || node !== unit.node || run !== unit.run) return { state: 'damaged', why: "another unit's record" };
  const nodePlan = manifest.plan?.find((entry) => entry.side === side && entry.case === casePath)?.nodes.find((entry) => entry.identifier === node);
  const why = recordMismatch(read.value, manifest.sides?.[side], manifest.pins?.dryRun, nodePlan);
  return why ? { state: 'damaged', why } : read;
}

// The case's folder, copied whole, so the files its Solutions and Contexts
// cite beside it and the cases it links are there to read. No saved review
// of any case in it is copied: a review starts empty, with no prior
// findings, whatever the case's suffix (.sacm.xmi, .sacm.xml, .sacm, .xmi).
const inCaseCopy = (name) => name !== '.git' && !name.endsWith('.review.json');

// A folder that holds an answer key (*.answers.json) is never copied: the
// reviewing session would read it (L9's keys are in testdata/review-eval-answers/).
export function copyCaseFolder(source, folder) {
  const keys = keysInFolder(dirname(source));
  if (keys.length) throw new Error(`${dirname(source)} holds an answer key (${keys.map((path) => basename(path)).join(', ')}); a reviewing session never sees one`);
  cpSync(dirname(source), folder, {
    recursive: true,
    filter: (path) => inCaseCopy(basename(path)),
  });
  return join(folder, basename(source));
}

// The review saved beside the scratch case, by the name af-mcp's
// `open_case` gives as `review`, and no other file. A name that is not a
// plain file name in the folder is refused.
export function readSavedReview(folder, reviewName) {
  if (!reviewName) return { name: null, report: null, error: null };
  if (basename(reviewName) !== reviewName) return { name: reviewName, report: null, error: `not a file name in the case's folder: ${reviewName}` };
  const path = join(folder, reviewName);
  if (!existsSync(path)) return { name: reviewName, report: null, error: `${reviewName} is not there` };
  try {
    return { name: reviewName, report: JSON.parse(readFileSync(path, 'utf8')), error: null };
  } catch (error) {
    return { name: reviewName, report: null, error: `${reviewName} does not read: ${error.message}` };
  }
}

// Runs `work` on each item, `concurrency` at once, in order. An item whose
// work throws is answered with its error and the others go on: one failure
// never leaves the other workers' sessions running unawaited. `stopped()`
// is asked before each item is started.
export async function runPool(items, concurrency, work, stopped = () => false) {
  const results = [];
  let next = 0;
  const worker = async () => {
    while (!stopped() && next < items.length) {
      const item = items[next];
      next += 1;
      try {
        results.push({ item, value: await work(item), error: null });
      } catch (error) {
        results.push({ item, value: null, error });
      }
    }
  };
  await Promise.all(Array.from({ length: Math.max(1, Math.min(concurrency, items.length)) }, worker));
  return results;
}

// A folder's SHA-256 over every file in it that a case copy holds (no
// .git, no saved review), by its path inside the folder and its bytes, in
// path order: any such file added, removed, renamed or changed changes it.
// The live folder and its copy therefore hash alike.
export function folderDigest(folder) {
  const hash = createHash('sha256');
  const files = [];
  const walk = (at, prefix) => {
    for (const entry of readdirSync(at, { withFileTypes: true })) {
      if (!inCaseCopy(entry.name)) continue;
      const path = join(at, entry.name);
      const name = prefix ? `${prefix}/${entry.name}` : entry.name;
      if (entry.isDirectory()) walk(path, name);
      else files.push([name, path]);
    }
  };
  walk(folder, '');
  files.sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
  for (const [name, path] of files) {
    const bytes = readFileSync(path);
    hash.update(`${name}\0${bytes.length}\0`);
    hash.update(bytes);
  }
  return hash.digest('hex');
}

// The case's folder frozen for the whole run into `into`, with no saved
// review: every pass copies its case from there, never from the checkout.
// - With no digest pinned yet (`expected` null), it is frozen afresh from
//   the checkout, whatever an earlier attempt left in `into`.
// - With one pinned, the checkout and the copy must both still hash to it:
//   a case edited or switched since the run began is refused, never used.
export function freezeCase(source, into, expected = null) {
  const live = folderDigest(dirname(source));
  if (expected === null) {
    rmSync(into, { recursive: true, force: true });
    copyCaseFolder(source, into);
  } else {
    if (live !== expected) throw new Error(`the case folder ${dirname(source)} changed since the run began (its SHA-256 is ${live}, not ${expected}); restore it or use a new output folder`);
    if (!existsSync(into)) copyCaseFolder(source, into);
  }
  const digest = folderDigest(into);
  if (digest !== live) throw new Error(`${into} is not a copy of ${dirname(source)}`);
  if (expected !== null && digest !== expected) throw new Error(`${into} is not the case folder the run began with (its SHA-256 is ${digest}, not ${expected}); use a new output folder`);
  return { source: join(into, basename(source)), digest };
}

// Written whole or not at all: to <path>.tmp, then renamed over <path>, so
// a kill mid-write never leaves a cut file.
export function writeTextAtomic(path, text) {
  mkdirSync(dirname(path), { recursive: true });
  const temporary = `${path}.tmp`;
  writeFileSync(temporary, text);
  renameSync(temporary, path);
}
export const writeJsonAtomic = (path, value) => writeTextAtomic(path, `${JSON.stringify(value, null, 2)}\n`);

// A JSON file read so that damage never crashes the reader: `missing` when
// there is none, `damaged` with why when it does not parse or is not what
// `valid` accepts, else `value`.
export function readJsonSafe(path, valid = () => true) {
  if (!existsSync(path)) return { state: 'missing' };
  let value;
  try {
    // A file that cannot be read (a folder in its place) is damaged too.
    value = JSON.parse(readFileSync(path, 'utf8'));
  } catch (error) {
    return { state: 'damaged', why: error.message };
  }
  if (!valid(value)) return { state: 'damaged', why: 'not the shape expected' };
  return { state: 'ok', value };
}

// A damaged file set aside beside itself, as <path>.damaged-<time>, so what
// it held can still be read and the work is done again.
export function setAside(path) {
  const aside = `${path}.damaged-${Date.now()}`;
  renameSync(path, aside);
  return aside;
}
