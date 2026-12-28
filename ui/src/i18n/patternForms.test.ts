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
    // The status bar's item, as App.tsx asks for it (SG5).
    expect(translate('en', 'modified')).toBe('Case not saved');
    expect(translate('en', 'modified', {}, true)).toBe('Pattern not saved');
    expect(translate('ja', 'modified', {}, true)).toBe('パターン未保存');
    // A message with no pattern form reads the same in either.
    expect(translate('en', 'proposalSummaryMore', { first: 'A', more: 2 }, true)).toBe(translate('en', 'proposalSummaryMore', { first: 'A', more: 2 }));
  });

  // #848: every message that names the file open as "the case" says the
  // pattern there. The rest that say "case" do not name it: names of panels
  // and commands, a package's kind, case files in general, a contrast of the
  // two. AF-OPEN-002 is shown while a file opens, before the page knows
  // whether it is a pattern, so it has no pattern form. A pattern's use
  // (AF-EDIT-096, 102, 104) is refused in a pattern file before anything
  // else, so the rest of its refusals are only ever about a case. A
  // pattern's copy is only ever in a case, so its removal is too (W82:
  // AF-EDIT-106, 107, and a proposal that removes it). A use that names
  // no pattern (AF-EDIT-109) is refused after a use in a pattern file is.
  // The case's own name (W93, #1235) is set in a case alone: a pattern's is
  // set with its description (W77).
  const NOT_THE_FILE = [
    'caseExplorerInText',
    'caseExplorer',
    'caseRenamed',
    'caseNameLanguage',
    'renameCase',
    'caseRenameTitle',
    'explorerMenu',
    'agentsSetupOtherTip',
    // What an agent asks before, on any file open (#1619).
    'agentToolConfirmText',
    // The guidelines' own name (#1488).
    // The cap's (?) speaks of cases in general: how an agent's findings
    // are counted on any file open (#1151).
    'agentsFindingsCapTip',
    'proposalChangeRenameCase',
    // The case's own description (W102, #1358), set in a case alone.
    'proposalChangeDescribeCase',
    'proposalChangeRemovePattern',
    'AF-OPEN-002',
    // The welcome page's, with no file open (#1486).
    'welcomeLead',
    'exploreExampleAbout',
    // The guide always teaches a new case, even with a pattern open.
    'firstCaseItem',
    'firstCaseTitle',
    'newCase',
    'newCaseMenu',
    'newCaseFile',
    'newCaseName',
    // The import of a GSN Metamodel file (GF-2) makes a case of it: never
    // of a pattern file, which is never open read-only.
    'importIntro',
    'importIntroDownload',
    'importCarriedHeading',
    'importAwayKept',
    'AF-IMPORT-004',
    'AF-IMPORT-008',
    // The Patterns panel's Use pattern… with no file open: a pattern file
    // open says it cannot be used within a pattern instead.
    'patternsNoCase',
    'pkgAssuranceCase',
    'AF-EDIT-069',
    'AF-EDIT-096',
    'AF-EDIT-102',
    'AF-EDIT-104',
    'AF-EDIT-106',
    'AF-EDIT-107',
    'AF-EDIT-109',
    'AF-EDIT-130',
    'AF-EDIT-131',
    // The case's own description (W102, #1358) is the case package's: a
    // pattern's is set with its other topics (W77).
    'AF-EDIT-139',
    'mdSccg',
  'AF-REPORT-018', // a case file it links to
  ];
  it('has a pattern form for every message that says "case", but those that do not name the file and the open phase', () => {
    const en = MESSAGES.en as Readonly<Record<string, string>>;
    // A placeholder, such as {case}, is the file's name, not the word.
    const says = (key: string) => /\bcase\b/i.test(en[key].replace(/\{\w+\}/g, ''));
    const without = Object.keys(en).filter((key) => isMessageKey(key) && says(key) && en[`${key}InPattern`] === undefined);
    expect(without).toEqual(NOT_THE_FILE);
    expect(Object.keys(en).filter((key) => isMessageKey(key) && says(key)).length).toBeGreaterThan(NOT_THE_FILE.length + 20);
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
    expect(translate('ja', 'AF-SAVE-006', {}, true)).toBe('その間にパターンが変更されました。もう一度やり直してください。');
  });
});
