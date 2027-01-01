// The open document as the page sees it: starting the core, opening files in
// order, and asking the core for the views the page shows, each checked
// against what is on screen before it is shown (freshness.ts). The document
// itself is in the core; this keeps only the answers.
//
// It also asks the shell to keep a recovery copy about a second after each
// change, while the case has changes that are not saved, and offers a copy
// found when a file opens before anything else (plan decisions R2 and R5).

import { useCallback, useEffect, useRef, useState } from 'react';
import { opensOnModules } from '../diagram/outline';
import type {
  KeptReview,
  ReviewOpened,
  ChangesOpened,
  SaveResult,
  Core,
  DiagramAt,
  EditResult,
  History,
  NodeKind,
  ImportRefusal,
  OpenedFile,
  Outline,
  OutlineDescription,
  OutlineRow,
  Package,
  Problems,
  RecentFile,
  TextStyle,
  ReviewResult,
} from '../core/Core';
import { OPEN_CANCELLED } from '../core/Core';
import { StartError } from '../core/start';
import { openOf, unknownOf } from '../overview/change';
import { DROPPED, withLanes, type Laned } from '../core/lanes';
import { reportSent } from '../testHook';
import { fileShown } from '../properties/keptDraft';
import type { OfferedRecovery } from '../shell/RecoveryDialog';
import { asksToDiscard, keepSaid, nextOffer, offeredOf, RECOVER_NOT_WRITTEN, REPORT_NOT_READ } from '../shell/recoveryOffers';
import { newerDiagram } from '../review/freshness';
import { saveNeedsSaying } from '../shell/saveWords';
import { besideEdit } from '../shell/statusUndo';
import { CASE_BYTES_MAX, caseTooLarge, readCapped } from '../shell/fileCaps';
import { leaveField } from '../shared/leaveField';
import type { Language } from '../i18n/messages';
import { heardBy, refusalHeardBy, type TextOutcome } from '../properties/textDraft';
import { languageAsks } from './languageAsks';
import type { Edits, EditKind } from './edits';
import { useKnownCause } from '../shell/useSiteUpdate';
import { relayoutFailed, showInstead, type DocumentState, type EditShown, type Opening, REVIEW_NOT_ANSWERED } from './documentState';
import { useArgumentCommands } from './useArgumentCommands';
import { useStructureCommands } from './useStructureCommands';
import { useTextCommands } from './useTextCommands';
import { useEvidenceCommands } from './useEvidenceCommands';
import { useGlossaryCommands } from './useGlossaryCommands';
import { useModuleCommands } from './useModuleCommands';
import { useExportCommands } from './useExportCommands';
import exampleUrl from '../../../testdata/sacm/assurance-forge-braking-example.sacm.xmi?url';

/** How long the welcome page waits for the recent files, in milliseconds, before it shows without them: long, as a list that comes later moves the page's actions. */
const RECENT_WAIT = 3000;

/**
 * The example the welcome page opens: its name, as a file would have one.
 * The web shell keeps recent files and recovery copies by name, so it is one
 * no file of the user's is likely to have.
 */
const EXAMPLE_NAME = 'assurance-forge-braking-example.sacm.xmi';

/** How long after the last change a recovery copy is kept, in milliseconds (R2). */
export const RECOVERY_DELAY = 1000;
/** The longest a copy whose keeping failed waits to be asked for again, in milliseconds. */
const RECOVERY_LATEST = 30_000;

/** Among the opens on their way, the open dialog's, which has no request until a file is chosen. */
const DIALOG = -1;

/** Asks what may be lost before the case is replaced, and goes on once it is answered: the closing question's. */
type Asking = (then: () => void) => void;
const goesOn: Asking = (then) => then();

