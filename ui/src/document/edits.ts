// What the commands on the case are made with: `useDocument` holds it, and each
// group of commands takes the part it needs.
import type { Dispatch, RefObject, SetStateAction } from 'react';
import type { Core, EditResult, NodeKind, OutlineRow, TextField } from '../core/Core';
import type { Laned } from '../core/lanes';
import type { TextOutcome } from '../properties/textDraft';
import type { DocumentState, EditShown } from './documentState';

/** What an edit is of, which says how it is shown and, refused, what the status says of it. */
export type EditKind = 'add' | 'challenge' | 'acp' | 'undo' | 'redo' | 'remove' | 'move' | 'mark' | 'restore' | 'glossary' | 'location' | 'proposal' | 'taken' | TextField;

/** The revision a command asked at `revision` is sent with, after the edits it follows. */
export type Following = (revision: number) => Promise<number>;

export interface Edits {
  /** The core once it has started. */
  coreRef: RefObject<Laned | null>;
  /** The revision on screen; null while nothing is open. */
  shown: RefObject<number | null>;
  /** The request of the last open: an answer asked before it is of another file. */
  latest: RefObject<number>;
  outlineRef: RefObject<OutlineRow[]>;
  /** The edits not yet shown, or refused. */
  inflight: RefObject<Set<Promise<TextOutcome>>>;
  setState: Dispatch<SetStateAction<DocumentState>>;
  setReviewStale: Dispatch<SetStateAction<boolean>>;
  /** Sends one change to the core and shows what it made. `following` is of the edits sent before it, applied and maybe not drawn. */
  edit: (
    run: (on: Core, following: Following) => Promise<EditResult>,
    what: EditKind,
    anchor: string | null,
    about: NodeKind | null,
    onShown: EditShown,
    said?: DocumentState,
    /** An add's: the relationship it joins as a premise that keeps its description (#944). */
    described?: string[],
    /** Asked as a refusal comes: the element whose field says it too, or null (#1300). The status line's is marked so. */
    refusedAtField?: () => string | null,
  ) => Promise<TextOutcome>;
  /** {@link Following} for what is asked of the diagram, outside an edit: once the edits on their way are drawn. */
  followingEdits: Following;
}
