// Edit ▸ Set language of untagged texts… (#1195): what is offered, what a
// choice asks for, and why the command cannot be chosen.

import { describe, expect, it } from 'vitest';
import type { EditLanguages, UntaggedTexts } from './core/Core';
import { OTHER_LANGUAGE, askedLanguage, untaggedMenuReason, untaggedOffer } from './untagged';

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
