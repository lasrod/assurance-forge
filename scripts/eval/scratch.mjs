// The review eval's scratch folders and its pool of workers: the parts that
// touch the disk or run concurrently, apart from the stages, so node --test
// checks them without af-mcp or a model.

import { createHash } from 'node:crypto';
import { cpSync, existsSync, readdirSync, readFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';

// The case's folder, copied whole, so the files its Solutions and Contexts
// cite beside it and the cases it links are there to read. No saved review
// of any case in it is copied: a review starts empty, with no prior
// findings, whatever the case's suffix (.sacm.xmi, .sacm.xml, .sacm, .xmi).
export function copyCaseFolder(source, folder) {
  cpSync(dirname(source), folder, {
    recursive: true,
    filter: (path) => basename(path) !== '.git' && !basename(path).endsWith('.review.json'),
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

// A folder's SHA-256 over every file in it, by its path inside the folder
// and its bytes, in path order: any file added, removed, renamed or changed
// changes it.
export function folderDigest(folder) {
  const hash = createHash('sha256');
  const files = [];
  const walk = (at, prefix) => {
    for (const entry of readdirSync(at, { withFileTypes: true })) {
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

// The case's folder frozen once for the whole run, into `into`, with no
// saved review: every pass copies its case from there, never from the
// checkout, so a branch switch or an edit during a night changes nothing.
// Made when missing; kept when there. Its digest must be `expected` when
// one is given (a run going on), or it is refused.
export function freezeCase(source, into, expected = null) {
  if (!existsSync(into)) copyCaseFolder(source, into);
  const digest = folderDigest(into);
  if (expected && digest !== expected) throw new Error(`${into} is not the case folder the run began with (its SHA-256 is ${digest}, not ${expected}); use a new output folder`);
  return { source: join(into, basename(source)), digest };
}
