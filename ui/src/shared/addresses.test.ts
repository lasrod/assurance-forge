// The web addresses a case's text holds (#1038, CS2 and CS3): the rule
// against the corpus af-weblink is held to as well, so the two cannot drift.

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

import { addressesIn, candidates } from './addresses';

interface Case {
  text: string;
  candidates: string[];
  hrefs: string[];
}

const corpus: { cases: Case[] } = JSON.parse(readFileSync(new URL('../../../testdata/links/corpus.json', import.meta.url), 'utf8'));

describe('the addresses a text holds', () => {
  it('are the candidates the corpus gives', () => {
    for (const each of corpus.cases) {
      expect(
        candidates(each.text).map((found) => found.text),
        JSON.stringify(each.text),
      ).toEqual(each.candidates);
    }
  });

  it('open the addresses the corpus gives, as the parser writes them, or none', () => {
    for (const each of corpus.cases) {
      expect(
        addressesIn(each.text).map((found) => found.href),
        JSON.stringify(each.text),
      ).toEqual(each.hrefs);
    }
  });

  it('say where each is, in the text as written', () => {
    const text = 'Report 0412 §3, see https://ex.org/r/0412 and https://ex.org/r/0412/annex-b.';
    for (const found of addressesIn(text)) expect(text.slice(found.start, found.end)).toBe(found.text);
    // After a character outside the BMP, offsets stay UTF-16.
    const emoji = '\u{1F4C4} https://ex.org/a';
    expect(addressesIn(emoji)).toEqual([{ start: 3, end: emoji.length, text: 'https://ex.org/a', href: 'https://ex.org/a' }]);
  });

  it('leave a text too long to open as text', () => {
    expect(candidates(`https://ex.org/${'a'.repeat(8192)}`)).toEqual([]);
  });

  // #1681: each took time with the square of its length.
  it('are found at once in a long text of addresses or of brackets', () => {
    expect(candidates('http://a.b '.repeat(50_000))).toHaveLength(50_000);
    expect(candidates(`see http://a.b/(c)${')'.repeat(500_000)}`).map((found) => found.text)).toEqual(['http://a.b/(c)']);
  });
});
