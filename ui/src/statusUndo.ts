// The status line's Undo (UT3 of docs/roadmap/ui-text.md): beside what an
// edit did, while that edit is the last one Undo would take back.

import type { DocumentState } from './useDocument';

/** What `undoable` needs of the history: the revision shown, and whether Undo has a step. */
interface Undoing {
  revision: number;
  canUndo: boolean;
}

/**
 * The revision of the edit that changed something besides what was clicked,
 * or undefined: one support mark in place of the other (UT7), or a public
 * mark that narrowed its module or shared it again (UT8, MX16).
 */
function consequential(state: DocumentState): number | undefined {
  switch (state.kind) {
    case 'undevelopedSet':
      return state.wasContract ? state.revision : undefined;
    case 'contractSet':
      return state.wasUndeveloped ? state.revision : undefined;
    case 'publicSet':
      return state.module !== undefined ? state.revision : undefined;
    default:
      return undefined;
  }
}

/**
 * The revision of the edit the status line offers to undo: one that changed
 * something besides what was clicked, while it is still the last edit. Null
 * when Undo is not offered.
 */
export function undoable(state: DocumentState, history: Undoing | null): number | null {
  const revision = consequential(state);
  if (revision === undefined) return null;
  return history !== null && history.canUndo && history.revision === revision ? revision : null;
}
