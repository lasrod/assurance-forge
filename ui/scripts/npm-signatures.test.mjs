// The signatures of the locked npm packages (#1686):
//   node --test ui/scripts/npm-signatures.test.mjs

import assert from 'node:assert/strict';
import { generateKeyPairSync, sign } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test } from 'node:test';

import { KEYS, lockedPackages, signatureProblem } from './npm-signatures.mjs';

const lockfile = (entries) => `lockfileVersion: '9.0'\n\npackages:\n\n${entries}\nsnapshots:\n\n  a@1.0.0: {}\n`;
const HASH = `sha512-${'A'.repeat(86)}==`;

test('each package of a lockfile is read with its hash', () => {
  const read = lockedPackages(
    lockfile(`  '@scope/one@1.0.0-beta.1':\n    resolution: {integrity: ${HASH}}\n    engines: {node: '>=20'}\n\n  two@2.0.0:\n    resolution: {integrity: ${HASH}}\n`),
  );
  assert.deepEqual(read, [
    { name: '@scope/one', version: '1.0.0-beta.1', integrity: HASH },
    { name: 'two', version: '2.0.0', integrity: HASH },
  ]);
});

test('a package from elsewhere, or without a sha512 hash, is refused', () => {
  for (const resolution of [`{tarball: https://example.com/a.tgz, integrity: ${HASH}}`, `{integrity: ${HASH}, tarball: https://example.com/a.tgz}`, '{integrity: sha1-AAAA}', '{directory: ../a, type: directory}']) {
    assert.throws(() => lockedPackages(lockfile(`  a@1.0.0:\n    resolution: ${resolution}\n`)), /not a package of the registry/, resolution);
  }
  assert.throws(() => lockedPackages("lockfileVersion: '9.0'\n"), /no packages/);
});

test("the repository's lockfiles are read whole", () => {
  for (const path of ['ui/pnpm-lock.yaml', 'ui/website/pnpm-lock.yaml', 'deploy/web/pnpm-lock.yaml']) {
    const text = readFileSync(resolve(import.meta.dirname, '../..', path), 'utf8');
    assert.equal(lockedPackages(text).length, text.match(/resolution: \{/g).length, path);
  }
});

test('a hash the registry did not sign, a key not known and no signature are found', () => {
  const { publicKey, privateKey } = generateKeyPairSync('ec', { namedCurve: 'prime256v1' });
  const keys = { ours: publicKey.export({ format: 'der', type: 'spki' }).toString('base64') };
  const one = { name: '@scope/one', version: '1.0.0', integrity: HASH };
  const sig = sign('sha256', Buffer.from(`@scope/one@1.0.0:${HASH}`), privateKey).toString('base64');
  const dist = { signatures: [{ keyid: 'ours', sig }] };
  assert.equal(signatureProblem(one, dist, keys), null);
  for (const changed of [{ integrity: HASH.replace('A', 'B') }, { version: '1.0.1' }, { name: 'one' }]) {
    assert.match(signatureProblem({ ...one, ...changed }, dist, keys), /not the one the registry signed/);
  }
  assert.match(signatureProblem(one, { signatures: [{ keyid: 'theirs', sig }] }, keys), /no signature by a key we know/);
  assert.match(signatureProblem(one, dist, KEYS), /no signature by a key we know/);
  assert.match(signatureProblem(one, {}, keys), /no signature/);
});
