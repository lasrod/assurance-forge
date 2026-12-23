import { describe, expect, it } from 'vitest';
import { heldCounts, heldTotal } from './UnsavedDialog';
import { nameList, translate, type Language } from '../i18n/messages';

const words = (language: Language) => ({
  t: (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate(language, key, values),
  list: (items: readonly string[]) => nameList(language, items),
});

describe('heldCounts, what a review holds that is not saved (DU2, DRc3 of docs/roadmap/ui-text.md)', () => {
  it('counts only what it holds, in one list', () => {
    const { t, list } = words('en');
    expect(heldCounts({ findings: 3, proposals: 2, marks: 4 }, t, list)).toBe('3 findings, 2 proposals and 4 checks');
    expect(heldCounts({ findings: 0, proposals: 1, marks: 0 }, t, list)).toBe('1 proposal');
    expect(heldCounts({ findings: 1, proposals: 0, marks: 2, requests: 1 }, t, list)).toBe('1 finding, 2 checks and 1 review request');
    expect(t('losingNotSaved', { counts: heldCounts({ findings: 3, proposals: 2, marks: 4 }, t, list) })).toBe(
      '3 findings, 2 proposals and 4 checks are not saved.',
    );
  });

  it('agrees in number in English: 1 of each noun, and 2', () => {
    const { t, list } = words('en');
    expect(heldCounts({ findings: 1, proposals: 0, marks: 0 }, t, list)).toBe('1 finding');
    expect(heldCounts({ findings: 2, proposals: 0, marks: 0 }, t, list)).toBe('2 findings');
    expect(heldCounts({ findings: 0, proposals: 1, marks: 0 }, t, list)).toBe('1 proposal');
    expect(heldCounts({ findings: 0, proposals: 2, marks: 0 }, t, list)).toBe('2 proposals');
    expect(heldCounts({ findings: 0, proposals: 0, marks: 1 }, t, list)).toBe('1 check');
    expect(heldCounts({ findings: 0, proposals: 0, marks: 2 }, t, list)).toBe('2 checks');
    expect(heldCounts({ findings: 0, proposals: 0, marks: 0, requests: 1 }, t, list)).toBe('1 review request');
    expect(heldCounts({ findings: 0, proposals: 0, marks: 0, requests: 2 }, t, list)).toBe('2 review requests');
    // The verb too: one thing is not saved; two, or two kinds, are not.
    const losing = (held: Parameters<typeof heldTotal>[0]) => t('losingNotSaved', { counts: heldCounts(held, t, list), count: heldTotal(held) });
    expect(losing({ findings: 1, proposals: 0, marks: 0 })).toBe('1 finding is not saved.');
    expect(losing({ findings: 0, proposals: 0, marks: 1 })).toBe('1 check is not saved.');
    expect(losing({ findings: 2, proposals: 0, marks: 0 })).toBe('2 findings are not saved.');
    expect(losing({ findings: 1, proposals: 1, marks: 0 })).toBe('1 finding and 1 proposal are not saved.');
    expect(heldCounts({ findings: 0, proposals: 0, marks: 0, decisions: 1 }, t, list)).toBe('1 decision on a change');
    expect(heldCounts({ findings: 1, proposals: 0, marks: 0, decisions: 2 }, t, list)).toBe('1 finding and 2 decisions on a change');
    expect(t('recoveryAlso', { counts: heldCounts({ findings: 1, proposals: 0, marks: 0 }, t, list) })).toBe('Also 1 finding.');
  });

  it('is empty when it holds none of them, as when only review requests changed and are not counted', () => {
    const { t, list } = words('en');
    expect(heldCounts({ findings: 0, proposals: 0, marks: 0 }, t, list)).toBe('');
  });

  it('is in the interface language', () => {
    const { t, list } = words('ja');
    expect(heldCounts({ findings: 3, proposals: 2, marks: 0 }, t, list)).toBe('指摘 3 件と提案 2 件');
  });
});
