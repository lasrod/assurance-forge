// An answer being checked (decision RS10 (b) of
// docs/roadmap/responsiveness.md, P6): while a derived answer (the problem
// list, a register, the glossary, the review) is being made again for a
// newer revision, the last one stays, marked as being checked, and nothing
// in it can be acted on. It is said only once it has taken 300 ms, so a
// fast check never flickers: from then on it is quieter, its panel says
// "Checking…", and its actions are unavailable, looking so. Before, an action taken from
// it reaches the core, which refuses one of an older revision as it always
// has: a repair carries the revision it was offered at (AF-EDIT-009), and
// Accept refuses a stale proposal (AF-REVIEW-013); the rest name what they
// act on, as it is in the case then.

import { useEffect, useState } from 'react';

/** How long an answer is made again before it is said to be checked. */
export const CHECKING_DELAY = 300;

/**
 * How an answer is shown: `current`, of the revision on screen; `stale`,
 * being made again, nothing said yet; `checking`, being made again for
 * 300 ms or more, said so ("Checking…", quieter, its actions unavailable).
 */
export type Freshness = 'current' | 'stale' | 'checking';

/**
 * Whether `freshness` lets the user act on the answer: not while it says
 * "Checking…". The actions look unavailable then, so a click is never
 * dropped unseen.
 */
export function actionable(freshness: Freshness): boolean {
  return freshness !== 'checking';
}

/** The freshness of an answer that is `stale` now: `checking` once it has been for {@link CHECKING_DELAY}. */
export function useFreshness(stale: boolean): Freshness {
  const [long, setLong] = useState(false);
  useEffect(() => {
    if (!stale) {
      setLong(false);
      return;
    }
    const timer = setTimeout(() => setLong(true), CHECKING_DELAY);
    return () => clearTimeout(timer);
  }, [stale]);
  return !stale ? 'current' : long ? 'checking' : 'stale';
}
