// A text field taken off the page with a draft in it (#1251). DATUM's
// Workspace draws its panels anew when the window's width changes its tier,
// as narrowing the window or zooming to 200% does, and a field removed with
// the focus in it is never left: React sends no blur. What was typed is
// applied then, as when the field is left.

import { useLayoutEffect, useRef } from 'react';

/** Counts the files opened, as the answers are shown: a draft typed in one is never applied to the next. */
let files = 0;

/** Another file is shown from now on. */
export function fileShown() {
  files += 1;
}

/**
 * Calls `apply` as the field goes, if something was typed in it for the file
 * still open; `apply` sends nothing for a draft already sent. Answers what
 * the field calls as it is typed in.
 */
export function useFieldGone(apply: () => void): () => void {
  const typedFor = useRef<number | null>(null);
  const latest = useRef(apply);
  latest.current = apply;
  // A layout effect's: it runs while a field that takes the draft over says
  // so (NameInLanguages).
  useLayoutEffect(
    () => () => {
      if (typedFor.current === files) latest.current();
    },
    [],
  );
  return () => {
    typedFor.current = files;
  };
}
