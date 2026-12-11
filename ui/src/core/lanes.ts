// The two lanes in front of the core (decision RS5 (b) of
// docs/roadmap/responsiveness.md, P6). The page schedules them, the same
// code in both shells: the browser's worker and the desktop's commands'
// thread each run what they are sent one at a time, in the order sent (P5,
// P4), and only the page knows which call is the user's, which a derived
// answer, and which revision is on screen.
//
// The first lane holds every call but the derived reads: the user's
// commands and the answers they wait for (the diagram, the outline, the
// history, the element added, the menus, Save). Each is sent at once, so
// they reach the core in the order the page made them.
//
// The second lane holds the derived reads: the problem list, the registers,
// the glossary, the term uses, the proposal open and the review, and the
// open proposals made again after a change of the case, one a call (RS6,
// P8): each is derived from the revision, and none is waited for. One is
// sent at a time, and only while nothing of the first lane is on its way,
// so an edit waits at most for the one derived read already sent. A read
// asked at a revision is dropped, never sent, once another revision is on
// screen or its asker no longer wants it: the page asks again for the
// revision it shows.
//
// The pattern library's summaries (TP9) go in the second lane too, one file
// a call: each is read for a panel no one waits on, so a whole folder never
// holds the user's commands, and derived reads take their turns between
// them. The library's listing and its files' texts go in neither lane: they
// read folders or the browser's own store, never the core, and a slow drive
// must hold nothing of it.

import type { Core } from './Core';

/** The reads derived from a revision, which wait for the user's commands and their answers. */
export const DERIVED = ['problems', 'evidence', 'cse', 'glossary', 'termUses', 'proposing', 'review', 'rebaseNext'] as const;
export type Derived = (typeof DERIVED)[number];

/** What a derived read answers when it was dropped: another revision came before it was sent. */
export const DROPPED: unique symbol = Symbol('dropped');
export type Dropped = typeof DROPPED;

/** The answer of the derived read `K`. */
export type DerivedAnswer<K extends Derived> = Awaited<ReturnType<Core[K]>>;

export interface Lanes {
  /**
   * The derived read `method`, asked at `revision`: sent in the second lane
   * once nothing of the first is on its way, and only if `revision` is
   * still the one on screen and `wanted` still holds then. Otherwise it is
   * never sent, and answers {@link DROPPED}.
   */
  derived<K extends Derived>(method: K, revision: number, wanted?: () => boolean): Promise<DerivedAnswer<K> | Dropped>;
}

/** A core whose calls go through the two lanes. */
export type Laned = Core & Lanes;

/** What the lanes are told of each call as it is sent: its name and its lane (the browser tests read them). */
export type Sent = (method: string, lane: 'first' | 'second') => void;

/** Calls with their arguments that go in the second lane as derived reads do, never dropped. */
const SECOND: ReadonlySet<string> = new Set(['patternSummary']);

/** The objects of `Core` whose methods are calls too, each in the first lane. */
const NESTED: ReadonlySet<PropertyKey> = new Set(['recent', 'library', 'recovery', 'handedOver', 'agents', 'reviewBeside', 'closeGuard']);

/**
 * Calls in neither lane: no one waits for them, and they keep nothing of
 * the core's (a file kept in the browser's recent files, written on the
 * page, a no-op on the desktop); an open's phases heard, and its Cancel,
 * which must not wait for the open it cancels (RS8).
 */
const ASIDE: ReadonlySet<string> = new Set(['recent.remember', 'onOpenPhase', 'cancelOpen', 'library.list', 'library.text']);

/** Runs `run` in a task of its own, after the page's work now and the promises it settles. */
function later(run: () => void): () => void {
  // A message, not a timer: a timer in a hidden page waits a second or more.
  const channel = new MessageChannel();
  channel.port1.onmessage = run;
  // Node, in the unit tests, would otherwise wait for the port at the end.
  (channel.port1 as unknown as { unref?: () => void }).unref?.();
  return () => channel.port2.postMessage(null);
}

/**
 * `core` behind the two lanes. `onScreen` is the revision the page shows,
 * null with nothing open; `sent` hears each call as it is sent.
 */
