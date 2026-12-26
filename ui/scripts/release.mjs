// The release build's own logic (SR12 of docs/roadmap/security-1-0.md,
// issue #1041): what .github/workflows/release.yml runs between the
// bundler and the draft release, kept here so it can be tested
// (ui/scripts/release.test.mjs) and run by hand. Node alone, no packages.
//
//   node ui/scripts/release.mjs check (--tag <tag> | --dry-run) [--notes <file>]
//       The tag is the workspace version (Cargo.toml) and tauri.conf.json's;
//       CHANGELOG.md has a dated section for it, and no fragment is left in
//       changes/; the release notes written.
//       A dry run checks what the branch would release: a -dev version's
//       notes are the Unreleased section, which stays empty now that entries
//       wait in changes/ (`cargo xtask changelog` shows them).
//   node ui/scripts/release.mjs deb-version <in.deb> <version> <out.deb>
//       The .deb again with apt's form of the version (0.4.0~alpha.1), its
//       files unchanged. Linux only: ar, tar and dpkg-deb.
//   node ui/scripts/release.mjs licences <pnpm-licences.json> <out.json>
//       The interface's licence report from `pnpm licenses list --prod
//       --json`, each licence one deny.toml allows or one named here.
//   node ui/scripts/release.mjs sbom --package <file> --out <file>
//       --rust <bom> [--rust <bom>] [--npm <bom> --licences <report>]
//       One CycloneDX SBOM for a package: its Rust programs' BOMs
//       (cargo-cyclonedx) and the interface's production packages (syft over
//       ui/pnpm-lock.yaml), with the licences of the report. Without --npm,
//       a file with no interface in it: af-mcp, the bundle, the plugin.
//   node ui/scripts/release.mjs manifest --system <s> --commit <sha>
//       --out <file> <artifact>...
//       What one system's build was made from and with, and its files' SHA-256.
//   node ui/scripts/release.mjs assemble --dir <dir> --version <v>
//       --systems <list>
//       The systems' parts as one manifest and one licence report, each
//       file's SHA-256 checked against what its build recorded, every file a
//       release holds for each system there (releaseFiles), and SHA256SUMS.

import { spawnSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');

export const PRODUCT = 'Assurance Forge';
/** The files' names begin with it, as the Claude Desktop bundle's do (DI2). */
export const SLUG = 'assurance-forge';

// ---------------------------------------------------------------- versions

// Semantic Versioning 2.0.0's grammar (semver.org), as a regular expression.
const SEMVER =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$/;

/**
 * The version a release may have: semantic, with no `v` (the tags are bare,
 * as 0.3.0-alpha.3 was), no build metadata, and no hyphen inside the
 * pre-release, which apt would read as the start of a Debian revision.
 * Returns `{ core, prerelease }` or throws with what is wrong.
 */
export function parseVersion(text) {
  const match = SEMVER.exec(text);
  if (!match) throw new Error(`"${text}" is not a semantic version such as 0.4.0 or 0.4.0-alpha.1 (no "v")`);
  const [, major, minor, patch, prerelease, build] = match;
  if (build !== undefined) throw new Error(`"${text}" has build metadata (+${build}), which a release does not take`);
  if (prerelease?.includes('-')) throw new Error(`"${text}" has a hyphen in its pre-release, which apt would read as a revision`);
  return { core: `${major}.${minor}.${patch}`, prerelease: prerelease ?? null };
}

/** A development version (0.4.0-dev), which is never tagged: its notes are Unreleased. */
export function isDevelopment(version) {
  return parseVersion(version).prerelease?.split('.').includes('dev') ?? false;
}

/**
 * The version as apt orders it: a pre-release after `~`, which sorts before
 * the release (0.4.0~alpha.1 < 0.4.0), where `-` would start a revision that
 * sorts after it (#793, DI13).
 */
export function debianVersion(version) {
  const { core, prerelease } = parseVersion(version);
  return prerelease === null ? core : `${core}~${prerelease}`;
}

/** `version` in Cargo.toml's `[workspace.package]`. */
export function workspaceVersion(cargoToml) {
  const section = /^\[workspace\.package\]\s*$([\s\S]*?)(?=^\[|(?![\s\S]))/m.exec(cargoToml);
  const version = section && /^version\s*=\s*"([^"]+)"\s*$/m.exec(section[1]);
  if (!version) throw new Error('Cargo.toml has no version in [workspace.package]');
  return version[1];
}

/** `repository` in Cargo.toml's `[workspace.package]`, with no trailing slash. */
export function workspaceRepository(cargoToml) {
  const section = /^\[workspace\.package\]\s*$([\s\S]*?)(?=^\[|(?![\s\S]))/m.exec(cargoToml);
  const repository = section && /^repository\s*=\s*"([^"]+)"\s*$/m.exec(section[1]);
  if (!repository) throw new Error('Cargo.toml has no repository in [workspace.package]');
  return repository[1].replace(/\/+$/, '');
}

/**
 * What a tag, or a dry run, would release, or throws with every reason it
 * may not. `tag` is null for a dry run, which takes the workspace's version.
 */
