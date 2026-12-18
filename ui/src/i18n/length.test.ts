// The length of what the interface says (UT11 of docs/roadmap/ui-text.md).
// Every English message is at most 25 words, unless it is content listed
// below with the reason it is longer: a sentence that stands on screen grows
// one change at a time, and this holds the line as the meanings test does
// for codes. U8 held the problem and refusal messages and the problem rows'
// toggletips to it, with no exception; U9 widened it to every message.

import { describe, expect, it } from 'vitest';
import { MESSAGES, type MessageKey } from './messages';
import { PROBLEM_KINDS } from './problemKinds';
import { PROBLEM_TIPS, PROBLEM_WORDS } from './problems';
import { REFUSAL_REASONS } from './refusals';

/** The most words an English message may have. */
const MOST_WORDS = 25;

/**
 * The messages longer than `MOST_WORDS`, each with why: content, not words
 * of the interface about itself. A problem, a refusal or a case's own text
 * may be one; a sentence that explains the interface is never one.
 */
const CONTENT: Readonly<Record<string, string>> = {
  exportSvgNotice:
    'Written into an exported SVG beside the fonts’ licence, never shown: it says the faces are renamed subsets, as the licence asks of a modified version, and matches af-export’s NOTICE.',
};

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

/** Every English text the interface shows or writes, by table and name. */
const TABLES: Readonly<Record<string, Readonly<Record<string, string>>>> = {
  MESSAGES: MESSAGES.en,
  PROBLEM_WORDS: PROBLEM_WORDS.en,
  PROBLEM_TIPS: PROBLEM_TIPS.en,
  PROBLEM_KINDS: PROBLEM_KINDS.en,
  REFUSAL_REASONS: REFUSAL_REASONS.en,
};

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

describe('the length of every English message (U9, UT11)', () => {
  it('counts the words a reader sees', () => {
    expect(words('Nothing changed.')).toBe(2);
    expect(words('  {a} is  public. ')).toBe(3);
    expect(words('Use File ▸ Save As…')).toBe(5);
  });

  it('says every message in at most 25 words, but the content listed', () => {
    const allowed = new Set(Object.keys(CONTENT));
    for (const [table, messages] of Object.entries(TABLES)) {
      expect(overLong(messages, allowed), table).toEqual({});
    }
  });

  it('lists only messages that are over 25 words, each once and with its reason', () => {
    for (const [name, reason] of Object.entries(CONTENT)) {
      const held = Object.values(TABLES).filter((messages) => Object.prototype.hasOwnProperty.call(messages, name));
      expect(held, name).toHaveLength(1);
      expect(words(held[0][name]), name).toBeGreaterThan(MOST_WORDS);
      expect(reason.trim(), name).not.toBe('');
    }
  });

  it('finds a message over 25 words, by name', () => {
    const long = Array.from({ length: 26 }, () => 'word').join(' ');
    expect(overLong({ short: 'Nothing changed.', long })).toEqual({ long: 26 });
    expect(overLong({ long }, new Set(['long']))).toEqual({});
  });
});

describe('the length of problem and refusal messages (U8, UT11)', () => {
  it('finds the refusals among the messages, of each kind', () => {
    for (const key of ['AF-EDIT-017', 'AF-EXPORT-007', 'AF-SAVE-004', 'AF-TERM-001', 'AF-EVID-001', 'reviewRefusedNode', 'menuReasonLine', 'citedByAwayNamed']) {
      expect(refusalMessages, key).toHaveProperty(key);
    }
    expect(refusalMessages).not.toHaveProperty('problems');
  });

  // Content, but held to 25 words with no exception since U8: the list
  // above is for none of them.
  it('says every problem, its row’s toggletip and every refusal in at most 25 words in English', () => {
    expect(overLong(PROBLEM_WORDS.en)).toEqual({});
    expect(overLong(PROBLEM_TIPS.en)).toEqual({});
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
