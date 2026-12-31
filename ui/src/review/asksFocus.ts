import { useLayoutEffect, useRef } from 'react';

/** Where focus may go, best first: the first that is there and takes it. */
export type FocusPlaces = () => ReadonlyArray<HTMLElement | null | undefined>;

interface Followed {
  from: HTMLElement;
  to: FocusPlaces;
  /** What had focus as it was held without having it: the page, or a panel a click focused (WebKit). */
  at: Element | null;
}

/**
 * Keeps focus on the page when what an item's detail asks (Resolve, how a
 * challenge ends, Say why, Remove) is closed, done or cancelled (#1043):
 * focus goes to the first of the places given that takes it, not to the
 * page's body.
 *
 * What is followed is the element in what is asked that has focus; where
 * none has, as when WebKit leaves a clicked button unfocused, what is asked
 * itself, from `box`; and for a removal, the item's detail, which goes only
 * once the review has caught up. As with useBarFocus, it is followed only
 * while focus stays in it or on nothing: once focus has moved on, as when
 * the action is refused and the person goes elsewhere, it is forgotten.
 * The place focus goes to is not followed, so a later render, of a change
 * the person did not make, never moves focus.
 */
export function useAsksFocus(box: () => HTMLElement | null | undefined) {
  const followed = useRef<Followed | null>(null);
  // Before the frame after: a dialog closed just before, as the one that asks
  // for a name (#1925), gives the focus a place of its own then (returnFocus.ts).
  useLayoutEffect(() => {
    const was = followed.current;
    if (was === null) return;
    const now = document.activeElement;
    const lost = now === null || now === document.body || now === was.at;
    if (was.from.isConnected) {
      if (!lost && !was.from.contains(now)) followed.current = null;
      return;
    }
    followed.current = null;
    if (!lost) return;
    for (const place of was.to()) {
      if (!place) continue;
      place.focus();
      // One hidden (the list while only the detail is shown) does not take it.
      if (document.activeElement === place) return;
    }
  });
  /** Called as what is asked is done or cancelled; with `item`, as the item is removed. */
  return (to: FocusPlaces, item = false) => {
    const now = document.activeElement;
    const asks = box();
    const held =
      now instanceof HTMLElement && now !== document.body && now.closest('.af-review-asks') !== null
        ? { from: now, at: null }
        : asks && (now === null || now.contains(asks))
          ? { from: asks, at: now }
          : null;
    if (held === null) {
      followed.current = null;
      return;
    }
    const from = item ? (held.from.closest<HTMLElement>('.af-finding') ?? held.from) : held.from;
    followed.current = { from, to, at: held.at };
  };
}
