// The release build's logic (ui/scripts/release.mjs, SR12): the version a
// tag may release, apt's form of it, the CHANGELOG section and the notes,
// the licence report, the package's SBOM, SHA256SUMS and the manifest.
// Run: node --test ui/scripts/release.test.mjs (the Release workflow does,
// before it builds anything).

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  absoluteLinks,
  allowedLicences,
  changelogSection,
  leftFragments,
  checksumsText,
  datumVersion,
  debianVersion,
  isDevelopment,
  licenceReport,
  licenceVerdict,
  mergeManifests,
  packageSbom,
  parseChecksums,
  parseVersion,
  releaseFiles,
  releaseNotes,
  releaseProblems,
  releaseVersion,
  sbomProblems,
  sha256File,
  withControlVersion,
  workspaceRepository,
  workspaceVersion,
  toolchainProblems,
} from './release.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const REPO = 'https://github.com/lasrod/assurance-forge';

const cargoToml = (version) => `[workspace]
members = ["crates/a"]

[workspace.package]
version = "${version}"
edition = "2024"
repository = "${REPO}"

[workspace.lints.rust]
unsafe_code = "forbid"

[package]
version = "9.9.9"
`;
const tauriConf = (version) => JSON.stringify({ productName: 'Assurance Forge', version });

// ---------------------------------------------------------------- versions

test('a release version is bare semver, with no build metadata and no hyphen in its pre-release', () => {
  assert.deepEqual(parseVersion('0.4.0-alpha.1'), { core: '0.4.0', prerelease: 'alpha.1' });
  assert.deepEqual(parseVersion('1.0.0'), { core: '1.0.0', prerelease: null });
  assert.throws(() => parseVersion('v0.4.0'), /not a semantic version/);
  assert.throws(() => parseVersion('0.4'), /not a semantic version/);
  assert.throws(() => parseVersion('0.4.0-alpha.01'), /not a semantic version/);
  assert.throws(() => parseVersion('0.4.0+build.5'), /build metadata/);
  assert.throws(() => parseVersion('0.4.0-rc-1'), /hyphen/);
});

test("apt's version puts a pre-release after a tilde, so it sorts before the release", () => {
  assert.equal(debianVersion('0.4.0-alpha.1'), '0.4.0~alpha.1');
  assert.equal(debianVersion('0.4.0-dev'), '0.4.0~dev');
  assert.equal(debianVersion('1.0.0'), '1.0.0');
});

test('the workspace version and repository are read from [workspace.package] alone', () => {
  assert.equal(workspaceVersion(cargoToml('0.4.0-alpha.1')), '0.4.0-alpha.1');
  assert.equal(workspaceRepository(cargoToml('0.4.0')), REPO);
  assert.throws(() => workspaceVersion('[package]\nversion = "1.0.0"\n'), /no version in \[workspace.package\]/);
  // The real file has one.
  parseVersion(workspaceVersion(readFileSync(join(root, 'Cargo.toml'), 'utf8')));
});

test('a tag releases only the version the workspace and tauri.conf.json both have', () => {
  const ok = { cargoToml: cargoToml('0.4.0-alpha.1'), tauriConf: tauriConf('0.4.0-alpha.1') };
  assert.equal(releaseVersion({ tag: '0.4.0-alpha.1', ...ok }), '0.4.0-alpha.1');
  assert.throws(() => releaseVersion({ tag: '0.4.0-alpha.2', ...ok }), /the tag is 0.4.0-alpha.2 but the workspace version \(Cargo.toml\) is 0.4.0-alpha.1/);
  assert.throws(() => releaseVersion({ tag: 'v0.4.0-alpha.1', ...ok }), /the tag: "v0.4.0-alpha.1" is not a semantic version/);
  assert.throws(
    () => releaseVersion({ tag: '0.4.0-alpha.1', cargoToml: ok.cargoToml, tauriConf: tauriConf('0.4.0-dev') }),
    /tauri.conf.json has version 0.4.0-dev, the workspace 0.4.0-alpha.1/,
  );
  const dev = { cargoToml: cargoToml('0.4.0-dev'), tauriConf: tauriConf('0.4.0-dev') };
  assert.throws(() => releaseVersion({ tag: '0.4.0-dev', ...dev }), /development version/);
  // A dry run takes what the branch has, a development version too.
  assert.equal(releaseVersion({ tag: null, ...dev }), '0.4.0-dev');
  assert.throws(() => releaseVersion({ tag: null, cargoToml: cargoToml('0.4.0-dev'), tauriConf: tauriConf('0.4.0') }), /tauri.conf.json/);
  assert.throws(() => releaseVersion({ tag: null, ...dev, connectConf: tauriConf('0.4.0') }), /af-connect-app\/tauri.conf.json/);
  assert.ok(isDevelopment('0.4.0-dev') && !isDevelopment('0.4.0-alpha.1') && !isDevelopment('0.4.0'));
});

