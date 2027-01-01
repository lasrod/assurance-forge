import { useMemo, useRef } from 'react';

/** Undo and Redo as they are pressed, one after another. */
export interface Turns {
  /** Runs `step` once every one before it has ended. */
  inTurn: (step: () => Promise<void> | void) => void;
  /** Whether one is waiting or under way. */
  busy: () => boolean;
}

/** What is pressed is done in turn: each waits for the one before, and one that fails is said with `onFailed` and holds up none after it (#1929). */
export function useTurns(onFailed: () => void): Turns {
  const failed = useRef(onFailed);
  failed.current = onFailed;
  return useMemo(() => {
    let last: Promise<void> = Promise.resolve();
    let count = 0;
    return {
      inTurn: (step) => {
        count += 1;
        last = last
          .then(step)
          .catch(() => failed.current())
          .finally(() => {
            count -= 1;
          });
      },
      busy: () => count > 0,
    };
  }, []);
}
