// Where the language switch starts, and which language is which side (#1454).

import { describe, expect, it } from 'vitest';
import type { EditLanguages } from '../core/Core';
import { ENGLISH_ONLY, LANGUAGES_UNKNOWN } from './languages';
import { sideOf, startSide, switched, tagOf } from './languageView';

const of = (ui: string, second: string | null, secondFrom?: EditLanguages['secondFrom']): EditLanguages => ({ interface: ui, english: 'en', second, secondFrom, others: [] });

describe('the language switch', () => {
  it('starts on the interface’s language only where the file holds it, or the case is new', () => {
    expect(startSide(of('ja', 'ja', 'file'), false)).toBe('second');
    // Second only because the interface is Japanese: every field would look empty.
    expect(startSide(of('ja', 'ja', 'interface'), false)).toBe('english');
    expect(startSide(of('ja', 'ja', 'interface'), true)).toBe('second');
    expect(startSide(of('en', 'ja', 'file'), false)).toBe('english');
    expect(startSide(of('ja', 'de', 'file'), true)).toBe('english');
    expect(startSide(of('en', null), true)).toBe('english');
  });

  it('is offered with a second language known, and not on a guess', () => {
    expect(switched(of('en', 'de', 'file'))).toBe(true);
    expect(switched(ENGLISH_ONLY)).toBe(false);
    expect(switched(LANGUAGES_UNKNOWN)).toBe(false);
  });

  it('reads a text in no language as English, and one in a third as neither', () => {
    const languages = of('en', 'ja', 'file');
    expect([null, '', 'en-GB', 'ja-JP', 'fr'].map((tag) => sideOf(tag, languages))).toEqual(['english', 'english', 'english', 'second', null]);
    expect(tagOf('second', languages)).toBe('ja');
    expect(tagOf('second', ENGLISH_ONLY)).toBe('en');
  });
});
