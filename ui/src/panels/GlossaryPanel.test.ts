import { describe, expect, it } from 'vitest';
import type { Glossary, GlossaryPackage, GlossaryTerm } from '../core/Core';
import { addTermMissing } from './AddTermDialog';
import { categoryChoices, freshName, termCategories, termPlace } from './GlossaryPanel';

describe('a new category is named apart from those of its package (W42)', () => {
  it('takes the word, or the first number after it that is free', () => {
    expect(freshName('Category', [])).toBe('Category');
    expect(freshName('Category', ['Scope', null])).toBe('Category');
    expect(freshName('Category', ['Category'])).toBe('Category 2');
    expect(freshName('Category', ['Category', 'Category 2', ' Category 3 '])).toBe('Category 4');
    expect(freshName('カテゴリ', ['カテゴリ'])).toBe('カテゴリ 2');
  });
});

// #1171 (WCAG 3.1.2): a term's categories menu gives each name its language,
// a category of another package's too; an id shown in place of a name is no
// case text and takes none.
describe('the categories a term offers', () => {
  const category = (id: string, name: string | null, nameLanguage: string | null) => ({ id, name, nameLanguage, uses: 0 }) as unknown as GlossaryPackage['categories'][number];
  const pkg = (id: string, categories: GlossaryPackage['categories']) => ({ id, name: id, nameLanguage: null, addable: true, terms: [], categories }) as unknown as GlossaryPackage;
  it('looks a category of another package up in the glossary, and marks no id', () => {
    const own = pkg('p1', [category('c1', 'Umfang', 'de'), category('c2', null, null)]);
    const other = pkg('p2', [category('c3', 'Portée', 'fr'), category('c4', null, null)]);
    const term = { id: 't1', categories: [{ id: 'c3', name: 'Portée' }, { id: 'c4', name: 'c4' }, { id: 'c9', name: 'Elsewhere' }] } as unknown as GlossaryTerm;
    expect(categoryChoices(term, own, [own, other])).toEqual([
      { id: 'c1', name: 'Umfang', language: 'de' },
      { id: 'c2', name: 'c2', language: undefined },
      { id: 'c3', name: 'Portée', language: 'fr' },
      { id: 'c4', name: 'c4', language: undefined },
      // Not in the glossary shown: a name in a language not known, marked unknown, not English.
      { id: 'c9', name: 'Elsewhere', language: '' },
    ]);
    // Those it names alone, as its row and the list show them (#1609): in its own order.
    const named = { ...term, categories: [{ id: 'c4', name: 'c4' }, { id: 'c1', name: 'Umfang' }] } as unknown as GlossaryTerm;
    expect(termCategories(named, [own, other])).toEqual([
      { id: 'c4', name: 'c4', language: undefined },
      { id: 'c1', name: 'Umfang', language: 'de' },
    ]);
  });
});

describe('where a new term or category goes (L1)', () => {
  const pkg = (id: string, terms: string[] = [], addable = true) => ({ id, name: id, nameLanguage: null, addable, terms: terms.map((id) => ({ id })), categories: [] }) as unknown as GlossaryPackage;
  const glossary = (...packages: GlossaryPackage[]) => ({ packages }) as unknown as Glossary;
  const a = pkg('a', ['t1']);
  const b = pkg('b', ['t2']);
  it('is the glossary selected, or the selected term’s, said among the several (#1602)', () => {
    expect(termPlace(glossary(a, b), 'b')).toEqual({ place: b, ask: [a, b] });
    expect(termPlace(glossary(a, b), 't1')).toEqual({ place: a, ask: [a, b] });
  });
  it('is asked where several can take it and none is chosen, a package that cannot take one being none', () => {
    const used = pkg('used', ['t9'], false);
    expect(termPlace(glossary(a, b, used), null)).toEqual({ place: null, ask: [a, b] });
    expect(termPlace(glossary(a, b, used), 't9')).toEqual({ place: null, ask: [a, b] });
  });
  it('is the file’s one, and nowhere in a file with none, where one is made', () => {
    expect(termPlace(glossary(a), null)).toEqual({ place: a, ask: null });
    expect(termPlace(glossary(), null)).toEqual({ place: null, ask: null });
    expect(termPlace(null, 't1')).toEqual({ place: null, ask: null });
  });
});

// #1217: why Add term is unavailable. What the person can put right comes
// before the glossary being checked, which passes by itself.
describe('what a new term still needs', () => {
  it('is its text, then a package where one is asked for, then the check to end', () => {
    expect(addTermMissing(' ', true, true)).toBe('glossaryTextMissing');
    expect(addTermMissing('fault', true, true)).toBe('glossaryPackageMissing');
    expect(addTermMissing('fault', false, true)).toBe('checking');
    expect(addTermMissing('fault', false, false)).toBeNull();
  });
});