test("the repository's own versions agree", () => {
  const version = releaseVersion({
    tag: null,
    cargoToml: readFileSync(join(root, 'Cargo.toml'), 'utf8'),
    tauriConf: readFileSync(join(root, 'crates/af-desktop/tauri.conf.json'), 'utf8'),
    connectConf: readFileSync(join(root, 'crates/af-connect-app/tauri.conf.json'), 'utf8'),
  });
  parseVersion(version);
});

// --------------------------------------------------------------- CHANGELOG

const changelog = `# Changelog

Some words.

## [Unreleased]

What is coming, with [a page](docs/roadmap/security-1-0.md).

### Added

- Something.

## [0.4.0-alpha.1] - 2026-12-12

The first Rust release. See [CONTRIBUTING.md](CONTRIBUTING.md#pull-requests),
[the site](https://example.org/x) and [below](#added).

### Security

- Nothing.

## [0.3.0-alpha.3] - 2026-11-15

The last C++ release.

[Unreleased]: ${REPO}/compare/0.4.0-alpha.1...main
[0.4.0-alpha.1]: ${REPO}/releases/tag/0.4.0-alpha.1
[0.3.0-alpha.3]: ${REPO}/releases/tag/0.3.0-alpha.3
`;

test("a version's notes are its dated section, up to the next one", () => {
  const { date, body } = changelogSection(changelog, '0.4.0-alpha.1');
  assert.equal(date, '2026-12-12');
  assert.ok(body.startsWith('The first Rust release.'));
  assert.ok(body.endsWith('- Nothing.'));
  assert.ok(!body.includes('0.3.0-alpha.3'));
});

test('the last section leaves out the link references after it', () => {
  const { body } = changelogSection(changelog, '0.3.0-alpha.3');
  assert.equal(body, 'The last C++ release.');
});

test("a development version's dry run takes the Unreleased section", () => {
  const { date, body } = changelogSection(changelog, '0.4.0-dev', { unreleased: true });
  assert.equal(date, null);
  assert.ok(body.startsWith('What is coming'));
  assert.ok(body.endsWith('- Something.'));
});

test('a version with no section, an undated one, a false date, two or an empty one is refused', () => {
  assert.throws(() => changelogSection(changelog, '0.4.0-alpha.2'), /no section "## \[0.4.0-alpha.2\] - <date>": write its notes before its tag/);
  // 0.4.0-alpha.1 is not a prefix of 0.4.0-alpha.10.
  assert.throws(() => changelogSection(changelog.replace('## [0.4.0-alpha.1]', '## [0.4.0-alpha.10]'), '0.4.0-alpha.1'), /no section/);
  assert.throws(() => changelogSection(changelog.replace('[0.4.0-alpha.1] - 2026-12-12', '[0.4.0-alpha.1]'), '0.4.0-alpha.1'), /has no date/);
  assert.throws(() => changelogSection(changelog.replace('2026-12-12', '2026-02-30'), '0.4.0-alpha.1'), /dated 2026-02-30, which is no date/);
  assert.throws(() => changelogSection(changelog.replace('2026-12-12', 'soon'), '0.4.0-alpha.1'), /dated soon, which is no date/);
  assert.throws(() => changelogSection(`${changelog}\n## [0.4.0-alpha.1] - 2026-12-13\n\nAgain.\n`, '0.4.0-alpha.1'), /2 times/);
  assert.throws(() => changelogSection('## [0.4.0] - 2026-12-12\n\n## [0.3.0] - 2026-11-01\n\nx\n', '0.4.0'), /is empty/);
  assert.throws(() => changelogSection('# Changelog\n', '0.4.0', { unreleased: true }), /no "## \[Unreleased\]" section/);
  // Just after a release, Unreleased is empty: a dry run goes on.
  assert.deepEqual(changelogSection('## [Unreleased]\n\n## [0.4.0] - 2026-12-12\n\nx\n', '0.4.1-dev', { unreleased: true }), { date: null, body: '' });
});

test("links relative to the repository's root lead to the tag's files", () => {
  const { body } = changelogSection(changelog, '0.4.0-alpha.1');
  const notes = absoluteLinks(body, REPO, '0.4.0-alpha.1');
  assert.ok(notes.includes(`[CONTRIBUTING.md](${REPO}/blob/0.4.0-alpha.1/CONTRIBUTING.md#pull-requests)`));
  assert.ok(notes.includes('[the site](https://example.org/x)'));
  // An anchor leads into CHANGELOG.md at the tag, not into the release page.
  assert.ok(notes.includes(`[below](${REPO}/blob/0.4.0-alpha.1/CHANGELOG.md#added)`));
  // A title, and a link reference definition, are made absolute too.
  const more = absoluteLinks('[a](docs/a.md "The page")\n\n[b]: docs/b.md\n[c]: https://example.org/c\n', REPO, 'abc');
  assert.equal(more, `[a](${REPO}/blob/abc/docs/a.md "The page")\n\n[b]: ${REPO}/blob/abc/docs/b.md\n[c]: https://example.org/c\n`);
});

