// The fields of a text held in languages, and a name's choice (LG1 to LG8
// of docs/roadmap/languages.md; the interface design of 13 December 2026).

import { describe, expect, it } from 'vitest';
import type { EditLanguages, LangText } from './core/Core';
import { ENGLISH_ONLY, NO_LANGUAGE, nameChoice, nameReplaced, newNameLanguage, primary, textFields } from './languages';

const ja = (ui = 'ja'): EditLanguages => ({ interface: ui, english: 'en', second: 'ja', others: [] });
const text = (values: LangText['values'], shown: number | null = values.length > 0 ? 0 : null): LangText => ({ values, shown });

describe('the fields of a text (LG2)', () => {
  it('an English-only case shown in English is one field, untagged, written in English', () => {
    const fields = textFields(text([{ lang: 'en', text: 'Stops.' }]), ENGLISH_ONLY);
    expect(fields).toEqual({ english: { writes: 'en', lang: 'en', text: 'Stops.', shown: false }, second: null, others: [], tagged: false });
  });

  it('an English-only case in the Japanese interface: English, marked shown, and an empty Japanese field', () => {
    const fields = textFields(text([{ lang: 'en', text: 'Stops.' }]), ja());
    expect(fields.english).toEqual({ writes: 'en', lang: 'en', text: 'Stops.', shown: true });
    expect(fields.second).toEqual({ writes: 'ja', lang: 'ja', text: '', shown: false });
    expect(fields.tagged).toBe(true);
  });

  it('the field shown in the interface language carries no mark', () => {
    const fields = textFields(text([{ lang: 'en', text: 'Stops.' }, { lang: 'ja', text: '止まる。' }], 1), ja());
    expect(fields.english.shown).toBe(false);
    expect(fields.second?.shown).toBe(false);
  });

  it('matches a value by its primary subtag and keeps its own tag for the label; an edit writes the two’s', () => {
    const fields = textFields(text([{ lang: 'en-GB', text: 'Stops.' }, { lang: 'ja-JP', text: '止まる。' }], 0), { interface: 'en', english: 'en-GB', second: 'ja', others: [] });
    expect(fields.english).toMatchObject({ writes: 'en-GB', lang: 'en-GB', text: 'Stops.' });
    expect(fields.second).toMatchObject({ writes: 'ja', lang: 'ja-JP', text: '止まる。' });
  });

  it('takes the value of the exact tag before another of its primary subtag, as the core writes (written_index)', () => {
    const british: EditLanguages = { interface: 'en', english: 'en-GB', second: null, others: [] };
    const fields = textFields(text([{ lang: 'en', text: 'A' }, { lang: 'en-GB', text: 'B' }]), british);
    expect(fields.english).toEqual({ writes: 'en-GB', lang: 'en-GB', text: 'B', shown: false });
    expect(fields.others).toEqual([{ lang: 'en', text: 'A', shown: false }]);
  });

  it('values in other languages and in none are rows read only, in the file’s order; an untagged value never fills the English field (Q3)', () => {
    const fields = textFields(
      text([{ lang: null, text: 'Untagged.' }, { lang: 'de', text: 'Hält an.' }, { lang: 'fr', text: 'S’arrête.' }], 1),
      { interface: 'en', english: 'en', second: 'de', others: ['fr'] },
    );
    expect(fields.english.text).toBe('');
    expect(fields.second).toMatchObject({ text: 'Hält an.', shown: true });
    expect(fields.others).toEqual([
      { lang: null, text: 'Untagged.', shown: false },
      { lang: 'fr', text: 'S’arrête.', shown: false },
    ]);
  });

  it('a row shown in another language is marked', () => {
    const fields = textFields(text([{ lang: 'fr', text: 'S’arrête.' }], 0), { interface: 'en', english: 'en', second: 'de', others: ['fr'] });
    expect(fields.others[0].shown).toBe(true);
  });

  it('no text at all: empty fields', () => {
    expect(textFields(null, ja()).english.text).toBe('');
    expect(textFields(undefined, ENGLISH_ONLY).tagged).toBe(false);
  });
});

describe('a name’s choice (LG6, Q4)', () => {
  it('offers English and the second language, on the name’s own', () => {
    expect(nameChoice('Braking is safe', 'en', ja())).toEqual({ options: ['en', 'ja'], choice: 'en', offered: true });
    expect(nameChoice('制動', 'ja-JP', ja())).toEqual({ options: ['en', 'ja'], choice: 'ja', offered: true });
  });

  it('adds the name’s own language while it is neither, or none', () => {
    expect(nameChoice('Bremsen', 'de', ja())).toEqual({ options: ['en', 'ja', 'de'], choice: 'de', offered: true });
    expect(nameChoice('Untagged', null, ja())).toEqual({ options: ['en', 'ja', NO_LANGUAGE], choice: NO_LANGUAGE, offered: true });
  });

  it('a new name takes the interface language when it is English or the second, else English (Q4)', () => {
    expect(nameChoice(null, null, ja('ja')).choice).toBe('ja');
    expect(nameChoice('', null, ja('en')).choice).toBe('en');
    expect(newNameLanguage({ interface: 'ja', english: 'en', second: 'de', others: [] })).toBe('en');
  });

  it('with no second language nothing is offered, and the name keeps its language', () => {
    expect(nameChoice('Braking', 'en', ENGLISH_ONLY)).toMatchObject({ choice: 'en', offered: false });
    expect(nameChoice('Untagged', null, ENGLISH_ONLY)).toMatchObject({ choice: NO_LANGUAGE, offered: false });
    expect(nameChoice(null, null, ENGLISH_ONLY)).toMatchObject({ choice: 'en', offered: false });
  });

  it('a name replaced is said only when it changes language and had text', () => {
    expect(nameReplaced({ text: 'Braking', lang: 'en' }, 'ja')).toBe(true);
    expect(nameReplaced({ text: 'Braking', lang: 'en-GB' }, 'en')).toBe(false);
    expect(nameReplaced({ text: 'Braking', lang: null }, NO_LANGUAGE)).toBe(false);
    expect(nameReplaced({ text: 'Untagged', lang: null }, 'en')).toBe(true);
    expect(nameReplaced({ text: '', lang: null }, 'ja')).toBe(false);
  });

  it('primary subtags', () => {
    expect(primary('en-GB')).toBe('en');
    expect(primary('JA')).toBe('ja');
    expect(primary(null)).toBe('');
  });
});
