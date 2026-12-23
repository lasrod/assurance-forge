// File ▸ Second language… (#1322): what the dialog offers and opens on,
// what a choice asks for, what Undo takes it back to, and a refusal in words.

import { describe, expect, it } from 'vitest';
import type { EditLanguages } from '../core/Core';
import { translate } from '../i18n/messages';
import { COMMON_LANGUAGES, ENGLISH_ALONE, OTHER_LANGUAGE, askedSecond, initialChoice, offeredLanguages, secondRefusal, unchanged, undoOf } from './secondLanguage';
import { refusalWords } from './SecondLanguageDialog';

const languages = (second: string | null, secondFrom: EditLanguages['secondFrom']): EditLanguages => ({ interface: 'en', english: 'en', second, others: [], secondFrom });

describe('the second language chosen (#1322)', () => {
  it('offers ten common languages, and the second the case has when it is none of them', () => {
    expect(COMMON_LANGUAGES).toHaveLength(10);
    expect(offeredLanguages(languages(null, null))).toEqual(COMMON_LANGUAGES);
    expect(offeredLanguages(languages('ja-JP', 'file'))).toEqual(COMMON_LANGUAGES);
    expect(offeredLanguages(languages('fi', 'file'))).toEqual([...COMMON_LANGUAGES, 'fi']);
  });

  it('opens on the second language as it is, English alone when there is none', () => {
    expect(initialChoice(languages(null, null))).toBeNull();
    expect(initialChoice(languages(null, 'chosen'))).toBeNull();
    expect(initialChoice(languages('ja-JP', 'interface'))).toBe('ja');
    expect(initialChoice(languages('fi', 'file'))).toBe('fi');
  });

  it('asks for a tag, English alone, or nothing while nothing is chosen or no tag is typed', () => {
    expect(askedSecond(null, 'de')).toBeUndefined();
    expect(askedSecond('de', '')).toBe('de');
    expect(askedSecond(ENGLISH_ALONE, 'de')).toBeNull();
    expect(askedSecond(OTHER_LANGUAGE, '  pt-BR ')).toBe('pt-BR');
    expect(askedSecond(OTHER_LANGUAGE, '  ')).toBeUndefined();
  });

  it('takes a choice back to the one before it, or clears it when there was none', () => {
    expect(undoOf(languages(null, null))).toBe('clear');
    expect(undoOf(languages('ja', 'interface'))).toBe('clear');
    expect(undoOf(languages('de', 'file'))).toBe('clear');
    expect(undoOf(languages('fr', 'chosen'))).toEqual({ choose: 'fr' });
    expect(undoOf(languages(null, 'chosen'))).toEqual({ choose: null });
  });

  it('knows a choice that would change nothing: the language there is, unless the interface gave it', () => {
    expect(unchanged(languages(null, null), null)).toBe(true);
    expect(unchanged(languages(null, null), 'de')).toBe(false);
    expect(unchanged(languages('de', 'file'), 'de')).toBe(true);
    expect(unchanged(languages('de', 'chosen'), 'de')).toBe(true);
    expect(unchanged(languages('de', 'chosen'), null)).toBe(false);
    expect(unchanged(languages('de', 'file'), 'fr')).toBe(false);
    // The offered option stands for the region the case has.
    expect(unchanged(languages('ja-JP', 'file'), 'ja')).toBe(true);
    expect(unchanged(languages('pt-BR', 'chosen'), 'pt')).toBe(true);
    // The interface's language taken in its place is pinned by choosing it.
    expect(unchanged(languages('ja', 'interface'), 'ja')).toBe(false);
    expect(unchanged(null, null)).toBe(false);
  });

  it('says a refusal with the language the file holds and how many texts hold it', () => {
    const t = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
    const named = (tag: string) => ({ de: 'German' })[tag] ?? tag;
    expect(secondRefusal({ result: 'chosen', languages: languages('de', 'chosen') })).toBeNull();
    const held = secondRefusal({ result: 'refused', code: 'AF-EDIT-132', arguments: ['de', '6'] });
    expect(held && refusalWords(held, t, named)).toBe('6 texts are written in German. Choose German.');
    expect(refusalWords({ code: 'AF-EDIT-132', arguments: ['de', '1'] }, t, named)).toBe('1 text is written in German. Choose German.');
    expect(refusalWords({ code: 'AF-EDIT-133', arguments: ['en-GB'] }, t, named)).toBe('English is the first language. Choose another.');
    expect(refusalWords({ code: 'AF-EDIT-128', arguments: ['x y'] }, t, named)).toBe(translate('en', 'untaggedTagBad'));
    const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
    expect(refusalWords({ code: 'AF-EDIT-132', arguments: ['de', '6'] }, ja, () => 'ドイツ語')).toBe('6 件のテキストがドイツ語で書かれています。ドイツ語を選んでください。');
  });
});
