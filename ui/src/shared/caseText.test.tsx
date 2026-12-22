import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { AddressText } from './AddressText';
import { IN_NO_LANGUAGE, caseText, langOf, quoting, shownLanguage, slot } from './caseText';
import { unslotted } from '../shell/slots';
import type { AddressOpener } from './openAddress';

// #1171 (WCAG 3.1.2): a case's text in its own span with its own language.
describe('caseText', () => {
  it('gives a tag as BCP 47 writes it, English for none (#1307), "" for a text in no language at all, and nothing when not known', () => {
    expect(langOf('de')).toBe('de');
    // A Java locale, as some tools write one, read as DATUM's langOf reads it.
    expect(langOf('de_DE')).toBe('de-DE');
    // A text with no language is read as English, and marked so (#1307); a term's text is in none (LG7).
    expect(langOf(null)).toBe('en');
    expect(langOf(IN_NO_LANGUAGE)).toBe('');
    expect(langOf(undefined)).toBeUndefined();
  });
  it('takes the language of the value shown', () => {
    expect(shownLanguage({ values: [{ lang: 'en', text: 'a' }, { lang: 'de', text: 'b' }], shown: 1 })).toBe('de');
    expect(shownLanguage({ values: [{ lang: null, text: 'a' }], shown: 0 })).toBeNull();
    // `lang=""` names none either (#1195), read as English (#1307).
    expect(shownLanguage({ values: [{ lang: '', text: 'a' }], shown: 0 })).toBeNull();
    expect(shownLanguage({ values: [], shown: null })).toBeUndefined();
  });
  it('splices each quoted text into the sentence in its own span', () => {
    const html = renderToStaticMarkup(<>{quoting(`Pattern ${slot(0)} used with ${slot(1)}.`, [
      { text: 'Bremsen', language: 'de' },
      { text: 'Safe', language: null },
    ])}</>);
    expect(html).toBe('<span>Pattern <span lang="de">Bremsen</span> used with <span lang="en">Safe</span>.</span>');
    expect(quoting('No slot here.', [])).toBe('No slot here.');
    // However many: none is dropped.
    const many = Array.from({ length: 1200 }, (_, index) => ({ text: `claim ${index}`, language: 'en' }));
    const shown = renderToStaticMarkup(<>{quoting(many.map((_, index) => slot(index)).join(', '), many)}</>);
    expect(shown).toBe(`<span>${many.map((each) => `<span lang="en">${each.text}</span>`).join(', ')}</span>`);
    expect(unslotted(many.map((_, index) => slot(index)).join(', '), many)).toBe(many.map((each) => each.text).join(', '));
    expect(renderToStaticMarkup(<>{caseText('Prüfung', 'de', 'Prüfung')}</>)).toBe('<span lang="de" title="Prüfung">Prüfung</span>');
  });
  it("marks a location's words and not its address, whose link keeps the interface's words", () => {
    const opener: AddressOpener = { open: () => {}, link: () => ({ opensLabel: '(opens in a new tab)' }) };
    const html = renderToStaticMarkup(<AddressText text="Bericht: https://example.org/b.pdf" opener={opener} lang="de" />);
    expect(html).toContain('<span lang="de">Bericht: </span><a');
    expect(html).not.toMatch(/<span lang="de">[^<]*<a/);
    expect(html.match(/lang=/g)).toHaveLength(1);
    // Without a language, as before.
    expect(renderToStaticMarkup(<AddressText text="plain" opener={opener} />)).toBe('plain');
  });
});
