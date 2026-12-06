// The status line's Undo (UT3 of docs/roadmap/ui-text.md): beside what an
// edit did, while that edit is the last one Undo would take back.

import type { DocumentState } from './useDocument';

/** What `undoable` needs of the history: the revision shown, and whether Undo has a step. */
interface Undoing {
  revision: number;
  canUndo: boolean;
}

/**
 * The revision of the edit the status line offers to undo: one that changed
 * something besides what was clicked (marking a Goal undeveloped in place of
 * its to-be-supported-by-contract mark), while it is still the last edit.
 * Null when Undo is not offered.
 */
export function undoable(state: DocumentState, history: Undoing | null): number | null {
  if (state.kind !== 'undevelopedSet' || !state.wasContract || state.revision === undefined) return null;
  return history !== null && history.canUndo && history.revision === state.revision ? state.revision : null;
}
