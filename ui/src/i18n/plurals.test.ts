// English counts agree in number (#780): "1 warning", "2 warnings". A count
// is the placeholder `{count}`; `messageForm` gives `<key>One`, the
// singular, where `Intl.PluralRules('en')` calls the count "one". A message
// that counts several things is made of counted pieces ("{errors},
// {warnings}", each `countErrors`, `countWarnings`), so each count is a
// message's `{count}`. Beside the guard on length (length.test.ts).

import { describe, expect, it } from 'vitest';
import { MESSAGES, messageForm, translate, type MessageKey } from './messages';
import { PROBLEM_TIPS, PROBLEM_WORDS } from './problems';
import { REFUSAL_REASONS } from './refusals';

/** Every English text, by table and name. */
const TABLES: Readonly<Record<string, Readonly<Record<string, string>>>> = {
  MESSAGES: MESSAGES.en,
  PROBLEM_WORDS: PROBLEM_WORDS.en,
  PROBLEM_TIPS: PROBLEM_TIPS.en,
  REFUSAL_REASONS: REFUSAL_REASONS.en,
};

/**
 * The messages whose `{count}` is followed by a word with no singular, each
 * with why. A word after the count may agree with it ("1 warning"), so it
 * needs one unless it reads the same for one or is never said of one.
 */
const NO_SINGULAR: Readonly<Record<string, string>> = {
  changesDecided: '"1 of 1 decided": nothing agrees with the count.',
  changesSuggestedCount: '"1 suggested by an agent": nothing agrees with the count.',
  glossaryInUseMore: '"and 1 more" reads as "and 2 more".',
  sharedWithMore: '"and 1 more" reads as "and 2 more".',
  askReviewBranch: '"(1 more)" reads as "(2 more)".',
  reviewViewOn: '"View (1 on)": nothing agrees with the count.',
  agentNoticeMany: 'Only of two or more: one is agentNoticeFinding or agentNoticeProposal.',
  problemMarkMany: 'Only of two or more: one problem is said in its own words.',
  exportSvgExportZip: 'Only of two files or more: offered only with a split, which makes two at least.',
  'AF-GLOS-001': 'Two terms or more: one term with its text is no problem.',
  recoverySetAsideMany: 'Only of two copies or more: one is recoverySetAside.',
  recoveryNotReadMany: 'Only of two copies or more: one is recoveryNotRead.',
  agentsAllowMore: 'No noun follows the count: "Allow {count} more" is right for any count.',
  overviewIncompleteCount: 'No noun follows the count: "1 incomplete", as the rest of the overview\'s.',
  overviewReviewed: '"0 of 1 reviewed": nothing agrees with the count.',
  overviewPartlyCount: 'No noun follows the count.',
  overviewNeverCount: 'No noun follows the count.',
  overviewChangedCount: 'No noun follows the count.',
};

/**
 * Words that follow a placeholder and end in "s" but are no plural noun
 * counted by it: "{a} is", "{a} cites", "{b} as".
 */
const NOT_NOUNS = new Set(['as', 'is', 'was', 'has', 'does', 'holds', 'sends', 'supports', 'names', 'uses', 'cites', 'gives', 'shares', 'applies', 'keeps', 'makes', 'restates']);

/** Its placeholders' names, sorted. */
const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();