test('the notes end with how to open the unsigned packages and check them', () => {
  const notes = releaseNotes({ section: 'The section.', repository: REPO });
  assert.ok(notes.startsWith('The section.\n\n## Opening the packages'));
  assert.match(notes, /\*\*More info\*\*, then \*\*Run anyway\*\*/);
  assert.match(notes, /\*\*Privacy & Security\*\*, and under \*\*Security\*\* choose \*\*Open Anyway\*\*/);
  assert.match(notes, /gh attestation verify <file> --repo lasrod\/assurance-forge/);
});

// --------------------------------------------------------------- the .deb

test('the control file gets the version apt orders, and nothing else changes', () => {
  const control = 'Package: assurance-forge\nVersion: 0.4.0-alpha.1\nArchitecture: amd64\nDescription: x\n Version: not a field\n';
  assert.equal(withControlVersion(control, '0.4.0~alpha.1'), control.replace('Version: 0.4.0-alpha.1', 'Version: 0.4.0~alpha.1'));
  assert.throws(() => withControlVersion('Package: x\n', '1'), /0 Version fields/);
  assert.throws(() => withControlVersion('Version: 1\nVersion: 2\n', '1'), /2 Version fields/);
});

// ---------------------------------------------------------------- licences

const allowed = ['MIT', 'Apache-2.0', 'Apache-2.0 WITH LLVM-exception', '0BSD'];

test("deny.toml's allow list is read, comments left out", () => {
  const read = allowedLicences('[licenses]\nversion = 2\nallow = [\n    "MIT", # the project\n    "Apache-2.0 WITH LLVM-exception",\n]\n\n[bans]\nallow = ["x"]\n');
  assert.deepEqual(read, ['MIT', 'Apache-2.0 WITH LLVM-exception']);
  assert.ok(allowedLicences(readFileSync(join(root, 'deny.toml'), 'utf8')).includes('MIT'));
});

test('an expression ships when one of OR, or all of AND, is allowed or named', () => {
  assert.equal(licenceVerdict('MIT', allowed).ok, true);
  assert.deepEqual(licenceVerdict('Apache-2.0 OR GPL-3.0', allowed).licences, [{ id: 'Apache-2.0', by: 'deny.toml' }]);
  assert.equal(licenceVerdict('(MIT AND GPL-3.0)', allowed).ok, false);
  assert.equal(licenceVerdict('MIT AND ISC', allowed).ok, true);
  assert.equal(licenceVerdict('Apache-2.0 WITH LLVM-exception', allowed).ok, true);
  assert.equal(licenceVerdict('GPL-3.0-only', allowed).ok, false);
  assert.equal(licenceVerdict('Unknown', allowed).ok, false);
  // What every object has is no licence named (#1759).
  for (const id of ['constructor', 'toString', '__proto__']) assert.equal(licenceVerdict(id, allowed).ok, false, id);
  // AND binds tighter than OR, and parentheses group.
  assert.deepEqual(licenceVerdict('(MIT AND 0BSD) OR GPL-3.0-only', allowed), {
    ok: true,
    licences: [
      { id: 'MIT', by: 'deny.toml' },
      { id: '0BSD', by: 'deny.toml' },
    ],
  });
  assert.equal(licenceVerdict('MIT AND 0BSD OR GPL-3.0-only', allowed).ok, true);
  assert.equal(licenceVerdict('MIT AND (0BSD OR GPL-3.0-only)', allowed).ok, true);
  assert.equal(licenceVerdict('GPL-3.0-only AND (MIT OR 0BSD)', allowed).ok, false);
  assert.equal(licenceVerdict('(Apache-2.0 WITH LLVM-exception) OR GPL-3.0-only', allowed).ok, true);
  // What does not parse is refused, never read leniently.
  assert.equal(licenceVerdict('MIT AND', allowed).ok, false);
  assert.equal(licenceVerdict('(MIT OR 0BSD', allowed).ok, false);
  assert.equal(licenceVerdict('MIT 0BSD', allowed).ok, false);
});

const pnpm = {
  MIT: [{ name: 'react', versions: ['19.3.1'], license: 'MIT', paths: ['C:\\x'] }],
  'Apache-2.0 OR MIT': [{ name: '@tauri-apps/api', versions: ['2.12.4'], license: 'Apache-2.0 OR MIT', paths: [] }],
  ISC: [{ name: 'lucide-react', versions: ['0.511.0'], license: 'ISC', paths: [] }],
  'Apache-2.0': [{ name: '@assurance-forge/datum-react', versions: ['0.6.8'], license: 'Apache-2.0', paths: [] }],
  'OFL-1.1': [{ name: '@assurance-forge/datum-fonts', versions: ['0.6.8'], license: 'OFL-1.1', paths: [] }],
};

