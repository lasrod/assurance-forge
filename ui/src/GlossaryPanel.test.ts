import { describe, expect, it } from 'vitest';
import { freshName } from './GlossaryPanel';

describe('a new category is named apart from those of its package (W42)', () => {
  it('takes the word, or the first number after it that is free', () => {
    expect(freshName('Category', [])).toBe('Category');
    expect(freshName('Category', ['Scope', null])).toBe('Category');
    expect(freshName('Category', ['Category'])).toBe('Category 2');
    expect(freshName('Category', ['Category', 'Category 2', ' Category 3 '])).toBe('Category 4');
    expect(freshName('カテゴリ', ['カテゴリ'])).toBe('カテゴリ 2');
  });
});
