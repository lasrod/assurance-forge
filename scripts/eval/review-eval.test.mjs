// review-eval.mjs runs as it is loaded, so node --test cannot import it.
// Instead: every name eval-lib exports that review-eval.mjs uses is in its
// import list, or the stage that uses it throws a ReferenceError (#1422:
// `sccgMatches` was used by the build stage and not imported).

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import * as lib from './eval-lib.mjs';

const source = readFileSync(fileURLToPath(new URL('./review-eval.mjs', import.meta.url)), 'utf8');

test('review-eval.mjs imports every name of eval-lib it uses', () => {
  const block = source.match(/import\s*\{([^}]*)\}\s*from\s*'\.\/eval-lib\.mjs'/);
  assert.ok(block, 'review-eval.mjs imports from ./eval-lib.mjs');
  const imported = new Set(block[1].split(',').map((name) => name.trim()).filter(Boolean));
  const rest = source.replace(block[0], '');
  const missing = Object.keys(lib).filter((name) => {
    // A use, not a property of something else (`pins.expectedSccg`, `Math.random`).
    const used = new RegExp(`(?<![.\\w$])${name}\\b`).test(rest);
    const ownDeclaration = new RegExp(`\\b(function|const|let|var|class)\\s+${name}\\b`).test(rest);
    return used && !ownDeclaration && !imported.has(name);
  });
  assert.deepEqual(missing, []);
  for (const name of imported) assert.ok(name in lib, `${name} is not exported by eval-lib.mjs`);
});