test("the licence report lists each package and version by the licence it reports, and no machine's paths", () => {
  const { report, problems } = licenceReport(pnpm, allowed);
  assert.deepEqual(problems, []);
  assert.deepEqual(
    report.packages.map((one) => `${one.name}@${one.version} ${one.licence}`),
    ['@assurance-forge/datum-fonts@0.6.8 OFL-1.1', '@assurance-forge/datum-react@0.6.8 Apache-2.0', '@tauri-apps/api@2.12.4 Apache-2.0 OR MIT', 'lucide-react@0.511.0 ISC', 'react@19.3.1 MIT'],
  );
  assert.deepEqual(Object.keys(report.named).sort(), ['ISC', 'OFL-1.1']);
  assert.ok(!JSON.stringify(report).includes('C:\\\\x'));
});

test("a licence neither allowed nor named, or an Unknown one, DATUM's too, is a problem", () => {
  const { problems } = licenceReport(
    { ...pnpm, 'GPL-3.0': [{ name: 'copyleft', versions: ['1.0.0'], license: 'GPL-3.0' }], Unknown: [{ name: 'mystery', versions: ['2.0.0'], license: 'Unknown' }, { name: '@assurance-forge/datum-css', versions: ['0.6.7'], license: 'Unknown' }] },
    allowed,
  );
  assert.deepEqual(problems, [
    '@assurance-forge/datum-css@0.6.7: Unknown is neither allowed by deny.toml nor named in ui/scripts/release.mjs',
    'copyleft@1.0.0: GPL-3.0 is neither allowed by deny.toml nor named in ui/scripts/release.mjs',
    'mystery@2.0.0: Unknown is neither allowed by deny.toml nor named in ui/scripts/release.mjs',
  ]);
});

// -------------------------------------------------------------------- SBOM

const rustBom = (program, crates) => ({
  bomFormat: 'CycloneDX',
  specVersion: '1.6',
  metadata: {
    tools: { components: [{ type: 'application', name: 'cargo-cyclonedx', version: '0.5.10' }] },
    component: {
      type: 'application',
      'bom-ref': `path+file:///w/crates/${program}#0.4.0`,
      name: program,
      version: '0.4.0',
      components: [{ type: 'library', 'bom-ref': `path+file:///w/crates/${program}#0.4.0 bin-target-0`, name: program.replace('-', '_'), version: '0.4.0' }],
    },
  },
  components: crates.map((name) => ({ type: 'library', 'bom-ref': `registry#${name}@1.0.0`, name, version: '1.0.0', purl: `pkg:cargo/${name}@1.0.0` })),
  dependencies: [{ ref: `path+file:///w/crates/${program}#0.4.0`, dependsOn: crates.map((name) => `registry#${name}@1.0.0`) }],
});

const npmBom = {
  bomFormat: 'CycloneDX',
  specVersion: '1.6',
  metadata: { tools: { components: [{ type: 'application', name: 'syft', version: '1.57.2' }] }, component: { 'bom-ref': 'lock', type: 'file', name: 'pnpm-lock.yaml' } },
  components: [
    { 'bom-ref': 'pkg:npm/react@19.3.1?id=1', type: 'library', name: 'react', version: '19.3.1', purl: 'pkg:npm/react@19.3.1' },
    { 'bom-ref': 'pkg:npm/scheduler@0.28.0?id=2', type: 'library', name: 'scheduler', version: '0.28.0', purl: 'pkg:npm/scheduler@0.28.0' },
    { 'bom-ref': 'pkg:npm/vite@6.4.6?id=3', type: 'library', name: 'vite', version: '6.4.6', purl: 'pkg:npm/vite@6.4.6' },
  ],
  dependencies: [
    { ref: 'pkg:npm/react@19.3.1?id=1', dependsOn: ['pkg:npm/scheduler@0.28.0?id=2', 'pkg:npm/vite@6.4.6?id=3'] },
    { ref: 'pkg:npm/vite@6.4.6?id=3', dependsOn: [] },
  ],
};

const report = {
  packages: [
    { name: 'react', version: '19.3.1', licence: 'MIT' },
    { name: 'scheduler', version: '0.28.0', licence: 'Apache-2.0 OR MIT' },
  ],
};

const merged = () =>
  packageSbom({
    file: 'assurance-forge-0.4.0-windows-x86_64-setup.exe',
    version: '0.4.0',
    repository: REPO,
    rust: [rustBom('af-desktop', ['serde', 'widestring']), rustBom('af-mcp', ['serde', 'rmcp'])],
    npm: npmBom,
    licences: report,
    direct: ['react'],
    timestamp: '2026-12-12T00:00:00Z',
    serial: '00000000-0000-4000-8000-000000000000',
  });

