// The status line's Undo (UT3 of docs/roadmap/ui-text.md): beside what an
// edit did, while that edit is the last one Undo would take back.

import type { DocumentState } from './useDocument';

/** What `undoable` needs of the history: the revision shown, and whether Undo has a step. */
interface Undoing {
  revision: number;
  canUndo: boolean;
}

/**
 * The revision of the edit the status line offers to undo: the one its
 * message says, while it is still the last edit. Null when Undo is not
 * offered: the message is of no edit (an open, a save, an undo), another
 * edit came after it, or the history has not come yet.
 */
export function undoable(state: DocumentState, history: Undoing | null): number | null {
  const revision = state.made;
  if (revision === undefined) return null;
  return history !== null && history.canUndo && history.revision === revision ? revision : null;
}