export function releaseVersion({ tag, cargoToml, tauriConf, connectConf = tauriConf }) {
  const problems = [];
  const workspace = workspaceVersion(cargoToml);
  try {
    parseVersion(workspace);
  } catch (error) {
    problems.push(`the workspace version: ${error.message}`);
  }
  for (const [name, conf] of [['af-desktop', tauriConf], ['af-connect-app', connectConf]]) {
    const { version } = JSON.parse(conf);
    if (version !== workspace) problems.push(`crates/${name}/tauri.conf.json has version ${version}, the workspace ${workspace}: the packages take tauri.conf.json's`);
  }
  if (tag !== null) {
    try {
      parseVersion(tag);
    } catch (error) {
      problems.push(`the tag: ${error.message}`);
    }
    if (tag !== workspace) problems.push(`the tag is ${tag} but the workspace version (Cargo.toml) is ${workspace}`);
    else if (problems.length === 0 && isDevelopment(tag)) problems.push(`${tag} is a development version: set the version to release in Cargo.toml first`);
  }
  if (problems.length > 0) throw new Error(problems.join('\n'));
  return workspace;
}

// --------------------------------------------------------------- CHANGELOG

const escapeRegExp = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

function isRealDate(text) {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text);
  if (!match) return false;
  const date = new Date(`${text}T00:00:00Z`);
  return !Number.isNaN(date.getTime()) && date.toISOString().slice(0, 10) === text;
}

/**
 * The notes of `version` in a Keep a Changelog file: `## [<version>] - <date>`,
 * its date a real one, and its text up to the next `## ` heading, link
 * references at the end left out. `unreleased: true` takes `## [Unreleased]`
 * instead, with no date, which may be empty. Throws when the section is
 * missing, undated, there twice, or empty.
 */
export function changelogSection(text, version, { unreleased = false } = {}) {
  const lines = text.replace(/\r\n/g, '\n').split('\n');
  const name = unreleased ? 'Unreleased' : version;
  const heading = new RegExp(`^## \\[${escapeRegExp(name)}\\](.*)$`);
  const found = lines.flatMap((line, index) => (heading.test(line) ? [index] : []));
  if (found.length === 0) {
    throw new Error(unreleased ? 'CHANGELOG.md has no "## [Unreleased]" section' : `CHANGELOG.md has no section "## [${version}] - <date>": write its notes before its tag`);
  }
  if (found.length > 1) throw new Error(`CHANGELOG.md has "## [${name}]" ${found.length} times`);
  const rest = heading.exec(lines[found[0]])[1];
  let date = null;
  if (!unreleased) {
    const dated = /^ - (\S+)$/.exec(rest);
    if (!dated) throw new Error(`"## [${version}]" in CHANGELOG.md has no date: "## [${version}] - YYYY-MM-DD"`);
    if (!isRealDate(dated[1])) throw new Error(`"## [${version}]" in CHANGELOG.md is dated ${dated[1]}, which is no date`);
    date = dated[1];
  } else if (rest.trim() !== '') {
    throw new Error(`"## [Unreleased]" in CHANGELOG.md has something after it: "${rest.trim()}"`);
  }
  let end = lines.findIndex((line, index) => index > found[0] && /^## /.test(line));
  if (end === -1) end = lines.length;
  const body = lines.slice(found[0] + 1, end);
  while (body.length > 0 && (body.at(-1).trim() === '' || /^\[[^\]]+\]:\s/.test(body.at(-1)))) body.pop();
  while (body.length > 0 && body[0].trim() === '') body.shift();
  // Unreleased is empty just after a release, which a dry run may follow.
  if (body.length === 0 && !unreleased) throw new Error(`"## [${name}]" in CHANGELOG.md is empty`);
  return { date, body: body.join('\n') };
}

/**
 * Links relative to the repository's root, as CHANGELOG.md writes them, made
 * absolute at `ref`, so they still lead somewhere from the release's page:
 * inline, with or without a title, and as link reference definitions; an
 * anchor (`#added`) leads into CHANGELOG.md there.
 */
export function absoluteLinks(markdown, repository, ref) {
  const absolute = (target) => {
    if (target.startsWith('#')) return `${repository}/blob/${ref}/CHANGELOG.md${target}`;
    if (/^([a-z][a-z0-9+.-]*:|\/)/i.test(target)) return target;
    return `${repository}/blob/${ref}/${target.replace(/^\.\//, '')}`;
  };
  return markdown
    .replace(/\]\(([^)\s]+)((?:\s+"[^"]*")?)\)/g, (_, target, title) => `](${absolute(target)}${title})`)
    .replace(/^(\s*\[[^\]]+\]:\s+)(\S+)/gm, (_, label, target) => `${label}${absolute(target)}`);
}

/**
 * The changelog fragments left in `changes/` (its README aside), from the
 * folder's file names: a tag is refused while any is, since its notes, its
 * CHANGELOG section, would miss them (`cargo xtask changelog release`
 * folds them in).
 */
export function leftFragments(names) {
  return names.filter((name) => name.endsWith('.md') && name !== 'README.md').sort();
}

