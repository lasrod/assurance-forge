// No test-only switch reaches the production build (TM3, GP15, #902): the
// interface's switches are read only when the build's mode is `e2e` (or, for
// `?sample=`, in development), and the bundler leaves their code out of any
// other build. This reads every script, page and style of a build and fails
// when one of them names a switch.
//
//   node scripts/check-dist.mjs [<folder>]   # ui/dist by default; run by `pnpm build`
//
// Run on dist-e2e it fails: that build is made to carry them.

import { readdirSync, readFileSync, statSync } from 'node:fs';
import { extname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

/** What only the tests' build carries, each with where it is read. */
export const SWITCHES = [
  ['besideReport', '`?besideReport=`, a review report stood in beside the case (src/core/wasmCore.ts)'],
  ['agentsPort', '`?agentsPort=`, the web link dialled on a port of the tests (src/core/wasmCore.ts)'],
  ['__assuranceForge', 'the test hook and the fake agents (src/testHook.ts, src/core/fakeAgents.ts)'],
  ['slowTexts', '`?slowTexts=`, a text slowed (src/core/wasmCore.ts)'],
  ['slowChecks', '`?slowChecks=`, the derived reads slowed (src/core/wasmCore.ts)'],
  ['slowOpen', '`?slowOpen=`, an open slowed (src/core/wasmCore.ts)'],
  ['/samples/', '`?sample=`, a sample case opened (src/document/useDocument.ts)'],
  ['further.sacm', '`?patterns=test`, a further pattern (src/testPatterns.ts)'],
];

/** The files a page runs or shows; fonts, images and the core's WebAssembly are not read. */
const TEXT = new Set(['.js', '.mjs', '.html', '.css', '.json', '.map', '.svg', '.txt', '.webmanifest']);

function files(folder) {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    return statSync(path).isDirectory() ? files(path) : [path];
  });
}

/** Each switch named in `folder`'s files: `[file, switch, why]`. */
export function switchesIn(folder) {
  const found = [];
  for (const file of files(folder)) {
    if (!TEXT.has(extname(file).toLowerCase())) continue;
    const text = readFileSync(file, 'utf8');
    for (const [name, why] of SWITCHES) {
      if (text.includes(name)) found.push([relative(folder, file), name, why]);
    }
  }
  return found;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const folder = resolve(process.argv[2] ?? join(fileURLToPath(new URL('..', import.meta.url)), 'dist'));
  let count = 0;
  try {
    count = files(folder).length;
  } catch {
    console.error(`check-dist: no build in ${folder}`);
    process.exit(1);
  }
  if (count === 0 || !files(folder).some((file) => file.endsWith('index.html'))) {
    console.error(`check-dist: no index.html in ${folder}`);
    process.exit(1);
  }
  const found = switchesIn(folder);
  for (const [file, name, why] of found) console.error(`check-dist: ${file} names ${name}: ${why}`);
  if (found.length > 0) {
    console.error(`check-dist: a test-only switch is in the production build (TM3, GP15)`);
    process.exit(1);
  }
  console.log(`check-dist: ${count} files, no test-only switch`);
}
