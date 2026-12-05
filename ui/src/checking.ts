// An answer being checked (decision RS10 (b) of
// docs/roadmap/responsiveness.md, P6): while a derived answer (the problem
// list, a register, the glossary, the review) is being made again for a
// newer revision, the last one stays, marked as being checked, and nothing
// in it can be acted on. Its actions are unavailable at once; "Checking…"
// shows only once it has taken 300 ms, so a fast check never flickers.

import { useEffect, useState } from 'react';

/** How long an answer is made again before it is said to be checked. */
export const CHECKING_DELAY = 300;

/**
 * Whether an answer can be acted on: `current`, of the revision on screen;
 * `stale`, being made again, its actions unavailable but nothing said yet;
 * `checking`, being made again and shown so ("Checking…", dimmed).
 */
export type Freshness = 'current' | 'stale' | 'checking';

/** Whether `freshness` lets the user act on the answer. */
export function actionable(freshness: Freshness): boolean {
  return freshness === 'current';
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
