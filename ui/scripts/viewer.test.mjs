import assert from 'node:assert/strict';
import { tmpdir } from 'node:os';
import { after, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { build } from 'vite';
import { buildViewer, FORMS } from '../website/viewer.mjs';

const started = process.cwd();

// The application's export is built from ui/, and docs/af/ from the
// repository's root: the two are to be the same bytes.
describe('the viewer is the same wherever its build is run', () => {
  after(() => process.chdir(started));

  for (const form of Object.keys(FORMS)) {
    it(form, async () => {
      const made = [];
      for (const folder of [fileURLToPath(new URL('..', import.meta.url)), fileURLToPath(new URL('../..', import.meta.url)), tmpdir()]) {
        process.chdir(folder);
        made.push((await buildViewer(build, form)).script);
      }
      assert.ok(made[0].length > 0);
      assert.ok(made.every((script) => script === made[0]), 'the script differs by the folder it was built in');
    });
  }
});
