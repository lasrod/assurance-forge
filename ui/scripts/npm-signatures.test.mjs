// The signatures of the locked npm packages (#1686):
//   node --test ui/scripts/npm-signatures.test.mjs

import assert from 'node:assert/strict';
import { generateKeyPairSync, sign } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test } from 'node:test';

import { answers, KEYS, lockedPackages, missingDatum, readLockfile, settingsProblems, signatureProblem } from './npm-signatures.mjs';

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
    assert.throws(() => lockedPackages(lockfile(`  a@1.0.0:\n    resolution: ${resolution}\n`)), /not one this check takes for a package of the registry/, resolution);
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
    'another version than the one asked for': `lockfileVersion: '9.0'\n\nimporters:\n\n  .:\n    dependencies:\n      a:\n        specifier: 1.0.1\n        version: 1.0.0\n\npackages:\n\n${good}`,
    'a wide space before a key': lockfile(`${good}\n\u00a0 b@1.0.0:\n    resolution: {integrity: ${HASH}}\n`),
    'a folder of the project': `lockfileVersion: '9.0'\n\nimporters:\n\n  .:\n    dependencies:\n      b:\n        specifier: link:../b\n        version: link:../b\n\npackages:\n\n${good}`,
  })) {
    assert.throws(() => lockedPackages(text), /lockfile/, name);
  }
});

test('each package of the project is locked at the version it was asked for at', () => {
  const lock = (...wanted) => `lockfileVersion: '9.0'\n\nimporters:\n\n  .:\n    dependencies:\n${wanted.join('')}\npackages:\n\n  a@1.0.0:\n    resolution: {integrity: ${HASH}}\n  b@2.0.0:\n    resolution: {integrity: ${HASH}}\n`;
  const a = '      a:\n        specifier: 1.0.0\n        version: 1.0.0\n';
  assert.equal(lockedPackages(lock(a, "      b:\n        specifier: ^2.0.0\n        version: 2.0.0(a@1.0.0)\n")).length, 2);
  for (const [name, b] of Object.entries({
    'asked for in quotes': "      b:\n        specifier: '2.0.1'\n        version: 2.0.0\n",
    'in double quotes': '      b:\n        specifier: "2.0.1"\n        version: 2.0.0\n',
    'with a space after it': '      b:\n        specifier: 2.0.1 \n        version: 2.0.0\n',
    'older than the range': '      b:\n        specifier: ^2.0.1\n        version: 2.0.0\n',
    'another major version': '      b:\n        specifier: ^1.9.0\n        version: 2.0.0\n',
    'another minor version': '      b:\n        specifier: ~2.1.0\n        version: 2.0.0\n',
    'a form not known': "      b:\n        specifier: '>=2.0.0'\n        version: 2.0.0\n",
    'an equals sign': '      b:\n        specifier: =2.0.1\n        version: 2.0.0\n',
    'a v': '      b:\n        specifier: v2.0.1\n        version: 2.0.0\n',
    'the version first': '      b:\n        version: 2.0.0\n        specifier: 2.0.1\n',
    'no version': '      b:\n        specifier: 2.0.0\n',
    'only a version': '      b:\n        version: 2.0.0\n',
    'neither': '      b:\n',
  })) {
    assert.throws(() => lockedPackages(lock(a, b)), /lockfile/, `${name}, last`);
    assert.throws(() => lockedPackages(lock(b, a)), /lockfile/, `${name}, first`);
  }
});

test('an override may name a range, and no other package', () => {
  const good = `  a@1.0.0:\n    resolution: {integrity: ${HASH}}\n`;
  const text = (override) => `lockfileVersion: '9.0'\n\noverrides:\n  ${override}\n\npackages:\n\n${good}`;
  for (const taken of ['a: 1.0.0', "'a@<5': '>=4.0.0'", "'@scope/a@<5': '>=4.0.0'"]) assert.equal(lockedPackages(text(taken)).length, 1, taken);
  for (const refused of ["a: 'npm:b@1.0.0'", 'a: link:../b']) assert.throws(() => lockedPackages(text(refused)), /lockfile/, refused);
});

test('a DATUM package not locked at the version asked for is found', () => {
  const manifest = { dependencies: { '@assurance-forge/datum-css': '1.0.0', '@assurance-forge/datum-react': '1.0.1', '@assurance-forge/new': '1.0.0', other: '1.0.0' } };
  const locked = [
    { name: '@assurance-forge/datum-css', version: '1.0.0' },
    { name: '@assurance-forge/datum-react', version: '1.0.0' },
  ];
  assert.deepEqual(missingDatum(manifest, locked), ['@assurance-forge/datum-react@1.0.1', '@assurance-forge/new@1.0.0']);
});

test('a version answers what was asked for as pnpm has it', () => {
  for (const [asked, version] of [['1.2.3', '1.2.3'], ['1.2.3-rc.1', '1.2.3-rc.1'], ['^1.2.3', '1.2.3'], ['^1.2.3', '1.10.0'], ['~1.2.3', '1.2.10'], ['^0.2.3', '0.2.4'], ['^0.0.3', '0.0.3']]) assert.ok(answers(asked, version), `${asked} ${version}`);
  for (const [asked, version] of [['1.2.3', '1.2.4'], ['^1.2.3', '1.2.2'], ['^1.10.0', '1.9.9'], ['^1.2.3', '2.0.0'], ['~1.2.3', '1.3.0'], ['~1.2.3', '1.2.2'], ['^0.2.3', '0.3.0'], ['^0.0.3', '0.0.4'], ['^1.2.3', '1.3.0-rc.1'], ['^1.2.3-rc.1', '1.2.3'], ['*', '1.0.0'], ['>=1.0.0', '1.0.0'], ['', '1.0.0']]) assert.ok(!answers(asked, version), `${asked} ${version}`);
});

test('a DATUM package that is locked, but not for the project, is found', () => {
  const css = '@assurance-forge/datum-css';
  const text = `lockfileVersion: '9.0'\n\nimporters:\n\n  .:\n    dependencies:\n      '${css}':\n        specifier: 1.0.0\n        version: 1.0.0\n\npackages:\n\n${['1.0.0', '2.0.0'].map((version) => `  '${css}@${version}':\n    resolution: {integrity: ${HASH}}\n`).join('')}`;
  const { packages, chosen } = readLockfile(text);
  assert.equal(packages.length, 2);
  assert.deepEqual(missingDatum({ dependencies: { [css]: '1.0.0' } }, chosen), []);
  assert.deepEqual(missingDatum({ dependencies: { [css]: '2.0.0' } }, chosen), [`${css}@2.0.0`]);
});

test('a file that would have pnpm install from elsewhere is found', () => {
  const found = (path, text = '') => settingsProblems([path], () => text).length;
  assert.equal(found('ui/pnpm-lock.yaml'), 0);
  assert.equal(found('ui/pnpm-workspace.yaml', 'packages: []\n'), 0);
  assert.equal(found('ui/package.json', '{"pnpm":{"overrides":{}}}'), 0);
  for (const [path, text] of [
    ['ui/pnpm-lock.main.yaml'],
    ['pnpm-lock.yaml'],
    ['ui/.npmrc', 'git-branch-lockfile=true'],
    ['.pnpmfile.cjs'],
    ['ui/pnpm-workspace.yaml', 'packages: []\nconfigDependencies:\n  a: 1.0.0+sha512-A\n'],
    ['ui/package.json', '{"pnpm":{"configDependencies":{}}}'],
  ]) {
    assert.equal(found(path, text), 1, path);
  }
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
