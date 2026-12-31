import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { FindFilters, FindLists, FindGroupKind, FindHit, Found } from '../core/Core';
import { FIRST, Finder, hitsShown, MORE, NO_FILTERS, placeOf, REST, SLOW } from './finder';
import { keepPlace, takePlace } from './places';

const hit = (id: string): FindHit => ({ id, kind: 'goal', identifier: id, name: null, nameLanguage: null, module: null, pattern: null, on: [], within: null, point: null, standing: null, parents: [], moreParents: 0, excerpt: null, lacks: [], through: [], connected: [] });

/** An answer whose groups hold `count` results each, of which at most `limit` are given. */
const lists: FindLists = { kinds: [], states: [], modules: [], languages: [], under: [] };

const found = (groups: Partial<Record<FindGroupKind, number>>, limit: number): Found => ({
  revision: 1,
  reviewRevision: 0,
  tooLong: false,
  longest: 300,
  nowhere: [],
  unfiltered: [],
  drawn: { whole: [], part: [] },
  lists,
  gone: [],
  looked: [{ what: 'elements', count: 9 }],
  notSearched: [],
  groups: Object.entries(groups).map(([kind, count]) => ({
    kind: kind as FindGroupKind,
    count,
    hits: Array.from({ length: Math.min(count, limit) }, (_, at) => hit(`${kind}${at + 1}`)),
  })),
});

/** A core whose answers are given by hand, in the order asked. */
function slowCore() {
  const asked: { typed: string; limit: number; answer: (found: Found | null) => void; fail: () => void }[] = [];
  const ask = vi.fn((typed: string, limit: number) => new Promise<Found | null>((answer, reject) => asked.push({ typed, limit, answer, fail: () => reject(new Error('no')) })));
  return { ask, asked };
}

const settle = () => vi.advanceTimersByTimeAsync(0);

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

it('looks once the keys rest, and only for the last text', async () => {
  const { ask } = slowCore();
  const finder = new Finder(ask);
  finder.search('s');
  await vi.advanceTimersByTimeAsync(REST - 20);
  finder.search('se');
  await vi.advanceTimersByTimeAsync(REST - 20);
  expect(ask).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(20);
  expect(ask.mock.calls).toEqual([['se', FIRST, NO_FILTERS]]);
});

it('has one search with the core at a time, and skips the texts between', async () => {
  const { ask, asked } = slowCore();
  const finder = new Finder(ask);
  for (const typed of ['a', 'ab', 'abc']) {
    finder.search(typed);
    await vi.advanceTimersByTimeAsync(REST);
  }
  expect(asked.map((each) => each.typed)).toEqual(['a']);
  asked[0]!.answer(found({ allWords: 1 }, FIRST));
  await settle();
  expect(asked.map((each) => each.typed)).toEqual(['a', 'abc']);
  asked[1]!.answer(found({ allWords: 2 }, FIRST));
  await settle();
  expect(finder.state.answer?.typed).toBe('abc');
});

it('opens the first result of the text now typed, never of an older answer', async () => {
  const { ask, asked } = slowCore();
  const finder = new Finder(ask);
  finder.search('G');
  await vi.advanceTimersByTimeAsync(REST);
  finder.search('G4');
  const first = finder.first();
  asked[0]!.answer(found({ allWords: 3 }, FIRST));
  await settle();
  asked[1]!.answer(found({ identifier: 1 }, FIRST));
  expect((await first)?.id).toBe('identifier1');
});

it('opens nothing when another text was typed meanwhile', async () => {
  const { ask, asked } = slowCore();
  const finder = new Finder(ask);
  finder.search('G4');
  const first = finder.first();
  finder.type('G45');
  asked[0]!.answer(found({ identifier: 1 }, FIRST));
  expect(await first).toBeNull();
});

