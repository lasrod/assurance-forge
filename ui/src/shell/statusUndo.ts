// The status line's Undo (UT3 of docs/roadmap/ui-text.md): beside what an
// edit did, while that edit is the last one Undo would take back, and
// beside an agent's news after it (#1075).

import type { DocumentState } from '../document/documentState';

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

/**
 * An agent's news (`news`: what it filed or saved), said in the status line
 * after `before`: beside the user's last edit, when `before` offered its
 * Undo, so the edit's words and Undo stay, the focus with it (#1075); the
 * news alone after a message of no edit. The edit is the first one news
 * followed, through news after news. An accept refused as a finding had
 * changed is still said when the news of that change comes after it (#1929).
 */
export function besideEdit(before: DocumentState, news: DocumentState): DocumentState {
  if (before.kind === 'notAccepted' && news.kind === 'agentFiled' && news.id === before.changed) return before;
  if (before.made === undefined) return news;
  return { ...news, made: before.made, edit: before.edit ?? before };
}
