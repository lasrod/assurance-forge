// Which language is which side of the switch (#1454). Where it starts is the core's (crates/af-api/tests/read_in.rs).

import { describe, expect, it } from 'vitest';
import type { EditLanguages } from '../core/Core';
import { ENGLISH_ONLY, LANGUAGES_UNKNOWN } from './languages';
import { sideOf, switched, tagOf } from './languageView';

const of = (ui: string, second: string | null, secondFrom?: EditLanguages['secondFrom']): EditLanguages => ({ interface: ui, reads: 'en', english: 'en', second, secondFrom, others: [] });

describe('the language switch', () => {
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
