// The search of the Find panel (#1918), apart from what draws it: what is
// typed, the answer shown for it, and which result comes next. One search is
// with the core at a time, and only the latest text waits behind it, so a
// slow answer never comes after, or in place of, that of a later text.

import type { Found, FindGroupKind, FindHit } from '../core/Core';

/** How long after the last key a search is made, and until it is said to be on its way. */
export const REST = 120;
export const SLOW = 300;

/** How many results of a group are shown at first, and how many more at a time. */
export const FIRST = 50;
export const MORE = 200;

export interface FindState {
  /** The text in the field. */
  typed: string;
  /** The last answer and the text it is of, kept until the next: null with nothing looked for. */
  answer: { typed: string; found: Found } | null;
  /** The last search failed: the answer shown is of none. */
  failed: boolean;
  /** A search is taking long enough to say so. */
  slow: boolean;
  /** The result opened last, by its SACM id. */
  opened: string | null;
  /** How many results of each group are shown, where more than {@link FIRST} are. */
  shown: Partial<Record<FindGroupKind, number>>;
}

const NOTHING: FindState = { typed: '', answer: null, failed: false, slow: false, opened: null, shown: {} };

/** How many of a group's results `state` shows. */
export function shownOf(state: FindState, kind: FindGroupKind): number {
  return state.shown[kind] ?? FIRST;
}

/** The results shown, in their order, over all the groups. */
export function hitsShown(state: FindState): FindHit[] {
  return (state.answer?.found.groups ?? []).flatMap((group) => group.hits.slice(0, shownOf(state, group.kind)));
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
  /** Bumped when the case is another one: what was asked of the last is dropped. */
  private of = 0;

  constructor(private readonly ask: (typed: string, limit: number) => Promise<Found | null>) {}

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  /** The text in the field changed; nothing is looked for yet. */
  type(typed: string): void {
    this.set({ typed });
  }

  /** The field's text is ready to look for (an input method is done with it): once the keys rest. */
  search(typed: string): void {
    this.set({ typed });
    clearTimeout(this.rest);
    if (typed.trim() === '') {
      this.stop();
      this.set({ answer: null, failed: false, slow: false, opened: null, shown: {} });
      return;
    }
    this.rest = setTimeout(() => void this.run(), REST);
  }

  /** The case changed: the same is looked for again, what is shown staying until then. */
  again(): void {
    if (this.state.typed.trim() !== '') void this.run();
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
    const { typed } = this.state;
    const of = this.of;
    if (typed.trim() === '') return null;
    clearTimeout(this.rest);
    this.rest = undefined;
    if (this.state.answer?.typed !== typed || this.asking !== null) await this.run();
    if (of !== this.of || this.state.typed !== typed || this.state.answer?.typed !== typed) return null;
    return hitsShown(this.state)[0] ?? null;
  }

  /** A result was opened. */
  open(id: string): void {
    this.set({ opened: id });
  }

  /** More of a group's results. */
  async more(kind: FindGroupKind): Promise<void> {
    this.set({ shown: { ...this.state.shown, [kind]: shownOf(this.state, kind) + MORE } });
    await this.run();
  }

  /**
   * The result after the one opened last, or before it: the first when none
   * was, or it is a result no more. At either end it stops and says so, for
   * going round would hide that all were seen (the plan, step 3).
   */
  async step(by: 1 | -1): Promise<Step> {
    const { answer, opened } = this.state;
    if (answer === null) return null;
    let hits = hitsShown(this.state);
    const of = hitCount(answer.found);
    if (hits.length === 0) return null;
    const at = hits.findIndex((hit) => hit.id === opened);
    const wanted = at === -1 ? 0 : at + by;
    if (wanted < 0) return 'first';
    // The next one is one not shown yet: the group that ends here has more.
    const group = answer.found.groups.find((each) => each.hits.slice(0, shownOf(this.state, each.kind)).at(-1)?.id === hits[at]?.id);
    if (by === 1 && at !== -1 && group && group.count > shownOf(this.state, group.kind)) {
      await this.more(group.kind);
      if (this.state.answer?.typed !== answer.typed) return null;
      hits = hitsShown(this.state);
    }
    const hit = hits[wanted];
    return hit ? { hit, place: placeOf(this.state, hit.id), of } : 'last';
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
      const { typed } = this.state;
      const of = this.of;
      const limit = Math.max(FIRST, ...Object.values(this.state.shown));
      clearTimeout(this.slow);
      this.slow = setTimeout(() => this.set({ slow: true }), SLOW);
      let found: Found | null = null;
      let failed = false;
      try {
        found = await this.ask(typed, limit);
      } catch {
        failed = true;
      }
      clearTimeout(this.slow);
      // Of a case closed since, or of a text emptied since.
      if (of !== this.of || this.state.typed.trim() === '') {
        this.set({ slow: false });
        continue;
      }
      const isOther = this.state.answer?.typed !== typed;
      this.set({
        answer: found === null ? null : { typed, found },
        failed,
        slow: false,
        // Another search starts at its first results, with none opened.
        ...(isOther ? { opened: null, shown: {} } : {}),
      });
    }
  }

  private set(change: Partial<FindState>): void {
    this.state = { ...this.state, ...change };
    for (const listener of this.listeners) listener();
  }
}

/** Where the result `id` is among all there are, from 1: those not shown of the groups before it counted. */
export function placeOf(state: FindState, id: string): number {
  let before = 0;
  for (const group of state.answer?.found.groups ?? []) {
    const at = group.hits.findIndex((hit) => hit.id === id);
    if (at !== -1) return before + at + 1;
    before += group.count;
  }
  return 0;
}
