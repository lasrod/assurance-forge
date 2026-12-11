import { useEffect, useRef } from 'react';

/** Where focus may go, best first: the first that is there and takes it. */
export type FocusPlaces = () => ReadonlyArray<HTMLElement | null | undefined>;

/**
 * Keeps focus on the page when what an item's detail asks (Resolve, how a
 * challenge ends, Say why, Remove) is closed with focus in it, done or
 * cancelled (#1043): focus goes to the first of the places given that takes
 * it, not to the page's body. As with useBarFocus, only the element that had
 * focus when it was closed is followed (then the place focus went to), and
 * only while it still has it: once
 * focus is elsewhere, as when the action is refused and the person moves on,
 * it is forgotten, so a later render never moves focus unbidden.
 */
export function useAsksFocus() {
  const followed = useRef<{ from: HTMLElement; to: FocusPlaces } | null>(null);
  useEffect(() => {
    const was = followed.current;
    if (was === null) return;
    const now = document.activeElement;
    if (was.from.isConnected) {
      if (now !== was.from) followed.current = null;
      return;
    }
    followed.current = null;
    if (now !== null && now !== document.body) return;
    for (const place of was.to()) {
      if (!place) continue;
      place.focus();
      // One hidden (the list while only the detail is shown) does not take it.
      if (document.activeElement !== place) continue;
      // Followed in turn: a removed item's row can be the place, and goes
      // as the review catches up.
      followed.current = { from: place, to: was.to };
      return;
    }
  });
  /** Called as what is asked is done or cancelled: follows the element in it that has focus, if one does. */
  return (to: FocusPlaces) => {
    const now = document.activeElement;
    followed.current = now instanceof HTMLElement && now.closest('.af-review-asks') !== null ? { from: now, to } : null;
  };
}
