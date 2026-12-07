// A pattern file names itself "the pattern" (#838): a message that names the
// file open as "the case" has a `<key>InPattern` form, which `translate`
// says when told the file is a pattern.

import { describe, expect, it } from 'vitest';
import { MESSAGES, isMessageKey, translate } from './messages';

const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();
const forms = Object.keys(MESSAGES.en).filter((key) => key.endsWith('InPattern'));

describe('the messages of a pattern file (#838)', () => {
  it('says the pattern where the case is named, in both languages, with the same placeholders', () => {
    expect(forms.length).toBeGreaterThan(0);
    for (const form of forms) {
      const key = form.slice(0, -'InPattern'.length);
      const en = MESSAGES.en as Readonly<Record<string, string>>;
      const ja = MESSAGES.ja as Readonly<Record<string, string>>;
      expect(en[key], form).toBeDefined();
      expect(en[key], key).toMatch(/\bcase\b/i);
      expect(en[form], form).toMatch(/\bpattern\b/i);
      expect(en[form], form).not.toMatch(/\bcase\b/i);
      expect(ja[form], form).toContain('パターン');
      expect(ja[form], form).not.toContain('ケース');
      expect(placeholders(en[form]), form).toEqual(placeholders(en[key]));
      expect(placeholders(ja[form]), form).toEqual(placeholders(ja[key]));
      // An English singular has its pattern form's singular.
      if (en[`${key}One`] !== undefined) expect(en[`${form}One`], form).toBeDefined();
      // Not asked for by name: only through `translate`.
      expect(isMessageKey(form)).toBe(false);
    }
  });

  it('is said only in a pattern file, its singular for one', () => {
    expect(translate('en', 'proposalRemake')).toBe('Check against the case now');
    expect(translate('en', 'proposalRemake', {}, true)).toBe('Check against the pattern now');
    expect(translate('ja', 'proposalRemake', {}, true)).toBe('現在のパターンで確認');
    expect(translate('en', 'proposalStaleTag', {}, true)).toBe('pattern edited since');
    expect(translate('en', 'askReviewCase', { count: 1 }, true)).toBe('The whole pattern (1 element)');
    expect(translate('en', 'askReviewCase', { count: 3 }, true)).toBe('The whole pattern (3 elements)');
    // A message with no pattern form reads the same in either.
    expect(translate('en', 'proposalSummaryMore', { first: 'A', more: 2 }, true)).toBe(translate('en', 'proposalSummaryMore', { first: 'A', more: 2 }));
  });

  // #848: every message a pattern file shows that names the file "the case"
  // says the pattern there. AF-OPEN-002 is shown while a file opens, before
  // the page knows whether it is a pattern, so it has no pattern form.
  it('has a pattern form for every message naming the file open as the case, but the open phase', () => {
    const en = MESSAGES.en as Readonly<Record<string, string>>;
    const names = Object.keys(en).filter((key) => isMessageKey(key) && /\b(the|this)( whole)? case\b/i.test(en[key]));
    expect(names.length).toBeGreaterThan(20);
    expect(names.filter((key) => en[`${key}InPattern`] === undefined)).toEqual(['AF-OPEN-002']);
  });

  it('says the pattern in the Agents dialog, beside the review and in the refusals of #848', () => {
    const listed = ['agentsTip', 'agentsOn', 'agentsReads', 'agentsReadsNot', 'agentsWhileOpen', 'besideTitle', 'AF-EXPORT-002', 'AF-EDIT-059', 'AF-EDIT-060', 'AF-SAVE-003', 'AF-SAVE-006'] as const;
    for (const key of listed) {
      expect(translate('en', key, {}, true), key).toMatch(/\bpattern\b/);
      expect(translate('en', key, {}, false), key).toMatch(/\bcase\b/);
      expect(translate('ja', key, {}, true), key).toContain('パターン');
    }
    expect(translate('en', 'agentsOn', {}, true)).toBe('Let my agents reach this pattern');
    expect(translate('en', 'besideTitle', {}, true)).toBe('Open the review beside this pattern?');
    expect(translate('ja', 'AF-SAVE-006', {}, true)).toBe('保存中にパターンが変更されました。もう一度保存してください。');
  });
});
