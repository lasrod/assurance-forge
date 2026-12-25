// What holds of every view of the centre: an id of its own, and words that
// keep the rules of the interface's.

import { describe, expect, it } from 'vitest';
import { MESSAGES } from './i18n/messages';
import { countsNotNamed, countsWithNoSingular, overLong, singularsAmiss } from './i18n/wordRules';
import { views } from './views';

/** The views' texts whose `{count}` is followed by a word with no singular, each with why (plurals.test.ts). */
const NO_SINGULAR: Readonly<Record<string, string>> = {
  changesDecided: '"1 of 1 decided": nothing agrees with the count.',
  changesSuggestedCount: '"1 suggested by an agent": nothing agrees with the count.',
  overviewIncompleteCount: 'No noun follows the count: "1 incomplete", as the rest of the overview\'s.',
  overviewReviewed: '"0 of 1 reviewed": nothing agrees with the count.',
  overviewPartlyCount: 'No noun follows the count.',
  overviewNeverCount: 'No noun follows the count.',
  overviewChangedCount: 'No noun follows the count.',
};

it('gives each view an id of its own, which is not the diagram’s', () => {
  const ids = views.map((view) => view.id);
  expect(new Set([...ids, 'diagram']).size).toBe(ids.length + 1);
});

it('lists only texts that count and have no singular', () => {
  const all: Record<string, string> = Object.assign({}, ...views.map((view) => view.words.en));
  expect(countsWithNoSingular(all, {}).sort()).toEqual(Object.keys(NO_SINGULAR).sort());
});

describe.each(views.map((view) => [view.id, view.words] as const))('the words of %s', (_, { en, ja }) => {
  it('are in both languages, singulars in English alone', () => {
    expect(Object.keys(ja).sort()).toEqual(
      Object.keys(en)
        .filter((key) => !key.endsWith('One'))
        .sort(),
    );
  });

  it('are none of the interface’s own, which would not be said', () => {
    expect(Object.keys(en).filter((key) => Object.prototype.hasOwnProperty.call(MESSAGES.en, key))).toEqual([]);
  });

  it('are at most 25 words long, and agree with their counts', () => {
    expect(overLong(en)).toEqual({});
    expect(singularsAmiss(en)).toEqual([]);
    expect(countsWithNoSingular(en, NO_SINGULAR)).toEqual([]);
    expect(countsNotNamed(en)).toEqual([]);
  });
});

const entries = views.flatMap((view) => (view.entries ?? []).map((entry) => [`${view.id}-${entry.action}`, entry.words] as const));

it('gives each menu entry an action of its own in its view', () => {
  expect(new Set(entries.map(([id]) => id)).size).toBe(entries.length);
});

it.each(entries)('words the menu entry %s in at most 25 words', (_, { en }) => {
  expect(overLong(en)).toEqual({});
});
