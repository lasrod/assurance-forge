// The build's WOFF2 faces kept between builds (#1124; scripts/woff2.mjs):
// `node --test scripts/woff2.test.mjs`, run by `pnpm check`.

import assert from 'node:assert/strict';
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { keptOnce } from './woff2.mjs';

test('builds making the same file at once all have it, and leave nothing else', async () => {
  const folder = await mkdtemp(join(tmpdir(), 'af-woff2-'));
  try {
    const made = (byte) => async () => {
      await new Promise((resolve) => setTimeout(resolve, 5));
      return new Uint8Array(4096).fill(byte);
    };
    // Many at once, many times: a name the makers share is a race lost
    // most rounds (ENOENT, EPERM on Windows).
    for (let round = 0; round < 20; round += 1) {
      const kept = join(folder, `${round}`, 'face.woff2');
      const all = await Promise.all(Array.from({ length: 8 }, () => keptOnce(kept, made(1))));
      for (const bytes of all) assert.equal(bytes.length, 4096);
      assert.equal((await readFile(kept)).length, 4096);
      assert.deepEqual(await readdir(join(folder, `${round}`)), ['face.woff2']);
      // Made once, it is read, not made again.
      assert.equal((await keptOnce(kept, made(2)))[0], 1);
    }
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
});