it('keeps what is shown until the case changed is answered, and the result opened', async () => {
  const { ask, asked } = slowCore();
  const finder = new Finder(ask);
  finder.search('a');
  await vi.advanceTimersByTimeAsync(REST);
  asked[0]!.answer(found({ allWords: 2 }, FIRST));
  await settle();
  finder.open(hit('allWords2'));
  finder.again();
  expect(hitsShown(finder.state)).toHaveLength(2);
  asked[1]!.answer(found({ allWords: 3 }, FIRST));
  await settle();
  expect(hitsShown(finder.state)).toHaveLength(3);
  expect(finder.state.opened).toBe('allWords2');
});

it('goes on from where the result opened was when that is a result no more', async () => {
  const { ask, asked } = slowCore();
  const finder = new Finder(ask);
  finder.search('a');
  await vi.advanceTimersByTimeAsync(REST);
  const three = found({ allWords: 3 }, FIRST);
  asked[0]!.answer(three);
  await settle();
  finder.open(hitsShown(finder.state)[1]!);
  finder.again();
  const without = { ...three, groups: three.groups.map((group) => ({ ...group, count: 2, hits: group.hits.filter((_, at) => at !== 1) })) };
  asked[1]!.answer(without);
  await settle();
  const next = await finder.step(1);
  expect(next).toMatchObject({ hit: { id: 'allWords3' }, place: 2 });
});

it('keeps a problem opened as it moves in a new list', async () => {
  const { ask, asked } = slowCore();
  const finder = new Finder(ask);
  finder.search('a');
  await vi.advanceTimersByTimeAsync(REST);
  const problem = (id: string, on: string): FindHit => ({ ...hit(id), kind: 'problem', identifier: 'AF-1', on: [{ id: on, identifier: on }] });
  const of = (revision: number, hits: FindHit[]) => ({ ...found({}, FIRST), revision, groups: [{ kind: 'allWords' as const, count: hits.length, hits }] });
  asked[0]!.answer(of(1, [problem('0', 'g1'), problem('1', 'g2')]));
  await settle();
  finder.open(hitsShown(finder.state)[1]!);
  finder.again();
  asked[1]!.answer(of(2, [problem('0', 'g2')]));
  await settle();
  expect(finder.state.opened).toBe('problem:0');
});

it('drops an answer of a case closed since, and of a text emptied since', async () => {
  const { ask, asked } = slowCore();
  const finder = new Finder(ask);
  finder.search('a');
  await vi.advanceTimersByTimeAsync(REST);
  finder.reset();
  asked[0]!.answer(found({ allWords: 2 }, FIRST));
  await settle();
  expect(finder.state.answer).toBeNull();
  finder.search('b');
  await vi.advanceTimersByTimeAsync(REST);
  finder.search('');
  asked[1]!.answer(found({ allWords: 2 }, FIRST));
  await settle();
  expect(finder.state.answer).toBeNull();
});

it('says a search failed, and never that nothing was found', async () => {
  const { ask, asked } = slowCore();
  const finder = new Finder(ask);
  finder.search('a');
  await vi.advanceTimersByTimeAsync(REST + SLOW);
  expect(finder.state.slow).toBe(true);
  asked[0]!.fail();
  await settle();
  expect(finder.state).toMatchObject({ failed: true, slow: false, answer: null });
});

it('steps over the groups, shows more where a group has more, and stops at both ends', async () => {
  const finder = new Finder(async (_, limit) => found({ identifier: 1, allWords: FIRST + 1, someWords: 1 }, limit));
  finder.search('a');
  await vi.advanceTimersByTimeAsync(REST);
  const step = async (by: 1 | -1) => {
    const next = await finder.step(by);
    if (next !== null && typeof next === 'object') finder.open(next.hit);
    return typeof next === 'object' && next !== null ? `${next.hit.id} ${next.place}/${next.of}` : next;
  };
  expect(await step(1)).toBe(`identifier1 1/${FIRST + 3}`);
  expect(await step(-1)).toBe('first');
  finder.open(hit(`allWords${FIRST}`));
  expect(await step(1)).toBe(`allWords${FIRST + 1} ${FIRST + 2}/${FIRST + 3}`);
  expect(finder.state.shown).toEqual({ allWords: FIRST + MORE });
  expect(await step(1)).toBe(`someWords1 ${FIRST + 3}/${FIRST + 3}`);
  expect(await step(1)).toBe('last');
  expect(await step(-1)).toBe(`allWords${FIRST + 1} ${FIRST + 2}/${FIRST + 3}`);
  expect(placeOf(finder.state, 'gone')).toBe(0);
});

