import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { PatternSummary } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import type { LibraryEntry, LibraryGroup } from './patternLibrary';
import { clashesShown, EntryDetail, folderName, groupName, markLabel, removal } from './PatternsPanel';

const en = (key: MessageKey) => translate('en', key);
const ja = (key: MessageKey) => translate('ja', key);

function entry(errors: number, warnings: number, clashes: string[]): LibraryEntry {
  const summary: PatternSummary = {
    name: 'p',
    identifier: 'p',
    version: '1',
    intent: null,
    applicability: null,
    consequences: null,
    nameLanguage: null,
    intentLanguage: null,
    applicabilityLanguage: null,
    consequencesLanguage: null,
    problems: [],
    counts: { errors, warnings, infos: 0 },
    unusable: null,
    content: 'c',
  };
  return { key: 'k', group: 'g', kind: 'picked', file: { id: 'f', name: 'f', stamp: 'f' }, summary, clashes };
}

const folder = (location: string): LibraryGroup => ({ key: `folder:${location}`, kind: 'folder', source: location, location, found: true, entries: [] });

describe('markLabel', () => {
  it('names every reason a pattern is marked', () => {
    expect(markLabel(entry(1, 0, []), en)).toBe('Has errors');
    expect(markLabel(entry(0, 2, ['other']), en)).toBe('Has warnings, Same identifier and version as another pattern');
    expect(markLabel(entry(1, 1, ['other']), ja)).toBe('エラーがあります、警告があります、ほかのパターンと識別子とバージョンが同じです');
  });
});

// #1190 (WCAG 3.1.2): a pattern's name and intent are in their own language, the panel's words in the interface's.
describe('a pattern of the library', () => {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
  const named = (key: string, name: string | null, nameLanguage: string | null): LibraryEntry => {
    const made = entry(0, 0, []);
    return { ...made, key, summary: { ...made.summary, name, nameLanguage, intent: 'Für jeden Befehl', intentLanguage: 'de' } };
  };
  const detail = (one: LibraryEntry) =>
    renderToStaticMarkup(createElement(EntryDetail, { entry: one, groups: [], t, language: 'en', whyNot: null, onUse: () => {}, onOpen: () => {} }));

  it('says its name and intent in their language, and its name describes its actions', () => {
    const shown = detail(named('k', 'Argument über Befehle', 'de_DE'));
    const [, id] = /<h3[^>]* id="([^"]+)" lang="de-DE">Argument über Befehle<\/h3>/.exec(shown)!;
    expect(shown).toContain(`role="group" aria-label="Actions" aria-describedby="${id}"`);
    expect(shown).toContain('<span lang="de">Für jeden Befehl</span>');
    // Its file's name in its place is no text of the pattern.
    expect(detail(named('k', null, null))).toMatch(/<h3[^>]* id="[^"]+">f<\/h3>/);
  });

  it('says when it can be used and what it leaves open, each in its language, or that it does not say (#1973)', () => {
    const made = named('k', 'Commands', 'en');
    const without = detail(made);
    const none = translate('en', 'propertyNone');
    expect(without).toMatch(new RegExp(`Applicability<.*?>${none}<.*Consequences<.*?>${none}<`, 's'));
    const said = detail({
      ...made,
      summary: { ...made.summary, applicability: 'Ein Programm', applicabilityLanguage: 'de', consequences: 'Each is open', consequencesLanguage: 'en' },
    });
    expect(said).toMatch(/Applicability.*<span lang="de">Ein Programm<\/span>.*Consequences.*<span lang="en">Each is open<\/span>/s);
  });

  it('says what is wrong before its description, which may be long', () => {
    const made = named('k', 'Commands', 'en');
    const other = named('other', 'Braking', 'en');
    const shown = renderToStaticMarkup(
      createElement(EntryDetail, {
        entry: { ...made, clashes: ['other'] },
        groups: [{ key: 'g', kind: 'folder', source: 'x', location: '/x', found: true, entries: [made, other] }],
        t,
        language: 'en',
        whyNot: null,
        onUse: () => {},
        onOpen: () => {},
      }),
    );
    expect(shown.indexOf('patterns-clash')).toBeGreaterThan(shown.indexOf('patterns-use'));
    expect(shown.indexOf('patterns-clash')).toBeLessThan(shown.indexOf('patterns-properties'));
  });

  it('names the patterns it clashes with, each in its language', () => {
    const group: LibraryGroup = { key: 'g', kind: 'folder', source: 'x', location: '/x', found: true, entries: [named('a', 'Bremsen', 'de'), named('b', 'Braking', null)] };
    expect(renderToStaticMarkup(createElement('p', null, clashesShown(['a', 'b'], [group], t)))).toBe(
      '<p><span>Same identifier and version, other content: <span lang="de">Bremsen</span> in x, <span lang="en">Braking</span> in x.</span></p>',
    );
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

describe('removal', () => {
  const picked: LibraryGroup = { key: 'picked:picked', kind: 'picked', source: 'picked', location: null, found: true, entries: [] };
  const shipped: LibraryGroup = { key: 'shipped', kind: 'shipped', source: null, location: null, found: true, entries: [] };

  it('removes a folder, or a file added in the browser, and says why not for a group or nothing', () => {
    expect(removal('folders', folder('C:/p'), null)).toEqual({ removing: { id: 'C:/p', label: 'patternsRemoveFolder' }, reason: undefined });
    expect(removal('files', picked, entry(0, 0, []))).toEqual({ removing: { id: 'f', label: 'patternsRemoveFile' }, reason: undefined });
    expect(removal('files', picked, null)).toEqual({ removing: null, reason: 'patternsChooseFile' });
    expect(removal('files', shipped, null)).toEqual({ removing: null, reason: 'patternsShippedStays' });
    expect(removal('folders', shipped, null)).toEqual({ removing: null, reason: 'patternsShippedStays' });
    expect(removal('files', null, null)).toEqual({ removing: null, reason: 'patternsNothingChosen' });
  });
});

describe('the clash in Japanese', () => {
  it('names the other pattern with its group in brackets, with no space', () => {
    expect(translate('ja', 'patternsClashWhere', { name: 'Argument over each item', group: 'このブラウザーで追加' })).toBe('Argument over each item（このブラウザーで追加）');
  });

  it('lists several with 「、」', () => {
    const group: LibraryGroup = { key: 'g', kind: 'folder', source: 'x', location: '/x', found: true, entries: ['a', 'b'].map((key) => ({ ...entry(0, 0, []), key })) };
    const shown = renderToStaticMarkup(createElement('p', null, clashesShown(['a', 'b'], [group], (key, values) => translate('ja', key, values))));
    expect(shown).toContain('（x）、<span lang="en">p</span>');
  });
});
