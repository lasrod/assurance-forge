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

/** What is recorded in the review only once the user has answered every question and the file is going to be replaced (#1949). */
export interface Accepts {
  /** Records it, while it is still `wanted`; false when it was not, and the file stays. */
  make: (wanted: () => boolean) => Promise<boolean>;
  /** Takes it back, where the file then stays; says so itself where it cannot be, and, `saved`, that the review file just saved still has it (#1997). */
  back: (saved: boolean) => Promise<void>;
}

/** The question about the review: what goes on once it is answered. */
interface Losing {
  then: () => void;
  accepts?: Accepts;
  /** With `accepts`: whether nothing else was asked for since. */
  wanted?: () => boolean;
  /** With `accepts`: whether the file may still be replaced, `saved` once the review was: yes, no longer asked for, or changed since, to be asked about again with `again`. */
  still?: (saved: boolean) => Promise<'yes' | 'overtaken' | 'changed'>;
  again?: () => void;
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
  unappliedTexts,
  textsOnWay,
  doc,
}: Pick<CaseDocument, 'opened' | 'diagram' | 'history'> & {
  core: CaseDocument['core'];
  review: Review | null;
  modified: boolean;
  linked: readonly LinkedFile[];
  fileReadOnly: MessageKey | null;
  /** What the views of the centre hold that is not saved. */
  works: readonly ViewWork[];
  /** How many texts sent and not applied are in their fields alone, as of now: no save keeps them. `revision` is the core's, null where it is not known. */
  unappliedTexts: (revision: number | null) => number;
  /** How many texts are sent and not answered, as of now: one refused in the page itself is no edit on its way. */
  textsOnWay: () => number;
  doc: Pick<CaseDocument, 'save' | 'settledHistory' | 'moment' | 'underWay' | 'editsTaken' | 'sameFile' | 'say'>;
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
  const [losing, setLosing] = useState<Losing | null>(null);
  useEffect(() => {
    // What is to be recorded first makes the review one not saved.
    if (!reviewModified) setLosing((asked) => (asked?.accepts ? asked : null));
  }, [reviewModified]);
  const worksNow = useRef(works);
  worksNow.current = works;
  const [unsavedView, setUnsavedView] = useState<{ work: ViewWork; then: () => void } | null>(null);
  // A text the core refused, or did not answer for, is in its field alone (S11): asked about in
  // place of the changes not saved, both in one question, which offers no
  // save, as one would not keep the text.
  const unappliedNow = useRef(unappliedTexts);
  unappliedNow.current = unappliedTexts;
  const historyNow = useRef<number | null>(null);
  historyNow.current = history?.revision ?? null;
  const [unapplied, setUnapplied] = useState<{ count: number; modified: boolean; closes: boolean; then: () => void } | null>(null);
  useEffect(() => setUnapplied(null), [opened]);
  const { settledHistory, moment, underWay, editsTaken, sameFile } = doc;
  /** Counts what was asked for: one answered, or its file read, after another was asked for goes no further (#1775). */
  const guarded = useRef(0);
  // Asked of the core, once the edits on their way are applied: a text field
  // left by the click that asked has sent its text, and is asked about, as an
  // edit not drawn yet is (#1744). What the page last heard is asked about
  // only where the core does not answer. What each view holds is asked about
  // first, then the review, then the case. An answer, the core's or the
  // user's, is of the edits sent until then: with another since, or another
  // file, it is asked again before `then`, which is told all that was asked.
  // A field still typed in is left first, so its text is sent and counted,
  // however it was asked: a file dropped, or the window closed, leaves none.
  // Work a view began since it was asked about is asked about too. `read`,
  // where the file to open is read first, says whether there is one. `then`
  // is given whether nothing was asked for since, for what it reads itself.
  // `closes`: the file is closed, and no other opened in its place.
  // `accepts`: recorded in the review before `then`. It is a change of it not
  // saved, so the review is asked about, last: what is asked before may still
  // be cancelled, and nothing is recorded then. Recording it and saving the
  // review take a while: an edit made meanwhile takes it back, and is asked
  // about.
  const guardSettled = useCallback(
    (then: (asked: Asked, wanted: () => boolean) => void, read?: Promise<boolean>, closes = false, accepts?: Accepts) => {
      guarded.current += 1;
      // What was asked about for an older request is not asked any more.
      setUnsavedView(null);
      setLosing(null);
      setUnsaved(null);
      setUnapplied(null);
      const mine = guarded.current;
      const wanted = () => mine === guarded.current;
      const asked: Asked = { modified: false, reviewModified: false, viewsHeld: false };
      // The works asked about: one given up is there still.
      const answered = new Set<ViewWork>();
      const begun = () => worksNow.current.filter((work) => !answered.has(work));
      const look = () => {
        // Answered for what was asked before: the question asked since stays.
        if (!wanted()) return;
        leaveField();
        const at = moment();
        const known = (past: History | null) => {
          if (!wanted()) return;
          if (moment() !== at) return look();
          const held = begun();
          if (held.length > 0) {
            asked.viewsHeld = true;
            for (const work of held) answered.add(work);
            // The core is asked again after: a view's save may have changed either.
            held.reduceRight<() => void>((after, work) => () => {
              if (wanted()) setUnsavedView({ work, then: after });
            }, look)();
            return;
          }
          // Where the core does not say, a change still on its way is not known to be saved.
          const modified = past?.modified ?? (modifiedNow.current || underWay());
          const reviewModified = past?.reviewModified ?? findingsNow.current;
          asked.modified ||= modified;
          asked.reviewModified ||= reviewModified;
          // The texts in their fields alone that were asked about.
          let texts = 0;
          const on = () => {
            if (!wanted()) return;
            // What was typed since the question, while a save was made, is sent as the field is left.
            leaveField();
            if (moment() !== at || begun().length > 0) look();
            else if (accepts)
              setLosing({
                then: () => {
                  if (wanted()) then({ ...asked, reviewModified: true }, wanted);
                },
                accepts,
                wanted,
                still: async (saved) => {
                  if (wanted()) leaveField();
                  const from = moment();
                  const now = await settledHistory().catch(() => null);
                  if (!wanted()) return 'overtaken';
                  const changed = now === null || now.revision !== past?.revision || (saved && now.reviewModified) || moment() !== from || begun().length > 0 || textsOnWay() > 0 || unappliedNow.current(now.revision) > texts;
                  return changed ? 'changed' : 'yes';
                },
                again: look,
              });
            else then({ ...asked }, wanted);
          };
          const unsavedThen = () => {
            if (!wanted()) return;
            const count = unappliedNow.current(past?.revision ?? null);
            texts = count;
            setUnapplied(count > 0 ? { count, modified, closes, then: on } : null);
            setUnsaved(count === 0 && modified ? () => on : null);
            if (count === 0 && !modified) on();
          };
          if (reviewModified && !accepts) setLosing({ then: unsavedThen });
          else unsavedThen();
        };
        void settledHistory().then(known, () => known(null));
      };
      if (read) {
        void read.then((there) => {
          if (there) look();
        });
      } else look();
    },
    [moment, settledHistory, underWay, textsOnWay],
  );
  const { say } = doc;
  /**
   * The answer to the question about the review: it is not saved, or saved
   * first with `save`, which tells where its file was written though it was
   * refused. What is to be accepted is recorded before the save,
   * for it to be kept; where the file then stays, whatever the reason, it is
   * taken back.
   */
  const answerLosing = async (save: ((written: () => void) => Promise<boolean>) | null): Promise<void> => {
    const asked = losing;
    setLosing(null);
    if (asked === null) return;
    const { accepts, still, wanted = () => true } = asked;
    if (accepts && !(wanted() && (await accepts.make(wanted)))) return;
    let saved = true;
    let written = false;
    if (save && wanted()) {
      saved = await save(() => (written = true)).catch(() => {
        say({ kind: 'reviewSaveRefused', code: 'AF-SAVE-007' });
        return false;
      });
      written ||= saved;
    }
    const goes = !saved ? 'not saved' : still ? await still(save !== null) : 'yes';
    if (goes === 'yes') return asked.then();
    await accepts?.back(written);
    if (goes === 'changed') asked.again?.();
  };
  /** For what closes the file with no other in its place: the window's close and Reload too. */
  const guardClosing = useCallback((then: Parameters<typeof guardSettled>[0]) => guardSettled(then, undefined, true), [guardSettled]);
  // The browser asks itself, in words of its own, before the page goes: a
  // field still typed in is left first, so its text is asked about too (#1775);
  // so is a change on its way, which `modified` does not say yet (#1799).
  useEffect(() => {
    if (!core || core.closeGuard) return;
    const onLeave = (event: BeforeUnloadEvent) => {
      const at = moment();
      leaveField();
      if (moment() === at && !underWay() && !modified && !reviewModified && works.length === 0 && textsOnWay() === 0 && unappliedNow.current(historyNow.current) === 0) return;
      event.preventDefault();
      event.returnValue = '';
    };
    window.addEventListener('beforeunload', onLeave);
    return () => window.removeEventListener('beforeunload', onLeave);
  }, [modified, reviewModified, works, core, moment, underWay, textsOnWay]);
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
  /** The files to name before a save, or none. */
  const linkedToName = useCallback(
    () => (askingWeb && linkedSaveAsked.current !== opened ? linkedNow.current.filter((file) => file.code !== 'AF-LINKED-004').map((file) => file.document) : []),
    [askingWeb, opened],
  );
  const linkedGate = useCallback(
    (then: () => void) => {
      const files = linkedToName();
      if (files.length === 0) then();
      else setLinkedSave({ files, then });
    },
    [linkedToName],
  );
  // A file open read-only (GF-1) is refused at once: the files it cites are
  // not named first, since nothing is saved (#1027). Before its history has
  // loaded, the core's says.
  const historyLoaded = history !== null;
  const gatedSave = useCallback(
    (as: boolean) => {
      const asked = () => {
        if (linkedToName().length === 0) {
          void saveWith(as);
          return;
        }
        // The text of a field just left may be refused, which the save, asked
        // for once the files are named, would not know: nothing is asked or
        // saved then, and the status says why (#1767).
        const here = sameFile();
        void editsTaken().then(async (taken) => {
          if (!taken || !(await here())) return;
          // Another case may be opened while they are named.
          linkedGate(() => void here().then((same) => same && void saveWith(as)));
        });
      };
      if (fileReadOnly !== null) void saveWith(as);
      else if (historyLoaded) asked();
      else {
        // Taken now: a refusal is forgotten once it is answered.
        const taken = editsTaken();
        const here = sameFile();
        const past = settledHistory().catch(() => null);
        void past.then(async (now) => {
          if (now?.readOnly) void saveWith(as);
          else if ((await taken) && (await here())) asked();
        });
      }
    },
    [fileReadOnly, historyLoaded, linkedToName, linkedGate, saveWith, settledHistory, editsTaken, sameFile],
  );
  const save = useCallback(() => gatedSave(false), [gatedSave]);
  const saveAs = useCallback(() => gatedSave(true), [gatedSave]);
  return {
    guardSettled,
    guardClosing,
    saveWith,
    linkedGate,
    save,
    saveAs,
    reviewModified,
    findingsNow,
    unsaved,
    setUnsaved,
    unapplied,
    setUnapplied,
    unsavedView,
    setUnsavedView,
    findingsHeld,
    proposalsHeld,
    marksHeld,
    decisionsHeld,
    suggestionsHeld,
    losing,
    setLosing,
    answerLosing,
    linkedSave,
    setLinkedSave,
    linkedSaveAsked,
    saveKeepsReview,
  };
}
