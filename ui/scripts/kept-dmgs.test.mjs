import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { keepOtherDmgs } from './kept-dmgs.mjs';

const APP = 'Assurance Forge_0.6.0_aarch64.dmg';
const CONNECT = 'Assurance Forge Connect_0.6.0_aarch64.dmg';

/** Makes `product`'s .dmg as the bundler does: the folder emptied first. */
function bundle(root, product, dmg) {
  const folder = join(root, 'dmg');
  const putBack = keepOtherDmgs(folder, product, join(root, 'aside'));
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, dmg), product);
  putBack();
}

test('the application and Connect made one after the other, in either order, are both there', () => {
  const root = mkdtempSync(join(tmpdir(), 'af-dmgs-'));
  try {
    bundle(root, 'Assurance Forge', APP);
    bundle(root, 'Assurance Forge Connect', CONNECT);
    assert.deepEqual(readdirSync(join(root, 'dmg')).sort(), [CONNECT, APP].sort());
    bundle(root, 'Assurance Forge', APP);
    assert.deepEqual(readdirSync(join(root, 'dmg')).sort(), [CONNECT, APP].sort());
    assert.deepEqual(readdirSync(root), ['dmg']);
  } finally {
    rmSync(root, { recursive: true });
  }
});

test('an older .dmg of the program being made is left to the bundler', () => {
  const root = mkdtempSync(join(tmpdir(), 'af-dmgs-'));
  try {
    bundle(root, 'Assurance Forge', 'Assurance Forge_0.5.0_aarch64.dmg');
    bundle(root, 'Assurance Forge', APP);
    assert.deepEqual(readdirSync(join(root, 'dmg')), [APP]);
  } finally {
    rmSync(root, { recursive: true });
  }
});
