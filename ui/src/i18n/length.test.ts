// The length of what the interface says (UT11 of docs/roadmap/ui-text.md).
// U8 holds every problem and refusal message, and every problem row's
// toggletip, to 25 words in English; U9 widens it to every message, with a
// list of the content messages it allows and why.

import { describe, expect, it } from 'vitest';
import { MESSAGES, type MessageKey } from './messages';
import { PROBLEM_TIPS, PROBLEM_WORDS } from './problems';
import { REFUSAL_REASONS } from './refusals';

/** The most words an English message may have. */
const MOST_WORDS = 25;

/**
 * Its words: what white space separates. A placeholder ("{a}") is one, as
 * is a sign standing alone ("▸"), though a name put in its place may be more.
 */
function words(text: string): number {
  return text.split(/\s+/).filter(Boolean).length;
}

/** The messages over `MOST_WORDS`, by name, with their counts: none, when all are within it. */
function overLong(messages: Readonly<Record<string, string>>, allowed: ReadonlySet<string> = new Set()): Record<string, number> {
  return Object.fromEntries(
    Object.entries(messages)
      .filter(([name, text]) => !allowed.has(name) && words(text) > MOST_WORDS)
      .map(([name, text]) => [name, words(text)]),
  );
}

/**
 * The interface's words for a refusal or a problem: a code's own (AF-EDIT-*,
 * AF-EXPORT-*, AF-SAVE-*, …), and those that word a code another way, as a
 * review's refusals, an unavailable item's reason and the away elements a
 * removal is refused for.
 */
const REFUSAL_KEY = /^(AF|SACM)-|^reviewRefused|^menuReason|^citedByAway|^publicCitedByAway|^editRefused$|^notOpened$/;

const refusalMessages = Object.fromEntries(
  (Object.keys(MESSAGES.en) as MessageKey[]).filter((key) => REFUSAL_KEY.test(key)).map((key) => [key, MESSAGES.en[key]]),
);

describe('the length of problem and refusal messages (U8, UT11)', () => {
  it('counts the words a reader sees', () => {
    expect(words('Nothing changed.')).toBe(2);
    expect(words('  {a} is  public. ')).toBe(3);
    expect(words('Use File ▸ Save As…')).toBe(5);
  });

  it('finds the refusals among the messages, of each kind', () => {
    for (const key of ['AF-EDIT-017', 'AF-EXPORT-007', 'AF-SAVE-004', 'AF-TERM-001', 'AF-EVID-001', 'reviewRefusedNode', 'menuReasonLine', 'citedByAwayNamed']) {
      expect(refusalMessages, key).toHaveProperty(key);
    }
    expect(refusalMessages).not.toHaveProperty('problems');
  });

  it('says every problem in at most 25 words in English', () => {
    expect(overLong(PROBLEM_WORDS.en)).toEqual({});
  });

  it('says every problem row’s toggletip in at most 25 words in English', () => {
    expect(overLong(PROBLEM_TIPS.en)).toEqual({});
  });

  it('says every refusal in at most 25 words in English', () => {
    expect(overLong(refusalMessages)).toEqual({});
    expect(overLong(REFUSAL_REASONS.en)).toEqual({});
  });

  it('has a toggletip in Japanese for each in English, and none other', () => {
    expect(Object.keys(PROBLEM_TIPS.ja).sort()).toEqual(Object.keys(PROBLEM_TIPS.en).sort());
  });

  it('keeps the standard’s clause out of the problem’s words: it is in the row’s toggletip', () => {
    for (const language of ['en', 'ja'] as const) {
      for (const [code, text] of Object.entries(PROBLEM_WORDS[language])) {
        expect(text, `${code} ${language}`).not.toMatch(/GSN (v3 )?(Table |表 )?\d+:\d/);
      }
    }
  });
});
