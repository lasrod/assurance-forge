import { describe, expect, it } from 'vitest';
import type { PatternSummary } from './core/Core';
import { translate, type MessageKey } from './i18n/messages';
import type { LibraryEntry, LibraryGroup } from './patternLibrary';
import { folderName, groupName, markLabel } from './PatternsPanel';

const en = (key: MessageKey) => translate('en', key);
const ja = (key: MessageKey) => translate('ja', key);

function entry(errors: number, warnings: number, clashes: string[]): LibraryEntry {
  const summary: PatternSummary = {
    name: 'p',
    identifier: 'p',
    version: '1',
    intent: null,
    problems: [],
    counts: { errors, warnings, infos: 0 },
    unusable: null,
    content: 'c',
  };
  return { key: 'k', group: 'g', kind: 'picked', file: { id: 'f', name: 'f', text: '' }, summary, clashes };
}

const folder = (location: string): LibraryGroup => ({ key: `folder:${location}`, kind: 'folder', source: location, location, found: true, entries: [] });

describe('markLabel', () => {
  it('names every reason a pattern is marked', () => {
    expect(markLabel(entry(1, 0, []), en, 'en')).toBe('Has errors');
    expect(markLabel(entry(0, 2, ['other']), en, 'en')).toBe('Has warnings, Same identifier and version as another pattern');
    expect(markLabel(entry(1, 1, ['other']), ja, 'ja')).toBe('エラーがあります、警告があります、ほかのパターンと識別子とバージョンが同じです');
  });
});

describe('groupName', () => {
  it('names a folder by the last part of its path, or its whole path when another ends the same', () => {
    expect(folderName(String.raw`C:\work\patterns\ `.trim())).toBe('patterns');
    const a = folder(String.raw`C:\a\patterns`);
    const b = folder(String.raw`D:\b\patterns`);
    const c = folder('/home/me/library');
    expect(groupName(c, en, [a, b, c])).toBe('library');
    expect(groupName(a, en, [a, b, c])).toBe(String.raw`C:\a\patterns`);
    expect(groupName(b, en, [a, b, c])).toBe(String.raw`D:\b\patterns`);
  });
});
