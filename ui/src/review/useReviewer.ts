// The user's name for reviews (FI5, RT10): kept per user, asked for before
// anything is recorded while there is none (#1925), and set or changed from
// the Review tab, Edit ▸ Your name for reviews… and "Recorded as".

import { useEffect, useMemo, useRef, useState } from 'react';
import { afterReturn } from '../design';
import { loadReviewer, saveReviewer } from './reviewer';

/** Who what the user files and decides is recorded as. */
export interface Recording {
  /** The name set; null while there is none. */
  now: () => string | null;
  /**
   * The name set, or the one the user gives when asked now: null when they
   * give none, and then nothing is recorded. Answered once the dialog that
   * asks is gone, and the focus is back where it was.
   */
  ask: () => Promise<string | null>;
}

/** The name the user gives, asked now: null when they give none, or when `same` says another file or review was opened meanwhile. */
export async function namedFor(recording: Recording, same: () => Promise<boolean>): Promise<string | null> {
  const given = await recording.ask();
  return given !== null && (await same()) ? given : null;
}

/** What is answered in place of a refusal when no name was given: nothing was recorded, and there is nothing to say. */
export const NOT_NAMED = '';

export function useReviewer(): {
  name: string | null;
  recording: Recording;
  /** The dialog that sets it is open. */
  naming: boolean;
  startNaming: () => void;
  save: (name: string) => void;
  cancel: () => void;
} {
  const [name, setName] = useState(loadReviewer);
  const [naming, setNaming] = useState(false);
  // Read when something is recorded: what asked was drawn before the name was given.
  const current = useRef(name);
  const waiting = useRef<Array<(name: string | null) => void>>([]);
  const given = useRef<string | null>(null);
  useEffect(() => {
    if (naming) return;
    const those = waiting.current;
    waiting.current = [];
    if (those.length === 0) return;
    const answered = given.current;
    afterReturn(() => {
      for (const answer of those) answer(answered);
    });
  }, [naming]);
  const recording = useMemo<Recording>(
    () => ({
      now: () => current.current,
      ask: () =>
        current.current !== null
          ? Promise.resolve(current.current)
          : new Promise((resolve) => {
              given.current = null;
              waiting.current.push(resolve);
              setNaming(true);
            }),
    }),
    [],
  );
  return {
    name,
    recording,
    naming,
    startNaming: () => setNaming(true),
    save: (typed) => {
      const kept = typed.trim();
      if (kept === '') return;
      saveReviewer(kept);
      current.current = kept;
      given.current = kept;
      setName(kept);
      setNaming(false);
    },
    cancel: () => {
      given.current = null;
      setNaming(false);
    },
  };
}
