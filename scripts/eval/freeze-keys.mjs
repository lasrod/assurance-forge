// Writes testdata/review-eval-answers/frozen.json: the SHA-256 of each answer
// key, of every file in the folder of the case it names (the case and the
// files it cites), and of the baseline's SCCG profiles (L9, #1397). Run once the keys are checked,
// before any run of the eval; keys.test.mjs then fails while a case or a
// key is not what frozen.json holds, so any later edit shows in review,
// with the new hashes beside it.
//
//   node scripts/eval/freeze-keys.mjs

import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { FROZEN, fileSha256, frozenFiles, readKeys, repo } from './keys.mjs';

const files = Object.fromEntries(frozenFiles(readKeys()).map((path) => [path, fileSha256(path)]));
const frozen = {
  about: 'The SHA-256 of each seeded case of the review eval (L9, T1), with every file of its folder, of its answer key, of the baseline SCCG profiles the keys are checked against and of the kept SCCG release they were written against (its profiles and the guidelines the judges read), frozen before any run. scripts/eval/keys.test.mjs fails while a file differs; write it again with node scripts/eval/freeze-keys.mjs only for a change reviewed as such.',
  files,
};
writeFileSync(join(repo, FROZEN), `${JSON.stringify(frozen, null, 2)}\n`);
console.log(`${FROZEN}: ${Object.keys(files).length} files`);
