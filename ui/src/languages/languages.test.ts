// The fields of a text held in languages, and a name's choice (LG1 to LG8
// of docs/roadmap/languages.md; the interface design of 13 December 2026).

import { describe, expect, it } from 'vitest';
import type { EditLanguages, LangText } from '../core/Core';
import { ENGLISH_ONLY, languageActions, languageSource, nameChoice, nameReplaced, newNameLanguage, primary, rowFound, shownChange, textFields } from './languages';

const ja = (ui = 'ja'): EditLanguages => ({ interface: ui, english: 'en', second: 'ja', others: [] });
// As the core says it (#1307): with no value tagged English, the first with no language is read as English.
const readAsEnglish = (values: LangText['values']) => (values.some((value) => primary(value.lang) === 'en') ? -1 : values.findIndex((value) => !value.lang));
const text = (values: LangText['values'], shown: number | null = values.length > 0 ? 0 : null): LangText => {
  const english = readAsEnglish(values);
  return english < 0 ? { values, shown } : { values, shown, english };
};

describe('the fields of a text (LG2)', () => {
  it('an English-only case shown in English is one field, untagged, written in English', () => {
    const fields = textFields(text([{ lang: 'en', text: 'Stops.' }]), ENGLISH_ONLY);
    expect(fields).toEqual({ english: { writes: 'en', lang: 'en', text: 'Stops.', shown: false, index: 0 }, second: null, others: [], tagged: false });
  });

  it('an English-only case in the Japanese interface: English, marked shown, and an empty Japanese field', () => {
    const fields = textFields(text([{ lang: 'en', text: 'Stops.' }]), ja());
    expect(fields.english).toEqual({ writes: 'en', lang: 'en', text: 'Stops.', shown: true, index: 0 });
    expect(fields.second).toEqual({ writes: 'ja', lang: 'ja', text: '', shown: false, index: null });
    expect(fields.tagged).toBe(true);
  });

  it('a case read in Japanese marks no Japanese text, and an English one it falls back to, whatever the interface (#1690)', () => {
    const read: EditLanguages = { ...ja('en'), reads: 'ja' };
    const both = textFields(text([{ lang: 'en', text: 'Stops.' }, { lang: 'ja', text: '止まる。' }], 1), read);
    expect([both.english.shown, both.second?.shown]).toEqual([false, false]);
    expect(textFields(text([{ lang: 'en', text: 'Stops.' }], 0), read).english.shown).toBe(true);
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
    expect(fields.english).toEqual({ writes: 'en-GB', lang: 'en-GB', text: 'B', shown: false, index: 1 });
    expect(fields.others).toEqual([{ lang: 'en', text: 'A', shown: false, index: 0 }]);
  });

  it('values in other languages are rows read only; an untagged value is the English field, written in English (#1307)', () => {
    const fields = textFields(
      text([{ lang: null, text: 'Untagged.' }, { lang: 'de', text: 'Hält an.' }, { lang: 'fr', text: 'S’arrête.' }], 1),
      { interface: 'en', english: 'en', second: 'de', others: ['fr'] },
    );
    expect(fields.english).toEqual({ writes: 'en', lang: 'en', text: 'Untagged.', shown: false, index: 0 });
    expect(fields.second).toMatchObject({ text: 'Hält an.', shown: true });
    expect(fields.others).toEqual([{ lang: 'fr', text: 'S’arrête.', shown: false, index: 2 }]);
  });

  it('an English-only case with no tags is one field holding its text (#1307)', () => {
    expect(textFields(text([{ lang: null, text: 'Stops.' }]), ENGLISH_ONLY)).toEqual({
      english: { writes: 'en', lang: 'en', text: 'Stops.', shown: false, index: 0 },
      second: null,
      others: [],
      tagged: false,
    });
  });

  it('beside a value tagged English, or a second untagged one, an untagged value is a row in no language', () => {
    const fields = textFields(text([{ lang: null, text: 'A' }, { lang: 'en', text: 'B' }, { lang: null, text: 'C' }], 1), ENGLISH_ONLY);
    expect(fields.english.text).toBe('B');
    expect(fields.others).toEqual([
      { lang: null, text: 'A', shown: false, index: 0 },
      { lang: null, text: 'C', shown: false, index: 2 },
    ]);
    const two = textFields(text([{ lang: null, text: 'A' }, { lang: null, text: 'C' }]), ENGLISH_ONLY);
    expect(two.english.text).toBe('A');
    expect(two.others).toEqual([{ lang: null, text: 'C', shown: false, index: 1 }]);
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
  });

  it('a name with no language is chosen as English (#1307)', () => {
    expect(nameChoice('Untagged', null, ja())).toEqual({ options: ['en', 'ja'], choice: 'en', offered: true });
    expect(nameChoice('Untagged', '', ja())).toEqual({ options: ['en', 'ja'], choice: 'en', offered: true });
  });

  it('a new name takes the interface language when it is English or the second, else English (Q4)', () => {
    expect(nameChoice(null, null, ja('ja')).choice).toBe('ja');
    expect(nameChoice('', null, ja('en')).choice).toBe('en');
    expect(newNameLanguage({ interface: 'ja', english: 'en', second: 'de', others: [] })).toBe('en');
  });

  it('with no second language nothing is offered, and the name keeps its language', () => {
    expect(nameChoice('Braking', 'en', ENGLISH_ONLY)).toMatchObject({ choice: 'en', offered: false });
    expect(nameChoice('Untagged', null, ENGLISH_ONLY)).toMatchObject({ choice: 'en', offered: false });
    expect(nameChoice(null, null, ENGLISH_ONLY)).toMatchObject({ choice: 'en', offered: false });
  });

  it('a name replaced is said only when it changes language and had text', () => {
    expect(nameReplaced({ text: 'Braking', lang: 'en' }, 'ja')).toBe(true);
    expect(nameReplaced({ text: 'Braking', lang: 'en-GB' }, 'en')).toBe(false);
    // A name with no language is English (#1307).
    expect(nameReplaced({ text: 'Untagged', lang: null }, 'en')).toBe(false);
    expect(nameReplaced({ text: 'Untagged', lang: null }, 'ja')).toBe(true);
    expect(nameReplaced({ text: '', lang: null }, 'ja')).toBe(false);
  });

  it('primary subtags', () => {
    expect(primary('en-GB')).toBe('en');
    expect(primary('JA')).toBe('ja');
    expect(primary(null)).toBe('');
  });
});

