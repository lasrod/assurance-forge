// The signatures of the locked npm packages (#1686):
//   node --test ui/scripts/npm-signatures.test.mjs

import assert from 'node:assert/strict';
import { generateKeyPairSync, sign } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test } from 'node:test';

import { KEYS, lockedPackages, missingDatum, signatureProblem } from './npm-signatures.mjs';

const lockfile = (entries, rest = 'snapshots:\n') => `lockfileVersion: '9.0'\n\npackages:\n\n${entries}\n${rest}`;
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
    assert.throws(() => lockedPackages(lockfile(`  a@1.0.0:\n    resolution: ${resolution}\n`)), /not one that pnpm writes for a package of the registry/, resolution);
  }
  assert.throws(() => lockedPackages("lockfileVersion: '9.0'\n"), /no packages/);
});

test('a lockfile pnpm would read in another way is refused', () => {
  const good = `  a@1.0.0:\n    resolution: {integrity: ${HASH}}\n`;
  const evil = `{integrity: ${HASH}, tarball: 'http://127.0.0.1/evil.tgz'}`;
  assert.equal(lockedPackages(lockfile(good, 'snapshots:\n\n  a@1.0.0: {}\n')).length, 1);
  for (const [name, text] of Object.entries({
    // pnpm takes a snapshot's own resolution where the packages have none.
    'a snapshot with a resolution': lockfile(good, `snapshots:\n\n  b@1.0.0:\n    resolution: ${evil}\n`),
    'the same in block style': lockfile(good, `snapshots:\n\n  b@1.0.0:\n    resolution:\n      integrity: ${HASH}\n`),
    'a snapshot of no package': lockfile(good, 'snapshots:\n\n  b@1.0.0: {}\n'),
    'packages inside a text': `lockfileVersion: '9.0'\nnote: "\n\npackages:\n\n${good}\nsnapshots:\n"\n"packages":\n  a@1.0.0:\n    resolution: ${evil}\n`,
    'packages twice': `${lockfile(good, '')}packages:\n\n${good}`,
    'a resolution inside a text': lockfile(`  a@1.0.0:\n    deprecated: "\n    resolution: {integrity: ${HASH}}\n    "\n    "resolution": ${evil}\n`),
    'a quoted key': lockfile(`  a@1.0.0:\n    "resolution": ${evil}\n`),
    'a resolution twice': lockfile(`  a@1.0.0:\n    resolution: {integrity: ${HASH}}\n    resolution: {integrity: ${HASH}}\n`),
    'a text over two lines': lockfile(`  a@1.0.0:\n    deprecated: old\n      b: 1\n    resolution: {integrity: ${HASH}}\n`),
    'a line end of its own': lockfile(`  a@1.0.0:\n    deprecated: old\r    resolution: ${evil}\n    resolution: {integrity: ${HASH}}\n`),
    'an anchor': lockfile(`  a@1.0.0: &a\n    resolution: {integrity: ${HASH}}\n`),
    'a second document': `${lockfile(good)}---\n${lockfile(good)}`,
    'a package without a hash': lockfile('  a@1.0.0:\n    hasBin: true\n'),
    // One package under the name of another.
    'an alias of the project': `lockfileVersion: '9.0'\n\nimporters:\n\n  .:\n    dependencies:\n      b:\n        specifier: npm:a@1.0.0\n        version: a@1.0.0\n\npackages:\n\n${good}`,
    'an alias of a package': lockfile(good, 'snapshots:\n\n  a@1.0.0:\n    dependencies:\n      b: a@1.0.0\n'),
    'an alias by an override': `lockfileVersion: '9.0'\n\noverrides:\n  b: npm:a@1.0.0\n\npackages:\n\n${good}`,
    'a folder of the project': `lockfileVersion: '9.0'\n\nimporters:\n\n  .:\n    dependencies:\n      b:\n        specifier: link:../b\n        version: link:../b\n\npackages:\n\n${good}`,
  })) {
    assert.throws(() => lockedPackages(text), /lockfile/, name);
  }
});

test('a DATUM package asked for and not locked is found', () => {
  const manifest = { dependencies: { '@assurance-forge/datum-css': '1.0.0', '@assurance-forge/new': '1.0.0', other: '1.0.0' } };
  assert.deepEqual(missingDatum(manifest, [{ name: '@assurance-forge/datum-css' }]), ['@assurance-forge/new']);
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