/** What every release's notes say after its CHANGELOG section. */
export function fixedNotes(repository) {
  const slug = repository.replace(/^https:\/\/github\.com\//, '');
  return `## Opening the packages, which are not signed yet

The packages are not signed yet: signing waits for certificates (#793).
Your system says so the first time you open them.

- **Windows.** Microsoft Defender SmartScreen says "Windows protected your
  PC". Choose **More info**, then **Run anyway**.
- **macOS.** Open the \`.dmg\` and drag Assurance Forge to Applications
  first: from anywhere else it cannot give an agent a lasting path to
  af-mcp. Open it once, and macOS says it could not verify that it is free
  of malware: choose **Done**. Then open **System Settings**, choose
  **Privacy & Security**, and under **Security** choose **Open Anyway**
  beside the line about Assurance Forge (it is offered for about an hour
  after you tried), and confirm with your password. On macOS 14 and earlier
  you can instead Control-click the application in Finder and choose
  **Open**.
- **Linux.** \`sudo apt install ./<file>.deb\` installs it; apt does not
  ask about a signature for a file on your disk.

## Checking what you downloaded

\`SHA256SUMS\` holds the SHA-256 of every file here. On Linux,
\`sha256sum --ignore-missing -c SHA256SUMS\`; on macOS,
\`shasum -a 256 --ignore-missing -c SHA256SUMS\`; on Windows, compare
\`Get-FileHash <file>\` with its line. Each file was built by the Release
workflow from this tag on GitHub's runners, which GitHub attests:
\`gh attestation verify <file> --repo ${slug}\`. Each package has its
CycloneDX SBOM beside it, the interface's licences are in the licence report,
af-mcp's in \`-af-mcp-licences.txt\`,
and the manifest names the commit, the toolchain and the DATUM version.
`;
}

/** The release's notes: the version's CHANGELOG section, then the fixed text. */
export function releaseNotes({ section, repository }) {
  return `${section.trimEnd()}\n\n${fixedNotes(repository)}`;
}

// --------------------------------------------------------------- the .deb

/** A Debian control file with its Version field set to `version`. */
export function withControlVersion(control, version) {
  const lines = control.replace(/\r\n/g, '\n').split('\n');
  const at = lines.flatMap((line, index) => (/^Version:/.test(line) ? [index] : []));
  if (at.length !== 1) throw new Error(`the control file has ${at.length} Version fields`);
  lines[at[0]] = `Version: ${version}`;
  return lines.join('\n');
}

// ---------------------------------------------------------------- licences

/** The `allow` list of deny.toml's `[licenses]`: the licences the Rust tree may use. */
export function allowedLicences(denyToml) {
  const section = /^\[licenses\]\s*$([\s\S]*?)(?=^\[|(?![\s\S]))/m.exec(denyToml);
  const allow = section && /^allow\s*=\s*\[([\s\S]*?)\]/m.exec(section[1]);
  if (!allow) throw new Error('deny.toml has no allow list in [licenses]');
  return allow[1]
    .split('\n')
    .map((line) => line.replace(/#.*$/, '').trim())
    .flatMap((line) => [...line.matchAll(/"([^"]+)"/g)].map((match) => match[1]));
}

/**
 * Licences of the interface's packages that deny.toml does not list, each
 * named with why it may ship (SR12: "only licences deny.toml allows, or each
 * other one named").
 */
export const NAMED_LICENCES = {
  ISC: 'Permissive, equivalent to MIT (lucide-react, the icons).',
  'OFL-1.1': "The SIL Open Font License, for fonts: they may be bundled with software, and not sold alone (IBM Plex, in DATUM's fonts).",
  'LicenseRef-DATUM-1.0':
    "DATUM Licence 1.0 (Assurance Forge only): DATUM, the design system, may be used as part of Assurance Forge and of modified versions of it (SD19; its package names it as 'SEE LICENSE IN LICENSE').",
};

/** DATUM's packages say `SEE LICENSE IN LICENSE`, which pnpm reports as Unknown. */
const DATUM = /^@assurance-forge\/datum-/;

/** The SPDX licence a package's reported licence stands for. */
export function licenceOf(name, reported) {
  if (DATUM.test(name) && (reported === 'Unknown' || /^SEE LICEN[CS]E IN /i.test(reported))) return 'LicenseRef-DATUM-1.0';
  return reported;
}

/**
 * Whether an SPDX expression may ship: for `A OR B` one of them, otherwise
 * every licence in it, allowed by deny.toml or named. Returns
 * `{ ok, licences: [{ id, by: 'deny.toml' | 'named' | null }] }`.
 */
export function licenceVerdict(expression, allowed) {
  const judge = (id) => ({ id, by: allowed.includes(id) ? 'deny.toml' : Object.hasOwn(NAMED_LICENCES, id) ? 'named' : null });
  // SPDX's grammar: AND binds tighter than OR, parentheses group, and a
  // licence WITH an exception is one licence, as deny.toml writes it.
  const tokens = expression.match(/\(|\)|[^\s()]+/g) ?? [];
  let at = 0;
  const unreadable = () => ({ ok: false, licences: [{ id: expression, by: null }] });
  const or = () => {
    const options = [and()];
    while (tokens[at] === 'OR') {
      at += 1;
      options.push(and());
    }
    const chosen = options.find((option) => option.ok);
    return chosen ?? { ok: false, licences: options.flatMap((option) => option.licences) };
  };
  const and = () => {
    const parts = [factor()];
    while (tokens[at] === 'AND') {
      at += 1;
      parts.push(factor());
    }
    return { ok: parts.every((part) => part.ok), licences: parts.flatMap((part) => part.licences) };
  };
  const factor = () => {
    if (tokens[at] === '(') {
      at += 1;
      const inner = or();
      if (tokens[at] !== ')') throw new Error('unbalanced');
      at += 1;
      return inner;
    }
    const id = tokens[at];
    if (id === undefined || ['AND', 'OR', 'WITH', ')'].includes(id)) throw new Error('no licence');
    at += 1;
    let licence = id;
    if (tokens[at] === 'WITH') {
      licence = `${id} WITH ${tokens[at + 1]}`;
      at += 2;
    }
    const verdict = judge(licence);
    return { ok: verdict.by !== null, licences: [verdict] };
  };
  try {
    const verdict = or();
    return at === tokens.length ? verdict : unreadable();
  } catch {
    return unreadable();
  }
}

/**
 * The interface's licence report from `pnpm licenses list --prod --json`
 * (`{ <licence>: [{ name, versions, ... }] }`): one entry per package and
 * version, sorted, with no paths of the machine it ran on. Returns
 * `{ report, problems }`; a problem is a licence neither allowed nor named.
 */
export function licenceReport(pnpm, allowed) {
  const packages = [];
  const problems = [];
  for (const [reported, list] of Object.entries(pnpm)) {
    for (const item of list) {
      const licence = licenceOf(item.name, item.license ?? reported);
      const verdict = licenceVerdict(licence, allowed);
      for (const version of item.versions) {
        packages.push({
          name: item.name,
          version,
          licence,
          allowedBy: verdict.ok ? verdict.licences.map((one) => `${one.id}: ${one.by}`) : [],
        });
        if (!verdict.ok) problems.push(`${item.name}@${version}: ${licence} is neither allowed by deny.toml nor named in ui/scripts/release.mjs`);
      }
    }
  }
  packages.sort((a, b) => (a.name === b.name ? a.version.localeCompare(b.version) : a.name < b.name ? -1 : 1));
  const used = new Set(packages.flatMap((one) => one.allowedBy.filter((by) => by.endsWith(': named')).map((by) => by.slice(0, -': named'.length))));
  const named = Object.fromEntries(Object.entries(NAMED_LICENCES).filter(([id]) => used.has(id)));
  problems.sort();
  return { report: { scope: 'the interface: ui/package.json dependencies, as pnpm installs them (--prod)', allowed: 'deny.toml [licenses] allow', named, packages }, problems };
}

// -------------------------------------------------------------------- SBOM

const bomRef = (component) => component['bom-ref'];

function licencesFor(licence) {
  if (licence === 'LicenseRef-DATUM-1.0') return [{ license: { name: 'DATUM Licence 1.0 (Assurance Forge only)' } }];
  if (/\s(OR|AND|WITH)\s/.test(licence)) return [{ expression: licence }];
  return [{ license: { id: licence } }];
}

/**
 * One CycloneDX 1.6 BOM for a package: its Rust programs' BOMs
 * (cargo-cyclonedx, each with its program as `metadata.component`), and,
 * where the file holds the interface (`npm` given), the interface's packages from syft's BOM of ui/pnpm-lock.yaml, kept only where
 * the licence report lists them (what `pnpm --prod` installs: the build
 * tools are not in the package), each with the report's licence. The
 * package is `metadata.component`, depending on each program and on the
 * interface. A crate both programs use is listed once.
 */
export function packageSbom({ file, version, repository, rust, npm = null, licences = null, direct = [], timestamp = new Date().toISOString(), serial = randomUUID() }) {
  if ((npm === null) !== (licences === null)) throw new Error('the interface\'s BOM and its licence report go together');
  const boms = npm === null ? rust : [...rust, npm];
  for (const bom of boms) {
    if (bom.bomFormat !== 'CycloneDX' || bom.specVersion !== '1.6') throw new Error(`a BOM to merge is not CycloneDX 1.6 (${bom.bomFormat} ${bom.specVersion})`);
  }
  const packageRef = `${SLUG}-package`;
  const uiRef = `${SLUG}-interface`;
  const components = [];
  const seen = new Set();
  const dependencies = new Map();
  const depend = (ref, on) => {
    if (!dependencies.has(ref)) dependencies.set(ref, new Set());
    for (const one of on) dependencies.get(ref).add(one);
  };
  const refs = (component) => [bomRef(component), ...(component.components ?? []).flatMap(refs)];
  const add = (component) => {
    if (seen.has(bomRef(component))) return;
    for (const ref of refs(component)) seen.add(ref);
    components.push(component);
  };

  const programs = rust.map((bom) => bom.metadata.component);
  for (const program of programs) add(program);
  for (const bom of rust) {
    for (const component of bom.components ?? []) add(component);
    for (const entry of bom.dependencies ?? []) depend(entry.ref, entry.dependsOn ?? []);
  }

  if (npm !== null) {
    const wanted = new Map(licences.packages.map((one) => [`${one.name}@${one.version}`, one.licence]));
    const kept = new Map();
    for (const component of npm.components ?? []) {
      if (!component.purl?.startsWith('pkg:npm/')) continue;
      const key = `${component.name}@${component.version}`;
      if (!wanted.has(key) || kept.has(key)) continue;
      kept.set(key, { ...component, licenses: licencesFor(wanted.get(key)) });
    }
    const missing = [...wanted.keys()].filter((key) => !kept.has(key));
    if (missing.length > 0) throw new Error(`the interface's BOM (ui/pnpm-lock.yaml) lacks what pnpm installed: ${missing.join(', ')}`);
    const keptRefs = new Set([...kept.values()].map(bomRef));
    add({ type: 'application', 'bom-ref': uiRef, name: 'assurance-forge-ui', version, description: 'The interface, built into the application.' });
    for (const component of kept.values()) add(component);
    for (const entry of npm.dependencies ?? []) {
      if (keptRefs.has(entry.ref)) depend(entry.ref, (entry.dependsOn ?? []).filter((ref) => keptRefs.has(ref)));
    }
    depend(
      uiRef,
      [...kept.values()].filter((component) => direct.includes(component.name)).map(bomRef),
    );
  }
  depend(packageRef, npm === null ? programs.map(bomRef) : [...programs.map(bomRef), uiRef]);

  const tools = boms.flatMap((bom) => bom.metadata?.tools?.components ?? []);
  const uniqueTools = [...new Map(tools.map((tool) => [`${tool.name}@${tool.version}`, tool])).values()];
  return {
    bomFormat: 'CycloneDX',
    specVersion: '1.6',
    serialNumber: `urn:uuid:${serial}`,
    version: 1,
    metadata: {
      timestamp,
      tools: { components: [...uniqueTools, { type: 'application', name: 'ui/scripts/release.mjs', description: 'Merges the BOMs above into one per package (SR12).' }] },
      component: {
        type: 'application',
        'bom-ref': packageRef,
        name: PRODUCT,
        version,
        description: `The package ${file}`,
        licenses: [{ license: { id: 'MIT' } }],
        externalReferences: [{ type: 'vcs', url: repository }],
      },
    },
    components,
    dependencies: [...dependencies].map(([ref, on]) => ({ ref, dependsOn: [...on].sort() })),
  };
}

/** What makes a BOM unsound: a bom-ref twice, a dependency naming nothing, a component without a name or version. */
export function sbomProblems(bom) {
  const problems = [];
  const refs = new Map();
  const visit = (component, where) => {
    const ref = bomRef(component);
    if (!component.name) problems.push(`a component in ${where} has no name`);
    if (ref === undefined) problems.push(`${component.name} has no bom-ref`);
    else refs.set(ref, (refs.get(ref) ?? 0) + 1);
    for (const child of component.components ?? []) visit(child, component.name);
  };
  if (!bom.metadata?.component) problems.push('no metadata.component: the BOM does not say what it is of');
  else visit(bom.metadata.component, 'metadata');
  for (const component of bom.components ?? []) {
    visit(component, 'components');
    if (!component.version) problems.push(`${component.name} has no version`);
  }
  for (const [ref, count] of refs) if (count > 1) problems.push(`bom-ref ${ref} is there ${count} times`);
  for (const entry of bom.dependencies ?? []) {
    for (const ref of [entry.ref, ...(entry.dependsOn ?? [])]) if (!refs.has(ref)) problems.push(`a dependency names ${ref}, which no component is`);
  }
  return problems;
}

// --------------------------------------------------------------- checksums

export function sha256File(path) {
  return createHash('sha256').update(readFileSync(path)).digest('hex');
}

/** SHA256SUMS as sha256sum writes it: `<hex>  <name>`, sorted by name. */
export function checksumsText(entries) {
  return (
    [...entries]
      .sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))
      .map(({ name, sha256 }) => {
        if (!/^[0-9a-f]{64}$/.test(sha256)) throw new Error(`${name}: "${sha256}" is not a SHA-256`);
        if (/[\s/\\]/.test(name)) throw new Error(`"${name}" is not a plain file name`);
        return `${sha256}  ${name}`;
      })
      .join('\n') + '\n'
  );
}

/** SHA256SUMS read back: `[{ name, sha256 }]`; throws on a line it does not read. */
export function parseChecksums(text) {
  return text
    .split('\n')
    .filter((line) => line !== '')
    .map((line) => {
      const match = /^([0-9a-f]{64}) [ *](\S+)$/.exec(line);
      if (!match) throw new Error(`SHA256SUMS: "${line}" is not "<sha256>  <name>"`);
      return { sha256: match[1], name: match[2] };
    });
}

// ------------------------------------------------------- a release's files

/** Each system's package, as the Release workflow names it from the bundler's. */
const PACKAGE_SUFFIX = { windows: '-setup.exe', macos: '.dmg', linux: '.deb' };

/**
 * Every file a release holds for one system's build, `target` the Rust
 * target it was built for (its processor is the triple's first part): the
 * package; Assurance Forge Connect's (#1621); af-mcp alone, the Claude Desktop bundle and the Claude Code
 * plugin's zip, for an agent's client without the desktop application
 * (#1321, step 1 of docs/roadmap/agent-clients.md); each one's SBOM; and
 * the licence texts that go with af-mcp alone, which the others hold (#1510).
 * Named `assurance-forge-<version>-<system>-<processor>`, as the bundle
 * is (DI2; `cargo xtask distribution`). For `web`, the web application's
 * site and its SBOM, which no processor names (#1688).
 */
export function releaseFiles({ version, system, target }) {
  if (system === 'web') return [`${SLUG}-${version}-web.tar.gz`, `${SLUG}-${version}-web.tar.gz.cdx.json`];
  const suffix = PACKAGE_SUFFIX[system];
  if (!suffix) throw new Error(`no package for the system ${system}`);
  const processor = /^([^-]+)-/.exec(target ?? '')?.[1];
  if (!processor) throw new Error(`${system}: "${target}" is not a target triple`);
  const base = `${SLUG}-${version}-${system}-${processor}`;
  const files = [`${base}${suffix}`, `${base}-connect${suffix}`, `${base}-af-mcp${system === 'windows' ? '.exe' : ''}`, `${base}.mcpb`, `${base}-claude-code.zip`];
  return [...files.flatMap((file) => [file, `${file}.cdx.json`]), `${base}-af-mcp-licences.txt`];
}

/**
 * What is wrong with a release's files: a file a build should have made
 * (`releaseFiles`) that it did not record, or that is not there; and a
 * file there, or in SHA256SUMS, that SHA256SUMS does not hold, or holds
 * and is not there. Empty when the release is whole.
 */
export function releaseProblems({ version, builds, present, checksums }) {
  const problems = [];
  const summed = new Set(checksums.map((entry) => entry.name));
  for (const build of builds) {
    const recorded = new Set(build.files.map((file) => file.name));
    for (const name of releaseFiles({ version, system: build.system, target: build.target })) {
      if (!recorded.has(name)) problems.push(`${name}: ${build.system}'s build did not make it`);
      else if (!present.includes(name)) problems.push(`${name}: not here`);
    }
  }
  for (const name of present) if (name !== 'SHA256SUMS' && !summed.has(name)) problems.push(`${name}: not in SHA256SUMS`);
  for (const name of summed) if (!present.includes(name)) problems.push(`${name}: in SHA256SUMS, not here`);
  return problems;
}

// ---------------------------------------------------------------- manifest

/** The six DATUM packages ui/package.json pins, at one exact version (AGENTS.md). */
export function datumVersion(uiPackage) {
  const pins = Object.entries(uiPackage.dependencies ?? {}).filter(([name]) => DATUM.test(name));
  if (pins.length === 0) throw new Error('ui/package.json pins no DATUM package');
  const versions = new Set(pins.map(([, version]) => version).sort());
  if (versions.size !== 1) throw new Error(`ui/package.json pins DATUM at ${[...versions].join(' and ')}: one exact version`);
  const [version] = versions;
  if (!SEMVER.test(version)) throw new Error(`ui/package.json pins DATUM at "${version}", not an exact version`);
  return { version, packages: pins.map(([name]) => name).sort() };
}

/**
 * How the tools a build runs differ from the ones the repository pins:
 * `rust-toolchain.toml`'s Rust, `.node-version`'s Node.js and the pnpm of
 * `ui/package.json`. A release is built with those and no other (#1498).
 */
export function toolchainProblems({ rustToolchain, nodeVersion, uiPackage }, { rustc, node, pnpm }) {
  const pinned = {
    rustc: /^channel = "(\d+\.\d+\.\d+)"$/m.exec(rustToolchain)?.[1],
    node: /^\d+\.\d+\.\d+$/.exec(nodeVersion.trim())?.[0],
    pnpm: /^pnpm@(\d+\.\d+\.\d+)$/.exec(uiPackage.packageManager ?? '')?.[1],
  };
  const running = { rustc: /^rustc (\S+)/.exec(rustc)?.[1], node: node.replace(/^v/, ''), pnpm };
  return Object.keys(pinned)
    .filter((tool) => pinned[tool] === undefined || pinned[tool] !== running[tool])
    .map((tool) => (pinned[tool] === undefined ? `${tool} is not pinned to one exact version` : `${tool} is ${running[tool]}, and the repository pins ${pinned[tool]}`));
}

/**
 * The systems' manifests as one: what was released, from which commit, and
 * each system's build with its toolchain and files. Throws when they do not
 * agree on the version, the commit or DATUM.
 */
export function mergeManifests(parts, systems) {
  const problems = [];
  const bySystem = new Map(parts.map((part) => [part.system, part]));
  for (const system of systems) if (!bySystem.has(system)) problems.push(`no manifest from ${system}`);
  for (const part of parts) if (!systems.includes(part.system)) problems.push(`a manifest from ${part.system}, which is not built`);
  const first = parts[0];
  for (const part of parts) {
    for (const key of ['version', 'debianVersion', 'tag', 'commit', 'repository']) {
      if (part[key] !== first[key]) problems.push(`${part.system} has ${key} ${part[key]}, ${first.system} ${first[key]}`);
    }
    if (JSON.stringify(part.datum) !== JSON.stringify(first.datum)) problems.push(`${part.system} and ${first.system} name different DATUM versions`);
    if (JSON.stringify(part.inputs) !== JSON.stringify(first.inputs)) problems.push(`${part.system} and ${first.system} were built from different locks or guidelines`);
  }
  if (problems.length > 0) throw new Error(problems.join('\n'));
  return {
    product: PRODUCT,
    version: first.version,
    debianVersion: first.debianVersion,
    tag: first.tag,
    commit: first.commit,
    repository: first.repository,
    datum: first.datum,
    inputs: first.inputs,
    builds: systems.map((system) => {
      const { version: _v, debianVersion: _d, tag: _t, commit: _c, repository: _r, datum: _datum, inputs: _inputs, ...build } = bySystem.get(system);
      return build;
    }),
  };
}

// ----------------------------------------------------------- the commands

function fail(message) {
  console.error(`release: ${message}`);
  process.exit(1);
}

function options(args, { multiple = [] } = {}) {
  const found = { _: [] };
  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index];
    if (!arg.startsWith('--')) {
      found._.push(arg);
      continue;
    }
    const key = arg.slice(2);
    if (['dry-run'].includes(key)) {
      found[key] = true;
      continue;
    }
    const value = args[index + 1];
    if (value === undefined || value.startsWith('--')) fail(`${arg} needs a value`);
    index += 1;
    if (multiple.includes(key)) (found[key] ??= []).push(value);
    else found[key] = value;
  }
  return found;
}

/** Each `name=value` to GitHub's step outputs, when run by Actions. */
function output(values) {
  for (const [name, value] of Object.entries(values)) console.log(`${name}=${value}`);
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, Object.entries(values).map(([name, value]) => `${name}=${value}\n`).join(''));
}

