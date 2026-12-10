import { useEffect, useRef } from 'react';

/**
 * Keeps focus in an action bar whose action takes its own button away
 * (Still applies, Reopen): focus then goes to the bar's first action, not to
 * the page. Only the button that had focus when the action ran is followed,
 * and only while it still has it: once focus is elsewhere (as when the
 * action is refused and the person moves on) or the button is gone, it is
 * forgotten, so a later render never moves focus unbidden.
 */
export function useBarFocus() {
  const bar = useRef<HTMLDivElement>(null);
  const followed = useRef<HTMLElement | null>(null);
  useEffect(() => {
    const was = followed.current;
    if (was === null) return;
    const now = document.activeElement;
    if (was.isConnected) {
      if (now !== was) followed.current = null;
      return;
    }
    followed.current = null;
    if (now === null || now === document.body) bar.current?.querySelector<HTMLElement>('button')?.focus();
  });
  return {
    bar,
    /** Called as an action runs: follows the bar's button that has focus, if one does. */
    hold: () => {
      const now = document.activeElement;
      followed.current = now instanceof HTMLElement && bar.current?.contains(now) ? now : null;
    },
  };
}
