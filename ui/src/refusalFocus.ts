// The focus after a refusal that is a field's error, in a dialog whose
// action was pressed (#1217): on the field, so that its error is read as its
// description, as a finding's is (#991). Only from the action, which keeps
// the focus while it is at work: a person who has gone to Cancel or another
// field meanwhile is left there. Enter in the field moves nothing; the
// status line says that refusal.

import { useEffect, useRef } from 'react';

/** The refs the field and the action take; `refusal` is what the field's error says, null for none. */
export function useRefusalFocus(busy: boolean, refusal: string | null) {
  const field = useRef<HTMLInputElement>(null);
  const action = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (busy || refusal === null) return;
    const at = document.activeElement;
    // On the action, or on what holds it: Safari gives a button pressed with
    // the mouse no focus, and the dialog round it takes it.
    if (at === null || at.contains(action.current)) field.current?.focus();
  }, [busy, refusal]);
  return { field, action };
}
