import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { changelog, inline, releases, unreleased } from './changelog.mjs';

const root = resolve(import.meta.dirname, '../..');
const COMMIT = 'a'.repeat(40);
const words = (parts) => parts.map((part) => (part.parts ? words(part.parts) : part.text)).join('');
const plain = (text) => text.replace(/\[([^\]]+)\]\([^)\s]+\)/g, '$1').replace(/\*|`/g, '');
const LAST = '\n## [0.4.0-alpha.1] - 2026-12-11\n\nThe first.\n\nIn Rust.\n';

test('an entry keeps its lead, its code and its issues, whatever the lead ends with', () => {
  assert.deepEqual(inline('**Names in `en`**, which was kept (#12, lasrod/datum-ui#7).'), [
    { type: 'strong', parts: [{ type: 'text', text: 'Names in ' }, { type: 'code', text: 'en' }] },
    { type: 'text', text: ', which was kept (' },
    { type: 'link', text: '#12', href: 'https://github.com/lasrod/assurance-forge/issues/12' },
    { type: 'text', text: ', ' },
    { type: 'link', text: 'lasrod/datum-ui#7', href: 'https://github.com/lasrod/datum-ui/issues/7' },
    { type: 'text', text: ').' },
  ]);
});

test('emphasis is read, and an asterisk that is none stays', () => {
  assert.deepEqual(inline('reads *Artifact "13"*.'), [{ type: 'text', text: 'reads ' }, { type: 'emphasis', parts: [{ type: 'text', text: 'Artifact "13"' }] }, { type: 'text', text: '.' }]);
  assert.deepEqual(inline('2 * 3 * 4 and *.md'), [{ type: 'text', text: '2 * 3 * 4 and *.md' }]);
});

test('what is not known is text: HTML, an address, a colour, another repository', () => {
  for (const text of ['<img src=x onerror=alert(1)>', 'https://evil.example/#1', 'the colour #12ab', 'evil/repo#12', '&#39;', '#0']) assert.deepEqual(inline(text), [{ type: 'text', text }]);
  assert.deepEqual(inline('[here](javascript:alert)', COMMIT), [{ type: 'text', text: 'here' }]);
  assert.deepEqual(inline('[here](docs/../../x.md)', COMMIT), [{ type: 'text', text: 'here' }]);
});

test('a page of docs/ opens at the build’s commit, and is words where the build has none', () => {
  assert.deepEqual(inline('[guide](docs/user-guide/a-b.md)', COMMIT), [{ type: 'link', text: 'guide', href: `https://github.com/lasrod/assurance-forge/blob/${COMMIT}/docs/user-guide/a-b.md` }]);
  assert.deepEqual(inline('[guide](docs/user-guide/a-b.md)'), [{ type: 'text', text: 'guide' }]);
});

test('the releases are read to the first of this application, an unknown group refused', () => {
  const read = releases(`# Changelog\n\nWords.\n\n## [Unreleased]\n\n## [0.6.0] - 2026-12-23\n\n### Fixed\n\n- One,\n  in two lines.\n- Two.\n${LAST}\n## [0.3.0-alpha.3] - 2026-11-15\n\n### Old\n`);
  assert.deepEqual(read.map((each) => [each.version, each.date]), [['0.6.0', '2026-12-23'], ['0.4.0-alpha.1', '2026-12-11']]);
  assert.deepEqual(read[0].groups, [{ name: 'Fixed', entries: [[{ type: 'text', text: 'One, in two lines.' }], [{ type: 'text', text: 'Two.' }]] }]);
  assert.deepEqual(read[1].about.map(words), ['The first.', 'In Rust.']);
  assert.throws(() => releases(`## [0.6.0] - 2026-12-23\n\n### Oddities\n${LAST}`), /no group is called Oddities/);
  assert.throws(() => releases(`## [0.6.0] - 2026-12-23\n\n### Fixed\n\nNot an entry.\n${LAST}`), /neither an entry/);
});

test('the fragments are folded by group and by issue, as a release folds them', () => {
  assert.equal(unreleased([['README.md', '# x']]), null);
  const next = unreleased([['30.fixed.md', '- C.\n'], ['200.added.md', '- B.\n'], ['30-b.added.md', '- A.\n  More.\n'], ['README.md', '#']]);
  assert.deepEqual(next.groups.map((group) => [group.name, group.entries.map(words)]), [['Added', ['A. More.', 'B.']], ['Fixed', ['C.']]]);
  assert.throws(() => unreleased([['notes.md', '- A.']]), /not named/);
});

test('no word of the changelog or of a fragment is lost', () => {
  const read = changelog(COMMIT);
  const shown = read.releases.map((release) => [release.version, ...release.about.map(words), ...release.groups.flatMap((group) => [group.name, ...group.entries.map(words)])].join(' ')).join(' ');
  const count = (text) => text.split(/\s+/).filter(Boolean).length;
  const file = readFileSync(join(root, 'CHANGELOG.md'), 'utf8').replace(/\r\n/g, '\n');
  const ours = file.slice(file.indexOf('\n## [Unreleased]') + '\n## [Unreleased]'.length, file.indexOf('\n## [0.3.0-alpha.3]'));
  const fragments = readdirSync(join(root, 'changes')).filter((name) => name !== 'README.md');
  const given = [...fragments.map((name) => readFileSync(join(root, 'changes', name), 'utf8')), ours.replace(/^## \[([^\]]+)\] - .*$/gm, '$1').replace(/^### /gm, '')].map((text) => plain(text.replace(/^- /gm, ''))).join(' ');
  // No mark of Markdown's is left for the reader to see.
  const drawn = (parts) => parts.flatMap((part) => (part.parts ? drawn(part.parts) : part.type === 'code' ? [] : [part.text]));
  const marks = read.releases.flatMap((release) => [...release.about, ...release.groups.flatMap((group) => group.entries)]).flatMap(drawn).filter((each) => /\*|`|\]\(/.test(each));
  assert.deepEqual(marks, []);
  const groups = read.releases[0].version === '' ? read.releases[0].groups.length : 0;
  assert.equal(count(shown), count(given) + groups);
  assert.equal(read.releases.at(-1).version, '0.4.0-alpha.1');
});
