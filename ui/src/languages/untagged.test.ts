// Edit ▸ Set language of untagged texts… (#1195): what is offered, what a
// choice asks for, and why the command cannot be chosen.

import { describe, expect, it } from 'vitest';
import type { EditLanguages, UntaggedTexts } from '../core/Core';
import { MESSAGES } from '../i18n/messages';
import { OTHER_LANGUAGE, askedLanguage, checkTypedAtOnce, untaggedMenuReason, untaggedOffer, untaggedTagReason } from './untagged';

const languages = (second: string | null, ui = 'en'): EditLanguages => ({ interface: ui, english: 'en', second, others: [] });

const counted = (texts: number): UntaggedTexts => ({ revision: 3, texts, tagged: 0, left: 0, held: [], refusal: null });

describe('the languages offered (LG2, LG4, LG8)', () => {
  it('offers English, and another typed, for an untagged case in the English interface', () => {
    expect(untaggedOffer(languages(null), [])).toEqual({ tags: ['en'], other: true });
  });

  it('offers the interface language as the second while the file holds none', () => {
    expect(untaggedOffer(languages('ja', 'ja'), ['en'])).toEqual({ tags: ['en', 'ja'], other: true });
  });

  it('types no other once the file holds a second language: a third would be read only', () => {
    expect(untaggedOffer(languages('de'), ['en', 'de-DE'])).toEqual({ tags: ['en', 'de'], other: false });
  });
});

describe('the language a choice asks for', () => {
  it('is none until one is chosen: nothing is tagged without the choice (LG8)', () => {
    expect(askedLanguage(null, 'de')).toBeNull();
  });

  it('is the tag chosen, or the one typed without the space around it', () => {
    expect(askedLanguage('en', '')).toBe('en');
    expect(askedLanguage(OTHER_LANGUAGE, '  de ')).toBe('de');
    expect(askedLanguage(OTHER_LANGUAGE, '  ')).toBeNull();
  });
});

describe('why the command cannot be chosen', () => {
  it('says a proposal shown, a file read only, nothing to tag, or that the core is asked', () => {
    expect(untaggedMenuReason(counted(4), true, false)).toBe('exportSvgProposalOpen');
    expect(untaggedMenuReason(counted(4), false, true)).toBe('AF-EDIT-126');
    expect(untaggedMenuReason(counted(0), false, false)).toBe('untaggedNone');
    expect(untaggedMenuReason(null, false, false)).toBeUndefined();
    expect(untaggedMenuReason(counted(4), false, false)).toBeNull();
  });
});

describe('a tag being typed', () => {
  it('is checked at once only when more typing cannot mend it', () => {
    expect(checkTypedAtOnce('de_DE')).toBe(true);
    expect(checkTypedAtOnce('de DE')).toBe(true);
    expect(checkTypedAtOnce('')).toBe(true);
    expect(checkTypedAtOnce('de-')).toBe(false);
    expect(checkTypedAtOnce(' ja-JP ')).toBe(false);
  });
});

describe('why the dialog does not tag yet', () => {
  const answer = (tagged: number, refusal: string | null = null): UntaggedTexts => ({ ...counted(11), tagged, refusal });
  it('says what is missing: a language, a tag, the count, or a text to tag', () => {
    expect(untaggedTagReason(null, null, null)).toBe('untaggedChoose');
    expect(untaggedTagReason(OTHER_LANGUAGE, null, null)).toBe('untaggedTagReason');
    expect(untaggedTagReason('de', 'de', null)).toBe('patternChecking');
    expect(untaggedTagReason(OTHER_LANGUAGE, 'd', answer(0, 'AF-EDIT-128'))).toBe('untaggedTagReason');
    expect(untaggedTagReason('en', 'en', answer(0))).toBe('untaggedNothingIn');
    expect(untaggedTagReason('fr', 'fr', answer(0, 'AF-EDIT-129'))).toBe('AF-EDIT-129');
    expect(untaggedTagReason('de', 'de', answer(11))).toBeNull();
  });
});

describe('the interface language a language is named in', () => {
  // proposalWords names a tag in the interface's language by this key: a
  // translation that changed it would name languages wrongly.
  it('is each language’s own tag', () => {
    expect(MESSAGES.en.interfaceLanguageTag).toBe('en');
    expect(MESSAGES.ja.interfaceLanguageTag).toBe('ja');
  });
});
