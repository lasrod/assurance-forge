import { describe, expect, it } from 'vitest';

import type { FindGroup, Found } from '../core/Core';
import { translate } from '../i18n/messages';
import type { Say } from '../shared/nodeNames';
import { outcomeWords, scopeWords } from './FindPanel';
import { NO_FILTERS } from './finder';

const say = (language: 'en' | 'ja'): Say => (key, values) => translate(language, key, values);
const group = (kind: FindGroup['kind'], count: number): FindGroup => ({ kind, count, hits: [] });
const found = (change: Partial<Found>): Found => ({
  revision: 1,
  reviewRevision: 0,
  tooLong: false,
  longest: 300,
  groups: [],
  nowhere: [],
  unfiltered: [],
  drawn: { whole: [], part: [] },
  lists: { kinds: [], states: [], modules: [], languages: [], under: [] },
  gone: [],
  looked: [
    { what: 'elements', count: 55 },
    { what: 'terms', count: 1 },
  ],
  notSearched: ['uncited', 'problems'],
  ...change,
});

describe('what a search came to, in words', () => {
  it('counts every result, those not shown too', () => {
    expect(outcomeWords(found({ groups: [group('identifier', 1), group('allWords', 60)] }), say('en'), 'en')).toEqual(['61 results']);
    expect(outcomeWords(found({ groups: [group('identifier', 1)] }), say('en'), 'en')).toEqual(['1 result']);
  });

  it('says that none has all the words, or which word none has', () => {
    const groups = [group('someWords', 21)];
    expect(outcomeWords(found({ groups }), say('en'), 'en')).toEqual(['21 results', 'No result has all the words.']);
    expect(outcomeWords(found({ groups, nowhere: ['happens', 'quince'] }), say('en'), 'en')).toEqual(['21 results', 'Not found: happens, quince']);
    expect(outcomeWords(found({ groups, nowhere: ['林檎', '葡萄'] }), say('ja'), 'ja')[1]).toContain('林檎、葡萄');
  });

  it('never says the case does not have it: what was searched and what was not, as the core answers', () => {
    const none = found({ nowhere: ['xyzzy'] });
    expect(outcomeWords(none, say('en'), 'en')).toEqual(['No match']);
    expect(scopeWords(none, say('en'))).toEqual({ searched: ['55 elements', '1 term'], notSearched: ['Evidence nothing cites', 'Problems'] });
    expect(scopeWords(found({ notSearched: ['notDrawn'] }), say('en')).notSearched).toEqual(['Elements not on the diagram']);
  });

  it('says nothing of a text too long to search: its field does', () => {
    expect(outcomeWords(found({ tooLong: true }), say('en'), 'en')).toEqual([]);
  });

  it('says what the filters leave out, and that they do', () => {
    const goals = { ...NO_FILTERS, kinds: ['goal' as const] };
    const words = (change: Partial<Found>) => outcomeWords(found(change), say('en'), 'en', goals, { g7: 'G7' });
    const unfiltered = [
      { kind: 'allWords' as const, count: 2 },
      { kind: 'someWords' as const, count: 12 },
    ];
    expect(words({ groups: [group('someWords', 3)], unfiltered })).toEqual(['3 of 14 results', 'None with these filters has all the words.']);
    expect(words({ unfiltered: [{ kind: 'allWords', count: 1 }] })).toEqual(['No match with these filters', '1 result without them']);
    expect(words({ nowhere: ['xyzzy'] })).toEqual(['No match']);
    expect(words({ groups: [group('filtered', 5)] })).toEqual(['5 results']);
    expect(words({ gone: ['g7'] })).toEqual(['No match with these filters', 'G7 is no longer there.']);
  });
});
