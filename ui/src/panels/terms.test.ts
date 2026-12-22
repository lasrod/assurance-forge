import { describe, expect, it } from 'vitest';
import type { Glossary, GlossaryTerm, TermUses } from '../core/Core';
import { definitionOf, hasTerms, statementTerms } from './terms';

const term = (id: string, value: string, definition: string | null = null): GlossaryTerm => ({
  id,
  kind: 'term',
  name: null,
  value,
  definition,
  definitionTexts: { values: definition === null ? [] : [{ lang: 'en', text: definition }], shown: definition === null ? null : 0 },
  nameLanguage: null,
  categories: [],
  source: null,
  parameter: false,
});

const glossary: Glossary = {
  revision: 1,
  language: 'en',
  packages: [
    { id: 'p1', name: 'Core', nameLanguage: null, addable: true, terms: [term('odd', 'ODD'), term('hazard', 'Hazard')], categories: [] },
    { id: 'p2', name: 'Standards', nameLanguage: null, addable: true, terms: [term('iso', 'ISO 26262')], categories: [] },
  ],
};

const uses: TermUses = {
  revision: 1,
  language: 'en',
  nodes: [
    {
      node: 'G1',
      uses: [
        { term: 'hazard', start: 0, end: 6 },
        { term: 'iso', start: 10, end: 19 },
        { term: 'hazard', start: 25, end: 31 },
        { term: 'gone', start: 35, end: 38 },
      ],
    },
  ],
};

describe('statementTerms', () => {
  it('lists each term once, in the order the statement first uses it, across packages', () => {
    expect(statementTerms(uses, glossary, 'G1').map((each) => each.id)).toEqual(['hazard', 'iso']);
  });

  it('lists none for a node that uses none, or before the core has answered', () => {
    expect(statementTerms(uses, glossary, 'G2')).toEqual([]);
    expect(statementTerms(null, glossary, 'G1')).toEqual([]);
    expect(statementTerms(uses, null, 'G1')).toEqual([]);
  });
});

describe('hasTerms and definitionOf', () => {
  it('tell a glossary with terms, and a definition that is only spaces from none', () => {
    expect(hasTerms(glossary)).toBe(true);
    expect(hasTerms({ ...glossary, packages: [{ ...glossary.packages[0], terms: [] }] })).toBe(false);
    expect(hasTerms(null)).toBe(false);
    expect(definitionOf(term('a', 'A', '  '))).toBeNull();
    expect(definitionOf(term('a', 'A', 'Said.'))).toBe('Said.');
  });
});