describe('English counts agree in number (#780)', () => {
  it('chooses the singular for one, through Intl.PluralRules, and the plural for any other count', () => {
    expect(translate('en', 'countWarnings', { count: 1 })).toBe('1 warning');
    expect(translate('en', 'countWarnings', { count: 0 })).toBe('0 warnings');
    expect(translate('en', 'countWarnings', { count: 2 })).toBe('2 warnings');
    expect(translate('en', 'countWarnings', { count: '1' })).toBe('1 warning');
    expect(messageForm('en', 'countWarnings', { count: 1 })).toBe('countWarningsOne');
    expect(messageForm('en', 'countWarnings', { count: 1.5 })).toBe('countWarnings');
    expect(messageForm('en', 'countWarnings')).toBe('countWarnings');
    // A message with no singular is itself, whatever the count.
    expect(messageForm('en', 'reviewCount', { count: 1 })).toBe('reviewCount');
  });

  it('counts the status bar’s errors and warnings each in its own number', () => {
    const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
    const counts = (errors: number, warnings: number) => en('findings', { errors: en('countErrors', { count: errors }), warnings: en('countWarnings', { count: warnings }) });
    expect(counts(0, 1)).toBe('0 errors, 1 warning');
    expect(counts(1, 1)).toBe('1 error, 1 warning');
    expect(counts(2, 0)).toBe('2 errors, 0 warnings');
    expect(en('opened', { nodes: en('countNodes', { count: 1 }), edges: en('countEdges', { count: 0 }) })).toBe('1 node, 0 edges');
    expect(en('problemsHidden', { count: 1 })).toBe('1 error or warning hidden by filters');
    expect(en('removedWithMore', { kind: 'Goal', identifier: 'G2', count: 1 })).toBe('Goal G2 and the element under it removed.');
    expect(en('losingNotSaved', { counts: '1 finding', count: 1 })).toBe('1 finding is not saved.');
  });

  it('has no singular in Japanese, whose words do not change with a count', () => {
    expect(Object.keys(MESSAGES.ja).filter((key) => key.endsWith('One'))).toEqual([]);
    expect(translate('ja', 'countWarnings', { count: 1 })).toBe('警告 1 件');
    expect(translate('ja', 'reviewRequestBranch', { node: 'G2', count: 1 })).toBe('G2 とその下の 1 件');
  });

  it('gives each singular a plural, with the same placeholders but the count, which a singular may say in words', () => {
    for (const [key, singular] of Object.entries(MESSAGES.en).filter(([name]) => name.endsWith('One'))) {
      const plural = (MESSAGES.en as Readonly<Record<string, string>>)[key.slice(0, -'One'.length)];
      expect(plural, `${key} has no plural`).toBeDefined();
      expect(placeholders(singular).filter((name) => name !== 'count'), key).toEqual(placeholders(plural).filter((name) => name !== 'count'));
    }
  });

  // Only MESSAGES is worded through messageForm: a problem or a refusal
  // (wordProblem, wordRefusal) has no singular, so one that counts is listed.
  it('gives a singular to every message whose count a word follows, but those listed', () => {
    const missing: string[] = [];
    for (const [table, messages] of Object.entries(TABLES)) {
      for (const [key, text] of Object.entries(messages)) {
        if (key.endsWith('One') || key in NO_SINGULAR || !/\{count\} [a-z]/.test(text)) continue;
        if (table !== 'MESSAGES' || !Object.prototype.hasOwnProperty.call(messages, `${key}One`)) missing.push(`${table}.${key}`);
      }
    }
    expect(missing).toEqual([]);
  });

  it('names every count {count}: no other placeholder is followed by a plural noun', () => {
    const escaped: string[] = [];
    for (const [table, messages] of Object.entries(TABLES)) {
      for (const [key, text] of Object.entries(messages)) {
        for (const [, name, word] of text.matchAll(/\{(\w+)\} ([a-z]+)\b/g)) {
          if (name !== 'count' && word.endsWith('s') && !NOT_NOUNS.has(word)) escaped.push(`${table}.${key}: {${name}} ${word}`);
        }
      }
    }
    expect(escaped).toEqual([]);
  });

  it('lists only messages that count and have no singular, each with its reason', () => {
    for (const [key, reason] of Object.entries(NO_SINGULAR)) {
      const held = Object.values(TABLES).find((messages) => Object.prototype.hasOwnProperty.call(messages, key));
      expect(held?.[key], key).toMatch(/\{count\} [a-z]/);
      expect(held && Object.prototype.hasOwnProperty.call(held, `${key}One`), key).toBe(false);
      expect(reason.trim(), key).not.toBe('');
    }
  });
});
