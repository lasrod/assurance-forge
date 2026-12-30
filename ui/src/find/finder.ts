// The search of the Find panel (#1918), apart from what draws it: what is
// typed, the answer shown for it, and which result comes next. One search is
// with the core at a time, and only the latest text waits behind it, so a
// slow answer never comes after, or in place of, that of a later text.

import type { FindFilters, FindLists, Found, FindGroupKind, FindHit } from '../core/Core';
import { keyOf } from './results';

/** How long after the last key a search is made, and until it is said to be on its way. */
export const REST = 120;
export const SLOW = 300;

/** How many results of a group are shown at first, and how many more at a time. */
export const FIRST = 50;
export const MORE = 200;

/** The lists of filters, in the order they are offered. */
export const LISTS = ['kinds', 'states', 'modules', 'languages', 'under'] as const;
export type FilterList = (typeof LISTS)[number];

export const NO_FILTERS: FindFilters = { kinds: [], states: [], modules: [], languages: [], under: [] };

export function filterCount(filters: FindFilters): number {
  return LISTS.reduce((sum, list) => sum + filters[list].length, 0);
}

export interface FindState {
  /** The text in the field. */
  typed: string;
  filters: FindFilters;
  /** What the filters may be set to, once asked for or once a search was answered. */
  lists: FindLists | null;
  /** The identifier last seen of each module and element a filter may name: one removed since keeps it. */
  names: Readonly<Record<string, string>>;
  /** The last answer and what it is of, kept until the next: null with nothing looked for. */
  answer: { typed: string; filters: FindFilters; found: Found } | null;
  /** The last search failed: the answer shown is of none. */
  failed: boolean;
  /** A search is taking long enough to say so. */
  slow: boolean;
  /** The result opened last, by its key (`keyOf`). */
  opened: string | null;
  /** How many results of each group are shown, where more than {@link FIRST} are. */
  shown: Partial<Record<FindGroupKind, number>>;
}

const NOTHING: FindState = { typed: '', filters: NO_FILTERS, lists: null, names: {}, answer: null, failed: false, slow: false, opened: null, shown: {} };

/** Whether there is something to look for: words, or filters alone. */
const isAsked = (state: FindState) => state.typed.trim() !== '' || filterCount(state.filters) > 0;

/** Whether the answer is of what is asked now. */
const isAnswered = (state: FindState) => state.answer !== null && state.answer.typed === state.typed && state.answer.filters === state.filters;

/** How many of a group's results `state` shows. */
export function shownOf(state: FindState, kind: FindGroupKind): number {
  return state.shown[kind] ?? FIRST;
}

/** The results shown, in their order, over all the groups. */
export function hitsShown(state: FindState): FindHit[] {
  return (state.answer?.found.groups ?? []).flatMap((group) => group.hits.slice(0, shownOf(state, group.kind)));
}

/** The result opened last, while it is one. */
export function hitOpened(state: FindState): FindHit | null {
  if (state.opened === null) return null;
  return hitsShown(state).find((hit) => keyOf(hit) === state.opened) ?? null;
}

/** How many results there are, shown or not. */
export function hitCount(found: Found): number {
  return found.groups.reduce((sum, group) => sum + group.count, 0);
}

export type Step = { hit: FindHit; place: number; of: number } | 'first' | 'last' | null;

export class Finder {
  state: FindState = NOTHING;
  private listeners = new Set<() => void>();
  private rest: ReturnType<typeof setTimeout> | undefined;
  private slow: ReturnType<typeof setTimeout> | undefined;
  /** The search with the core now, if one is. */
  private asking: Promise<void> | null = null;
  /** The state changed since that search was sent: another follows it. */
  private stale = false;
  /** The field's text may be looked for: not one an input method is still at. */
  private isReady = true;
  /** Where the result opened last was, of one that is a result no more: what followed it is there now. */
  private gap: number | null = null;
  /** Bumped when the case is another one: what was asked of the last is dropped. */
  private of = 0;

  constructor(private readonly ask: (typed: string, limit: number, filters: FindFilters) => Promise<Found | null>) {}

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  /** The text in the field changed; nothing is looked for yet. */
  type(typed: string): void {
    this.isReady = false;
    this.set({ typed });
  }

  /** The field's text is ready to look for (an input method is done with it): once the keys rest. */
  search(typed: string): void {
    this.isReady = true;
    this.set({ typed });
    clearTimeout(this.rest);
    if (!isAsked(this.state)) {
      this.stop();
      this.set({ answer: null, failed: false, slow: false, opened: null, shown: {} });
      return;
    }
    this.rest = setTimeout(() => void this.run(), REST);
  }

  /** The filters changed: looked for at once. */
  filter(filters: FindFilters): void {
    clearTimeout(this.rest);
    this.set({ filters });
    if (!isAsked(this.state)) this.set({ answer: null, failed: false, opened: null, shown: {} });
    // Nothing to look for, and the counts are other ones.
    void this.run();
  }

  /** The filters are about to be chosen from: what they may be, and how many each gives, as things are now. */
  offer(): void {
    void this.run();
  }

  /** The case changed: the same is looked for again, what is shown staying until then. */
  again(): void {
    if (this.isReady && isAsked(this.state)) void this.run();
  }

  /** Another case is open, or none. */
  reset(): void {
    this.of += 1;
    this.stop();
    this.set(NOTHING);
  }