export function withLanes(core: Core, onScreen: () => number | null, sent: Sent = () => undefined): Laned {
  // Calls of the first lane sent and not yet answered.
  let first = 0;
  // A derived read sent and not yet answered: one at a time.
  let reading = false;
  // The derived reads asked and not yet sent, each to be sent or dropped.
  const waiting: (() => void)[] = [];
  let asked = false;
  /**
   * Sends the next derived read, if nothing is on its way. Taken in a task
   * of its own: a command's caller asks for its answers as soon as the
   * command is answered, and they go before any derived read.
   */
  const turn = later(() => {
    asked = false;
    while (!reading && first === 0 && waiting.length > 0) waiting.shift()!();
  });
  const pump = () => {
    if (asked) return;
    asked = true;
    turn();
  };

  /** `call`, as `method` of the first lane: counted until it is answered. */
  const firstLane =
    (method: string, call: (...args: unknown[]) => unknown) =>
    (...args: unknown[]): unknown => {
      first += 1;
      const done = () => {
        first -= 1;
        pump();
      };
      let answer: unknown;
      try {
        sent(method, 'first');
        answer = call(...args);
      } catch (error) {
        done();
        throw error;
      }
      if (answer instanceof Promise) return answer.finally(done);
      done();
      return answer;
    };

  /** `call`, as `method` of the second lane, sent if `keep` holds when its turn comes. */
  const inSecond = <T>(method: string, keep: () => boolean, call: () => Promise<T>): Promise<T | Dropped> =>
    new Promise((resolve, reject) => {
      waiting.push(() => {
        if (!keep()) {
          resolve(DROPPED);
          return;
        }
        reading = true;
        let answer: Promise<T>;
        try {
          sent(method, 'second');
          answer = call();
        } catch (error) {
          answer = Promise.reject(error);
        }
        answer
          .finally(() => {
            reading = false;
            pump();
          })
          .then(resolve, reject);
      });
      pump();
    });
  /** The derived read `method`, sent in the second lane if `keep` holds when its turn comes. */
  const second = <K extends Derived>(method: K, keep: () => boolean): Promise<DerivedAnswer<K> | Dropped> =>
    inSecond(method, keep, () => (core[method] as () => Promise<DerivedAnswer<K>>).call(core));
  const derived: Lanes['derived'] = (method, revision, wanted = () => true) => second(method, () => onScreen() === revision && wanted());

  // Each method is wrapped once, so the page sees the same function each time.
  const made = new Map<PropertyKey, unknown>();
  const nested = (name: string, inner: object) => {
    const own = new Map<PropertyKey, unknown>();
    return new Proxy(inner, {
      get(target, key) {
        const value: unknown = Reflect.get(target, key, target);
        if (typeof value !== 'function') return value;
        const method = `${name}.${String(key)}`;
        if (!own.has(key)) {
          const call = (value as (...args: unknown[]) => unknown).bind(target);
          own.set(key, ASIDE.has(method) ? call : firstLane(method, call));
        }
        return own.get(key);
      },
    });
  };
  return new Proxy(core as Laned, {
    get(target, key) {
      if (key === 'derived') return derived;
      if (made.has(key)) return made.get(key);
      const value: unknown = Reflect.get(target, key, target);
      let wrapped: unknown = value;
      if (typeof value === 'function' && ASIDE.has(String(key))) {
        wrapped = (value as (...args: unknown[]) => unknown).bind(target);
      } else if (typeof value === 'function' && SECOND.has(String(key))) {
        const call = (value as (...args: unknown[]) => Promise<unknown>).bind(target);
        // Never dropped: `keep` always holds.
        wrapped = (...args: unknown[]) => inSecond(String(key), () => true, () => call(...args));
      } else if (typeof value === 'function') {
        wrapped = (DERIVED as readonly PropertyKey[]).includes(key)
          ? // A derived read asked as a call: in the second lane, and never dropped.
            () => second(key as Derived, () => true).then((answer) => (answer === DROPPED ? null : answer))
          : firstLane(String(key), (value as (...args: unknown[]) => unknown).bind(target));
      } else if (NESTED.has(key) && typeof value === 'object' && value !== null) {
        wrapped = nested(String(key), value);
      }
      made.set(key, wrapped);
      return wrapped;
    },
  });
}