test("a package's SBOM holds both programs, each crate once, and the interface's production packages with their licences", () => {
  const bom = merged();
  assert.deepEqual(sbomProblems(bom), []);
  assert.equal(bom.metadata.component.name, 'Assurance Forge');
  assert.equal(bom.metadata.component.description, 'The package assurance-forge-0.4.0-windows-x86_64-setup.exe');
  const names = bom.components.map((component) => component.name);
  assert.deepEqual(names, ['af-desktop', 'af-mcp', 'serde', 'widestring', 'rmcp', 'assurance-forge-ui', 'react', 'scheduler']);
  assert.ok(!names.includes('vite'), 'a build tool is not in the package');
  assert.deepEqual(bom.components.find((component) => component.name === 'scheduler').licenses, [{ expression: 'Apache-2.0 OR MIT' }]);
  assert.deepEqual(bom.components.find((component) => component.name === 'react').licenses, [{ license: { id: 'MIT' } }]);
  const dependsOn = (ref) => bom.dependencies.find((entry) => entry.ref === ref).dependsOn;
  assert.deepEqual(dependsOn('assurance-forge-package'), ['assurance-forge-interface', 'path+file:///w/crates/af-desktop#0.4.0', 'path+file:///w/crates/af-mcp#0.4.0']);
  assert.deepEqual(dependsOn('assurance-forge-interface'), ['pkg:npm/react@19.3.1?id=1']);
  assert.deepEqual(dependsOn('pkg:npm/react@19.3.1?id=1'), ['pkg:npm/scheduler@0.28.0?id=2']);
  assert.deepEqual(
    bom.metadata.tools.components.map((tool) => tool.name),
    ['cargo-cyclonedx', 'syft', 'ui/scripts/release.mjs'],
  );
});

test('a package installed but not in the lockfile BOM, or a BOM of another version, is refused', () => {
  assert.throws(
    () => packageSbom({ ...mergedArgs(), licences: { packages: [...report.packages, { name: 'left-pad', version: '1.3.0', licence: 'MIT' }] } }),
    /lacks what pnpm installed: left-pad@1.3.0/,
  );
  assert.throws(() => packageSbom({ ...mergedArgs(), npm: { ...npmBom, specVersion: '1.7' } }), /not CycloneDX 1.6/);
});

test("af-mcp's SBOM, the bundle's and the plugin's hold af-mcp alone, with no interface", () => {
  const bom = packageSbom({
    file: 'assurance-forge-0.4.0-linux-x86_64-af-mcp',
    version: '0.4.0',
    repository: REPO,
    rust: [rustBom('af-mcp', ['serde', 'rmcp'])],
    timestamp: '2026-12-12T00:00:00Z',
    serial: '00000000-0000-4000-8000-000000000000',
  });
  assert.deepEqual(sbomProblems(bom), []);
  assert.deepEqual(bom.components.map((component) => component.name), ['af-mcp', 'serde', 'rmcp']);
  assert.deepEqual(bom.dependencies.find((entry) => entry.ref === 'assurance-forge-package').dependsOn, ['path+file:///w/crates/af-mcp#0.4.0']);
  assert.deepEqual(bom.metadata.tools.components.map((tool) => tool.name), ['cargo-cyclonedx', 'ui/scripts/release.mjs']);
  // The interface's BOM and its licence report go together.
  assert.throws(() => packageSbom({ ...mergedArgs(), licences: null }), /go together/);
  assert.throws(() => packageSbom({ ...mergedArgs(), npm: null }), /go together/);
});

function mergedArgs() {
  return {
    file: 'x',
    version: '0.4.0',
    repository: REPO,
    rust: [rustBom('af-desktop', ['serde'])],
    npm: npmBom,
    licences: report,
    direct: ['react'],
  };
}

test('an SBOM with a bom-ref twice, a dependency on nothing, or a component without a version is unsound', () => {
  const bom = merged();
  bom.components.push({ ...bom.components[2] });
  bom.dependencies.push({ ref: 'assurance-forge-package', dependsOn: ['nowhere'] });
  bom.components.push({ type: 'library', 'bom-ref': 'bare', name: 'bare' });
  assert.deepEqual(sbomProblems(bom), ['bare has no version', 'bom-ref registry#serde@1.0.0 is there 2 times', 'a dependency names nowhere, which no component is']);
  assert.deepEqual(sbomProblems({ components: [] }), ['no metadata.component: the BOM does not say what it is of']);
});

// --------------------------------------------------------------- checksums