describe('a statement’s language menu (#1307)', () => {
  const de: EditLanguages = { interface: 'en', english: 'en', second: 'de', others: ['fr'] };
  const both = text([{ lang: 'en', text: 'Stops.' }, { lang: 'de', text: 'Hält.' }]);

  it('a field moves to the other where it holds no text, else swaps or replaces; each removes its own', () => {
    const half = textFields(text([{ lang: 'en', text: 'Stops.' }]), de);
    expect(languageActions(half, 'english')).toEqual([{ kind: 'move', to: 'de' }, { kind: 'remove' }]);
    expect(languageActions(half, 'second')).toEqual([]);
    const full = textFields(both, de);
    expect(languageActions(full, 'english')).toEqual([{ kind: 'swap', to: 'de' }, { kind: 'replace', to: 'de' }, { kind: 'remove' }]);
    expect(languageActions(full, 'second')).toEqual([{ kind: 'swap', to: 'en' }, { kind: 'replace', to: 'en' }, { kind: 'remove' }]);
    const german = textFields(text([{ lang: 'de', text: 'Hält.' }]), de);
    expect(languageActions(german, 'english')).toEqual([]);
    expect(languageActions(german, 'second')).toEqual([{ kind: 'move', to: 'en' }, { kind: 'remove' }]);
  });

  it('a row is made the English or the second text, replacing one there, never swapped', () => {
    const fields = textFields(text([{ lang: 'en', text: 'Stops.' }, { lang: 'fr', text: 'Arrête.' }, { lang: null, text: 'Halt.' }]), de);
    const [french, none] = fields.others;
    expect(languageActions(fields, french)).toEqual([{ kind: 'replace', to: 'en' }, { kind: 'move', to: 'de' }, { kind: 'remove' }]);
    expect(languageSource(fields, french)).toEqual({ from: 'fr', lang: 'fr', row: true, index: 1 });
    expect(languageSource(fields, none)).toEqual({ from: '', lang: null, row: true, index: 2 });
  });

  it('a row has a menu only where the core finds it by its tag: of two in one language, or in none, the first', () => {
    const texts = text([{ lang: 'en', text: 'Stops.' }, { lang: 'de', text: 'Hält.' }, { lang: 'de', text: 'Hält an.' }, { lang: 'fr', text: 'Arrête.' }, { lang: 'FR', text: 'Arrête vite.' }, { lang: null, text: 'Halt.' }, { lang: null, text: 'Halts.' }]);
    const rows = textFields(texts, de).others;
    expect(rows.map((row) => [row.lang, rowFound(texts, row)])).toEqual([
      ['de', false],
      ['fr', true],
      ['FR', false],
      [null, true],
      [null, false],
    ]);
  });

  it('a field is named by the language it writes; an empty one has no value to name', () => {
    const fields = textFields(text([{ lang: null, text: 'Stops.' }]), de);
    expect(languageSource(fields, 'english')).toEqual({ from: 'en', lang: 'en', row: false, index: 0 });
    expect(languageSource(fields, 'second')).toBeNull();
  });

  it('says when the diagram then shows another language, or nothing (LG5)', () => {
    const fields = textFields(both, de);
    const english = languageSource(fields, 'english')!;
    const german = languageSource(fields, 'second')!;
    // Moving English to German, replacing it, leaves German alone: shown in the English interface.
    expect(shownChange(both, de, english, { kind: 'replace', to: 'de' }, fields)).toBe('de');
    // A swap keeps an English text, and so the language shown.
    expect(shownChange(both, de, english, { kind: 'swap', to: 'de' }, fields)).toBeUndefined();
    expect(shownChange(both, de, german, { kind: 'remove' }, fields)).toBeUndefined();
    expect(shownChange(both, de, english, { kind: 'remove' }, fields)).toBe('de');
    const alone = text([{ lang: 'en', text: 'Stops.' }]);
    const one = textFields(alone, de);
    expect(shownChange(alone, de, languageSource(one, 'english')!, { kind: 'move', to: 'de' }, one)).toBe('de');
    expect(shownChange(alone, de, languageSource(one, 'english')!, { kind: 'remove' }, one)).toBe('');
    // English moved away, a text in no language is then read as English: the diagram shows another text, said (#1307).
    const untagged = text([{ lang: 'en', text: 'Stops.' }, { lang: null, text: 'Halts.' }]);
    const three = textFields(untagged, de);
    expect(shownChange(untagged, de, languageSource(three, 'english')!, { kind: 'move', to: 'de' }, three)).toBe('en');
  });
});