export function useDocument(start: (language: Language) => Promise<Core>, initialLanguage: Language, language: Language, sharedOnce = false) {
  // The core behind the two lanes (core/lanes.ts, RS5): the user's commands
  // and their answers first, the answers derived from a revision after.
  const [core, setCore] = useState<Laned | null>(null);
  const [state, setState] = useState<DocumentState>({ kind: 'starting' });
  // A file that did not come is said with its cause: the connection, or a new build on the site (#1568).
  const said = useKnownCause(state);
  const [diagram, setDiagram] = useState<DiagramAt | null>(null);
  // What the left panels show: the argument's tree and the file's packages.
  const [outline, setRows] = useState<OutlineRow[]>([]);
  // The ACPs' descriptions, which have no row (R17).
  const [descriptions, setDescriptions] = useState<OutlineDescription[]>([]);
  const setOutline = useCallback((read: Outline | null) => {
    setRows(read?.rows ?? []);
    setDescriptions(read?.descriptions ?? []);
  }, []);
  const [packages, setPackages] = useState<Package[]>([]);
  // The problem list of the revision on screen; null while nothing is open.
  const [problems, setProblems] = useState<Problems | null>(null);
  // The problem list is being made again (RS10): asked and not yet answered.
  // Counted, so only the answer to the last asked ends it.
  const [problemsChecking, setProblemsChecking] = useState(false);
  // The problem list of the case shown could not be read: an open's comes
  // after its diagram (RS7), so the case is shown without one.
  const [problemsUnread, setProblemsUnread] = useState(false);
  const problemsAsked = useRef(0);
  // The review changed and the problem list, which carries its revision and
  // so asks for it again, is not yet read: the review shown is an older one.
  const [reviewStale, setReviewStale] = useState(false);
  const [fileName, setFileName] = useState<string | null>(null);
  const [recent, setRecent] = useState<RecentFile[]>([]);
  // Whether the list has been read once: until then an empty one says nothing.
  const [recentRead, setRecentRead] = useState(false);
  // A file is being read, or the shell has not yet said whether it was started
  // with one: the welcome page waits, so it does not flash before a diagram.
  const [reading, setReading] = useState(false);
  const [asked, setAsked] = useState(false);
  // The open on its way, which the page shows with its phase after 300 ms,
  // and offers to cancel after 2 s (RS8, RS9); null when none is.
  const [opening, setOpening] = useState<Opening | null>(null);
  const openings = useRef(0);
  // The request whose open the page last sent the core (the shell's open
  // dialog included): a phase the core tells is of that open, and shown
  // only while that request is the page's latest (RS9).
  const sentFor = useRef<number | null>(null);
  // The requests whose open the core may have made and the page not yet
  // shown (DIALOG for the open dialog's): the core holds the next document
  // while the page still shows the one before, so an edit of the one shown
  // is not made: it goes with its file, not into the other (#1251).
  const coreAhead = useRef(new Set<number>());
  // Told once none is: each came to nothing, or its file is the page's.
  const caughtUp = useRef<(() => void)[]>([]);
  const notAhead = useCallback((request?: number) => {
    if (request === undefined) coreAhead.current.clear();
    else coreAhead.current.delete(request);
    if (coreAhead.current.size === 0) for (const told of caughtUp.current.splice(0)) told();
  }, []);
  // What Edit ▸ Undo and Redo can do; null while nothing is open.
  const [history, setHistory] = useState<History | null>(null);
  // What the document on screen says of itself when it is a pattern (R24,
  // TP2): it is edited in the pattern editor (TP19). Read with the history
  // at every revision, so an open, a restore, an undo and a redo are all
  // followed. Null for a case, or nothing open.
  const pattern = history?.pattern ?? null;
  // Counts the files opened: what resets for a new file (the view, the
  // selection, the tree's branches) does not reset for a new revision of it.
  const [opened, setOpened] = useState(0);
  // A recovery copy found when the file opened, offered until it is
  // restored or discarded (R5).
  const [recovery, setRecovery] = useState<OfferedRecovery | null>(null);
  // The browser's report kept from the case's Save (SG5 of the agent save
  // plan), found when the file opened: offered until opened or discarded,
  // after the recovery copy, and not once that is restored.
  const [reportsWaiting, setReportsWaiting] = useState<KeptReview[]>([]);
  // How many of their Discards have failed, each said in their question (#1821).
  const [reportDiscardsFailed, setReportDiscardsFailed] = useState(0);
  // A copy that cannot be read, by its code, asked about: to keep or to
  // discard (#1783). `another` when one was asked about before it.
  const [unreadCopy, setUnreadCopy] = useState<{ code: string; another: boolean } | null>(null);
  const unreadAsked = useRef(false);
  // The next copy is being looked for, or one is being answered: no other
  // question of the opening is asked before it is known (I5, RR11).
  const [copiesSought, setCopiesSought] = useState(false);
  const seeking = useRef<object | null>(null);
  // What could not be read as the file opened, by its codes: said with what
  // is answered of the others, not lost to it.
  const openingUnread = useRef<string[]>([]);
  // The report being discarded, until it is gone or could not be.
  const reportGoing = useRef<string | null>(null);

  // A file given before the core is ready waits for it.
  // A file read, or one refused by its size (`bytes` null), before the core started.
  const [pending, setPending] = useState<{ name: string; bytes: Uint8Array | null; size: number; request: number } | null>(null);
  // Each open is numbered, so a slower earlier read cannot replace the file
  // chosen last.
  const latest = useRef(0);
  // The revision on screen, or null. A relayout (language, text size) shows a
  // diagram only of that revision, and only a newer layout of it.
  const shown = useRef<number | null>(null);
  // The revision the last edit put on screen, as `shown` holds it: for what
  // follows from the history of a revision once it is the one on screen.
  const [reached, setReached] = useState<number | null>(null);
  /**
   * The edits applied lately: the revision on screen when each was sent, and
   * the one it made. A command asked at a revision these alone have moved on
   * from was asked on the same screen as they were, by the click that sent
   * them (a text field left by it), and follows them ({@link followingEdits}),
   * for as long as a click takes: a second after, it is refused again.
   */
  const followed = useRef<{ from: number; made: number; at: number }[]>([]);
  // A relayout answered for a revision newer than the one on screen: an edit
  // is on its way, and reads its picture again once shown, so a language or
  // text size chosen meanwhile is not lost.
  const missed = useRef(false);
  /**
   * The newest revision an edit of the page's made in the core: ahead of the
   * one on screen while its diagram waits, for a slow layout or the Japanese
   * faces (#1744). Null while no edit was made of the file open.
   */
  const applied = useRef<number | null>(null);
  /**
   * The newest revision made by what a command does not follow: an undo, a
   * redo, a proposal shown or closed, a recovery copy restored, or the core
   * on its own (#1745). One decided on a screen before it is refused.
   */
  const taken = useRef(0);
  /** Of those, the newest that showed a proposal or the case in its place: nothing asked of the one reaches the other. */
  const crossed = useRef(0);
  /**
   * What the core showed from each revision on, the case (null) or a
   * proposal: an Undo waiting its turn is of what was on screen when it was
   * pressed (#1997). `by` an accept or Undo itself, where it was not the
   * user's going from one to the other. `review` the count of the reviews
   * opened: a proposal's id says nothing of its review.
   */
  const crossings = useRef<{ revision: number; proposal: string | null; review: number; by: 'accept' | 'undo' | null }[]>([]);
  /** The revision Undo itself closed or opened a proposal at. */
  const undoCrossed = useRef<number | null>(null);
  /** The edits not yet shown, or refused. */
  const inflight = useRef(new Set<Promise<TextOutcome>>());
  /** Of those, the ones the core has not yet answered: what a question or a save waits for (#1744). */
  const applying = useRef(new Set<Promise<TextOutcome>>());
  /** Of those, the ones a later command is not to overtake: not given to the core yet, waiting for the answers before them, or a proposal shown or closed. */
  const held = useRef(new Set<Promise<void>>());
  /** Undos and redos on their way: a key held down sends no more until they are answered, since Edit ▸ Undo's state is of the revision before them. */
  const undoing = useRef(new Set<Promise<unknown>>());
  /**
   * Counts the user's edits sent, the changes of the review, an agent's too,
   * and the files opened and closed: an answer asked before one of them does
   * not say what may be lost after it.
   */
  const moments = useRef(0);
  /**
   * Counts what the user did that Undo takes back: edits, accepts and
   * decisions, not an undo or a redo, a proposal shown, or what an agent
   * filed. An Undo waiting its turn is of none made after it was pressed.
   */
  const doings = useRef(0);
  /** What was said of each edit, by the revision it made: an Undo or a Redo says it of the one it takes back (#2023). */
  const saidOf = useRef(new Map<number, DocumentState>());
  /** Counts the commands sent for what is shown: edits, undos, redos, and proposals opened and closed; not what an agent filed. */
  const commands = useRef(0);
  /** How many changes of the review are on their way, or not yet in the history read. */
  const reviewing = useRef(0);
  /** The moment the last open began at: what is changed while its file is read was not asked about. */
  const begun = useRef(0);
  /** Counts the times what was open went: opened over, closed, or not read. */
  const gone = useRef(0);
  /** Counts the reviews opened in place of the one there was, each case's own aside (#1783). */
  const reviewsOpened = useRef(0);
  /** The reviews being opened now, by the core or in its dialog, each with what ends the waits for it. */
  const reviewOpening = useRef(new Map<Promise<void>, () => void>());
  const showRelayout = useCallback((next: DiagramAt | null) => {
    if (next && shown.current !== null && next.revision > shown.current) missed.current = true;
    setDiagram((current) => newerDiagram(current, next, shown.current));
  }, []);
  const coreRef = useRef<Laned | null>(null);
  coreRef.current = core;
  // The diagram on screen, for an edit to say what it replaced.
  const diagramRef = useRef(diagram);
  diagramRef.current = diagram;
  const outlineRef = useRef(outline);
  outlineRef.current = outline;
  /** Nothing is open on the page: the welcome page shows. */
  const clear = useCallback(() => {
    shown.current = null;
    gone.current += 1;
    notAhead();
    applied.current = null;
    taken.current = 0;
    crossed.current = 0;
    undoCrossed.current = null;
    crossings.current = [];
    // The edits of the file before, whose diagrams may never come: nothing of the next one waits for them.
    inflight.current = new Set();
    applying.current = new Set();
    held.current = new Set();
    undoing.current = new Set();
    for (const end of [...reviewOpening.current.values()]) end();
    moments.current += 1;
    followed.current = [];
    setReached(null);
    setDiagram(null);
    setOutline(null);
    setPackages([]);
    setProblems(null);
    problemsAsked.current += 1;
    setProblemsChecking(false);
    setProblemsUnread(false);
    setReviewStale(false);
    setFileName(null);
    setReading(false);
    setOpening(null);
    setHistory(null);
    setRecovery(null);
    setUnreadCopy(null);
    setReportsWaiting([]);
    seeking.current = null;
    setCopiesSought(false);
    openingUnread.current = [];
    unreadAsked.current = false;
    reportGoing.current = null;
    setReportDiscardsFailed(0);
  }, [setOutline, notAhead]);
  /** A read that failed, unless a later request has started: nothing is open, in the core too. */
  const unreadable = useCallback(
    (request: number, error?: unknown) => {
      if (request !== latest.current) return;
      clear();
      setState({ kind: error instanceof StartError ? 'fontsMissing' : 'unreadable' });
      void coreRef.current?.close();
    },
    [clear],
  );
  /**
   * Reads the problem list on its own, so that a failure to read the rest
   * of an edit's answers does not leave it at an older revision; shown only
   * if it is of the revision on screen.
   */
  const readProblems = useCallback((on: Laned, request: number) => {
    const revision = shown.current;
    if (revision === null) return;
    problemsAsked.current += 1;
    const asked = problemsAsked.current;
    setProblemsChecking(true);
    // Dropped unsent once another revision is on screen, another file is
    // opened or the list is asked again: each of those asks for its own.
    on.derived('problems', revision, () => request === latest.current && asked === problemsAsked.current).then(
      (listed) => {
        // Dropped with nothing asked since (another open begun that came to
        // nothing): the list shown is checked by its revision alone.
        if (listed !== DROPPED && request === latest.current && listed && listed.revision === shown.current) {
          setProblems(listed);
          setProblemsUnread(false);
        }
        if (asked === problemsAsked.current) {
          setProblemsChecking(false);
          setReviewStale(false);
        }
      },
      () => {
        if (asked === problemsAsked.current) {
          setProblemsChecking(false);
          setReviewStale(false);
          // A list held before stays, marked as before; with none, the
          // page says the case's problems could not be read.
          setProblemsUnread(true);
        }
      },
    );
  }, []);
  /**
   * A linked file read, or not (SF3 of docs/roadmap/modular-files.md): the
   * away elements that cite it are drawn again, as for another language,
   * at the same revision; the tree and the problem list are read again.
   */
  const relinked = useCallback(async () => {
    if (!core) return;
    const request = latest.current;
    let next, rows;
    try {
      [next, rows] = await Promise.all([core.diagram(), core.outline()]);
    } catch (error) {
      if (request === latest.current) setState(relayoutFailed(error));
      return;
    }
    if (request !== latest.current) return;
    showRelayout(next);
    if (rows && rows.revision === shown.current) setOutline(rows);
    readProblems(core, request);
  }, [core, showRelayout, readProblems, setOutline]);
  /**
   * Offers the desktop's next copy set aside beside the file (#1088), once
   * the one before it is answered or there was none, unless a later request
   * has started. One this version cannot read is asked about, to keep or to
   * discard (#1783). One not read now is said, as the file's own is (R7),
   * with what could not be read before it: every one, not the last alone
   * (#1106).
   */
  const offerNext = useCallback((on: Core, request: number) => {
    const search = {};
    seeking.current = search;
    setCopiesSought(true);
    const over = () => {
      if (seeking.current === search) setCopiesSought(false);
    };
    nextOffer(on.recovery).then(({ offered, refused, unreadable }) => {
      over();
      if (request !== latest.current) return;
      if (unreadable.length > 0) {
        openingUnread.current = [...openingUnread.current, ...unreadable];
        const codes = openingUnread.current;
        // After what was answered just before, which stands.
        setState((said) => (said.kind === 'recoveryDiscarded' || said.kind === 'recoveryNotDiscarded' || said.kind === 'unreadCopyKept' ? { ...said, unread: codes } : { kind: 'recoverySetAside', codes }));
      }
      if (offered) setRecovery(offered);
      if (refused !== null) {
        setUnreadCopy({ code: refused, another: unreadAsked.current });
        unreadAsked.current = true;
      }
    }, over);
  }, []);
  /** `state`, with what could not be read as the file opened, if anything. */
  const withNotRead = useCallback(<S extends DocumentState>(state: S): S => (openingUnread.current.length > 0 ? { ...state, unread: openingUnread.current } : state), []);
  const refreshRecent = useCallback((on: Core) => {
    // A list that is slow, or never comes, does not keep the welcome page's
    // actions from the user: they show, and the list when it does (#1486).
    const waited = setTimeout(() => setRecentRead(true), RECENT_WAIT);
    const read = (files: RecentFile[]) => {
      clearTimeout(waited);
      setRecent(files);
      setRecentRead(true);
    };
    on.recent.list().then(read, () => read([]));
  }, []);
  /**
   * Shows what an open gave, unless a later request has started: the diagram
   * of a file that opened, or its refusal. The core may have read the bytes
   * itself (a file named at start, or chosen in the desktop's open dialog).
   */
  const show = useCallback(
    async (on: Laned, opening: () => Promise<OpenedFile>, request: number) => {
      coreAhead.current.add(request);
      try {
        const { name, result } = await opening();
        const isOpen = result.result === 'opened';
        // A case of more than one module opens on its modules, the whole
        // case's architecture view (#1304), before its diagram is drawn.
        const listed = isOpen ? await on.packages() : [];
        // Not once a later open has started: the view asked for would be that file's.
        if (request === latest.current && opensOnModules(listed)) await on.showArchitecture(null);
        // The diagram first; the problem list after, as a background
        // answer, the status bar's counts with it (RS7 (b)).
        const [next, rows, held, past, found, waiting] = isOpen
          ? await Promise.all([
              on.diagram(),
              on.outline(),
              listed,
              on.history(),
              // A copy that cannot be found is no copy: the file opens all the same.
              // Nor is one looked for once a later open or a close has started.
              request === latest.current ? on.recovery.found(name).catch(() => null) : null,
              request === latest.current && on.handedOver ? on.handedOver.waiting(name).catch(() => 'notRead' as const) : null,
            ])
          : [null, null, [], null, null, null];
        if (request !== latest.current) return;
        clear();
        shown.current = isOpen ? result.revision : null;
        if (isOpen) {
          fileShown();
          setOpened((count) => count + 1);
          saidOf.current.clear();
        }
        setState(result.result === 'refused' && result.code === OPEN_CANCELLED ? { kind: 'openCancelled', name } : { kind: 'result', result });
        setDiagram(next);
        setOutline(rows);
        setPackages(held);
        setHistory(past);
        setReviewStale(false);
        if (isOpen) readProblems(on, request);
        setFileName(isOpen ? name : null);
        // What could not be read, each said: a copy, a review kept (#1821).
        const asks = found?.result === 'unreadable' && asksToDiscard(found.code);
        const unread = [...(found?.result === 'unreadable' && !asks ? [found.code] : []), ...(waiting === 'notRead' ? [REPORT_NOT_READ] : [])];
        if (found?.result === 'found') setRecovery(offeredOf(found, false));
        if (asks) {
          setUnreadCopy({ code: found.code, another: false });
          unreadAsked.current = true;
        }
        openingUnread.current = unread;
        if (unread.length > 0) setState({ kind: 'recoverySetAside', codes: unread });
        setReportsWaiting(waiting === 'notRead' || waiting === null ? [] : waiting);
        refreshRecent(on);
        // With none of its own to offer, the desktop's copies set aside
        // beside the file come next (#1088).
        if (isOpen && found?.result !== 'found' && !asks) offerNext(on, request);
      } catch (error) {
        // The Japanese faces a case needs, not fetched, are said as such (#1124).
        unreadable(request, error);
      }
    },
    [clear, readProblems, refreshRecent, unreadable, offerNext, setOutline],
  );
  const open = useCallback(
    async (name: string, bytes: Uint8Array, request: number) => {
      // A later request has started: this one must not reach the core, which
      // holds one document, nor wait for it.
      if (request !== latest.current) return;
      if (!core) {
        setPending({ name, bytes, size: bytes.length, request });
        return;
      }
      await show(
        core,
        async () => {
          // The name goes too: an agent's answers name the case by it (DL13).
          sentFor.current = request;
          const result = await core.open(bytes, name);
          // A file the page read itself: the shell keeps it as a recent file
          // if it can. The diagram does not wait for the copy to be written.
          void core.recent.remember(name, bytes, result);
          return { name, result };
        },
        request,
      );
    },
    [core, show],
  );
  /**
   * Starts a request: the bytes it reads open only if no later one started.
   * With the `name` of a file still to be opened, the page shows the open
   * on its way (RS9); a file the shell has opened already has none.
   */
  const begin = (name?: string | null) => {
    latest.current += 1;
    begun.current = moments.current;
    setReading(true);
    if (name !== undefined) {
      openings.current += 1;
      setOpening({ id: openings.current, name, phase: null });
    }
    return latest.current;
  };
  /**
   * A file larger than a case is read (SD14): refused by its size, unread,
   * with SACM-SEC-003 as the core refuses it, and nothing open after it, in
   * the core too (#910). Before the core has started, it waits for it, as a
   * file read does.
   */
  const tooLarge = useCallback(
    (name: string, size: number, request: number) => {
      if (request !== latest.current) return;
      if (!core) {
        setPending({ name, bytes: null, size, request });
        return;
      }
      void show(
        core,
        async () => {
          sentFor.current = request;
          // Nothing open after it; a close that fails does not hide why.
          await core.close().catch(() => undefined);
          return { name, result: caseTooLarge(size) };
        },
        request,
      );
    },
    [core, show],
  );
  useEffect(() => {
    if (core && pending) {
      setPending(null);
      if (pending.bytes) void open(pending.name, pending.bytes, pending.request);
      else tooLarge(pending.name, pending.size, pending.request);
    }
  }, [core, pending, open, tooLarge]);

  // The core starts once, in the language the page opened in. A start that
  // is no longer wanted (StrictMode runs effects twice in development) frees
  // its core.
  const [startLanguage] = useState(initialLanguage);
  useEffect(() => {
    let wanted = true;
    let started: Core | null = null;
    start(startLanguage).then(
      (core) => {
        if (!wanted) {
          core.dispose();
          return;
        }
        started = core;
        setCore(withLanes(core, () => shown.current, reportSent));
        setState({ kind: 'empty' });
      },
      (error: unknown) => {
        if (!wanted) return;
        const known = error instanceof StartError;
        setState({ kind: 'failed', code: known ? error.code : 'core', detail: known ? error.detail : '', cause: known ? error.cause : null });
      },
    );
    return () => {
      wanted = false;
      started?.dispose();
    };
  }, [start, startLanguage]);

  /**
   * Takes the history read with a diagram in another language, as soon as it
   * is answered: the diagram may wait for its fonts, and what a save says
   * meanwhile is newer (#1767). Over the same revision's alone, so an edit's
   * newer history is never put back, and not while the core may hold another
   * file than the page shows.
   */
  const sameRevision = useCallback((past: History) => {
    if (shown.current === null || coreAhead.current.size > 0) return;
    setHistory((now) => ((now === null ? shown.current : now.revision) === past.revision ? past : now));
  }, []);

  // The interface's language: what the core writes a text in when none is
  // named, and where it starts the texts of a case (#1690), so a file's are
  // read again. A case the user has chosen a language for keeps that one.
  useEffect(() => {
    if (!core) return;
    let current = true;
    core
      .setLanguage(language)
      .then(() =>
        Promise.all([
          core.diagram(),
          core.outline(),
          // A pattern's description, read with the history, follows the language too (R33).
          core.history().then((past) => {
            if (current) sameRevision(past);
          }),
        ]),
      )
      .then(
        ([next, rows]) => {
          if (!current) return;
          showRelayout(next);
          // The tree's names follow the language, as the nodes' do.
          if (rows && rows.revision === shown.current) setOutline(rows);
        },
        (error: unknown) => {
          if (current) setState(relayoutFailed(error));
        },
      );
    // With nothing open no diagram wants the Japanese faces the switch
    // fetches (#1124): a fetch that failed is said on its own.
    if (language === 'ja' && shown.current === null) {
      core.japaneseFaces?.().catch((error: unknown) => {
        if (current && shown.current === null) setState(relayoutFailed(error, false));
      });
    }
    return () => {
      current = false;
    };
  }, [core, language, showRelayout, setOutline, sameRevision]);

  /**
   * The language the case's texts are read in (#1690), as the language
   * switch and its key choose it: the diagram and the tree are read again,
   * at the same revision, as for a text size. `follow` moves the view with
   * the new layout, before it is drawn.
   */
  const [askLanguage] = useState(languageAsks);
  const readIn = useCallback(
    async (tag: string, follow: (before: DiagramAt | null, next: DiagramAt) => void) => {
      if (!core) return;
      const request = latest.current;
      await askLanguage({
        current: () => request === latest.current,
        tell: () => core.readIn(tag),
        draw: async (wanted) => {
          // A pattern's own description comes with the history.
          const read = core.history().then((past) => {
            if (wanted()) sameRevision(past);
            return past;
          });
          const [next, rows, past, held] = await Promise.all([core.diagram(), core.outline(), read, core.packages()]);
          if (!wanted()) return false;
          const before = diagramRef.current;
          if (next && newerDiagram(before, next, shown.current) === next) follow(before, next);
          showRelayout(next);
          if (rows && rows.revision === shown.current) setOutline(rows);
          // The names of the modules, as with the diagram.
          if (past.revision === shown.current) setPackages(held);
          return true;
        },
        fail: (error) => setState(relayoutFailed(error)),
      });
    },
    [core, askLanguage, showRelayout, setOutline, sameRevision],
  );

  // View ▸ Draw shared elements once (#996): given to the core before a
  // file named at start opens, as the language is, and the diagram laid out
  // again when it changes. Nothing of the case changes: the same revision.
  useEffect(() => {
    if (!core) return;
    let current = true;
    core
      .setSharedLeaves(sharedOnce)
      .then((changed) => (changed && current ? core.diagram() : undefined))
      .then(
        (next) => {
          if (next !== undefined && current) showRelayout(next);
        },
        (error: unknown) => {
          if (current) setState(relayoutFailed(error));
        },
      );
    return () => {
      current = false;
    };
  }, [core, sharedOnce, showRelayout]);

  // The desktop application opens a file named on its command line.
  useEffect(() => {
    if (!core) return;
    let wanted = true;
    core.initialFile().then(
      (file) => {
        if (!wanted) return;
        setAsked(true);
        if (!file) return;
        const request = begin();
        void show(core, async () => file, request);
      },
      () => {
        if (wanted) setAsked(true);
      },
    );
    refreshRecent(core);
    return () => {
      wanted = false;
    };
  }, [core, show, refreshRecent]);

  // Each phase of an open on its way, as the core starts it (RS9), shown
  // only while the open the page last sent is of its latest request: not
  // an older open's while the page still reads the next file, nor one given
  // up by File ▸ Close or Cancel. A file the desktop's open dialog chose is
  // first heard of here, with its name.
  useEffect(
    () =>
      core?.onOpenPhase(({ phase, name }) => {
        if (sentFor.current !== latest.current) return;
        setOpening((now) => {
          if (now) return { ...now, phase, name: now.name ?? name };
          openings.current += 1;
          return { id: openings.current, name, phase };
        });
      }),
    [core],
  );

  /**
   * Cancels the open on its way (RS8): nothing is open after it, as the
   * plan has it, and the status bar says so. The core stops the open where
   * it is in one (the worker stopped, or refused at its next phase); the
   * page drops whatever of it is still to come, the file it is reading or
   * the answers it is reading, and the core closes what it may have opened.
   */
  const cancelOpen = () => {
    if (!core) return;
    const name = opening?.name ?? '';
    const kept = changedSince();
    latest.current += 1;
    if (kept) {
      // Changed while the file was read, which nothing asked about: it stays open.
      stays(latest.current);
      setState({ kind: 'openCancelled', name });
      return;
    }
    core.cancelOpen().catch(() => undefined);
    clear();
    setState({ kind: 'openCancelled', name });
    void core.close();
  };

  // In development and the browser tests, `?sample=<file>` opens a sample
  // case; a production build has no samples, and no such switch (GP15).
  useEffect(() => {
    if (!import.meta.env.DEV && import.meta.env.MODE !== 'e2e') return;
    const sample = new URLSearchParams(location.search).get('sample');
    if (!core || !sample) return;
    const request = begin(sample);
    fetch(`/samples/${encodeURIComponent(sample)}`)
      .then((response) => (response.ok ? response.arrayBuffer() : Promise.reject(new Error(String(response.status)))))
      .then((buffer) => open(sample, new Uint8Array(buffer), request))
      .catch(() => unreadable(request));
  }, [core, open, unreadable]);

  /**
   * Whether the case open was changed while the file of the last open was
   * read, before the core was given it: what asked before the open did not
   * ask about that. A field still typed in is left first.
   */
  const changedSince = (): boolean => {
    if (shown.current === null || coreAhead.current.size > 0) return false;
    leaveField();
    return moments.current !== begun.current;
  };
  /**
   * The file open stays, the open `request` having come to nothing before the
   * core was given its file: its problem list, which the request dropped if
   * it was on its way, is read again, and its history, so the proposals still
   * to be made again are asked for again (RS6). An edit sent before the open
   * and not drawn is drawn for this request, its own answer being dropped.
   */
  const stays = (request: number) => {
    setReading(false);
    setOpening(null);
    if (!core) return;
    readProblems(core, request);
    core.history().then(
      (past) => {
        if (request !== latest.current) return;
        setHistory(past);
        if (shown.current !== null && past.revision > shown.current) take(past.revision);
      },
      () => {
        const made = revisionApplied();
        if (request === latest.current && made !== null && made > (shown.current ?? 0)) take(made);
      },
    );
  };
  /**
   * Gives the core the file read for `request`, with `go`, unless a later
   * open has started. What is open is replaced only once `ask` is answered
   * again when it was changed while the file was read (#1744). Where
   * something else was asked for since, though its question is not answered
   * yet (`wanted`), the file gives way to that (#1775).
   */
  const replace = (request: number, name: string, ask: Asking, wanted: () => boolean, go: (request: number) => void) => {
    if (request !== latest.current) return;
    if (!wanted()) {
      stays(request);
      return;
    }
    if (!changedSince()) {
      go(request);
      return;
    }
    stays(request);
    ask(() => go(begin(name)));
  };
  /** Says `why` the file of `request` was not read; what was changed meanwhile stays open (#1744). */
  const notRead = (request: number, why: DocumentState, wanted: () => boolean) => {
    if (request !== latest.current) return;
    if (!wanted() || changedSince()) stays(request);
    else {
      clear();
      void core?.close();
    }
    setState(why);
  };

  /** `wanted`: whether nothing else was asked for since. */
  const openFile = (file: File | undefined, ask: Asking = goesOn, wanted: () => boolean = () => true) => {
    if (!file) return;
    const request = begin(file.name);
    // Its size first: a file over the cap is never read whole (#910).
    readCapped(file, CASE_BYTES_MAX).then(
      (read) => replace(request, file.name, ask, wanted, (mine) => (read.kind === 'bytes' ? void open(file.name, read.bytes, mine) : tooLarge(file.name, read.size, mine))),
      () => notRead(request, { kind: 'unreadable' }, wanted),
    );
  };

  /** The example the welcome page offers: a file built into the application. */
  const openExample = (ask: Asking = goesOn, wanted: () => boolean = () => true) => {
    const request = begin(EXAMPLE_NAME);
    fetch(exampleUrl)
      .then((response) => (response.ok ? response.arrayBuffer() : Promise.reject(new Error(String(response.status)))))
      .then(
        (buffer) => replace(request, EXAMPLE_NAME, ask, wanted, (mine) => void open(EXAMPLE_NAME, new Uint8Array(buffer), mine)),
        () => notRead(request, { kind: 'exampleMissing' }, wanted),
      );
  };

  /**
   * File ▸ New Case and the welcome page's New case (W51): a case with no
   * file, `name` until it is saved, its packages named `caseName` and
   * `packageName` in the interface's words. Not a recent file: there is no
   * file to open again.
   */
  const newCase = useCallback(
    (name: string, caseName: string, packageName: string) => {
      if (!core) return;
      const request = begin(name);
      sentFor.current = request;
      void show(core, async () => ({ name, result: await core.newCase(name, caseName, packageName) }), request);
    },
    [core, show],
  );

  /**
   * File ▸ New pattern… (W64): a pattern with no file, `name` until it is
   * saved, named `patternName` with `identifier` and `version`, its
   * argument package `packageName`. Not a recent file, as a new case is not.
   */
  const newPattern = useCallback(
    (name: string, patternName: string, packageName: string, identifier: string, version: string) => {
      if (!core) return;
      const request = begin(name);
      sentFor.current = request;
      void show(core, async () => ({ name, result: await core.newPattern(name, patternName, packageName, identifier, version) }), request);
    },
    [core, show],
  );

  /**
   * Opens the new pattern an agent proposed as `id`, once accepted (TP18 b;
   * pattern templates plan, T8), as a new pattern opens: with no file,
   * named `name`, its changes not saved.
   */
  const openProposedPattern = useCallback(
    (name: string, id: string) => {
      if (!core) return;
      const request = begin(name);
      sentFor.current = request;
      void show(core, async () => ({ name, result: await core.openProposedPattern(name, id) }), request);
    },
    [core, show],
  );

  /**
   * Opens a file the shell keeps (`reading`, given whether this request is
   * still the latest), named `name` while it is on its way: a recent file,
   * or a file of the pattern library. One no longer there opens nothing, the
   * file open stays, and `gone` is said.
   */
  const openKept = (name: string | null, reading: (wanted: () => boolean) => Promise<OpenedFile | null>, gone: 'recentGone' | 'libraryGone') => {
    if (!core) return;
    const request = begin(name);
    sentFor.current = request;
    // The shell reads the file and opens it in one call, and answers the
    // calls in order: an edit sent from here on would be made after it.
    coreAhead.current.add(request);
    reading(() => request === latest.current).then(
      (file) => {
        if (!file) notAhead(request);
        if (file) {
          void show(core, async () => file, request);
          return;
        }
        if (request !== latest.current) return;
        // An open given up for this one had reached the core: what was open is gone there.
        if (coreAhead.current.size > 0) {
          clear();
          void core.close();
          setState({ kind: gone });
          refreshRecent(core);
          return;
        }
        // No longer there: off the list, and said so. The core was not
        // touched, so what was open stays open.
        refreshRecent(core);
        stays(request);
        setState({ kind: gone });
      },
      () => unreadable(request),
    );
  };

  const openRecent = (id: string) => {
    if (!core) return;
    openKept(recent.find((file) => file.id === id)?.name ?? null, (wanted) => core.recent.open(id, wanted), 'recentGone');
  };

  /** A file of the pattern library (TP9), a folder's or a copy picked, opened as a recent file is. */
  const openLibrary = (id: string, name: string) => {
    if (!core) return;
    openKept(name, (wanted) => core.library.open(id, wanted), 'libraryGone');
  };

  /** A pattern shipped with the application (TP9): a file of the build, opened as the example is. */
  const openShipped = (name: string, text: string) => {
    const request = begin(name);
    void open(name, new TextEncoder().encode(text), request);
  };

  const clearRecent = () => {
    if (!core) return;
    // A file chosen while the list clears says its own news, not this; and
    // news already on the line, such as why an open was refused, stays.
    // A clear that failed is said over it: the list alone does not show it.
    const request = latest.current;
    const finish = (kind: 'recentCleared' | 'recentClearFailed') => {
      refreshRecent(core);
      if (latest.current !== request) return;
      setState((now) =>
        kind === 'recentClearFailed' || now.kind === 'empty' || now.kind === 'starting' || now.kind === 'recentClearFailed' || now.kind === 'recentCleared' ? { kind } : now,
      );
    };
    core.recent.clear().then(
      () => finish('recentCleared'),
      () => finish('recentClearFailed'),
    );
  };

  /** File ▸ Close: nothing is open after, in the core too, and the welcome page shows. */
  /** Closes the file; the promise settles once the core has, and what is kept to recover it is gone. */
  const closeFile = (): Promise<void> => {
    begin();
    clear();
    setState({ kind: 'empty' });
    return core ? core.close() : Promise.resolve();
  };

  /**
   * The desktop's own open dialog, which knows the file's path; in the
   * browser, `fallback` (the file input).
   */
  const chooseFile = useCallback(
    (fallback: () => void) => {
      const dialog = core?.openDialog;
      if (!core || !dialog) {
        fallback();
        return;
      }
      // Numbered once a file is chosen: a cancelled dialog leaves an open in
      // progress alone. The core has read the file by then. An open the user
      // cancelled meanwhile, or gave up for another, is not shown.
      const asked = latest.current;
      sentFor.current = asked;
      const done = () => latest.current === asked;
      // As in openKept: the dialog's answer comes once the core has the file.
      coreAhead.current.add(DIALOG);
      dialog().then(
        (file) => {
          if (!file) notAhead(DIALOG);
          if (done() && file) void show(core, async () => file, begin());
        },
        () => {
          if (done()) unreadable(begin());
        },
      );
    },
    [core, show, unreadable, notAhead],
  );

  /**
   * File ▸ Import GSN Metamodel File… (GF-2): the file open read-only
   * imported as a SACM 2.3 case, written to a new file (downloaded in the
   * browser) as `name` or where the user chooses, and shown in its place,
   * as an open is. Answers the refusals, nothing written and the file still
   * open; or whether it was imported, or the save dialog cancelled. Thrown,
   * the shell failed: the file written, if any, did not open. `source` is
   * the name of the file imported, which the status line says.
   */
  const importGsnMetamodel = useCallback(
    async (source: string, name: string): Promise<ImportRefusal[] | 'imported' | 'cancelled'> => {
      if (!core) return 'cancelled';
      // Numbered once the file is written, as the open dialog's open is: a
      // cancelled dialog leaves the file read-only shown as it is.
      const asked = latest.current;
      sentFor.current = asked;
      const imported = await core.importGsnMetamodel(name);
      if (imported.result === 'refused') return imported.refusals;
      if (imported.result === 'cancelled') return 'cancelled';
      if (latest.current !== asked) return 'imported';
      const request = begin();
      await show(core, async () => imported.file, request);
      // Said as an import, from the file it was made of, once it is shown.
      if (request === latest.current && imported.file.result.result === 'opened') {
        setState({ kind: 'imported', source, name: imported.file.name, downloaded: core.saveAs === null });
      }
      return 'imported';
    },
    [core, show],
  );

  /** Counts the saves sent, and the last of them that has said how it went: an edit drawn after one sent since it leaves that on the status line. */
  const savesSent = useRef(0);
  const savesSaid = useRef(0);
  /** The history as last drawn, for one the core cannot give. */
  const historyDrawn = useRef(history);
  historyDrawn.current = history;
  /** The revision the core holds once the edits asked are applied: the one on screen, or an edit's not drawn yet. */
  const revisionApplied = useCallback((): number | null => (shown.current === null ? null : Math.max(shown.current, applied.current ?? 0)), []);
  /**
   * Runs a command and shows what it gave: the new revision's diagram and
   * trees, with `onShown` told in the same update so the view follows before
   * it is painted. Its history is taken on its own, as soon as it is
   * answered: the case is changed, and not saved, whatever becomes of its
   * diagram (#1744). A refusal changes nothing and says why. `about` is
   * the kind of node an add was asked for, which a refusal names. Answers
   * what the core made of it.
   */
  const runEdit = useCallback(
    async (
      /** Told what the core made of it, once what shows it is asked for: a command after it is sent behind those. */
      answered: (outcome: TextOutcome) => void,
      run: (on: Core) => Promise<EditResult>,
      what: EditKind,
      anchor: string | null,
      about: NodeKind | null,
      onShown: EditShown,
      said?: DocumentState,
      /** An add's: the relationship it joins as a premise that keeps its description (#944). */
      described: string[] = [],
      /** Asked as a refusal comes: the element whose field says it too, or null (#1300). The status line's is marked so. */
      refusedAtField: () => string | null = () => null,
    ): Promise<TextOutcome> => {
      const on = coreRef.current;
      const unanswered = heardBy();
      const refusalHeard = refusalHeardBy();
      if (!on || shown.current === null) return 'refused';
      // Not refused, which would mark the field: its file is on its way out.
      if (coreAhead.current.size > 0) return 'unchanged';
      const request = latest.current;
      const file = gone.current;
      const from = shown.current;
      // Undo, redo and a proposal change the argument other than the click
      // that sent them: a command decided before they are shown is refused.
      const followable = what !== 'undo' && what !== 'redo' && what !== 'proposal' && what !== 'restore' && what !== 'taken';
      const savesBefore = savesSent.current;
      let result: EditResult;
      try {
        result = await run(on);
      } catch {
        if (request === latest.current) setState({ kind: 'relayoutFailed' });
        unanswered?.();
        return 'refused';
      }
      // A save on accept (SG9) wrote a file: the recent files follow, as
      // after File ▸ Save. One that wrote less than asked is said below
      // even where the accept's own status is not shown.
      if (said?.kind === 'proposalAccepted' && said.saved?.result === 'saved') refreshRecent(on);
      const sayTheSave = () => {
        if (saveNeedsSaying(said) && said) setState(said);
      };
      // A text set to what it was: nothing to show.
      if (result.result === 'unchanged') return 'unchanged';
      // A recovery copy of the same document restored its findings alone
      // (FI12): the problem list has them; the diagram is as it was.
      // Not "Changes restored": there is nothing for Undo to take back.
      if (result.result === 'reviewed') {
        if (request === latest.current) {
          readProblems(on, request);
          if (what === 'restore') setState({ kind: 'findingsRestored' });
        }
        return 'applied';
      }
      const history = what === 'undo' || what === 'redo';
      if (result.result === 'refused') {
        // Edit ▸ Undo and Redo are greyed when there is nothing to do, so
        // AF-EDIT-008 comes only from keys sent before an answer: the undos
        // the user wanted were made, and the status says so already.
        const raced = history && result.code === 'AF-EDIT-008';
        const at = refusedAtField();
        refusalHeard?.(result.code, about);
        if (request === latest.current && !raced) setState({ kind: 'editRefused', code: result.code, about, ...(at !== null ? { atField: at } : {}) });
        return 'refused';
      }
      // A proposal opened or closed (PP3) shows another case: read again as
      // after an edit, with nothing added to select.
      const added = result.result === 'applied' ? result.element : null;
      const historyRead = on.history();
      historyRead.then(
        (past) => {
          // Never over a later edit's.
          if (request === latest.current) setHistory((now) => (now !== null && now.revision > past.revision ? now : past));
        },
        () => {
          // Changed, and not known to be saved: not saved, until it is known.
          // What a proposal shown holds is the review's.
          if (request === latest.current && what !== 'taken') {
            setHistory((now) => (now !== null && now.revision < result.revision ? { ...now, revision: result.revision, modified: true, reviewModified: now.reviewModified || now.proposal !== null || what === 'proposal' } : now));
          }
        },
      );
      let answers;
      try {
        const reads = Promise.all([
          on.diagram(),
          on.outline(),
          on.packages(),
          added ? on.element(added) : Promise.resolve(null),
          // One that cannot be read keeps nothing from being drawn.
          historyRead.catch(() => null),
        ]);
        // Of the file still open, an open begun meanwhile or not: one
        // cancelled leaves it there, and a command after it is then of what
        // this made (#1775).
        if (file === gone.current) {
          applied.current = Math.max(applied.current ?? 0, result.revision);
          if (!followable) taken.current = Math.max(taken.current, result.revision);
          if (what === 'proposal') {
            crossed.current = Math.max(crossed.current, result.revision);
            crossings.current.push({
              revision: result.revision,
              proposal: result.result === 'shown' ? (result.proposal ?? null) : null,
              review: reviewsOpened.current,
              by: said?.kind === 'proposalAccepted' ? 'accept' : undoCrossed.current === result.revision ? 'undo' : null,
            });
          }
        }
        answered('applied');
        answers = await reads;
      } catch (error) {
        // The core made the change but its new picture could not be read. The
        // revision on screen follows the core all the same, so the next menu
        // and relayout are taken as current and bring the picture back. Not
        // when a later edit is shown already, as an Undo of this one is.
        if (request === latest.current && shown.current !== null && shown.current <= result.revision) {
          shown.current = result.revision;
          setReached(result.revision);
          if (followable) followed.current = [...followed.current.slice(-15), { from, made: result.revision, at: performance.now() }];
          // Over what a save said meanwhile only if that says the case is saved.
          const refused = (now: DocumentState) => savesSaid.current > savesBefore && (now.kind === 'saveRefused' || now.kind === 'reviewSaveRefused');
          setState((now) => (refused(now) ? now : relayoutFailed(error)));
          readProblems(on, request);
        }
        sayTheSave();
        return 'applied';
      }
      const [next, rows, held, details] = answers;
      // Another file was opened meanwhile, or a later command is on its way or shown.
      if (request !== latest.current || !next || next.revision !== result.revision || (shown.current ?? 0) > result.revision) {
        sayTheSave();
        return 'applied';
      }
      shown.current = result.revision;
      setReached(result.revision);
      if (followable) followed.current = [...followed.current.slice(-15), { from, made: result.revision, at: performance.now() }];
      readProblems(on, request);
      onShown(diagramRef.current, next, anchor, added);
      // As every answer: shown only if no older a layout than the one shown.
      setDiagram((current) => newerDiagram(current, next, shown.current));
      if (rows && rows.revision === shown.current) setOutline(rows);
      setPackages(held);
      if (missed.current) {
        missed.current = false;
        void Promise.all([on.diagram(), on.outline()]).then(
          ([again, outlineAgain]) => {
            if (request !== latest.current) return;
            showRelayout(again);
            if (outlineAgain && outlineAgain.revision === shown.current) setOutline(outlineAgain);
          },
          () => undefined,
        );
      }
      // A save sent since this edit was has said more: how it went (#1744).
      if (savesSaid.current > savesBefore) {
        sayTheSave();
        return 'applied';
      }
      // What an edit of the user's did is said with the revision it made,
      // for the status line's Undo (UT3), a proposal accepted included: one
      // undo step. An undo, a redo, a proposal shown or closed and a
      // recovery restored are not edits Undo takes back alone.
      const undoable = followable || said?.kind === 'proposalAccepted';
      const marksTaken = result.result === 'applied' ? result.unmarked : undefined;
      const say = (next: DocumentState) => {
        if (undoable) saidOf.current.set(result.revision, next);
        setState({ ...next, ...(undoable ? { made: result.revision } : {}), ...(marksTaken ? { marksTaken } : {}) });
      };
      // A challenge recorded names the counter goal it made, read with it.
      if (said?.kind === 'challengeRecorded') say({ ...said, identifier: details?.identifier ?? said.identifier });
      else if (said) say(said);
      else if (what === 'proposal') {
        if (result.result === 'shown' && result.proposal) say({ kind: 'proposalShown', id: result.proposal });
      } else if (what === 'add') {
        if (details) say({ kind: 'added', added: details.kind, identifier: details.identifier, module: details.away?.module, described });
      } else if (what === 'challenge') {
        if (details) say({ kind: 'challenged', added: details.kind, identifier: details.identifier });
      } else if (what === 'acp') {
        if (details) say({ kind: 'acpAdded', identifier: details.identifier });
      } else if (what === 'undo' && result.result === 'applied' && result.reopened) say({ kind: 'proposalReopened', ids: result.reopened });
      else if (history) {
        const edit = result.result === 'applied' ? result.edit : undefined;
        const made = edit === undefined ? undefined : saidOf.current.get(edit);
        say({ kind: what === 'undo' ? 'undone' : 'redone', ...(made ? { what: made } : {}) });
      }
      else if (what === 'glossary') say({ kind: 'glossaryChanged' });
      else if (what === 'location') say({ kind: 'locationChanged' });
      else if (what !== 'remove' && what !== 'move' && what !== 'mark' && what !== 'restore' && what !== 'taken') say({ kind: 'textChanged', field: what });
      return 'applied';
    },
    [showRelayout, readProblems, refreshRecent, setOutline],
  );
  /**
   * The revision a command asked at `revision` is sent with, once the edits
   * `before` it are answered. Asked at the revision on screen, it follows
   * them, drawn or not: they are the user's own, made just before (a text
   * field left by the click that asked), and the command is of the argument
   * they make. So it does when those edits were sent from the same screen
   * and are applied, not yet shown. Asked at another revision, or before one
   * the core made on its own, it stays out of date and the core refuses it.
   */
  const following = useCallback(async (revision: number, before: readonly Promise<unknown>[]): Promise<number> => {
    // Applied already, before the screen showed them: WebKit leaves a field
    // on the press, and its text can be applied before the click is.
    const sameScreen = () => {
      const now = shown.current;
      if (now === null || now <= revision) return false;
      const lately = performance.now() - 1000;
      return followed.current.filter((edit) => edit.from === revision && edit.made > revision && edit.made <= now && edit.at >= lately).length === now - revision;
    };
    if (revision !== shown.current && !sameScreen()) return revision;
    if (before.length > 0) await Promise.allSettled(before);
    return taken.current > revision ? revision : (revisionApplied() ?? revision);
  }, [revisionApplied]);
  /** {@link following}, for what is asked of the diagram: once the edits on their way are drawn. */
  const followingEdits = useCallback((revision: number) => following(revision, [...inflight.current]), [following]);
  /**
   * `runEdit`, kept among the edits in flight until it is shown, and among
   * those being applied until the core has answered: a save and the next
   * command wait for the latter, so a text applied just before (a field left
   * by Ctrl+S) is in what is saved, and not for a diagram, which may never
   * come (#1744). None overtakes one asked before it that is not yet given to
   * the core, nor a proposal still being shown or closed; and one asked on a
   * screen before a proposal, or the case in its place, was shown is refused.
   * `run` is given what follows the edits sent before this one.
   */
  const edit: Edits['edit'] = useCallback(
    (run, what, ...rest) => {
      const before = [...applying.current];
      const ahead = [...held.current];
      // Those of the file open now: another has sets of its own.
      const [waiting, drawing, holding] = [applying.current, inflight.current, held.current];
      let answered: (outcome: TextOutcome) => void = () => undefined;
      const application = new Promise<TextOutcome>((resolve) => (answered = resolve));
      waiting.add(application);
      void application.then(() => waiting.delete(application));
      // Settled once the core has it: a later command waits for one held so.
      let give: () => void = () => undefined;
      const given = new Promise<void>((resolve) => (give = resolve));
      void given.then(() => holding.delete(given));
      void application.then(give);
      if (what === 'proposal' || (ahead.length > 0 && what !== 'taken')) holding.add(given);
      if (what !== 'taken') {
        moments.current += 1;
        commands.current += 1;
      }
      const said = rest[3];
      if (what === 'proposal' ? said?.kind === 'proposalAccepted' : what !== 'taken' && what !== 'undo' && what !== 'redo') doings.current += 1;
      const from = shown.current ?? 0;
      const inTurn = async (on: Core): Promise<EditResult> => {
        // What the core has made already waits for nothing.
        if (ahead.length > 0 && what !== 'taken') {
          await Promise.allSettled(ahead);
          // Another file meanwhile, on screen or in the core.
          if (applying.current !== waiting || coreAhead.current.size > 0) return { result: 'unchanged' };
        }
        if (crossed.current > from && what !== 'proposal' && what !== 'restore' && what !== 'taken') return { result: 'refused', code: 'AF-EDIT-009' };
        let waits = false;
        const made = run(on, (revision) => {
          const known = following(revision, before);
          waits = true;
          holding.add(given);
          // After `run` has gone on with it, which gives it to the core.
          void known.then(() => undefined).then(() => undefined).then(give);
          return known;
        });
        if (!waits && what !== 'proposal') give();
        return made;
      };
      const running = runEdit(answered, inTurn, what, ...rest);
      drawing.add(running);
      // One refused, one that changed nothing, or one the core did not answer.
      void running.then(answered, () => answered('refused')).finally(() => drawing.delete(running));
      return running;
    },
    [runEdit, following],
  );
  /** Shows the revision `made`, which the core holds with no edit of the page's to show it. */
  const take = useCallback(
    (made: number) => void edit(async () => ({ result: 'applied', revision: made, element: null, created: [], changed: [], deleted: [] }), 'taken', null, null, () => undefined),
    [edit],
  );
  /**
   * The history once the edits on their way are applied, drawn or not
   * (#1744): whether the case and its review have changes not saved, as a
   * question before replacing the case must know it. The last answer shown
   * can be older: a field left by the click that asked sends its text just
   * before. Null when nothing is open, the core did not answer, or another
   * file is opening, which the core would answer of once it has. `answered`:
   * null too where the page knows of an edit the core did not answer of, for
   * what Undo takes back next, which only the core knows (#1929).
   */
  const settledHistory = useCallback(async (answered = false): Promise<History | null> => {
    if (coreAhead.current.size > 0) return null;
    await Promise.allSettled([...applying.current]);
    const on = coreRef.current;
    if (!on || shown.current === null || coreAhead.current.size > 0) return null;
    try {
      return await on.history();
    } catch {
      if (answered) return null;
      // An edit the page does not know to be saved, and may not have drawn yet.
      const now = historyDrawn.current;
      return now !== null && applied.current !== null && applied.current > now.revision ? { ...now, revision: applied.current, modified: true, reviewModified: now.reviewModified || now.proposal !== null } : null;
    }
  }, []);
  /**
   * The revision the core holds once the edits on their way are answered, for
   * an Undo to be of it and of no edit made since. Known here, so that Undo
   * waits for no check the core is making. Null as {@link settledHistory} is.
   */
  const settledRevision = useCallback(async (): Promise<number | null> => {
    if (coreAhead.current.size > 0) return null;
    await Promise.allSettled([...applying.current]);
    return coreRef.current && coreAhead.current.size === 0 ? revisionApplied() : null;
  }, [revisionApplied]);
  /** Whether every edit on its way is taken, once each is answered: not where one is refused, as a text may be. */
  const editsTaken = useCallback(async (): Promise<boolean> => {
    const outcomes = await Promise.allSettled([...applying.current]);
    return !outcomes.some((outcome) => outcome.status === 'fulfilled' && outcome.value === 'refused');
  }, []);
  /** Tells one moment from another, as {@link moments} counts them. */
  const moment = useCallback(() => moments.current, []);
  /** Once every edit sent is drawn and said, for what is to be said after it. */
  const editsDrawn = useCallback(async () => void (await Promise.allSettled([...inflight.current])), []);
  /** Tells whether a command was sent since, as {@link commands} counts. */
  const commanded = useCallback(() => commands.current, []);
  /** Tells whether the user did anything Undo takes back since, as {@link doings} counts. */
  const done = useCallback(() => doings.current, []);
  /**
   * Told at a press of Undo or Redo: answers, at its turn, whether the core
   * shows another than was on screen then, the case or a proposal (#1997),
   * and whether Undo itself opened it. Going back to the case by an accept,
   * which was asked before the press where nothing was done since, or by an
   * Undo before this one, is followed.
   */
  const crossedSince = useCallback((): (() => 'user' | 'undo' | null) => {
    // Of what is drawn: one the core made and the page could not draw is not on screen.
    const pressed = diagramRef.current?.revision ?? shown.current ?? 0;
    return () => {
      const now = crossings.current.at(-1);
      const seen = crossings.current.filter((each) => each.revision <= pressed || (each.by !== null && each.proposal === null)).at(-1);
      const same = (now?.proposal ?? null) === (seen?.proposal ?? null);
      if (same && (!now?.proposal || now.review === seen?.review)) return null;
      return now?.by === 'undo' ? 'undo' : 'user';
    };
  }, []);
  /**
   * Told by Undo, as it closes or opens a proposal, the revision that made;
   * and `undone` false where what it closed it for was then not done: an
   * Undo after it does not follow it there.
   */
  const crossedByUndo = useCallback((revision: number, undone = true) => {
    undoCrossed.current = undone ? revision : null;
    for (const each of undone ? [] : crossings.current) if (each.revision === revision) each.by = null;
  }, []);
  /**
   * Whether an edit or a change of the review is on its way, or made and not
   * yet known in the history: what may be lost with the page (#1799).
   */
  const underWay = useCallback(() => applying.current.size > 0 || reviewing.current > 0 || (applied.current ?? 0) > (historyDrawn.current?.revision ?? 0), []);
  /**
   * Answers, whenever it is asked, whether the file open now still is, on the
   * page and in the core: for what is done in several steps, which goes no
   * further in another. A proposal's id says nothing of its case: they begin
   * at P1 in each (#1775). While the core may be given another file, by the
   * open dialog or a recent file read, the answer waits for what comes of it:
   * cancelled, or no longer there, the file is still the one open.
   */
  const sameFile = useCallback((): (() => Promise<boolean>) => {
    const began = gone.current;
    return async () => {
      while (gone.current === began && coreAhead.current.size > 0) await new Promise<void>((resolve) => caughtUp.current.push(resolve));
      return gone.current === began;
    };
  }, []);
  /** Which review is open, by the count of those opened: asked before it is read, it says which was read. */
  const reviewsNow = useCallback(() => reviewsOpened.current, []);
  /**
   * As {@link sameFile}, and the review `of` with it, the one the page showed
   * as it was asked: a proposal's id says nothing of its review either, and
   * another may be opened for the same case (#1783). While one is being
   * opened the answer waits for what comes of it.
   */
  const sameReview = useCallback((of: number): (() => Promise<boolean>) => {
    const same = sameFile();
    return async () => {
      for (;;) {
        if (!(await same()) || reviewsOpened.current !== of) return false;
        if (reviewOpening.current.size === 0) return true;
        await Promise.all(reviewOpening.current.keys());
      }
    };
  }, [sameFile]);
  const track = useCallback((running: Promise<TextOutcome>): Promise<TextOutcome> => {
    const tracked = undoing.current;
    tracked.add(running);
    void running.finally(() => tracked.delete(running));
    return running;
  }, []);
  /**
   * Takes back the last change of what is shown, with `asked` only while the
   * case is at that revision still, asked of the core with the undo itself.
   * `onReopened` is told the proposals an accept undone opened again (#1949).
   */
  const undo = useCallback(
    (onShown: EditShown, asked: number | null = null, onReopened?: (ids: string[]) => void) => {
      const run = async (on: Core): Promise<EditResult> => {
        const result = await on.undo(asked);
        if (result.result === 'applied' && result.reopened) onReopened?.(result.reopened);
        return result;
      };
      return track(edit(run, 'undo', null, null, onShown));
    },
    [edit, track],
  );
  const redo = useCallback((onShown: EditShown) => void track(edit((on) => on.redo(), 'redo', null, null, onShown)), [edit, track]);
  /** Whether undos or redos are still on their way. */
  const editsPending = useCallback(() => undoing.current.size > 0, []);

  // The commands on the case, by what they change.
  const edits: Edits = { coreRef, shown, latest, outlineRef, inflight, setState, setReviewStale, edit, followingEdits };
  const argumentCommands = useArgumentCommands(edits);
  const structureCommands = useStructureCommands(edits);
  const textCommands = useTextCommands(edits);
  const evidenceCommands = useEvidenceCommands(edits);
  const glossaryCommands = useGlossaryCommands(edits);
  const moduleCommands = useModuleCommands(edits);
  const exportCommands = useExportCommands({ ...edits, fileName, revisionApplied });

  /**
   * The review's revision a save asked now is of: the core's, once the
   * edits on their way are answered, as the case's is the revision on
   * screen then. The page's own, from the problem list, can be behind it:
   * 0 before the list first comes, or before the list brings an agent's
   * finding or one just filed, and a save at it would be refused as
   * changed meanwhile though nothing changed during it. A change after
   * this is still refused (AF-REPORT-009). Read from the history, not the
   * review, which would be made whole for its revision alone. When the
   * core does not answer, the page's, or the one the proposals made again
   * in the background left (RS6).
   */
  const reviewAsked = useCallback(async (on: Laned, request: number): Promise<number> => {
    try {
      return (await on.history()).reviewRevision;
    } catch {
      // The page's, below.
    }
    const rebased = rebasedReview.current;
    return rebased?.request === request ? Math.max(reviewRevisionNow.current, rebased.revision) : reviewRevisionNow.current;
  }, []);

  /**
   * File ▸ Save, or Save As… when `as` and the shell has a save dialog.
   * Waits for the edits on their way first; when one of them was refused (a
   * field left by Ctrl+S with text the core does not take), nothing is
   * saved and the status keeps saying why, so the user does not take that
   * text to be in the file. Answers whether the case was saved: a cancelled
   * dialog or a refusal is not, and the status says why.
   *
   * With `withReview`, the review on screen is saved after the case, when
   * it has something to save (SG5 of the agent save plan), and the status
   * says how each fared; without, the case alone (the closing question's
   * Save, which asked about the review first).
   */
  const save = useCallback(
    async (as: boolean, withReview = true): Promise<boolean> => {
      const on = coreRef.current;
      if (!on || shown.current === null || fileName === null) return false;
      // A file open read-only (GF-1) is never saved over: refused before
      // the desktop asks where to save it (Save As…, Ctrl+Shift+S). Before
      // its history has loaded, the core's is asked (#1027); the desktop
      // refuses before its dialog too.
      const request = latest.current;
      const readOnly = history !== null ? history.readOnly : await on.history().then((past) => past.readOnly, () => null);
      // Another file opened meanwhile: this save is not that file's.
      if (request !== latest.current) return false;
      if (readOnly) {
        setState({ kind: 'saveRefused', code: 'AF-SAVE-013' });
        return false;
      }
      if (!(await editsTaken())) return false;
      const saving = as && on.saveAs ? on.saveAs : on.save;
      // The revision once the edits on their way are applied, whether or
      // not it is drawn yet: what the user asked to save.
      const revision = revisionApplied();
      if (revision === null) return false;
      const reviewRevision = withReview ? await reviewAsked(on, request) : null;
      if (request !== latest.current) return false;
      savesSent.current += 1;
      const mine = savesSent.current;
      let result;
      try {
        result = await saving(fileName, revision, reviewRevision);
      } catch {
        // Not the file: the shell or the core failed to answer.
        result = { result: 'refused', code: 'AF-SAVE-007' } as const;
      }
      if (request !== latest.current) return result.result === 'saved';
      if (result.result === 'cancelled') return false;
      savesSaid.current = Math.max(savesSaid.current, mine);
      if (result.result === 'refused') {
        setState({ kind: 'saveRefused', code: result.code, document: result.document });
        return false;
      }
      setFileName(result.name);
      // The browser cannot tell whether the download was kept (S7). A save
      // to another folder lists the references it rewrote (SF8).
      setState({ kind: 'saved', name: result.name, downloaded: on.saveAs === null, relinked: result.relinked, review: result.review });
      refreshRecent(on);
      // References rewritten for another folder are a change of the case the
      // core made with the save (SF8), Save As… or a Save that asked where:
      // taken as an edit applied, so the next edit and the next save are of
      // it (#1745), whenever it is drawn. The status line keeps what the
      // save said, unless the case cannot be drawn.
      if (result.revision > revision) {
        take(result.revision);
        return true;
      }
      // Saved elsewhere, a relative reference names another file: the
      // desktop forgets the linked files read, and the away elements that
      // read through to them are drawn again (SF3).
      if (as && on.saveAs) void relinked();
      try {
        const past = await on.history();
        if (request === latest.current) setHistory(past);
      } catch {
        // The next edit's answer brings it.
      }
      return true;
    },
    [editsTaken, fileName, history, refreshRecent, relinked, reviewAsked, revisionApplied, take],
  );

  /**
   * File ▸ Save Review and Save Review As… (RR7): the review as the page
   * shows it, with the case at the revision on screen. Whether it was saved;
   * `onWritten` is told where it was not, but its file was handed over.
   */
  const saveReview = useCallback(
    async (as: boolean, onWritten?: () => void): Promise<boolean> => {
      const on = coreRef.current;
      if (!on || shown.current === null || fileName === null) return false;
      const request = latest.current;
      await Promise.allSettled([...applying.current]);
      const revision = revisionApplied();
      const reviewRevision = await reviewAsked(on, request);
      if (revision === null || request !== latest.current) return false;
      const saving = as && on.saveReviewAs ? on.saveReviewAs : on.saveReview;
      savesSent.current += 1;
      const mine = savesSent.current;
      let result: SaveResult & { written?: true };
      try {
        result = await saving(fileName, revision, reviewRevision, Date.now());
      } catch {
        result = { result: 'refused', code: 'AF-SAVE-007' };
      }
      if (result.written) onWritten?.();
      if (request !== latest.current) return result.result === 'saved';
      if (result.result === 'cancelled') return false;
      savesSaid.current = Math.max(savesSaid.current, mine);
      if (result.result === 'refused') {
        setState({ kind: 'reviewSaveRefused', code: result.code });
        return false;
      }
      setState({ kind: 'reviewSaved', name: result.name, downloaded: on.saveReviewAs === null, markdown: false });
      try {
        const past = await on.history();
        if (request === latest.current) setHistory(past);
      } catch {
        // The next edit's answer brings it.
      }
      return true;
    },
    [fileName, reviewAsked, revisionApplied],
  );
  /**
   * A review report opened in place of the review (RR6), by `read`: the
   * shell's dialog, the report beside the case, or bytes the page read.
   * Null from `read` is a dialog cancelled. A proposal open is closed by
   * the core first, so everything is read again as after an edit.
   */
  const openReview = useCallback(
    async (read: (on: Core) => Promise<ReviewOpened | null>, onShown: EditShown): Promise<void> => {
      let opened: ReviewOpened | null = null;
      await edit(
        async (on) => {
          // From its turn on: what it waits for may itself wait for a review being opened.
          let ended: () => void = () => undefined;
          const opening = new Promise<void>((resolve) => (ended = resolve));
          const over = () => {
            reviewOpening.current.delete(opening);
            ended();
          };
          reviewOpening.current.set(opening, over);
          // A file the shell could not read is a refusal, said in words.
          opened = await read(on).catch(
            (): ReviewOpened => ({ result: 'refused', code: 'AF-REPORT-011', arguments: [] }),
          );
          // Of a file no longer open, it is not a review of this one.
          if (opened?.result === 'opened' && reviewOpening.current.has(opening)) reviewsOpened.current += 1;
          over();
          if (opened === null) return { result: 'unchanged' };
          if (opened.result === 'refused') return { result: 'refused', code: opened.code };
          return { result: 'shown', revision: opened.revision, proposal: null };
        },
        'proposal',
        null,
        null,
        onShown,
      );
      const answer = opened as ReviewOpened | null;
      if (answer?.result === 'opened') {
        const { findings, marks, proposals, stale, orphaned } = answer;
        setState({ kind: 'reviewOpened', findings, marks, proposals, stale, orphaned });
      } else if (answer?.result === 'refused') {
        setState({ kind: 'reviewOpenRefused', code: answer.code, arguments: answer.arguments });
      }
    },
    [edit],
  );

  /**
   * A change file held beside the file open (#1489), by `read`: the shell's
   * dialog or bytes the page read; null is a dialog cancelled. Answers
   * whether one was opened. Nothing in the file open changes.
   */
  const openChanges = useCallback(async (read: (on: Core) => Promise<ChangesOpened | null>): Promise<boolean> => {
    const on = coreRef.current;
    if (!on) return false;
    const request = latest.current;
    const answer = await read(on).catch((): ChangesOpened => ({ result: 'refused', code: 'AF-CHANGE-010', arguments: [] }));
    // Another file opened, or being opened, meanwhile: the core may hold the
    // change file beside that one, where nothing would show it.
    if (answer?.result === 'opened' && (request !== latest.current || coreAhead.current.size > 0)) {
      await on.closeChanges();
      return false;
    }
    const impact = answer?.result === 'opened' ? await on.changeImpact().catch(() => null) : null;
    if (request !== latest.current || answer === null) return false;
    if (answer.result === 'refused') {
      setState({ kind: 'changesRefused', code: answer.code, arguments: answer.arguments });
      return false;
    }
    if (impact === null) {
      await on.closeChanges();
      setState({ kind: 'changesRefused', code: 'AF-CHANGE-010', arguments: [] });
      return false;
    }
    setState({ kind: 'changesOpened', name: impact.name, again: openOf(impact).length, unknown: unknownOf(impact) });
    return true;
  }, []);
  const closeChanges = useCallback(async (): Promise<void> => {
    if (await coreRef.current?.closeChanges()) setState({ kind: 'changesClosed' });
  }, []);

  /** Restores the copy offered, as one change that Edit ▸ Undo takes back (R5). */
  const restoreRecovery = useCallback(
    (onShown: EditShown) => {
      setRecovery(null);
      // Its review is later than those kept from an earlier Save: none is
      // offered over it now, and they stay kept (SG5).
      setReportsWaiting([]);
      const on = coreRef.current;
      const request = latest.current;
      // The next is asked about once this is answered: no other question before (RR11).
      const answering = {};
      seeking.current = answering;
      setCopiesSought(true);
      const over = () => {
        if (seeking.current === answering) setCopiesSought(false);
      };
      void edit((on) => on.recovery.restore(), 'restore', null, null, onShown, withNotRead({ kind: 'restored' })).then(
        // One restored, the desktop offers no other; one that held what the
        // file holds went, and the next is offered (#1088).
        () => {
          if (on && seeking.current === answering) offerNext(on, request);
          else over();
        },
        over,
      );
    },
    [edit, offerNext, withNotRead],
  );
  /** Keeps the copy asked about that cannot be read, set aside, and says so (R7). */
  const keepUnreadCopy = useCallback(() => {
    const on = coreRef.current;
    if (!on || unreadCopy === null) return;
    setUnreadCopy(null);
    setState(withNotRead({ kind: 'unreadCopyKept' }));
    offerNext(on, latest.current);
  }, [offerNext, unreadCopy, withNotRead]);
  /** Discards the copy offered, or the one asked about that cannot be read: the only way one is deleted. */
  const discardRecovery = useCallback(() => {
    const on = coreRef.current;
    // Answered already: the shell may have the next by now, which was not shown.
    if (!on || (recovery === null && unreadCopy === null)) return;
    setRecovery(null);
    setUnreadCopy(null);
    const answering = {};
    seeking.current = answering;
    setCopiesSought(true);
    const request = latest.current;
    const then = (kind: 'recoveryDiscarded' | 'recoveryNotDiscarded') => () => {
      if (request !== latest.current) {
        if (seeking.current === answering) setCopiesSought(false);
        return;
      }
      setState(withNotRead({ kind }));
      // The desktop's next copy set aside beside the file (#1088).
      offerNext(on, request);
    };
    // One not deleted is there still, and offered when the file is next opened (#1783).
    void on.recovery.discard().then(then('recoveryDiscarded'), then('recoveryNotDiscarded'));
  }, [offerNext, recovery, unreadCopy, withNotRead]);

  /**
   * Brings back the review of the report kept as `id` from a Save of the
   * case (SG5), the others left for the next opening (#1821),
   * in place of the review as Open Review… puts one, with changes not
   * saved; the case stays as it opened.
   */
  const openWaitingReport = useCallback(
    (id: string, onShown: EditShown) => {
      setReportsWaiting([]);
      void openReview(async (on) => (on.handedOver ? on.handedOver.open(id, Date.now()) : null), onShown);
    },
    [openReview],
  );
  /** Answers neither: the reviews stay kept as they are, and are asked about when the case is next opened (#1821). */
  const leaveWaitingReports = useCallback(() => setReportsWaiting([]), []);
  // The reviews asked about, as they are on screen now.
  const reportsAsked = useRef(reportsWaiting);
  reportsAsked.current = reportsWaiting;
  /**
   * Discards the report kept as `id`; the others are asked about still
   * (#1821). It is in the question until it is gone, and one not deleted
   * stays there, which the question says; the status line where the question
   * has been answered since. One at a time.
   */
  const discardWaitingReport = useCallback(
    (id: string) => {
      const on = coreRef.current;
      if (!on?.handedOver || reportGoing.current !== null) return;
      reportGoing.current = id;
      setReportDiscardsFailed(0);
      const file = gone.current;
      const request = latest.current;
      void on.handedOver.discard(id).then(
        () => {
          if (gone.current !== file) return;
          reportGoing.current = null;
          setReportsWaiting((those) => those.filter((each) => each.id !== id));
          if (request === latest.current) setState(withNotRead({ kind: 'reportDiscarded' }));
        },
        () => {
          if (gone.current !== file) return;
          reportGoing.current = null;
          if (reportsAsked.current.some((each) => each.id === id)) setReportDiscardsFailed((count) => count + 1);
          else setState({ kind: 'reportNotDiscarded' });
        },
      );
    },
    [withNotRead],
  );

  // A copy of the changes not saved, about a second after the last one, and
  // removed at once when there are none (R2, R3). A change to the review
  // asks for one too, a second after it: the copy keeps findings, which
  // nothing else does (FI12). A copy that cannot be kept is said once per
  // file (R8). One whose asking failed is asked for again, later each time
  // but at least every RECOVERY_LATEST, and said once that failed too,
  // whatever was changed between them (#1767).
  const notKeptSaid = useRef(false);
  const keepsFailed = useRef(0);
  useEffect(() => {
    notKeptSaid.current = false;
    keepsFailed.current = 0;
  }, [opened]);
  const reviewRevision = problems?.reviewRevision ?? 0;
  const reviewRevisionNow = useRef(reviewRevision);
  reviewRevisionNow.current = reviewRevision;
  // Whether the review has changes not saved to a report is the core's
  // (RR8): read again with each change to the review, which an edit of the
  // case does not bring.
  useEffect(() => {
    const on = coreRef.current;
    if (!on || reviewRevision === 0) return;
    const request = latest.current;
    void on.history().then(
      (past) => {
        if (request === latest.current) setHistory(past);
      },
      () => undefined,
    );
  }, [reviewRevision]);

  // The open proposals made again after each change of the case (RS6 of
  // docs/roadmap/responsiveness.md, P8): not inside the change, but one a
  // call in the second lane, asked while the history of the revision on
  // screen says some wait. A call asked for a revision no longer on screen
  // is dropped unsent: the newer revision's history asks again, and the
  // core makes them again for it. Once none waits the review is read again:
  // with the problem list, which carries the review's revision, if that
  // moved, or else at once (`rebased`).
  const [rebasing, setRebasing] = useState(false);
  const [rebased, setRebased] = useState(0);
  const rebaseAsked = useRef(0);
  // The review's revision the last rebase left, of the opening it was
  // made in: Save Review saves it before the problem list brings it.
  const rebasedReview = useRef<{ request: number; revision: number } | null>(null);
  // The opening whose slices were being asked and not all answered.
  const underway = useRef<number | null>(null);
  useEffect(() => {
    // Of an edit not drawn yet: asked once it is (`reached`), and those
    // asked for the revision on screen go on until then.
    if (history && shown.current !== null && history.revision > shown.current) return;
    rebaseAsked.current += 1;
    const mine = rebaseAsked.current;
    const on = coreRef.current;
    if (!on || !history || history.rebasing === 0 || history.revision !== shown.current) {
      // Every one made again by another call while the slices were asked
      // (Save Review, an accept, an agent's review): none is left to say
      // so, so the review and the problem list are read again here.
      if (on && history && history.rebasing === 0 && history.revision === shown.current && underway.current === latest.current) {
        readProblems(on, latest.current);
        setRebased((count) => count + 1);
      }
      underway.current = null;
      setRebasing(false);
      return;
    }
    const request = latest.current;
    underway.current = request;
    const revision = history.revision;
    const wanted = () => mine === rebaseAsked.current && request === latest.current;
    setRebasing(true);
    const next = () => {
      on.derived('rebaseNext', revision, wanted).then(
        (made) => {
          // Dropped for a revision moved past with no history of its own
          // (a layout that failed): no newer run asks, so none says so.
          if (made === DROPPED) {
            if (mine === rebaseAsked.current) setRebasing(false);
            return;
          }
          if (!wanted()) return;
          if (made && made.waiting > 0) {
            next();
            return;
          }
          setRebasing(false);
          underway.current = null;
          // The review moved: the problem list brings its revision, and the
          // review is read again with it. Otherwise it is read again here,
          // no proposal being checked now.
          if (made && made.reviewRevision !== reviewRevisionNow.current) {
            rebasedReview.current = { request, revision: made.reviewRevision };
            setReviewStale(true);
            readProblems(on, request);
          } else setRebased((count) => count + 1);
        },
        () => {
          if (wanted()) setRebasing(false);
        },
      );
    };
    next();
  }, [history, reached, readProblems]);
  /**
   * The open proposal `id` made again before the others that wait (RT9), and
   * the review read again with it. Those are still asked for above, which
   * says when none is left; with no answer here, that is when it is read.
   */
  const settleProposal = useCallback(async (id: string): Promise<void> => {
    const request = latest.current;
    const made = await coreRef.current?.settleProposal(id).catch(() => null);
    if (made && request === latest.current) setRebased((count) => count + 1);
  }, []);
  useEffect(() => {
    if (!core || !history || fileName === null || recovery !== null) return;
    const { revision, modified } = history;
    const name = fileName;
    const request = latest.current;
    const changed = modified || history.reviewModified;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let over = false;
    // One not written is asked for again by itself, an answer or none (#1767).
    const again = () => {
      keepsFailed.current += 1;
      timer = setTimeout(keep, Math.min(RECOVERY_DELAY * 2 ** (keepsFailed.current - 1), RECOVERY_LATEST));
    };
    const keep = () => {
      core.recovery.keep(name, revision).then(
        (kept) => {
          const notWritten = kept.result === 'refused' && kept.code === RECOVER_NOT_WRITTEN;
          if (notWritten && !over) again();
          else if (notWritten) keepsFailed.current += 1;
          else if (!over) keepsFailed.current = 0;
          // Said at the second in a row, as for no answer: another program
          // may hold the file for a moment, and the next is written (#1828).
          if (notWritten && keepsFailed.current < 2) return;
          const said = keepSaid(kept, notKeptSaid.current, request === latest.current);
          if (said === null) return;
          if (said.kind === 'recoveryNotKept') notKeptSaid.current = true;
          setState(said.kind === 'recoveryEarlierSetAside' && core.saveAs === null ? { ...said, inBrowser: true } : said);
        },
        () => {
          if (over) return;
          again();
          if (keepsFailed.current > 1 && changed && !notKeptSaid.current && request === latest.current) {
            notKeptSaid.current = true;
            setState({ kind: 'recoveryNotKept', code: RECOVER_NOT_WRITTEN });
          }
        },
      );
    };
    if (!modified && (reviewRevision === 0 || !history.reviewModified)) keep();
    else timer = setTimeout(keep, RECOVERY_DELAY);
    return () => {
      over = true;
      clearTimeout(timer);
    };
    // Kept again once the proposals are made again after a change (RS6):
    // one kept while they waited records them as not current (PP11).
  }, [core, history, fileName, recovery, reviewRevision, rebased]);

  // The diagram's text follows DATUM's type tokens, so the user's text size:
  // the sizes asked for last, answered or not, as the ones before them may be
  // asked for again meanwhile (#1748).
  const askedStyle = useRef('');
  /**
   * Lays the diagram out again for other text sizes. Answers whether a new
   * layout is shown. A theme or pixel-ratio change gives the same sizes:
   * nothing to lay out.
   */
  const setTextStyle = useCallback(
    async (style: TextStyle): Promise<boolean> => {
      const key = JSON.stringify(style);
      if (!core || key === askedStyle.current) return false;
      askedStyle.current = key;
      try {
        await core.setStyle(style);
        const next = await core.diagram();
        showRelayout(next);
        return true;
      } catch (error) {
        // The core may not have it: asked for again, it is tried again.
        if (askedStyle.current === key) askedStyle.current = '';
        setState(relayoutFailed(error));
        return false;
      }
    },
    [core, showRelayout],
  );

  /**
   * Shows the argument package `id` as the diagram, or the whole case for
   * null. Answers whether it is shown; the diagram comes as a new layout of
   * the same revision.
   */
  const showPackage = useCallback(
    async (id: string | null): Promise<boolean> => {
      if (!core) return false;
      const shown = await showInstead(core, (on) => on.showPackage(id), diagramRef.current);
      if (shown.next !== undefined) showRelayout(shown.next);
      if (shown.failed) setState(shown.failed);
      return shown.shown;
    },
    [core, showRelayout],
  );

  /**
   * Shows the architecture view (CA9) of the module of modules `id`, or of
   * the whole case for null. Answers whether it is shown; the diagram comes
   * as a new layout of the same revision.
   */
  const showArchitecture = useCallback(
    async (id: string | null): Promise<boolean> => {
      if (!core) return false;
      const shown = await showInstead(core, (on) => on.showArchitecture(id), diagramRef.current);
      if (shown.next !== undefined) showRelayout(shown.next);
      if (shown.failed) setState(shown.failed);
      return shown.shown;
    },
    [core, showRelayout],
  );

  /**
   * The review was changed, by the user or an agent: the problem list and
   * the history are read again. The history at once, as the problem list
   * waits for the diagram: from it the review is known as not saved, and is
   * kept to recover (#1767, #1775); so it is when the history cannot be read.
   * While the core may hold another file, once it is known that it does not.
   */
  const reviewMoved = useCallback(
    async (on: Laned, request: number, refused = false): Promise<void> => {
      if (!refused) {
        setReviewStale(true);
        readProblems(on, request);
      }
      if (shown.current === null) return;
      reviewing.current += 1;
      try {
        if (coreAhead.current.size > 0 && !(await sameFile()())) return;
        await on.history().then(
          (past) => {
            if (request === latest.current) setHistory((now) => (now !== null && now.revision > past.revision ? now : past));
          },
          () => {
            if (request === latest.current && !refused) setHistory((now) => now && { ...now, reviewModified: true });
          },
        );
      } finally {
        reviewing.current -= 1;
      }
    },
    [readProblems, sameFile],
  );

  /**
   * A change to the review (milestone 4, step 1): not an edit of the
   * document, so nothing of the diagram is read again; the problem list is,
   * which carries the review's revision (FI6, FI10). Not made while the core
   * may hold another file than the page shows (#1775), as no edit is: a
   * finding's or a proposal's id names one there too. It overtakes no edit
   * asked before it that the core has not been given yet, as no edit does,
   * and a save or a question waits for one held so.
   */
  const changeReview = useCallback(
    // `forgetsRedo`: the change may leave nothing to redo, so what can be is read again (#1655).
    // `forgetsUndo`: refused, it may leave another to undo next, so the history is read again (#1929).
    // `undoes`: it is Undo's own, so no decision made since Undo was pressed.
    async (run: (on: Core) => Promise<ReviewResult>, { forgetsRedo = false, forgetsUndo = false, undoes = false } = {}): Promise<ReviewResult> => {
      const on = coreRef.current;
      if (!on) return { result: 'refused', code: 'AF-REVIEW-010', arguments: [] };
      if (coreAhead.current.size > 0) return { result: 'refused', code: REVIEW_NOT_ANSWERED, arguments: [] };
      const file = gone.current;
      moments.current += 1;
      if (!undoes && !forgetsUndo) doings.current += 1;
      reviewing.current += 1;
      const ahead = [...held.current];
      const waiting = applying.current;
      let settled: (outcome: TextOutcome) => void = () => undefined;
      if (ahead.length > 0) {
        const turn = new Promise<TextOutcome>((resolve) => (settled = resolve));
        waiting.add(turn);
        void turn.then(() => waiting.delete(turn));
      }
      let result: ReviewResult;
      try {
        if (ahead.length > 0) {
          await Promise.allSettled(ahead);
          // Another file meanwhile, on screen or in the core.
          if (applying.current !== waiting || coreAhead.current.size > 0) return { result: 'refused', code: REVIEW_NOT_ANSWERED, arguments: [] };
        }
        result = await run(on);
      } catch {
        // The shell or the core did not answer: not a refusal of the finding.
        return { result: 'refused', code: REVIEW_NOT_ANSWERED, arguments: [] };
      } finally {
        settled('unchanged');
        reviewing.current -= 1;
      }
      // Of the file still open, an open begun and cancelled meanwhile or not, as an edit is.
      if (result.result === 'done' && file === gone.current) {
        const read = reviewMoved(on, latest.current);
        if (forgetsRedo) await read;
      } else if (forgetsUndo && file === gone.current) await reviewMoved(on, latest.current, true);
      return result;
    },
    [reviewMoved],
  );

  return {
    core,
    state: said,
    showPackage,
    showArchitecture,
    changeReview,
    diagram,
    outline,
    descriptions,
    packages,
    problems,
    /** Whether the problem list is being made again: its last answer is kept, and is not to be acted on (RS10). */
    problemsChecking,
    problemsUnread,
    /**
     * Whether the review has changed and is not yet asked for again: the
     * one shown is older, and is not to be acted on (RS10). It is asked for
     * once the problem list brings the review's new revision.
     */
    reviewStale,
    /**
     * Whether the open proposals are being made again on the revision on
     * screen (RS6): each still waiting is shown as last judged, and says so
     * once it has taken 300 ms.
     */
    rebasing,
    /**
     * Counts the times the review is read again though its revision did not
     * move: every open proposal made again, or one before the others.
     */
    rebased,
    settleProposal,
    relinked,
    fileName,
    recent,
    recentRead,
    reading,
    asked,
    history,
    opened,
    openFile,
    opening,
    cancelOpen,
    openExample,
    newCase,
    newPattern,
    openProposedPattern,
    pattern,
    openRecent,
    openLibrary,
    openShipped,
    clearRecent,
    closeFile,
    chooseFile,
    importGsnMetamodel,
    setTextStyle,
    readIn,
    ...argumentCommands,
    ...structureCommands,
    ...textCommands,
    ...evidenceCommands,
    ...glossaryCommands,
    ...moduleCommands,
    undo,
    redo,
    editsPending,
    settledHistory,
    settledRevision,
    crossedSince,
    crossedByUndo,
    editsTaken,
    moment,
    commanded,
    done,
    editsDrawn,
    underWay,
    sameFile,
    sameReview,
    reviewsNow,
    /** Says `state` in the status bar: for a change the caller ran itself. */
    say: setState,
    /** Says news that is no edit in the status bar, an agent's or a second language's (#1482), beside the user's last edit and its Undo (#1075). */
    sayNews: (news: DocumentState) => setState((before) => besideEdit(before, news)),
    /**
     * The review changed outside the page, by an agent (DL8): the problem
     * list, which carries the review's revision, is read again, and with
     * it the review.
     */
    reviewChanged: () => {
      const on = coreRef.current;
      if (!on) return;
      moments.current += 1;
      void reviewMoved(on, latest.current);
    },
    /** An agent's save wrote the case or its review (SG6): said, and what is saved read again. */
    agentSaved: (said: DocumentState) => {
      const on = coreRef.current;
      if (!on) return;
      const request = latest.current;
      setState((before) => besideEdit(before, said));
      void on.history().then(
        (past) => {
          if (request === latest.current) setHistory(past);
        },
        () => undefined,
      );
    },
    save,
    saveReview,
    ...exportCommands,
    openReview,
    openChanges,
    closeChanges,
    recovery,
    restoreRecovery,
    discardRecovery,
    reportsWaiting,
    unreadCopy,
    keepUnreadCopy,
    copiesSought,
    reportDiscardsFailed,
    openWaitingReport,
    discardWaitingReport,
    leaveWaitingReports,
  };
}

/** The open document as the page uses it: its answers from the core, and its commands. */
export type CaseDocument = ReturnType<typeof useDocument>;
