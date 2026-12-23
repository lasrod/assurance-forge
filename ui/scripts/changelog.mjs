// The changelog as data (#1577), for Help ▸ What's New…: read from
// CHANGELOG.md and the fragments in changes/ as the interface is built, so
// the application shows what its own build holds, offline too. Only what the
// changelog uses of Markdown is read; anything else stays the text it is, and
// the interface draws every part as text, never as HTML. The groups and their
// order are crates/xtask/src/changelog.rs's.

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '../..');

/** The groups of a release's section, in the order a release writes them. */
export const GROUPS = ['Upgrading', 'Added', 'Changed', 'Deprecated', 'Removed', 'Fixed', 'Security'];

/** The first release of this application: those before are the C++ one's. */
const FIRST = '0.4.0-alpha.1';

const REPOSITORY = 'lasrod/assurance-forge';
const DATUM = 'lasrod/datum-ui';

/**
 * `text`, one paragraph, in its parts: words, `code`, **strong**, *emphasis*, an issue
 * (`#12`, `lasrod/datum-ui#12`) and a link to a page of docs/, which opens at
 * `commit`, the build's; words alone where it has none, or the link is to
 * something else.
 */
export function inline(text, commit = '') {
  const parts = [];
  const words = (value) => {
    const last = parts.at(-1);
    if (last?.type === 'text') last.text += value;
    else if (value !== '') parts.push({ type: 'text', text: value });
  };
  const known = /`([^`]+)`|\*\*(.+?)\*\*|(?<![\w*])\*([^\s*](?:[^*]*[^\s*])?)\*(?![\w*])|\[([^\]]+)\]\(([^)\s]+)\)|(?<![\w/&#-])(?:(lasrod\/datum-ui)|(lasrod\/assurance-forge))?#([1-9]\d{0,6})(?!\w)/g;
  let at = 0;
  for (const match of text.matchAll(known)) {
    words(text.slice(at, match.index));
    at = match.index + match[0].length;
    const [whole, code, strong, emphasis, label, target, datum, , issue] = match;
    if (code !== undefined) parts.push({ type: 'code', text: code });
    else if (strong !== undefined) parts.push({ type: 'strong', parts: inline(strong, commit) });
    else if (emphasis !== undefined) parts.push({ type: 'emphasis', parts: inline(emphasis, commit) });
    else if (issue !== undefined) parts.push({ type: 'link', text: whole, href: `https://github.com/${datum ? DATUM : REPOSITORY}/issues/${issue}` });
    else if (/^docs\/(?:[a-z0-9-]+\/)*[a-z0-9-]+\.md$/.test(target) && commit !== '') parts.push({ type: 'link', text: label, href: `https://github.com/${REPOSITORY}/blob/${commit}/${target}` });
    else words(label);
  }
  words(text.slice(at));
  return parts;
}

/** The lines of one paragraph or entry, joined as Markdown joins them. */
const joined = (lines) => lines.map((line) => line.trim()).join(' ').trim();

/** The entries of `lines`: each starts `- `, its next lines indented. `where` names them for an error. */
function entries(lines, commit, where) {
  const found = [];
  for (const line of lines) {
    if (line.trim() === '') continue;
    if (line.startsWith('- ')) found.push([line.slice(2)]);
    else if (line.startsWith('  ') && found.length > 0) found.at(-1).push(line);
    else throw new Error(`changelog.mjs: ${where}: neither an entry nor its next line: ${line}`);
  }
  return found.map((entry) => inline(joined(entry), commit));
}

/** The releases of `changelog`, the text of CHANGELOG.md, newest first, from this application's first on. */
export function releases(changelog, commit = '') {
  const found = [];
  let release = null;
  let group = null;
  const lines = changelog.replace(/\r\n/g, '\n').split('\n');
  for (const line of lines) {
    if (line.startsWith('## ')) {
      if (release?.version === FIRST) break;
      const heading = /^## \[([^\]]+)\](?: - (\d{4}-\d{2}-\d{2}))?$/.exec(line);
      if (!heading) throw new Error(`changelog.mjs: not a release's heading: ${line}`);
      release = { version: heading[1], date: heading[2] ?? '', about: [], groups: [] };
      group = null;
      if (release.version !== 'Unreleased') found.push(release);
    } else if (release === null) {
      continue;
    } else if (line.startsWith('### ')) {
      const name = line.slice(4).trim();
      if (!GROUPS.includes(name)) throw new Error(`changelog.mjs: ${release.version}: no group is called ${name}`);
      group = { name, lines: [] };
      release.groups.push(group);
    } else if (group) {
      group.lines.push(line);
    } else {
      release.about.push(line);
    }
  }
  if (found.at(-1)?.version !== FIRST) throw new Error(`changelog.mjs: no section for ${FIRST}`);
  return found.map(({ version, date, about, groups }) => ({
    version,
    date,
    about: about
      .join('\n')
      .split(/\n\s*\n/)
      .filter((paragraph) => paragraph.trim() !== '')
      .map((paragraph) => inline(joined(paragraph.split('\n')), commit)),
    groups: groups.map((each) => ({ name: each.name, entries: entries(each.lines, commit, version) })),
  }));
}

/**
 * What `fragments` ([name, text] of changes/) say of the next release, as a
 * release will fold them, with no version or date; null where there is none.
 */
export function unreleased(fragments, commit = '') {
  const known = fragments
    .filter(([name]) => name !== 'README.md')
    .map(([name, text]) => {
      const parsed = /^([1-9]\d*)(?:-([a-z0-9-]+))?\.([a-z]+)\.md$/.exec(name);
      const group = GROUPS.find((each) => each.toLowerCase() === parsed?.[3]);
      if (!parsed || !group) throw new Error(`changelog.mjs: changes/${name}: not named as a fragment is`);
      return { name, group, issue: Number(parsed[1]), word: parsed[2] ?? '', lines: text.replace(/\r\n/g, '\n').split('\n') };
    })
    .sort((a, b) => a.issue - b.issue || (a.word < b.word ? -1 : a.word > b.word ? 1 : 0));
  if (known.length === 0) return null;
  return {
    version: '',
    date: '',
    about: [],
    groups: GROUPS.map((name) => ({ name, entries: known.filter((each) => each.group === name).flatMap((each) => entries(each.lines, commit, `changes/${each.name}`)) })).filter((group) => group.entries.length > 0),
  };
}

/** What `/changelog.json` holds: what is not yet released, if anything, and the releases, newest first. */
export function changelog(commit = '') {
  const folder = join(root, 'changes');
  const fragments = existsSync(folder)
    ? readdirSync(folder)
        .filter((name) => name.endsWith('.md'))
        .map((name) => [name, readFileSync(join(folder, name), 'utf8')])
    : [];
  const next = unreleased(fragments, commit);
  return { releases: [...(next ? [next] : []), ...releases(readFileSync(join(root, 'CHANGELOG.md'), 'utf8'), commit)] };
}