it('goes back to the places the user chose, and not to the results between', () => {
  const same = (a: string, b: string) => a === b;
  let places = keepPlace<string>([], 'A', null, same);
  places = keepPlace(places, 'result 1', 'result 1', same);
  expect(places).toEqual(['A']);
  places = keepPlace(places, 'its parent', 'result 2', same);
  expect(places).toEqual(['A', 'its parent']);
  expect(takePlace(places, () => true)).toEqual({ place: 'its parent', left: ['A'] });
  expect(takePlace(places, (place) => place === 'A')).toEqual({ place: 'A', left: [] });
  expect(takePlace(places, () => false)).toBeNull();
  for (let at = 0; at < 30; at += 1) places = keepPlace(places, `p${at}`, null, same);
  expect(places).toHaveLength(20);
});

it('looks for nothing an input method is still at, though the case changes', async () => {
  const { ask } = slowCore();
  const finder = new Finder(ask);
  finder.type('こしょう');
  finder.again();
  await vi.advanceTimersByTimeAsync(REST);
  expect(ask).not.toHaveBeenCalled();
  finder.search('故障');
  await vi.advanceTimersByTimeAsync(REST);
  expect(ask).toHaveBeenCalledTimes(1);
});

describe('filters', () => {
  const goals: FindFilters = { ...NO_FILTERS, kinds: ['goal'] };

  it('are looked for at once, with no text too, and kept as the field is emptied', async () => {
    const { ask, asked } = slowCore();
    const finder = new Finder(ask);
    finder.filter(goals);
    expect(ask.mock.calls).toEqual([['', FIRST, goals]]);
    asked[0]!.answer(found({ filtered: 2 }, FIRST));
    await settle();
    expect(hitsShown(finder.state)).toHaveLength(2);
    finder.search('a');
    await vi.advanceTimersByTimeAsync(REST);
    asked[1]!.answer(found({ allWords: 1 }, FIRST));
    await settle();
    finder.search('');
    await vi.advanceTimersByTimeAsync(REST);
    expect(ask.mock.calls.at(-1)).toEqual(['', FIRST, goals]);
    finder.reset();
    expect(finder.state.filters).toEqual(NO_FILTERS);
  });

  it('changed, leave no result opened, and an answer from before them is not theirs', async () => {
    const { ask, asked } = slowCore();
    const finder = new Finder(ask);
    finder.search('a');
    await vi.advanceTimersByTimeAsync(REST);
    asked[0]!.answer(found({ allWords: 3 }, FIRST));
    await settle();
    finder.open(hit('allWords2'));
    finder.filter(goals);
    const first = finder.first();
    asked[1]!.answer(found({ allWords: 1 }, FIRST));
    await settle();
    asked[2]?.answer(found({ allWords: 1 }, FIRST));
    expect((await first)?.id).toBe('allWords1');
    expect(finder.state.opened).toBeNull();
    expect(finder.state.answer?.filters).toBe(goals);
  });

  it('are offered with no search shown, and one removed from the case keeps its name', async () => {
    const { ask, asked } = slowCore();
    const finder = new Finder(ask);
    finder.offer();
    const under = [{ element: { id: 'g7', identifier: 'G7' }, count: 3 }];
    asked[0]!.answer({ ...found({}, FIRST), lists: { ...lists, under } });
    await settle();
    expect(finder.state).toMatchObject({ answer: null, lists: { under } });
    finder.filter({ ...NO_FILTERS, under: ['g7'] });
    asked[1]!.answer({ ...found({}, FIRST), gone: ['g7'] });
    await settle();
    expect(finder.state.names['g7']).toBe('G7');
  });
});