  /**
   * The first result of the text in the field now, once it is answered: null
   * when there is none, or when another text was typed meanwhile.
   */
  async first(): Promise<FindHit | null> {
    const { typed, filters } = this.state;
    const of = this.of;
    if (!isAsked(this.state)) return null;
    clearTimeout(this.rest);
    this.rest = undefined;
    if (!isAnswered(this.state) || this.asking !== null) await this.run();
    if (of !== this.of || this.state.typed !== typed || this.state.filters !== filters || !isAnswered(this.state)) return null;
    return hitsShown(this.state)[0] ?? null;
  }

  /** A result was opened. */
  open(hit: FindHit): void {
    this.gap = null;
    this.set({ opened: keyOf(hit) });
  }

  /** More of a group's results. */
  async more(kind: FindGroupKind): Promise<void> {
    this.set({ shown: { ...this.state.shown, [kind]: shownOf(this.state, kind) + MORE } });
    await this.run();
  }

  /**
   * The result after the one opened last, or before it: the first when none
   * was, and what followed it when it is a result no more. At either end it stops and says so, for
   * going round would hide that all were seen (the plan, step 3).
   */
  async step(by: 1 | -1): Promise<Step> {
    const { answer, opened } = this.state;
    if (answer === null) return null;
    let hits = hitsShown(this.state);
    const of = hitCount(answer.found);
    if (hits.length === 0) return null;
    const at = hits.findIndex((hit) => keyOf(hit) === opened);
    const wanted = at !== -1 ? at + by : this.gap === null ? 0 : by === 1 ? this.gap : this.gap - 1;
    if (wanted < 0) return 'first';
    // The next one is one not shown yet: the group that ends here has more.
    const group = answer.found.groups.find((each) => each.hits.slice(0, shownOf(this.state, each.kind)).at(-1) === hits[at]);
    if (by === 1 && at !== -1 && group && group.count > shownOf(this.state, group.kind)) {
      await this.more(group.kind);
      if (this.state.answer?.typed !== answer.typed || this.state.answer.filters !== answer.filters) return null;
      hits = hitsShown(this.state);
    }
    const hit = hits[wanted];
    return hit ? { hit, place: placeOf(this.state, keyOf(hit)), of } : 'last';
  }

  private stop(): void {
    clearTimeout(this.rest);
    clearTimeout(this.slow);
    this.rest = undefined;
    this.stale = false;
  }

  /** Looks for what is typed now, after the search with the core now. */
  private run(): Promise<void> {
    this.stale = true;
    this.asking ??= this.loop().finally(() => {
      this.asking = null;
    });
    return this.asking;
  }

  private async loop(): Promise<void> {
    while (this.stale) {
      this.stale = false;
      const { typed, filters } = this.state;
      const of = this.of;
      const limit = Math.max(FIRST, ...Object.values(this.state.shown));
      clearTimeout(this.slow);
      this.slow = setTimeout(() => this.set({ slow: true }), SLOW);
      let found: Found | null = null;
      let failed = false;
      try {
        found = await this.ask(typed, limit, filters);
      } catch {
        failed = true;
      }
      clearTimeout(this.slow);
      // Of a case closed since.
      if (of !== this.of) {
        this.set({ slow: false });
        continue;
      }
      if (found !== null) this.set({ lists: found.lists, names: namesIn(found.lists, this.state.names) });
      // Of a text emptied since, or of the lists alone.
      if (!isAsked(this.state) || (typed.trim() === '' && filterCount(filters) === 0)) {
        this.set({ slow: false });
        continue;
      }
      // A problem is known by its place in the list, which an edit makes anew.
      const isOther = this.state.answer?.typed !== typed || this.state.answer.filters !== filters;
      const was = hitsShown(this.state).findIndex((hit) => keyOf(hit) === this.state.opened);
      const last = hitsShown(this.state)[was];
      const now = found?.groups.flatMap((group) => group.hits) ?? [];
      const isMoved = last?.kind === 'problem' && found?.revision !== this.state.answer?.found.revision;
      const same = last && now.find((hit) => (isMoved ? isSameProblem(hit, last) : keyOf(hit) === keyOf(last)));
      if (isOther) this.gap = null;
      else if (last && !same) this.gap = was;
      this.set({
        answer: found === null ? null : { typed, filters, found },
        failed,
        slow: false,
        // Another search starts at its first results, with none opened.
        ...(isOther ? { opened: null, shown: {} } : isMoved ? { opened: same ? keyOf(same) : null } : {}),
      });
    }
  }

  private set(change: Partial<FindState>): void {
    this.state = { ...this.state, ...change };
    for (const listener of this.listeners) listener();
  }
}

/** Whether two problems of different lists are one: the same words of the same elements. */
function isSameProblem(one: FindHit, other: FindHit): boolean {
  const told = (hit: FindHit) => JSON.stringify([hit.kind, hit.identifier, hit.on.map((each) => each.id), hit.excerpt?.pieces.map((piece) => piece.text).join('')]);
  return told(one) === told(other);
}

function namesIn(lists: FindLists, before: Readonly<Record<string, string>>): Readonly<Record<string, string>> {
  const names = { ...before };
  for (const { module } of lists.modules) names[module.id] = module.identifier;
  for (const { element } of lists.under) names[element.id] = element.identifier;
  return names;
}

/** Where the result with this key is among all there are, from 1: those not shown of the groups before it counted. */
export function placeOf(state: FindState, key: string): number {
  let before = 0;
  for (const group of state.answer?.found.groups ?? []) {
    const at = group.hits.findIndex((hit) => keyOf(hit) === key);
    if (at !== -1) return before + at + 1;
    before += group.count;
  }
  return 0;
}
