import { describe, expect, it } from 'vitest';
import type { LibraryFile, LibrarySource, PatternSummary, PatternSummaryResult } from '../core/Core';
import { agentPatterns, entryKey, libraryGroups, marked, unread, type Read } from './patternLibrary';

function summary(identifier: string | null, version: string | null, content: string, counts = { errors: 0, warnings: 0, infos: 0 }): PatternSummary {
  return { name: identifier, identifier, version, intent: null, applicability: null, consequences: null, nameLanguage: null, intentLanguage: null, applicabilityLanguage: null, consequencesLanguage: null, problems: [], counts, unusable: null, content };
}

const file = (id: string): LibraryFile => ({ id, name: id, stamp: id });
const picked = (...files: LibraryFile[]): LibrarySource => ({ id: 'picked', kind: 'picked', location: null, found: true, files });

describe('libraryGroups', () => {
  it('lists the shipped patterns first, then each source, and only what the core read as a pattern', () => {
    const reads = new Map<string, PatternSummaryResult>([
      [entryKey('shipped', file('a.sacm')), { kind: 'summary', summary: summary('a', '1', 'x') }],
      [entryKey('picked:picked', file('b')), { kind: 'summary', summary: summary('b', '1', 'y') }],
      [entryKey('picked:picked', file('c')), { kind: 'refused', code: 'AF-EDIT-094' }],
    ]);
    const groups = libraryGroups([file('a.sacm')], [picked(file('b'), file('c'), file('unread'))], (key) => reads.get(key));
    expect(groups.map((group) => group.key)).toEqual(['shipped', 'picked:picked']);
    expect(groups[0]!.source).toBeNull();
    expect(groups[1]!.source).toBe('picked');
    expect(groups.map((group) => group.entries.map((entry) => entry.file.id))).toEqual([['a.sacm'], ['b']]);
  });

  it('marks patterns with one identifier and version and other content, each naming the others', () => {
    const reads = new Map<string, PatternSummaryResult>([
      [entryKey('shipped', file('a')), { kind: 'summary', summary: summary('p', '1.0', 'one') }],
      [entryKey('picked:picked', file('same')), { kind: 'summary', summary: summary('p', '1.0', 'one') }],
      [entryKey('picked:picked', file('other')), { kind: 'summary', summary: summary('p', '1.0', 'two') }],
      [entryKey('picked:picked', file('newer')), { kind: 'summary', summary: summary('p', '1.1', 'three') }],
      [entryKey('picked:picked', file('unversioned')), { kind: 'summary', summary: summary('p', null, 'four') }],
      [entryKey('picked:picked', file('unversioned too')), { kind: 'summary', summary: summary('p', null, 'five') }],
    ]);
    const groups = libraryGroups(
      [file('a')],
      [picked(file('same'), file('other'), file('newer'), file('unversioned'), file('unversioned too'))],
      (key) => reads.get(key),
    );
    const clashes = Object.fromEntries(groups.flatMap((group) => group.entries).map((entry) => [entry.file.id, entry.clashes]));
    // A copy with the same content is no clash; another version is another
    // pattern; without a version there is nothing to compare (its own warning says so).
    expect(clashes).toEqual({
      a: ['picked:picked|other'],
      same: ['picked:picked|other'],
      other: ['shipped|a', 'picked:picked|same'],
      newer: [],
      unversioned: [],
      'unversioned too': [],
    });
  });
});

describe('agentPatterns', () => {
  it('tells agents each pattern by its source and file name, folders numbered as listed, never a path', () => {
    const folder = (id: string, ...files: LibraryFile[]): LibrarySource => ({ id, kind: 'folder', location: id, found: true, files });
    // A desktop file's id is its path; only its name is told.
    const inFolder = (folderPath: string, name: string): LibraryFile => ({ id: `${folderPath}/${name}`, name, stamp: '1' });
    const one = folder('C:/team/patterns', inFolder('C:/team/patterns', 'hazards.sacm'), inFolder('C:/team/patterns', 'case.sacm'));
    const two = folder('D:/mine', inFolder('D:/mine', 'hazards.sacm'));
    const reads = new Map<string, PatternSummaryResult>([
      [entryKey('shipped', file('a.sacm')), { kind: 'summary', summary: summary('a', '1', 'x') }],
      [entryKey('folder:C:/team/patterns', one.files[0]!), { kind: 'summary', summary: summary('h', '1', 'y') }],
      [entryKey('folder:C:/team/patterns', one.files[1]!), { kind: 'refused', code: 'AF-EDIT-094' }],
      [entryKey('folder:D:/mine', two.files[0]!), { kind: 'summary', summary: summary('h', '2', 'z') }],
      [entryKey('picked:picked', file('b')), { kind: 'summary', summary: summary('b', '1', 'w') }],
    ]);
    const groups = libraryGroups([file('a.sacm')], [one, two, picked(file('b'))], (key) => reads.get(key));
    const texts = new Map(groups.flatMap((group) => group.entries).map((entry) => [entry.key, `text of ${entry.file.name}`]));
    // A pattern whose text is not at hand is left out.
    texts.delete(entryKey('picked:picked', file('b')));
    const told = agentPatterns(groups, (key) => texts.get(key));
    expect(told).toEqual([
      { source: 'shipped', name: 'a.sacm', text: 'text of a.sacm' },
      { source: 'folder1', name: 'hazards.sacm', text: 'text of hazards.sacm' },
      { source: 'folder2', name: 'hazards.sacm', text: 'text of hazards.sacm' },
    ]);
    expect(JSON.stringify(told)).not.toMatch(/[A-Z]:\/|\\|\/mine|\/team/);
  });
});

describe('marked', () => {
  const entry = (counts: { errors: number; warnings: number; infos: number }, clashes: string[] = []) => ({
    key: 'k',
    group: 'g',
    kind: 'picked' as const,
    file: file('f'),
    summary: summary('p', '1', 'c', counts),
    clashes,
  });

  it('marks errors, warnings and clashes, and not information', () => {
    expect(marked(entry({ errors: 1, warnings: 0, infos: 0 }))).toBe(true);
    expect(marked(entry({ errors: 0, warnings: 1, infos: 0 }))).toBe(true);
    expect(marked(entry({ errors: 0, warnings: 0, infos: 0 }, ['other']))).toBe(true);
    expect(marked(entry({ errors: 0, warnings: 0, infos: 3 }))).toBe(false);
  });
});

describe('unread', () => {
  const read = (result: PatternSummaryResult | null, listing = 1): Read => ({ stamp: '10-1', language: 'en', listing, result });
  const refused: PatternSummaryResult = { kind: 'refused', code: 'AF-EDIT-094' };

  it('reads a file again only when its stamp or the language changed', () => {
    expect(unread(undefined, '10-1', 'en', 1)).toBe(true);
    expect(unread(read(refused), '10-1', 'en', 2)).toBe(false);
    expect(unread(read(refused), '11-2', 'en', 2)).toBe(true);
    expect(unread(read(refused), '10-1', 'ja', 2)).toBe(true);
  });

  it('tries a failed reading again in the next listing, not in its own', () => {
    expect(unread(read(null, 1), '10-1', 'en', 1)).toBe(false);
    expect(unread(read(null, 1), '10-1', 'en', 2)).toBe(true);
  });
});
