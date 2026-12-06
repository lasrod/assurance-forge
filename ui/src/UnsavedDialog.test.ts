import { describe, expect, it } from 'vitest';
import { heldCounts } from './UnsavedDialog';
import { nameList, translate, type Language } from './i18n/messages';

const words = (language: Language) => ({
  t: (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate(language, key, values),
  list: (items: readonly string[]) => nameList(language, items),
});

describe('heldCounts, what a review holds that is not saved (DU2, DRc3 of docs/roadmap/ui-text.md)', () => {
  it('counts only what it holds, in one list', () => {
    const { t, list } = words('en');
    expect(heldCounts({ findings: 3, proposals: 2, marks: 4 }, t, list)).toBe('3 findings, 2 proposals and 4 checks');
    expect(heldCounts({ findings: 0, proposals: 1, marks: 0 }, t, list)).toBe('1 proposals');
    expect(heldCounts({ findings: 1, proposals: 0, marks: 2, requests: 1 }, t, list)).toBe('1 findings, 2 checks and 1 review requests');
    expect(t('losingNotSaved', { counts: heldCounts({ findings: 3, proposals: 2, marks: 4 }, t, list) })).toBe(
      '3 findings, 2 proposals and 4 checks are not saved.',
    );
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
