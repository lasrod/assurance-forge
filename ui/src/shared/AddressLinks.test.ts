import { describe, expect, it } from 'vitest';
import { translate, type MessageKey } from '../i18n/messages';
import { linkWords } from './AddressLinks';

const words = (hrefs: string[], language: 'en' | 'ja' = 'en') => linkWords(hrefs, (key: MessageKey, values) => translate(language, key, values));

describe('the words of the links under a field (#1950)', () => {
  it('says Open link for one, and tells several apart by their hosts', () => {
    expect(words(['https://a.example/x'])).toEqual(['Open link']);
    expect(words(['https://a.example/x', 'http://b.example:8080/y'])).toEqual(['Open a.example', 'Open b.example:8080']);
    expect(words(['https://a.example/x', 'https://b.example/y'], 'ja')).toEqual(['a.example を開く', 'b.example を開く']);
  });

  it('numbers them all where two share a host', () => {
    expect(words(['https://a.example/x', 'https://b.example/y', 'https://a.example/z'])).toEqual(['Open link 1', 'Open link 2', 'Open link 3']);
  });
});