test('SHA256SUMS is what sha256sum writes and reads, sorted by name', () => {
  const dir = mkdtempSync(join(tmpdir(), 'af-release-test-'));
  try {
    writeFileSync(join(dir, 'b.txt'), 'abc');
    writeFileSync(join(dir, 'a.txt'), '');
    const entries = ['b.txt', 'a.txt'].map((name) => ({ name, sha256: sha256File(join(dir, name)) }));
    const text = checksumsText(entries);
    // The SHA-256 of "" and of "abc" (FIPS 180-2's example).
    assert.equal(
      text,
      'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  a.txt\nba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  b.txt\n',
    );
    assert.deepEqual(parseChecksums(text), [
      { sha256: entries[1].sha256, name: 'a.txt' },
      { sha256: entries[0].sha256, name: 'b.txt' },
    ]);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  assert.throws(() => checksumsText([{ name: 'a b', sha256: 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855' }]), /not a plain file name/);
  assert.throws(() => checksumsText([{ name: 'a', sha256: 'abc' }]), /not a SHA-256/);
  assert.throws(() => parseChecksums('abc  a\n'), /is not "<sha256>  <name>"/);
});

// ---------------------------------------------------------------- manifest

test('DATUM is the one exact version ui/package.json pins its packages at', () => {
  const pins = { dependencies: { '@assurance-forge/datum-css': '0.4.0-rc.5', '@assurance-forge/datum-react': '0.4.0-rc.5', react: '^19.1.0' } };
  assert.deepEqual(datumVersion(pins), { version: '0.4.0-rc.5', packages: ['@assurance-forge/datum-css', '@assurance-forge/datum-react'] });
  assert.throws(() => datumVersion({ dependencies: { ...pins.dependencies, '@assurance-forge/datum-css': '0.4.0-rc.4' } }), /pins DATUM at 0.4.0-rc.4 and 0.4.0-rc.5: one exact version/);
  assert.throws(() => datumVersion({ dependencies: { '@assurance-forge/datum-css': '^0.4.0' } }), /not an exact version/);
  assert.throws(() => datumVersion({ dependencies: { react: '19' } }), /pins no DATUM/);
  assert.equal(datumVersion(JSON.parse(readFileSync(join(root, 'ui/package.json'), 'utf8'))).packages.length, 6);
});

const part = (system, overrides = {}) => ({
  system,
  version: '0.4.0-alpha.1',
  debianVersion: '0.4.0~alpha.1',
  tag: '0.4.0-alpha.1',
  commit: 'abc123',
  repository: REPO,
  datum: { version: '0.4.0-rc.5', packages: ['@assurance-forge/datum-css'] },
  inputs: { 'Cargo.lock': 'a'.repeat(64) },
  target: `${system}-triple`,
  toolchain: { rustc: 'rustc 1.92.0' },
  files: [{ name: `${system}.pkg`, sha256: '0'.repeat(64), bytes: 1 }],
  ...overrides,
});

test("the systems' manifests become one: the release once, each build with its toolchain and files", () => {
  const manifest = mergeManifests([part('linux'), part('windows'), part('macos')], ['windows', 'macos', 'linux']);
  assert.equal(manifest.version, '0.4.0-alpha.1');
  assert.equal(manifest.commit, 'abc123');
  assert.equal(manifest.datum.version, '0.4.0-rc.5');
  assert.deepEqual(manifest.inputs, { 'Cargo.lock': 'a'.repeat(64) });
  assert.deepEqual(manifest.builds.map((build) => build.system), ['windows', 'macos', 'linux']);
  assert.deepEqual(Object.keys(manifest.builds[0]), ['system', 'target', 'toolchain', 'files']);
});

test('manifests that disagree, or a system missing or not built, are refused', () => {
  const systems = ['windows', 'linux'];
  assert.throws(() => mergeManifests([part('windows'), part('linux', { commit: 'def456' })], systems), /linux has commit def456, windows abc123/);
  assert.throws(() => mergeManifests([part('windows'), part('linux', { datum: { version: '0.4.0-rc.6', packages: [] } })], systems), /different DATUM/);
  assert.throws(() => mergeManifests([part('windows'), part('linux', { inputs: {} })], systems), /different locks/);
  assert.throws(() => mergeManifests([part('windows')], systems), /no manifest from linux/);
  assert.throws(() => mergeManifests([part('windows'), part('linux'), part('macos')], systems), /from macos, which is not built/);
});

// #1498: a release is built with the tools the repository pins.
test('a build with other tools than the pinned ones is refused, and so is a pin that is no one version', () => {
  const pins = { rustToolchain: '[toolchain]\nchannel = "1.100.0"\n', nodeVersion: '24.24.0\n', uiPackage: { packageManager: 'pnpm@10.12.4' } };
  const running = { rustc: 'rustc 1.100.0 (0ef1bc386 2026-11-09)\nhost: x', node: 'v24.24.0', pnpm: '10.12.4' };
  assert.deepEqual(toolchainProblems(pins, running), []);
  assert.deepEqual(toolchainProblems(pins, { ...running, rustc: 'rustc 1.101.0 (x)', node: 'v24.3.0', pnpm: '10.13.0' }), [
    'rustc is 1.101.0, and the repository pins 1.100.0',
    'node is 24.3.0, and the repository pins 24.24.0',
    'pnpm is 10.13.0, and the repository pins 10.12.4',
  ]);
  assert.deepEqual(toolchainProblems({ ...pins, rustToolchain: 'channel = "stable"' }, running), ['rustc is not pinned to one exact version']);
  // The repository's own are.
  const read = (path) => readFileSync(join(root, path), 'utf8');
  const own = toolchainProblems({ rustToolchain: read('rust-toolchain.toml'), nodeVersion: read('.node-version'), uiPackage: JSON.parse(read('ui/package.json')) }, running);
  assert.ok(own.every((problem) => !problem.includes('not pinned')), own.join('\n'));
});

// #1321, step 1 of docs/roadmap/agent-clients.md: af-mcp, the bundle and the
// plugin's zip on the release, for each system and processor, each with its
// SBOM, as the package is.
test("a release holds for each system its package, Connect's, af-mcp, the bundle and the plugin's zip, each with its SBOM", () => {
  assert.deepEqual(releaseFiles({ version: '0.4.0', system: 'windows', target: 'x86_64-pc-windows-msvc' }), [
    'assurance-forge-0.4.0-windows-x86_64-setup.exe',
    'assurance-forge-0.4.0-windows-x86_64-setup.exe.cdx.json',
    'assurance-forge-0.4.0-windows-x86_64-connect-setup.exe',
    'assurance-forge-0.4.0-windows-x86_64-connect-setup.exe.cdx.json',
    'assurance-forge-0.4.0-windows-x86_64-af-mcp.exe',
    'assurance-forge-0.4.0-windows-x86_64-af-mcp.exe.cdx.json',
    'assurance-forge-0.4.0-windows-x86_64.mcpb',
    'assurance-forge-0.4.0-windows-x86_64.mcpb.cdx.json',
    'assurance-forge-0.4.0-windows-x86_64-claude-code.zip',
    'assurance-forge-0.4.0-windows-x86_64-claude-code.zip.cdx.json',
    'assurance-forge-0.4.0-windows-x86_64-af-mcp-licences.txt',
  ]);
  assert.deepEqual(releaseFiles({ version: '0.4.0-alpha.3', system: 'macos', target: 'aarch64-apple-darwin' }).filter((name) => !name.endsWith('.cdx.json')), [
    'assurance-forge-0.4.0-alpha.3-macos-aarch64.dmg',
    'assurance-forge-0.4.0-alpha.3-macos-aarch64-connect.dmg',
    'assurance-forge-0.4.0-alpha.3-macos-aarch64-af-mcp',
    'assurance-forge-0.4.0-alpha.3-macos-aarch64.mcpb',
    'assurance-forge-0.4.0-alpha.3-macos-aarch64-claude-code.zip',
    'assurance-forge-0.4.0-alpha.3-macos-aarch64-af-mcp-licences.txt',
  ]);
  assert.equal(releaseFiles({ version: '0.4.0', system: 'linux', target: 'x86_64-unknown-linux-gnu' })[0], 'assurance-forge-0.4.0-linux-x86_64.deb');
  assert.deepEqual(releaseFiles({ version: '0.4.0', system: 'web', target: 'x86_64-unknown-linux-gnu' }), [
    'assurance-forge-0.4.0-web.tar.gz',
    'assurance-forge-0.4.0-web.tar.gz.cdx.json',
  ]);
  assert.throws(() => releaseFiles({ version: '0.4.0', system: 'freebsd', target: 'x86_64-unknown-freebsd' }), /no package for the system freebsd/);
  assert.throws(() => releaseFiles({ version: '0.4.0', system: 'linux', target: null }), /not a target triple/);
});

test('a release missing a file, or with a file SHA256SUMS does not hold, or one it holds not there, is refused', () => {
  const version = '0.4.0';
  const build = (system, target, leave = []) => ({
    system,
    target,
    files: releaseFiles({ version, system, target })
      .filter((name) => !leave.includes(name))
      .map((name) => ({ name, sha256: '0'.repeat(64), bytes: 1 })),
  });
  const builds = [build('windows', 'x86_64-pc-windows-msvc'), build('linux', 'x86_64-unknown-linux-gnu')];
  const all = [...builds.flatMap((one) => one.files.map((file) => file.name)), 'assurance-forge-0.4.0-manifest.json', 'assurance-forge-0.4.0-ui-licences.json'];
  const checksums = all.map((name) => ({ name, sha256: '0'.repeat(64) }));
  assert.deepEqual(releaseProblems({ version, builds, present: [...all, 'SHA256SUMS'], checksums }), []);

  // A build that did not make af-mcp: missing, though the rest agree.
  const lacking = [build('windows', 'x86_64-pc-windows-msvc', ['assurance-forge-0.4.0-windows-x86_64-af-mcp.exe']), builds[1]];
  assert.deepEqual(releaseProblems({ version, builds: lacking, present: [...all, 'SHA256SUMS'], checksums }), [
    "assurance-forge-0.4.0-windows-x86_64-af-mcp.exe: windows's build did not make it",
  ]);
  // Recorded, but not here.
  const zip = 'assurance-forge-0.4.0-linux-x86_64-claude-code.zip';
  assert.deepEqual(
    releaseProblems({ version, builds, present: all.filter((name) => name !== zip), checksums: checksums.filter((entry) => entry.name !== zip) }),
    [`${zip}: not here`],
  );
  // Here, not in SHA256SUMS; and in it, not here.
  const bundle = 'assurance-forge-0.4.0-linux-x86_64.mcpb';
  assert.deepEqual(releaseProblems({ version, builds, present: all, checksums: checksums.filter((entry) => entry.name !== bundle) }), [`${bundle}: not in SHA256SUMS`]);
  assert.deepEqual(releaseProblems({ version, builds, present: all, checksums: [...checksums, { name: 'stray.txt', sha256: '0'.repeat(64) }] }), [
    'stray.txt: in SHA256SUMS, not here',
  ]);
});

// What the workflow runs around release.mjs: the files made, recorded and
// checked once more where the release is drafted (no checkout there).
test('the Release workflow makes af-mcp, the bundle and the plugin, records each with its SBOM, and checks the release is whole', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  const job = (name) => {
    const start = workflow.indexOf(`\n  ${name}:\n`);
    assert.ok(start >= 0, `no job ${name}`);
    const next = workflow.slice(start + 1).search(/\n  [a-z-]+:\n/);
    return next < 0 ? workflow.slice(start) : workflow.slice(start, start + 1 + next);
  };
  const build = job('build');
  assert.ok(build.includes('cargo xtask distribution "$sidecar" "$RUNNER_TEMP/agents" --release'));
  assert.ok(build.includes('cmp "$RUNNER_TEMP/agents/$base.mcpb" "target/packages/agents/$base.mcpb"'), 'the bundle is the one the package carries');
  assert.ok(build.includes('for file in "$AF_MCP" "$BUNDLE" "$PLUGIN"; do'), 'an SBOM for each');
  for (const file of ['PACKAGE', 'AF_MCP', 'BUNDLE', 'PLUGIN']) {
    assert.ok(build.includes(`"$out/$${file}" "$out/$${file}.cdx.json"`), `the manifest records ${file} and its SBOM`);
  }
  assert.ok(build.includes('"$out/$AF_MCP_LICENCES"'), "the manifest records af-mcp's licence texts");
  // The site app. is deployed from (web.yml's deploy-production, #1688).
  const web = job('web');
  assert.ok(web.includes('sh deploy/web/pack.sh "$RUNNER_TEMP/site" "$RUNNER_TEMP/release/$file"'));
  assert.ok(web.includes('"$out/$SITE" "$out/$SITE.cdx.json"'), 'the manifest records the site and its SBOM');
  const programs = [...readFileSync(join(root, 'ui/scripts/wasm.mjs'), 'utf8').matchAll(/^build\('([a-z-]+)'/gm)].map(([, program]) => program);
  assert.ok(programs.includes('af-wasm'));
  for (const program of programs) assert.ok(web.includes(`--rust crates/${program}/release-sbom.json`), `the site's SBOM holds ${program}`);
  const deployed = /file="(assurance-forge-\$TAG-web\.tar\.gz)"/.exec(readFileSync(join(root, '.github/workflows/web.yml'), 'utf8'))?.[1];
  assert.equal(deployed?.replace('$TAG', '0.4.0'), releaseFiles({ version: '0.4.0', system: 'web' })[0], 'the file app. is deployed from is the one the release holds');
  assert.ok(web.includes('file="assurance-forge-$VERSION-web.tar.gz"'));
  assert.ok(job('assemble').includes('release.mjs assemble'));
  assert.ok(job('assemble').includes('--systems windows,macos,linux,web'));
  const release = job('release');
  assert.ok(release.includes('diff "$RUNNER_TEMP/here" "$RUNNER_TEMP/summed"'), 'SHA256SUMS names every file');
  assert.ok(release.indexOf('"$RUNNER_TEMP/summed"') < release.indexOf('attest-build-provenance'), 'before anything is attested');
  assert.ok(release.includes(`gh release view "$TAG" --json assets --jq '.assets[].name'`));
  assert.ok(release.includes('diff "$RUNNER_TEMP/files" "$RUNNER_TEMP/released"'), 'the draft holds every file');
});

test('a tag is refused while a changelog fragment is left in changes/', () => {
  assert.deepEqual(leftFragments(['README.md']), []);
  assert.deepEqual(leftFragments(['README.md', '1081.security.md', '775.added.md', '.gitkeep']), ['1081.security.md', '775.added.md']);
});