function run(command, args, { cwd = root, shell = false } = {}) {
  const result = spawnSync(command, args, { cwd, encoding: 'utf8', shell });
  if (result.error || result.status !== 0) fail(`${command} ${args.join(' ')}: ${result.error?.message ?? result.stderr}`);
  return result.stdout.trim();
}

function check(args) {
  const opts = options(args);
  if (!opts['dry-run'] === !opts.tag) fail('check: give --tag <tag> or --dry-run');
  const tag = opts.tag ?? null;
  const cargoToml = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const conf = (name) => readFileSync(join(root, 'crates', name, 'tauri.conf.json'), 'utf8');
  let version;
  try {
    version = releaseVersion({ tag, cargoToml, tauriConf: conf('af-desktop'), connectConf: conf('af-connect-app') });
  } catch (error) {
    fail(error.message);
  }
  const repository = workspaceRepository(cargoToml);
  const changelog = join(root, 'CHANGELOG.md');
  const development = isDevelopment(version);
  const folder = join(root, 'changes');
  // Only the tag refuses fragments left: between releases main keeps the
  // version last released while fragments gather, so a dry run (any pull
  // request touching the release's files) would fail on them.
  const left = tag === null || !existsSync(folder) ? [] : leftFragments(readdirSync(folder));
  if (left.length > 0) {
    fail(`changes/ still holds ${left.join(', ')}: fold them into the release's section with "cargo xtask changelog release ${version} <date>" before its tag`);
  }
  // A tag and a dry run alike take their notes from CHANGELOG.md.
  if (!existsSync(changelog)) fail('there is no CHANGELOG.md: a release takes its notes from its section');
  let section;
  try {
    const found = changelogSection(readFileSync(changelog, 'utf8'), version, { unreleased: tag === null && development });
    section = found.body || '(Nothing under Unreleased yet.)';
    console.log(found.date ? `CHANGELOG.md: ${version}, dated ${found.date}` : 'CHANGELOG.md: the Unreleased section (a dry run of a development version)');
  } catch (error) {
    fail(error.message);
  }
  const notes = releaseNotes({ section: absoluteLinks(section, repository, tag ?? process.env.GITHUB_SHA ?? 'main'), repository });
  if (opts.notes) writeFileSync(opts.notes, notes);
  output({
    version,
    'debian-version': debianVersion(version),
    prerelease: String(parseVersion(version).prerelease !== null),
    tag: tag ?? '',
  });
}

