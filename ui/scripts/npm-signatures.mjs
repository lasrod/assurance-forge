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
// `gh attestation verify` (needs `gh`, signed in), and be there at all. How many of the others have
// one is only counted. Nothing is installed, and only names go out.

import { execFileSync } from 'node:child_process';
import { createHash, createPublicKey, verify } from 'node:crypto';
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(import.meta.dirname, '../..');
export const LOCKFILES = ['ui/pnpm-lock.yaml', 'ui/website/pnpm-lock.yaml', 'deploy/web/pnpm-lock.yaml'];
export const REGISTRY = 'https://registry.npmjs.org';
export const DATUM = /^@assurance-forge\//;
const DATUM_REPOSITORY = 'lasrod/datum-ui';
const DATUM_WORKFLOW = `${DATUM_REPOSITORY}/.github/workflows/release.yml`;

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

// The lines pnpm writes in a lockfile, and no others: read so, and not as any
// YAML may be written, a text that pnpm would read in another way than this
// script is refused, not misread. A value is whole on its line. What pnpm may
// write and our packages have not needed, such as one package under another's
// name, is refused too: it is looked at, then let through here.
const NAME = String.raw`(?:@[\w.~-]+\/)?[\w.~-]+`;
const KEY = String.raw`(?:'${NAME}'|[\w.~-]+)`;
const VERSION = String.raw`\d+\.\d+\.\d+(?:[-+][\w.+-]+)?`;
const RANGE = String.raw`@[\d.^~<>=*| -]+`;
const PEERS = String.raw`(?:\([^\s'"]+\))?`;
const SCALAR = String.raw`(?:'(?:[^']|'')*'|"(?:[^"\\]|\\.)*"|[\w.^~*<>=][^{}[\]#&]*)`;
const FLOW = String.raw`(?:'[^']*'|"[^"\\]*"|[\w.^~*<>=][^'"{}[\],:#&]*)`;
const line = (pattern) => new RegExp(`^(?:${pattern})$`);
const TOP = line(String.raw`lockfileVersion: '9\.0'|(?:settings|overrides|importers|packages|snapshots):`);
const LINES = {
  settings: { 2: line(String.raw`\w+: (?:true|false)`) },
  overrides: { 2: line(`(?:'${NAME}${RANGE}'|${KEY}): (?:${VERSION}|'[\\d.^~<>=*| -]+')`) },
  importers: {
    2: line(String.raw`\.:`),
    4: line('(?:dependencies|devDependencies|optionalDependencies):'),
    6: line(`${KEY}:`),
    8: line(`specifier: (?!")${SCALAR}|version: ${VERSION}${PEERS}`),
  },
  packages: {
    2: line(`(?:'${NAME}@${VERSION}'|[\\w.~-]+@${VERSION}):`),
    4: line(
      [
        String.raw`resolution: \{integrity: sha512-[A-Za-z0-9+/]+={0,2}\}`,
        String.raw`(?:cpu|os|libc): \[[\w!, -]+\]`,
        String.raw`engines: \{(?:${KEY}: ${FLOW}(?:, )?)+\}`,
        'hasBin: true',
        `deprecated: ${SCALAR}`,
        'peerDependencies:',
        'peerDependenciesMeta:',
      ].join('|'),
    ),
    6: line(`${KEY}: ${SCALAR}|${KEY}:`),
    8: line('optional: true'),
  },
  snapshots: {
    2: line(`(?:'${NAME}@${VERSION}${PEERS}'|[\\w.~-]+@${VERSION}${PEERS}):(?: \\{\\})?`),
    4: line('(?:dependencies|optionalDependencies|transitivePeerDependencies):|optional: true'),
    6: line(`${KEY}: ${VERSION}${PEERS}|- ${KEY}`),
  },
};

/** Whether a locked `version` is what was `asked` for: that very version, or one from it on in the same major (`^`) or minor (`~`) version. Any other form does not. */
export function answers(asked, version) {
  if (/^\d/.test(asked)) return asked === version;
  const [, sign, ...from] = /^([\^~])(\d+)\.(\d+)\.(\d+)$/.exec(asked) ?? [];
  const [, ...is] = /^(\d+)\.(\d+)\.(\d+)$/.exec(version) ?? [];
  if (!sign || is.length === 0) return false;
  const [wanted, locked] = [from.map(Number), is.map(Number)];
  // `^` holds the first number that is not 0, and what is before it.
  const first = wanted.findIndex((number) => number > 0);
  const held = sign === '~' ? 2 : (first < 0 ? 2 : first) + 1;
  const differs = locked.findIndex((number, at) => number !== wanted[at]);
  return differs < 0 || (differs >= held && locked[differs] > wanted[differs]);
}

