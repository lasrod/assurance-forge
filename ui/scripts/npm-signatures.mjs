// Every npm package the lockfiles name is the one the registry signed (#1686,
// DE2 of docs/security/threat-model.md):
//
//   node ui/scripts/npm-signatures.mjs [<pnpm-lock.yaml>...]
//
// For each package it asks registry.npmjs.org for the signatures of that
// version, and checks one with npm's public key over the hash the *lockfile*
// has, so a hash changed in the lockfile fails as a package changed in the
// registry does. DATUM's packages must also have a provenance attestation
// that says GitHub built them from DATUM's repository, checked by
// `gh attestation verify` (needs `gh`, signed in). How many of the others have
// one is only counted. Nothing is installed, and only names go out.

import { execFileSync } from 'node:child_process';
import { createHash, createPublicKey, verify } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(import.meta.dirname, '../..');
const LOCKFILES = ['ui/pnpm-lock.yaml', 'ui/website/pnpm-lock.yaml', 'deploy/web/pnpm-lock.yaml'];
const REGISTRY = 'https://registry.npmjs.org';
const DATUM = /^@assurance-forge\/datum-/;
const DATUM_REPOSITORY = 'lasrod/datum-ui';

/**
 * npm's signing keys, kept here and not asked of the registry, which could
 * then sign with a key of its own: the two that npm's own command trusts, from
 * Sigstore's root. The first signed until 29 January 2025, and packages
 * published before are signed with it alone. A package signed with another key
 * fails: read npm's announcement of the new key before adding it.
 */
export const KEYS = {
  'SHA256:jl3bwswu80PjjokCgh0o2w5c2U4LhQAE57gj9cz1kzA':
    'MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE1Olb3zMAFFxXKHiIkQO5cJ3Yhl5i6UPp+IhuteBJbuHcA5UogKo0EWtlWwW6KSaKoTNEYL7JlCQiVnkhBktUgg==',
  'SHA256:DhQ8wR5APBvFHLF/+Tc+AYvPOdTpcIDqOhxsBHRwC7U':
    'MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEY6Ya7W++7aUPzvMTrezH6Ycx3c+HOKYCcNGybJZSCJq/fd7Qa8uuAKtdIkUQtQiEKERhAmE5lMMJhP8OkDOa2g==',
};

/** The packages of a pnpm lockfile: `[{ name, version, integrity }]`. An entry without a hash, or from elsewhere than the registry, throws. */
export function lockedPackages(lockfile) {
  const section = /^packages:\r?\n([\s\S]*?)(?=^\S|(?![\s\S]))/m.exec(lockfile);
  if (!section) throw new Error('the lockfile has no packages');
  return section[1]
    .split(/\r?\n(?= {2}\S)/)
    .filter((entry) => entry.trim() !== '')
    .map((entry) => {
      const key = /^\s*'?(@?[^@'\s]+)@([^'\s]+?)'?:\s*$/m.exec(entry.trim().split(/\r?\n/)[0]);
      const integrity = /^ {4}resolution: \{integrity: (sha512-[A-Za-z0-9+/=]+)\}\s*$/m.exec(entry);
      if (!key || !integrity) throw new Error(`not a package of the registry with a sha512 hash: ${entry.trim().split(/\r?\n/).slice(0, 2).join(' ')}`);
      return { name: key[1], version: key[2], integrity: integrity[1] };
    });
}

/** Why the registry's `dist` of a package does not stand for the one locked, or null. */
export function signatureProblem({ name, version, integrity }, dist, keys = KEYS) {
  const known = (dist?.signatures ?? []).filter(({ keyid }) => Object.hasOwn(keys, keyid));
  if (known.length === 0) return `${name}@${version}: no signature by a key we know`;
  const signed = Buffer.from(`${name}@${version}:${integrity}`);
  const isGood = known.some(({ keyid, sig }) =>
    verify('sha256', signed, createPublicKey({ key: Buffer.from(keys[keyid], 'base64'), format: 'der', type: 'spki' }), Buffer.from(sig, 'base64')),
  );
  return isGood ? null : `${name}@${version}: the hash in the lockfile is not the one the registry signed`;
}

/** The registry's answer, asked again when it is busy or does not answer. */
async function ask(path, as = 'json') {
  for (let turn = 1; ; turn += 1) {
    let why;
    try {
      const answer = await fetch(`${REGISTRY}/${path}`, { signal: AbortSignal.timeout(30_000) });
      if (answer.ok) return as === 'json' ? await answer.json() : Buffer.from(await answer.arrayBuffer());
      why = `answered ${answer.status}`;
      if (answer.status < 500 && answer.status !== 429) turn = Infinity;
    } catch (error) {
      why = error.message;
    }
    if (turn >= 4) throw new Error(`${REGISTRY}/${path}: ${why}`);
    await new Promise((done) => setTimeout(done, turn * 2_000));
  }
}

/** Why a DATUM package is not one that DATUM's repository built on GitHub, or null. */
async function provenanceProblem({ name, version, integrity }) {
  const { attestations } = await ask(`-/npm/v1/attestations/${name.replace('/', '%2f')}@${version}`);
  const bundle = attestations.find(({ predicateType }) => predicateType === 'https://slsa.dev/provenance/v1')?.bundle;
  if (!bundle) return `${name}@${version}: no provenance`;
  const tarball = await ask(`${name}/-/${name.split('/')[1]}-${version}.tgz`, 'bytes');
  if (`sha512-${createHash('sha512').update(tarball).digest('base64')}` !== integrity) return `${name}@${version}: the file is not the one locked`;
  const folder = mkdtempSync(join(tmpdir(), 'af-npm-'));
  try {
    const [file, beside] = [join(folder, 'package.tgz'), join(folder, 'bundle.json')];
    writeFileSync(file, tarball);
    writeFileSync(beside, JSON.stringify(bundle));
    execFileSync('gh', ['attestation', 'verify', file, '--bundle', beside, '--digest-alg', 'sha512', '--repo', DATUM_REPOSITORY], { stdio: 'pipe' });
    return null;
  } catch (error) {
    return `${name}@${version}: its provenance is not ${DATUM_REPOSITORY}'s: ${String(error.stderr ?? error.message).trim()}`;
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

async function main(lockfiles) {
  const locked = new Map();
  for (const path of lockfiles) {
    for (const one of lockedPackages(readFileSync(resolve(root, path), 'utf8'))) locked.set(`${one.name}@${one.version} ${one.integrity}`, one);
  }
  const waiting = [...locked.values()];
  const count = waiting.length;
  const problems = [];
  let withProvenance = 0;
  let datum = 0;
  const work = async () => {
    for (let one = waiting.pop(); one; one = waiting.pop()) {
      const { dist } = await ask(`${one.name.replace('/', '%2f')}/${one.version}`);
      let problem = signatureProblem(one, dist);
      if (dist?.attestations?.provenance) withProvenance += 1;
      if (DATUM.test(one.name)) {
        datum += 1;
        problem ??= await provenanceProblem(one);
      }
      if (problem) problems.push(problem);
    }
  };
  await Promise.all(Array.from({ length: 12 }, work));
  if (problems.length > 0) {
    console.error(problems.sort().join('\n'));
    return 1;
  }
  console.log(`${count} npm packages, each with the hash the registry signed; ${datum} of DATUM's, each built by ${DATUM_REPOSITORY}`);
  console.log(`${withProvenance} of the ${count} say where they were built (counted, not checked, but for DATUM's)`);
  return 0;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exitCode = await main(process.argv.length > 2 ? process.argv.slice(2) : LOCKFILES);
}
