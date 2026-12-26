// What is asked before changes not saved are lost (S8), a view's own work among
// them, or a save in the browser
// leaves the files a case cites behind (SF8); and File ▸ Save behind both.

import { useCallback, useEffect, useRef, useState } from 'react';
import type { MessageKey } from '../i18n/messages';
import type { History, LinkedFile, Review } from '../core/Core';
import type { CaseDocument } from '../document/useDocument';
import type { ViewWork } from '../shared/centreView';
import { leaveField } from '../shared/leaveField';

/** What was asked about, as not saved, before going on. */
export interface Asked {
  modified: boolean;
  reviewModified: boolean;
  /** A view of the centre held work of its own. */
  viewsHeld: boolean;
}

export function useSaveGuard({
  core,
  opened,
  diagram,
  history,
  review,
  modified,
  linked,
  fileReadOnly,
  works,
  doc,
}: Pick<CaseDocument, 'opened' | 'diagram' | 'history'> & {
  core: CaseDocument['core'];
  review: Review | null;
  modified: boolean;
  linked: readonly LinkedFile[];
  fileReadOnly: MessageKey | null;
  /** What the views of the centre hold that is not saved. */
  works: readonly ViewWork[];
  doc: Pick<CaseDocument, 'save' | 'settledHistory' | 'moment'>;
}) {
  // Changes that are not saved are asked about before anything loses them
  // (plan decision S8): `guardSettled` runs `then` at once, or once the user
  // has saved or chosen not to.
  const modifiedNow = useRef(modified);
  modifiedNow.current = modified;
  const [unsaved, setUnsaved] = useState<(() => void) | null>(null);
  useEffect(() => {
    if (!modified) setUnsaved(null);
  }, [modified]);
  // Review findings and proposals are not saved with the case (FI11,
  // PP11): closing the file, opening another or quitting with any asks
  // first, before the question about changes not saved. A proposal started
  // and unchanged is not counted: closed, it is dropped.
  const findingsHeld = review?.findings.length ?? 0;
  // A pass assessed one guideline at a time is one check, as a pass marked is.
  const marksHeld = new Set([...(review?.marks ?? []), ...(review?.assessments ?? [])].map((each) => `${each.node.id}|${each.pass ?? ''}`)).size;
  const decisionsHeld = review?.decisions?.length ?? 0;
  const suggestionsHeld = review?.suggestions?.length ?? 0;
  const proposalsHeld =
    review?.proposals.filter((each) => !(each.id === review.open && each.status.status === 'open' && each.changes.length === 0)).length ?? 0;
  // Asked only while the review has changes not saved to a report (RR8):
  // one saved there, or holding nothing, loses nothing.
  const reviewModified = diagram !== null && (history?.reviewModified ?? false);
  // Whether File ▸ Save keeps the review here (the browser cannot for a new
  // case, or while it keeps nothing): asked again as the history moves.
  // Not known to keep it until the core says so: a private window may not.
  const [saveKeepsReview, setSaveKeepsReview] = useState(false);
  useEffect(() => {
    if (!reviewModified || !core?.handedOver) {
      setSaveKeepsReview(true);
      return;
    }
    let current = true;
    // Not said to keep it while the answer is pending, nor when none comes.
    setSaveKeepsReview(false);
    void core.handedOver
      .keeps()
      .then((keeps) => current && setSaveKeepsReview(keeps))
      .catch(() => current && setSaveKeepsReview(false));
    return () => {
      current = false;
    };
  }, [reviewModified, history, core]);
  const findingsNow = useRef(reviewModified);
  findingsNow.current = reviewModified;
  const [losing, setLosing] = useState<(() => void) | null>(null);
  useEffect(() => {
    if (!reviewModified) setLosing(null);
  }, [reviewModified]);
  const worksNow = useRef(works);
  worksNow.current = works;
  const [unsavedView, setUnsavedView] = useState<{ work: ViewWork; then: () => void } | null>(null);
  const { settledHistory, moment } = doc;
  // Asked of the core, once the edits on their way are applied: a text field
  // left by the click that asked has sent its text, and is asked about, as an
  // edit not drawn yet is (#1744). What the page last heard is asked about
  // only where the core does not answer. What each view holds is asked about
  // first, then the review, then the case. An answer, the core's or the
  // user's, is of the edits sent until then: with another since, or another
  // file, it is asked again before `then`, which is told all that was asked.
  // A field still typed in is left first, so its text is sent and counted,
  // however it was asked: a file dropped, or the window closed, leaves none.
  const guardSettled = useCallback(
    (then: (asked: Asked) => void) => {
      const asked: Asked = { modified: false, reviewModified: false, viewsHeld: false };
      const look = (views: boolean) => {
        leaveField();
        const at = moment();
        const known = (past: History | null) => {
          if (moment() !== at) return look(views);
          const held = views ? worksNow.current : [];
          if (held.length > 0) {
            asked.viewsHeld = true;
            // The core is asked again after: a view's save may have changed either.
            held.reduceRight<() => void>((after, work) => () => setUnsavedView({ work, then: after }), () => look(false))();
            return;
          }
          const modified = past?.modified ?? modifiedNow.current;
          const reviewModified = past?.reviewModified ?? findingsNow.current;
          asked.modified ||= modified;
          asked.reviewModified ||= reviewModified;
          const on = () => {
            // What was typed since the question, while a save was made, is sent as the field is left.
            leaveField();
            if (moment() === at) then({ ...asked });
            else look(false);
          };
          const unsavedThen = () => {
            if (modified) setUnsaved(() => on);
            else on();
          };
          if (reviewModified) setLosing(() => unsavedThen);
          else unsavedThen();
        };
        void settledHistory().then(known, () => known(null));
      };
      look(true);
    },
    [moment, settledHistory],
  );
  const { save: saveWith } = doc;
  // SF8: the browser knows no folders, so a save rewrites no reference: once
  // each opening, before the first save, it names the files the case cites
  // by a path from its folder, which must stay where those name them, and
  // the user confirms. The desktop rewrites them on a save elsewhere.
  const [linkedSave, setLinkedSave] = useState<{ files: string[]; then: () => void } | null>(null);
  const linkedSaveAsked = useRef<number | null>(null);
  const linkedNow = useRef(linked);
  linkedNow.current = linked;
  const askingWeb = core !== null && core.saveAs === null;
  const linkedGate = useCallback(
    (then: () => void) => {
      const files = linkedNow.current.filter((file) => file.code !== 'AF-LINKED-004').map((file) => file.document);
      if (!askingWeb || files.length === 0 || linkedSaveAsked.current === opened) then();
      else setLinkedSave({ files, then });
    },
    [askingWeb, opened],
  );
  // A file open read-only (GF-1) is refused at once: the files it cites are
  // not named first, since nothing is saved (#1027). Before its history has
  // loaded, the core's says.
  const historyLoaded = history !== null;
  const gatedSave = useCallback(
    (as: boolean) => {
      const asked = () => linkedGate(() => void saveWith(as));
      if (fileReadOnly !== null) void saveWith(as);
      else if (historyLoaded) asked();
      else void settledHistory().then((past) => (past?.readOnly ? void saveWith(as) : asked()), asked);
    },
    [fileReadOnly, historyLoaded, linkedGate, saveWith, settledHistory],
  );
  const save = useCallback(() => gatedSave(false), [gatedSave]);
  const saveAs = useCallback(() => gatedSave(true), [gatedSave]);
  return {
    guardSettled,
    saveWith,
    linkedGate,
    save,
    saveAs,
    reviewModified,
    findingsNow,
    unsaved,
    setUnsaved,
    unsavedView,
    setUnsavedView,
    findingsHeld,
    proposalsHeld,
    marksHeld,
    decisionsHeld,
    suggestionsHeld,
    losing,
    setLosing,
    linkedSave,
    setLinkedSave,
    linkedSaveAsked,
    saveKeepsReview,
  };
}