function debVersion(args) {
  const [input, version, out] = args;
  if (!out) fail('usage: deb-version <in.deb> <version> <out.deb>');
  const wanted = debianVersion(version);
  const work = mkdtempSync(join(tmpdir(), 'af-deb-'));
  try {
    const inputPath = resolve(input);
    const members = run('ar', ['t', inputPath], { cwd: work }).split('\n');
    const control = members.find((member) => /^control\.tar(\.(gz|xz|zst))?$/.test(member));
    if (members[0] !== 'debian-binary' || !control || !members.some((member) => member.startsWith('data.tar'))) {
      fail(`${input} is not a .deb as dpkg-deb writes one: ${members.join(', ')}`);
    }
    run('ar', ['x', inputPath], { cwd: work });
    const unpacked = join(work, 'control');
    mkdirSync(unpacked);
    run('tar', ['-xf', join(work, control), '-C', unpacked]);
    const controlFile = join(unpacked, 'control');
    writeFileSync(controlFile, withControlVersion(readFileSync(controlFile, 'utf8'), wanted));
    const compress = { 'control.tar': [], 'control.tar.gz': ['--gzip'], 'control.tar.xz': ['--xz'], 'control.tar.zst': ['--zstd'] }[control];
    run('tar', ['-cf', join(work, control), ...compress, '--sort=name', '--owner=0', '--group=0', '--numeric-owner', '-C', unpacked, '.']);
    rmSync(resolve(out), { force: true });
    // In the order dpkg wants: debian-binary, control, data; the data as it was.
    run('ar', ['rc', resolve(out), ...members], { cwd: work });
    const field = run('dpkg-deb', ['--field', resolve(out), 'Version']);
    if (field !== wanted) fail(`${out} has version ${field}, not ${wanted}`);
    const before = run('dpkg-deb', ['--contents', inputPath]);
    const after = run('dpkg-deb', ['--contents', resolve(out)]);
    if (before !== after) fail(`${out} does not hold what ${input} held`);
    console.log(`${basename(out)}: version ${wanted}, the files of ${basename(input)}`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

function licences(args) {
  const [input, out] = args;
  if (!out) fail('usage: licences <pnpm-licences.json> <out.json>');
  const allowed = allowedLicences(readFileSync(join(root, 'deny.toml'), 'utf8'));
  const { report, problems } = licenceReport(JSON.parse(readFileSync(input, 'utf8')), allowed);
  if (problems.length > 0) fail(problems.join('\n'));
  writeFileSync(out, `${JSON.stringify(report, null, 2)}\n`);
  console.log(`${basename(out)}: ${report.packages.length} packages, each licence allowed by deny.toml or named`);
}

function sbom(args) {
  const opts = options(args, { multiple: ['rust'] });
  if (!opts.package || !opts.out || !opts.rust || !opts.version || !opts.npm !== !opts.licences) {
    fail('usage: sbom --package <file name> --version <v> --rust <bom>... [--npm <bom> --licences <report>] --out <file>');
  }
  const read = (path) => JSON.parse(readFileSync(path, 'utf8'));
  const cargoToml = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const uiPackage = read(join(root, 'ui', 'package.json'));
  const bom = packageSbom({
    file: opts.package,
    version: opts.version,
    repository: workspaceRepository(cargoToml),
    rust: opts.rust.map(read),
    npm: opts.npm ? read(opts.npm) : null,
    licences: opts.licences ? read(opts.licences) : null,
    direct: Object.keys(uiPackage.dependencies ?? {}),
  });
  const problems = sbomProblems(bom);
  if (problems.length > 0) fail(`the SBOM of ${opts.package}:\n${problems.join('\n')}`);
  writeFileSync(opts.out, `${JSON.stringify(bom, null, 2)}\n`);
  console.log(`${basename(opts.out)}: ${bom.components.length} components`);
}

function manifest(args) {
  const opts = options(args);
  const artifacts = opts._;
  if (!opts.system || !opts.commit || !opts.out || !opts.version || artifacts.length === 0) {
    fail('usage: manifest --system <s> --version <v> --commit <sha> [--tag <tag>] --out <file> <artifact>...');
  }
  const cargoToml = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const uiPackage = JSON.parse(readFileSync(join(root, 'ui', 'package.json'), 'utf8'));
  const windows = process.platform === 'win32';
  const rustc = run('rustc', ['-vV']);
  const pnpm = run('pnpm', ['--version'], { shell: windows });
  const problems = toolchainProblems(
    { rustToolchain: readFileSync(join(root, 'rust-toolchain.toml'), 'utf8'), nodeVersion: readFileSync(join(root, '.node-version'), 'utf8'), uiPackage },
    { rustc, node: process.version, pnpm },
  );
  if (problems.length > 0) fail(`the build's tools:\n${problems.join('\n')}`);
  // As committed, whatever line endings this system checks out:
  // `git show <commit>:Cargo.lock | sha256sum`.
  const committed = (path) => {
    const shown = spawnSync('git', ['show', `HEAD:${path}`], { cwd: root, maxBuffer: 64 * 1024 * 1024 });
    if (shown.status !== 0) fail(`git show HEAD:${path}: ${shown.stderr}`);
    return createHash('sha256').update(shown.stdout).digest('hex');
  };
  const part = {
    system: opts.system,
    version: opts.version,
    debianVersion: debianVersion(opts.version),
    tag: opts.tag ?? null,
    commit: opts.commit,
    repository: workspaceRepository(cargoToml),
    datum: datumVersion(uiPackage),
    inputs: {
      'Cargo.lock': committed('Cargo.lock'),
      'ui/pnpm-lock.yaml': committed('ui/pnpm-lock.yaml'),
      'external/safety-case-core-guidelines': run('git', ['rev-parse', 'HEAD:external/safety-case-core-guidelines']),
    },
    target: opts.system === 'web' ? 'wasm32-unknown-unknown' : (/^host: (.+)$/m.exec(rustc)?.[1] ?? null),
    runner: { os: process.env.ImageOS ?? null, image: process.env.ImageVersion ?? null },
    toolchain: {
      rustc: rustc.split('\n')[0],
      rustcCommit: /^commit-hash: (.+)$/m.exec(rustc)?.[1] ?? null,
      cargo: run('cargo', ['-V']),
      node: process.version,
      pnpm,
      wasmPack: run('wasm-pack', ['--version']),
      tauriCli: uiPackage.devDependencies?.['@tauri-apps/cli'] ?? null,
      cargoCyclonedx: run('cargo', ['cyclonedx', '--version']),
      syft: run('syft', ['version']).match(/^Version:\s+(\S+)/m)?.[1] ?? null,
    },
    files: artifacts.map((path) => ({ name: basename(path), sha256: sha256File(path), bytes: statSync(path).size })),
  };
  writeFileSync(opts.out, `${JSON.stringify(part, null, 2)}\n`);
  console.log(`${basename(opts.out)}: ${part.files.map((file) => file.name).join(', ')}`);
}

function assemble(args) {
  const opts = options(args);
  if (!opts.dir || !opts.version || !opts.systems) fail('usage: assemble --dir <dir> --version <v> --systems <list>');
  const dir = resolve(opts.dir);
  const systems = opts.systems.split(',');
  const partOf = (prefix) => systems.map((system) => join(dir, `${prefix}-${system}.json`));
  for (const path of [...partOf('manifest'), ...partOf('ui-licences')]) if (!existsSync(path)) fail(`${basename(path)} is missing`);

  let merged;
  try {
    merged = mergeManifests(
      partOf('manifest').map((path) => JSON.parse(readFileSync(path, 'utf8'))),
      systems,
    );
  } catch (error) {
    fail(error.message);
  }
  if (merged.version !== opts.version) fail(`the builds are of ${merged.version}, not ${opts.version}`);

  const reports = partOf('ui-licences').map((path) => readFileSync(path, 'utf8'));
  if (reports.some((report) => report !== reports[0])) fail('the systems differ in the interface\'s licence report');

  const name = (suffix) => `${SLUG}-${opts.version}-${suffix}`;
  const expected = new Set();
  for (const build of merged.builds) {
    for (const file of build.files) {
      const path = join(dir, file.name);
      if (!existsSync(path)) fail(`${file.name}, which ${build.system} built, is not here`);
      const sha256 = sha256File(path);
      if (sha256 !== file.sha256) fail(`${file.name} has SHA-256 ${sha256}, but ${build.system} built ${file.sha256}`);
      expected.add(file.name);
    }
  }
  for (const part of [...partOf('manifest'), ...partOf('ui-licences')]) rmSync(part);
  writeFileSync(join(dir, name('ui-licences.json')), reports[0]);
  writeFileSync(join(dir, name('manifest.json')), `${JSON.stringify(merged, null, 2)}\n`);
  expected.add(name('ui-licences.json'));
  expected.add(name('manifest.json'));

  const unexpected = readdirSync(dir).filter((file) => !expected.has(file));
  if (unexpected.length > 0) fail(`files no build made: ${unexpected.join(', ')}`);
  const sums = checksumsText([...expected].map((file) => ({ name: file, sha256: sha256File(join(dir, file)) })));
  writeFileSync(join(dir, 'SHA256SUMS'), sums);
  const problems = releaseProblems({ version: opts.version, builds: merged.builds, present: readdirSync(dir), checksums: parseChecksums(sums) });
  if (problems.length > 0) fail(`the release is not whole:\n${problems.join('\n')}`);
  console.log(`SHA256SUMS: ${expected.size} files`);
  process.stdout.write(sums);
}

const commands = { check, 'deb-version': debVersion, licences, sbom, manifest, assemble };

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [command, ...rest] = process.argv.slice(2);
  if (!(command in commands)) fail(`usage: release.mjs ${Object.keys(commands).join(' | ')} ...`);
  commands[command](rest);
}
