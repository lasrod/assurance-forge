import { useEffect, useLayoutEffect, useRef, useState } from 'react';

/**
 * The status line's messages written while a question has the page inert
 * (#1061, WCAG 4.1.3). A question asked as a case opens (the recovery copy's,
 * the report kept from the browser's Save, the report beside the case, and
 * Open Review's replacing question after it) hides the rest of the page from
 * assistive technology, the status line's live region with it. A message
 * written there meanwhile (the first question's answer, "The copy of the
 * changes was discarded.", arriving once the next question is open) is shown
 * but never said, and the next question's answer then writes its own in its
 * place.
 *
 * So such a message is held until no question is open, and then said
 * together with the answer's own: the region holds one message at a time,
 * each replacing the last, so two said one after the other would have the
 * second cut the first short. An answer that writes nothing of its own (Not
 * now) has the message held said again alone, as news, a moment after the
 * question has gone: the region does not say what it already held while it
 * was hidden, nor what is put in it as it is shown again, in the same
 * change. An answer that was to write its own and has not within a second
 * (it failed, or a dialog it opened was cancelled) has the held said alone
 * too, rather than with some later, unrelated message.
 */

/** How long after the questions go a message held is said alone when the answer writes none: past the page shown again. */
export const UNHIDDEN_WAIT = 250;
/** How long the held wait for the answer's own message before they are said alone. */
export const ANSWER_WAIT = 1000;

export interface Holding<S> {
  /** The state of the last render, and whether a question was open then. */
  readonly state: S;
  readonly asking: boolean;
  /** The state as the questions began, which is not held: it was said, or not news. */
  readonly base: S | null;
  /** Each state written while a question was open, in order. */
  readonly held: readonly S[];
  /** Held, once the questions have gone, for the status the last answer writes, until `wait` has passed. */
  readonly waiting: readonly S[] | null;
  readonly wait: number;
  /** What the status line says for `for`: the messages before its own, and the key that makes it news. */
  readonly said: {
    readonly before: readonly S[];
    readonly for: S;
    readonly key: object;
  } | null;
}

export function holding<S>(state: S, asking: boolean): Holding<S> {
  return {
    state,
    asking,
    base: asking ? state : null,
    held: [],
    waiting: null,
    wait: 0,
    said: null,
  };
}

/**
 * The holding after a render with `state`, while a question is open or not;
 * `says` is whether the answer that closed the last question writes a status
 * of its own.
 */
export function heldStep<S>(was: Holding<S>, state: S, asking: boolean, says: boolean): Holding<S> {
  const changed = state !== was.state;
  if (asking) {
    const base = was.asking ? was.base : was.state;
    const held = changed && state !== base ? [...was.held, state] : was.held;
    return { ...was, state, asking, base, held };
  }
  if (was.asking) {
    // The questions have gone. Nothing written meanwhile: nothing to say.
    if (was.held.length === 0) return { ...was, state, asking, base: null };
    // Held for the answer's own message, or, if it writes none or came in
    // this same change, said a moment after the page is shown again.
    return {
      ...was,
      state,
      asking,
      base: null,
      held: [],
      waiting: was.held,
      wait: says && !changed ? ANSWER_WAIT : UNHIDDEN_WAIT,
      said: null,
    };
  }
  if (changed && was.waiting !== null) {
    return {
      ...was,
      state,
      waiting: null,
      said: { before: was.waiting, for: state, key: {} },
    };
  }
  return { ...was, state, said: changed ? null : was.said };
}

/** The holding once its wait has passed: the held said, before the state's own unless it is the last of them. */
export function heldFlush<S>(was: Holding<S>): Holding<S> {
  if (was.waiting === null) return was;
  const before = was.waiting[was.waiting.length - 1] === was.state ? was.waiting.slice(0, -1) : was.waiting;
  return { ...was, waiting: null, said: { before, for: was.state, key: {} } };
}

/**
 * The messages said before the state's own, and the key the status line's
 * region is given for it; `answered` tells it, as a question is answered,
 * whether that answer writes a status of its own.
 */
export function useHeldStatus<S extends object>(state: S, asking: boolean): { before: readonly S[]; key: object; answered: (says: boolean) => void } {
  const ref = useRef<Holding<S> | null>(null);
  const says = useRef(false);
  const [flushes, setFlushes] = useState(0);
  const flushed = useRef(0);
  // Worked out from the last committed holding, so a render React makes
  // twice works it out the same.
  let next = ref.current === null ? holding(state, asking) : heldStep(ref.current, state, asking, says.current);
  if (flushes !== flushed.current) next = heldFlush(next);
  useLayoutEffect(() => {
    if (ref.current !== null && ref.current.asking && !next.asking) says.current = false;
    ref.current = next;
    flushed.current = flushes;
  });
  const { waiting, wait } = next;
  useEffect(() => {
    if (waiting === null) return;
    const timer = window.setTimeout(() => setFlushes((count) => count + 1), wait);
    return () => window.clearTimeout(timer);
  }, [waiting, wait]);
  const answered = useRef((answer: boolean) => {
    says.current = answer;
  }).current;
  if (next.said !== null && next.said.for === state) return { before: next.said.before, key: next.said.key, answered };
  return { before: [], key: state, answered };
}