/** What a pnpm lockfile has: its `packages`, `[{ name, version, integrity }]`, and those the project itself asks for, `chosen`, `[{ name, version }]`. One with a line pnpm does not write, a package that is not the registry's with a sha512 hash, or one under another's name throws. */
export function readLockfile(lockfile) {
  const refuse = (number, text, why) => {
    throw new Error(`line ${number} of the lockfile, ${why}: ${text.trim()}`);
  };
  const lines = lockfile.split(/\r?\n/);
  const packages = new Map();
  const used = [];
  const seen = new Set();
  // The lines a line stands under, by their indentation.
  let above = [];
  // The package of the project being read: what was asked for, then what is locked.
  let wanted;
  const chosen = [];
  const finish = () => {
    if (wanted && !wanted.version) refuse(wanted.number, wanted.text, 'without the version locked');
    wanted = undefined;
  };
  lines.forEach((text, at) => {
    const number = at + 1;
    // What some reader takes for the end of a line, or nobody sees.
    if (/[\p{Cc}\p{Cf}\u2028\u2029]/u.test(text)) refuse(number, JSON.stringify(text), 'a hidden character');
    if (text === '') return;
    // Spaces alone, as YAML has it: any other wide one stays with the text.
    const indent = /^ */.exec(text)[0].length;
    const own = text.slice(indent);
    above = above.filter((one) => one.indent < indent);
    const parent = above.at(-1);
    const isWritten = indent === 0 ? TOP.test(own) : LINES[above[0]?.key]?.[indent]?.test(own);
    if (!isWritten) refuse(number, text, 'not one this check takes for a package of the registry');
    if (indent > 0 && (parent.indent !== indent - 2 || !parent.opens)) refuse(number, text, 'not under what it belongs to');
    const key = own.replace(/:(?: .*)?$/, '').replaceAll("'", '');
    const path = [...above.map((one) => one.key), key].join('\n');
    if (seen.has(path)) refuse(number, text, 'there twice');
    seen.add(path);
    above.push({ indent, key, opens: own.endsWith(':') });
    const section = above[0].key;
    if (indent <= 6) finish();
    if (section === 'importers' && indent === 6) wanted = { number, text };
    if (section === 'packages' && indent === 2) {
      const split = key.lastIndexOf('@');
      packages.set(key, { name: key.slice(0, split), version: key.slice(split + 1), integrity: undefined });
    }
    if (section === 'packages' && indent === 4 && key === 'resolution') packages.get(parent.key).integrity = own.slice('resolution: {integrity: '.length, -1);
    if (section === 'snapshots' && indent === 2) used.push([number, text, key.replace(/\(.*$/, '')]);
    if (section === 'snapshots' && indent === 6 && !own.startsWith('- ')) used.push([number, text, `${key}@${own.replace(/^.*?: /, '').replace(/\(.*$/, '')}`]);
    if (section === 'importers' && indent === 8 && key === 'specifier') wanted.specifier = own.slice('specifier: '.length).replaceAll("'", '').trim();
    if (section === 'importers' && indent === 8 && key === 'version') {
      const { specifier } = wanted;
      const version = own.slice('version: '.length).replace(/\(.*$/, '');
      if (!specifier) refuse(number, text, 'before what was asked for');
      // pnpm does not look whether the version locked is one asked for.
      if (!answers(specifier, version)) refuse(number, text, `not the ${specifier} asked for`);
      wanted.version = version;
      chosen.push({ name: parent.key, version });
      used.push([number, text, `${parent.key}@${version}`]);
    }
  });
  finish();
  if (packages.size === 0) throw new Error('the lockfile has no packages');
  for (const [number, text, key] of used) if (!packages.has(key)) refuse(number, text, 'of a package that is not among the packages');
  for (const [key, { integrity }] of packages) if (!integrity) throw new Error(`${key}: no hash in the lockfile`);
  return { packages: [...packages.values()], chosen };
}

/** The packages of a pnpm lockfile, as `readLockfile` has them. */
export const lockedPackages = (lockfile) => readLockfile(lockfile).packages;

/** The DATUM packages a `package.json` asks for that the lockfile has not `chosen` for the project at the very version it names. */
export function missingDatum(manifest, chosen) {
  const asked = ['dependencies', 'devDependencies', 'optionalDependencies'].flatMap((group) => Object.entries(manifest[group] ?? {}));
  return asked.filter(([name, version]) => DATUM.test(name) && !chosen.some((one) => one.name === name && one.version === version)).map(([name, version]) => `${name}@${version}`);
}

/**
 * What of the repository's files would have pnpm install from elsewhere than
 * the lockfiles read here: another lockfile, which a setting can choose by the
 * branch's name, packages named in the settings, or a script that changes what
 * is read. `read` gives a file's text.
 */
export function settingsProblems(files, read) {
  return files.flatMap((path) => {
    const name = basename(path).toLowerCase();
    if (/^pnpm-lock.*\.ya?ml$/.test(name) && !LOCKFILES.includes(path)) return [`${path}: a lockfile this check does not read`];
    if (name === '.npmrc' || /^\.?pnpmfile\./.test(name)) return [`${path}: may change what pnpm installs`];
    if (/^pnpm-workspace\.ya?ml$/.test(name) && read(path).trim() !== 'packages: []') return [`${path}: has more than "packages: []"`];
    if (name === 'package.json') {
      const more = Object.keys(JSON.parse(read(path)).pnpm ?? {}).filter((key) => !['onlyBuiltDependencies', 'overrides'].includes(key));
      return more.map((key) => `${path}: pnpm.${key} may change what pnpm installs`);
    }
    return [];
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

/** What `url` answers, asked again when it is busy or does not answer. */
export async function askAt(url, as = 'json', headers = {}) {
  for (let turn = 1; ; turn += 1) {
    let why;
    try {
      const answer = await fetch(url, { headers, signal: AbortSignal.timeout(30_000) });
      if (answer.ok) return as === 'bytes' ? Buffer.from(await answer.arrayBuffer()) : await answer[as]();
      why = `answered ${answer.status}`;
      if (answer.status < 500 && answer.status !== 429) turn = Infinity;
    } catch (error) {
      why = error.message;
    }
    if (turn >= 4) throw new Error(`${url}: ${why}`);
    await new Promise((done) => setTimeout(done, turn * 2_000));
  }
}

const ask = (path, as) => askAt(`${REGISTRY}/${path}`, as);

/** Runs `gh`, again when it fails: it fetches Sigstore's roots, which may not answer. */
async function gh(args) {
  for (let turn = 1; ; turn += 1) {
    try {
      execFileSync('gh', args, { stdio: 'pipe' });
      return;
    } catch (error) {
      if (turn >= 3) throw new Error(String(error.stderr ?? '').trim() || error.message);
      await new Promise((done) => setTimeout(done, turn * 2_000));
    }
  }
}

/** Why a DATUM package is not one that DATUM's release workflow built on GitHub from the version's tag, or null. */
async function provenanceProblem({ name, version, integrity }) {
  const { attestations } = await ask(`-/npm/v1/attestations/${name.replaceAll('/', '%2f')}@${version}`);
  const bundle = attestations.find(({ predicateType }) => predicateType === 'https://slsa.dev/provenance/v1')?.bundle;
  if (!bundle) return `${name}@${version}: no provenance`;
  const tarball = await ask(`${name}/-/${name.split('/')[1]}-${version}.tgz`, 'bytes');
  if (`sha512-${createHash('sha512').update(tarball).digest('base64')}` !== integrity) return `${name}@${version}: the file is not the one locked`;
  const folder = mkdtempSync(join(tmpdir(), 'af-npm-'));
  try {
    const [file, beside] = [join(folder, 'package.tgz'), join(folder, 'bundle.json')];
    writeFileSync(file, tarball);
    writeFileSync(beside, JSON.stringify(bundle));
    const from = ['--repo', DATUM_REPOSITORY, '--signer-workflow', DATUM_WORKFLOW, '--source-ref', `refs/tags/v${version}`, '--deny-self-hosted-runners'];
    await gh(['attestation', 'verify', file, '--bundle', beside, '--digest-alg', 'sha512', ...from]);
    return null;
  } catch (error) {
    return `${name}@${version}: could not be verified as built by ${DATUM_WORKFLOW} from v${version}: ${error.message}`;
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

async function main(lockfiles) {
  const locked = new Map();
  const tracked = execFileSync('git', ['ls-files', '-z'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 26 }).split('\0');
  const problems = settingsProblems(tracked, (path) => readFileSync(resolve(root, path), 'utf8'));
  for (const path of lockfiles) {
    const file = resolve(root, path);
    const { packages, chosen } = readLockfile(readFileSync(file, 'utf8'));
    for (const one of packages) locked.set(`${one.name}@${one.version} ${one.integrity}`, one);
    const manifest = JSON.parse(readFileSync(join(dirname(file), 'package.json'), 'utf8'));
    for (const name of missingDatum(manifest, chosen)) problems.push(`${name}: in ${path}'s package.json and not locked`);
  }
  const waiting = [...locked.values()];
  const count = waiting.length;
  let withProvenance = 0;
  let datum = 0;
  const check = async (one) => {
    const { dist } = await ask(`${one.name.replaceAll('/', '%2f')}/${one.version}`);
    if (dist?.attestations?.provenance) withProvenance += 1;
    const problem = signatureProblem(one, dist);
    if (problem || !DATUM.test(one.name)) return problem;
    datum += 1;
    return provenanceProblem(one);
  };
  const work = async () => {
    for (let one = waiting.pop(); one; one = waiting.pop()) {
      // A package that cannot be asked about is a problem beside the others.
      const { name, version } = one;
      const problem = await check(one).catch((error) => `${name}@${version}: ${error.message}`);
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

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exitCode = await main(process.argv.length > 2 ? process.argv.slice(2) : LOCKFILES);
}
