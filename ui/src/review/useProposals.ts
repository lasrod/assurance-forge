// Proposals (PP3 to PP10, RT9): the one previewed and what it changes, starting
// and closing one, and accepting or rejecting it.

import { useEffect, useMemo, useRef, useState } from 'react';
import { findingOpen } from './challenges';
import { loadSaveOnAccept, saveSaveOnAccept } from '../agents/agents';
import { useViewport } from '../canvas/useViewport';
import type { FindingRead, FindingShown, Proposing, Review, ReviewFinding, AcceptedSaved, Core, EditResult, ReviewResult } from '../core/Core';
import { refusalText } from '../diagram/addMenu';
import type { ProposedMarks } from '../canvas/draw';
import { patternFileName } from '../patterns/PatternDialog';
import { narrowedBy, sharingChanged } from '../modules/moduleSharing';
import type { MessageKey } from '../i18n/messages';
import { FINDING_CHANGED, reviewRefusal } from './FindingDialog';
import { findingShown, saysSame } from './findingShown';
import { afterReturn } from '../design';
import type { Accepts } from '../shell/useSaveGuard';
import type { ReviewActions } from './ReviewPanel';
import { namedFor, type Recording } from './useReviewer';
import { acceptedWith } from './reviewQueue';
import { saveNeedsSaying } from '../shell/saveWords';
import { afterGoneWords, proposalWords, type TermName } from './proposalWords';
import type { CaseDocument } from '../document/useDocument';
import type { DocumentState, ProposalAccepted, ProposalDecided, ProposalRejected, ProposalReopened } from '../document/documentState';

/** What a dialog asks of a proposal. */
type How = 'reject' | 'acceptChain' | 'acceptNeeded';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function useProposals({
  core,
  opened,
  diagram,
  history,
  review,
  reviews,
  recording,
  termName,
  setSelected,
  showNode,
  guardSettled,
  followEdit,
  t,
  proposing,
  sayAt,
  onReopened,
  chosen,
  doc,
}: Pick<CaseDocument, 'opened' | 'diagram' | 'history'> & {
  core: CaseDocument['core'];
  review: Review | null;
  /** Which review `review` is, as `reviewsNow` of the document counts them. */
  reviews: number;
  /** Who it is recorded as, asked for while no name is set (#1925). */
  recording: Recording;
  termName: TermName;
  setSelected: (id: string | null) => void;
  showNode: (id: string) => void;
  guardSettled: (then: () => void, accepts?: Accepts) => void;
  followEdit: ReturnType<typeof useViewport>['followEdit'];
  t: T;
  proposing: Proposing | null;
  /** Says what the edit `made` changed besides, in a popup at `node` (UT3). */
  sayAt: (made: number, node: string | null) => void;
  /** The proposal `id` was undone, and is undecided again, or decided in a dialog: it is shown chosen, with the focus where the tab had it. */
  onReopened: (id: string) => void;
  /** The proposal chosen in the Review tab, or null. */
  chosen: string | null;
  doc: CaseDocument;
}) {
  // The proposal open (milestone 4, step 2): every view is of the case as
  // it leaves it, and every edit goes into it (PP3). What it adds and
  // changes is marked on the diagram of the revision it was read at (PP4).
  const proposalOpen = diagram !== null ? (history?.proposal ?? null) : null;
  // What the proposal previewed changes, of the revision drawn.
  const proposingShown = proposing && proposing.id === proposalOpen && proposing.revision === diagram?.revision ? proposing : null;
  const proposedMarks = useMemo<ProposedMarks | null>(() => {
    if (!proposing || !diagram || proposing.revision !== diagram.revision) return null;
    const theirs = proposing.after ? [...proposing.after.added, ...proposing.after.changed] : [];
    return { added: new Set(proposing.added), changed: new Set(proposing.changed), theirs: new Set(theirs) };
  }, [proposing, diagram]);
  // The node the Review tab asked to select once the proposal it chose is
  // shown (RT9): on the diagram of that proposal, which may add it.
  const wantedNode = useRef<{ node: string; proposal: string | null } | null>(null);
  useEffect(() => {
    const wanted = wantedNode.current;
    // The history says it is open before its diagram is drawn (#1744).
    if (!wanted || !diagram || diagram.revision !== history?.revision || proposalOpen !== wanted.proposal) return;
    wantedNode.current = null;
    showNode(wanted.node);
    // Only once the proposal asked for is the one shown.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [diagram, history?.revision, proposalOpen]);
  /** What is drawn now, for what was asked before it was. */
  const drawn = useRef({ diagram, history, proposalOpen });
  drawn.current = { diagram, history, proposalOpen };
  // Reject…, or accepting several, asked of a proposal.
  // Of the review shown as it was asked: with another shown it closes (#1783).
  const [asking, setAsking] = useState<{ id: string; how: How; here: () => Promise<boolean>; reviews: number; read: ReadonlyMap<string, FindingShown> } | null>(null);
  const deciding = asking?.reviews === reviews ? asking : null;
  const setDeciding = (next: { id: string; how: How } | null) => {
    setAsking(next && { ...next, here: sameFile(), reviews, read: new Map((review?.findings ?? []).filter(findingOpen).map((each) => [each.id, findingShown(each)])) });
  };
  useEffect(() => {
    setAsking(null);
    decisions.current = new Set();
  }, [opened]);
  // Asked of one that can no longer be accepted with those it needs, the
  // review read again since: closed, not to come back by itself later.
  const neededGone = deciding?.how === 'acceptNeeded' && acceptedWith(deciding.id, review?.proposals ?? [], review?.open ?? null) === null;
  useEffect(() => {
    if (neededGone) setAsking(null);
  }, [neededGone]);
  // What is done in several steps asks, before each after the first, whether
  // the file it began in is still the one open, and stops without a word to
  // the core when it is not: another case may have a proposal of the same id,
  // which the step would reach (#1775); and so may another review opened for
  // the same case (#1783).
  // Which review that is, is the page's: the one it shows, though another is
  // open by now.
  const { proposal, sameReview } = doc;
  const sameFile = () => sameReview(reviews);
  /** `run`, given to the core only while `here`, as it may wait its turn behind a review being opened. */
  const heldTo =
    (here: () => Promise<boolean>, run: (on: Core) => Promise<EditResult>) =>
    async (on: Core): Promise<EditResult> =>
      (await here()) ? run(on) : { result: 'unchanged' };
  /** As `heldTo`, for a change of the review: told as one that was not answered. */
  const reviewHeldTo =
    (here: () => Promise<boolean>, run: (on: Core) => Promise<ReviewResult>) =>
    async (on: Core): Promise<ReviewResult> =>
      (await here()) ? run(on) : { result: 'refused', code: 'AF-REVIEW-011', arguments: [] };
  /** The proposals of the file open whose decision is on its way: decided once, as first asked (#1783). */
  const decisions = useRef(new Set<string>());
  /** Runs the decision `run` on `ids`, or answers `none` while one of them is being decided. */
  const once = <R,>(ids: readonly string[], none: R, run: () => Promise<R>): Promise<R> => {
    const underway = decisions.current;
    if (ids.some((id) => underway.has(id))) return Promise.resolve(none);
    for (const id of ids) underway.add(id);
    const running = run().finally(() => {
      for (const id of ids) underway.delete(id);
    });
    decideRun.current = Promise.allSettled([decideRun.current, running]).then(() => undefined);
    return running;
  };
  /** The decisions on their way, all of them (#1803): another proposal is previewed only once they are answered, as one may close the one shown first. */
  const decideRun = useRef<Promise<unknown> | null>(null);
  /** The name asked for while none is set; null records nothing. Asked only then: with one, what is recorded begins at once, in turn with an Undo pressed next. */
  const named = () => namedFor(recording, sameFile());
  /** Starts a proposal, answering `finding` if given, with `node` selected. */
  const starting = useRef<object | null>(null);
  const startProposal = (finding: string | null, node: string | null) => {
    // A second click before the first is answered starts nothing more.
    if (starting.current) return;
    const mine = {};
    starting.current = mine;
    const here = sameFile();
    const over = () => {
      if (starting.current === mine) starting.current = null;
    };
    const start = (by: string) =>
      void proposal(heldTo(here, (on) => on.startProposal(finding, by, Date.now())), undefined, followEdit).then(async (outcome) => {
        over();
        if (outcome === 'applied' && node && (await here())) setSelected(node);
      });
    const by = recording.now();
    if (by !== null) start(by);
    else void recording.ask().then((given) => (given === null ? over() : start(given)));
  };
  const closeProposal = (id: string) => void proposal(heldTo(sameFile(), (on) => on.closeProposal(Date.now())), { kind: 'proposalClosed', id }, followEdit);
  /**
   * Accepts the proposals `ids` with `accept`, saying with it what the
   * public marks they set changed in modules' sharing, as a mark made from
   * the menu says it (MX16; #753): in the status line, and in a popup at the
   * node when it is drawn (UT3). The marks are read on the case before: a
   * proposal shown is closed first, as a step of its own, as the accept
   * would close it, and shown again if the accept is refused. Answers
   * whether the accept was made, and its case is still the one open.
   */
  const acceptSaying = (ids: readonly string[], said: ProposalAccepted, accept: (on: Core) => Promise<EditResult>, read: readonly FindingRead[], here = sameFile()): Promise<boolean> => {
    return once(ids, false, () => accepting(ids, said, accept, read, here));
  };
  const accepting = async (ids: readonly string[], said: Extract<DocumentState, { kind: 'proposalAccepted' }>, asked: (on: Core) => Promise<EditResult>, read: readonly FindingRead[], here: () => Promise<boolean>): Promise<boolean> => {
    if (!(await here())) return false;
    const marked = new Set<string>();
    for (const id of ids) {
      for (const change of review?.proposals.find((each) => each.id === id)?.changes ?? []) {
        if (change.command === 'setPublic' && change.elements[0]) marked.add(change.elements[0].id);
      }
    }
    const nodes = [...marked];
    // One that changes nothing is dropped as it closes: it is left to the
    // accept, which refuses it.
    const empty = proposing?.id === proposalOpen && proposing?.commands === 0;
    const open = nodes.length > 0 && proposalOpen !== null && ids.includes(proposalOpen) && !empty ? proposalOpen : null;
    if (open !== null) {
      const closed = await proposal(heldTo(here, (on) => on.closeProposal(Date.now())), { kind: 'proposalClosed', id: open }, followEdit);
      if (closed !== 'applied' || !(await here())) return false;
    }
    let made: number | null = null;
    let at: string | null = null;
    // Why the accept was refused, for the status once the proposal is shown again.
    let refused: DocumentState = { kind: 'relayoutFailed' };
    let changed: string | null = null;
    const accept = async (on: Core): Promise<EditResult> => {
      const result = await asked(on);
      if (result.result === 'refused' && 'finding' in result) changed = result.finding;
      return result;
    };
    const outcome = await proposal(
      async (on) => {
        if (!(await here())) return { result: 'unchanged' };
        if (nodes.length === 0) {
          const result = await accept(on);
          if (result.result === 'applied') said.made = result.revision;
          return result;
        }
        const read = (id: string) =>
          on.element(id).catch(() => {
            // Left out of the comparison below, which is then said not to be whole (#1799).
            said.sharingUnread = true;
            return null;
          });
        const before = await Promise.all(nodes.map(read));
        // What each module reference a first interface may change stands for
        // now (V16): marks made together may leave it as it was.
        const goalsOf = async (id: string) => (await read(id))?.reference?.goals.join(' ') ?? null;
        const stoodFor = new Map<string, string | null>();
        for (const was of before) {
          for (const narrowing of [was?.publicNarrowing, ...(was?.publicIn ?? []).flatMap((module) => module.narrowing)]) {
            for (const { id } of narrowing?.references ?? []) if (!stoodFor.has(id)) stoodFor.set(id, await goalsOf(id));
          }
        }
        if (!(await here())) return { result: 'unchanged' };
        const result = await accept(on);
        if (result.result === 'refused') refused = { kind: 'editRefused', code: result.code, about: null };
        if (result.result !== 'applied') return result;
        made = result.revision;
        said.made = result.revision;
        // Another case's elements say nothing of this one's sharing.
        if (!(await here())) return result;
        const after = await Promise.all(nodes.map(read));
        // An away element is reported once what it cites is not public:
        // one made public by the same accept is not, nor one it removed.
        const reported = new Map<string, boolean>();
        for (const [index, was] of before.entries()) {
          const now = after[index];
          for (const citer of was && now ? narrowedBy(was, now).flatMap((narrowing) => narrowing.affected) : []) {
            if (reported.has(citer.id)) continue;
            const away = await read(citer.id);
            const cited = away?.away ? await read(away.away.cites) : null;
            reported.set(citer.id, away !== null && (cited === null || !cited.public));
          }
        }
        const standsAnew = new Set<string>();
        for (const [id, goals] of stoodFor) {
          const now = await goalsOf(id);
          if (now !== null && now !== goals) standsAnew.add(id);
        }
        if (!(await here())) return result;
        said.modules = sharingChanged(
          nodes.map((_, index) => ({ before: before[index], after: after[index] })),
          (citer) => reported.get(citer.id) ?? false,
          (reference) => standsAnew.has(reference.id),
          t,
        );
        at = nodes.find((_, index) => before[index]?.public !== after[index]?.public || before[index]?.publicIn.some((module, at) => module.public !== after[index]?.publicIn[at]?.public)) ?? null;
        return result;
      },
      said,
      followEdit,
    );
    if (!(await here())) return false;
    if (outcome === 'applied') {
      if (made !== null && (said.modules ?? []).length > 0) sayAt(made, at);
    } else if (open !== null) {
      // Shown again as it was, the refusal still said.
      const shown = proposal(heldTo(here, (on) => on.openProposal(open)), refused, followEdit);
      if (changed !== null) await shown;
    }
    if (outcome !== 'applied' && changed !== null && (await here())) sayNotAccepted(ids, read, FINDING_CHANGED, changed);
    return outcome === 'applied';
  };
  // A new pattern an agent proposed (TP18 b; pattern templates plan, T8):
  // opened as a new pattern, with no file, in place of the case, which is
  // asked about first as opening another file asks.
  const { openProposedPattern: openProposedPatternWith } = doc;
  const openProposedPattern = (id: string, accepts?: Accepts) => {
    const made = review?.proposals.find((each) => each.id === id)?.pattern ?? null;
    const name = made?.name ?? made?.identifier ?? t('newPatternName');
    const here = sameFile();
    guardSettled(() => {
      void here().then((same) => {
        if (same) openProposedPatternWith(patternFileName(name, t('newPatternFile')), id);
      });
    }, accepts);
  };
  // Save when I accept a proposal (SG9 of the agent save plan): kept per
  // user, never in a file, and offered only where the shell saves with the
  // accept in one call (the desktop; not the browser, question 6).
  const [saveOnAccept, setSaveOnAcceptShown] = useState(loadSaveOnAccept);
  const setSaveOnAccept = (on: boolean) => {
    setSaveOnAcceptShown(on);
    saveSaveOnAccept(on);
  };
  const savesOnAccept = typeof core?.acceptProposalSaving === 'function' && typeof core?.acceptChainSaving === 'function';
  /** The accept of `accepting`, its save's outcome put in `said` for the status. */
  const acceptedSaving = async (said: Extract<DocumentState, { kind: 'proposalAccepted' }>, accepting: Promise<AcceptedSaved>): Promise<EditResult> => {
    const { edit, save } = await accepting;
    if (save) said.saved = save;
    return edit;
  };
  /**
   * A new pattern is opened in place of the case once it is recorded
   * accepted, which it is only when the user has answered for the case and
   * the review and it is going to open: cancelled, nothing is accepted.
   */
  const acceptPattern = (id: string, note: string | null, read: FindingRead[], by: string, here = sameFile()): void =>
    openProposedPattern(id, {
      make: (wanted) =>
        once([id], false, async () => {
          if (!(await here()) || !wanted()) return false;
          const result = await doc.changeReview(reviewHeldTo(here, (on) => on.acceptPatternProposal(id, note, read, by, Date.now())));
          if (!(await here())) return false;
          if (result.result === 'done') return true;
          sayNotAccepted([id], read, result.code, result.arguments[0]);
          return false;
        }),
      // The case stays open: nothing is accepted, or, where it cannot be taken back, that it is is said.
      back: async (saved) => {
        const result = await doc.changeReview(reviewHeldTo(here, (on) => on.reopenProposal(id)));
        if (!(await here())) return;
        if (result.result !== 'done') doc.say({ kind: 'patternNotOpened', id });
        // After what the edit that kept the case open says of itself, and
        // without the next question waiting for its drawing (#1997).
        // Saved again before that, the file has it as it is here.
        else if (saved)
          void doc.editsDrawn().then(async () => {
            const now = await core?.history().catch(() => null);
            if (now?.reviewModified !== false && (await here())) doc.say({ kind: 'savedAsAccepted', id });
          });
      },
    });
  // What the findings of the proposal chosen said as it was chosen (#1929):
  // that is what the user read, and what Accept is of, though one is drawn
  // as its agent amended it since. Such an accept is refused, once: what is
  // shown then is what counts next (`readAgain`).
  const readAs = useRef<{ of: string | null; said: Map<string, FindingShown>; again: { id: string; shown: FindingShown } | null }>({ of: null, said: new Map(), again: null });
  // Open again, by an Undo of its accept or Reopen, it is as chosen anew.
  const chosenOpen = review?.proposals.find((each) => each.id === chosen)?.status.status === 'open';
  useEffect(() => {
    readAs.current = { of: chosen, said: new Map(chosen === null ? [] : answeredOpen([chosen]).map((each) => [each.id, findingShown(each)])), again: null };
    // As it was chosen, not as the review is read again.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [chosen, chosenOpen, opened, reviews]);
  /** Takes the finding an accept was refused for as it is shown now, once that is no longer what was refused. */
  const readAgain = () => {
    const { said, again } = readAs.current;
    const now = latestReview.current?.findings.find((each) => each.id === again?.id);
    if (again === null || saysSame(again.shown, now)) return;
    if (now !== undefined && findingOpen(now)) said.set(again.id, findingShown(now));
    else said.delete(again.id);
    readAs.current.again = null;
  };
  const latestReview = useRef(review);
  latestReview.current = review;
  useEffect(readAgain, [review]);
  /** The findings the proposals `ids` answer that accepting them is to resolve, all but those of `leave`, each as it was in `was`, what was read; null for what is shown now. `unread`: one that waits and was not there then. */
  const readOf = (ids: readonly string[], leave: readonly string[], was: ReadonlyMap<string, FindingShown> | null): { read: FindingRead[]; unread: ReviewFinding | undefined } => {
    const waiting = answeredOpen(ids).filter((each) => !leave.includes(each.id));
    const said = was ?? new Map(waiting.map((each) => [each.id, findingShown(each)]));
    const read = answersOf(ids).flatMap((id) => {
      const shown = said.get(id);
      return shown === undefined || leave.includes(id) ? [] : [{ id, shown }];
    });
    return { read, unread: waiting.find((each) => !said.has(each.id)) };
  };
  /** Says why the proposals `ids` were not accepted: `changed`, the finding the core named, where it is no longer as it was read. */
  const sayNotAccepted = (ids: readonly string[], read: readonly FindingRead[], code: string, changed: string | undefined): void => {
    if (code !== FINDING_CHANGED || changed === undefined) return doc.say({ kind: 'editRefused', code, about: null });
    const refused = read.find((each) => each.id === changed);
    if (refused && readAs.current.said.has(changed)) {
      readAs.current.again = refused;
      readAgain();
    }
    doc.say({ kind: 'notAccepted', ids: [...ids], changed });
  };
  /** Accepts `id` with the note its findings, `read`, are resolved with, or null; answers what was accepted, or null when it was not. */
  const acceptOne = async (id: string, note: string | null, read: FindingRead[], by: string, here = sameFile()): Promise<ProposalAccepted | null> => {
    const said: ProposalAccepted = { kind: 'proposalAccepted', ids: [id] };
    const saving = saveOnAccept && savesOnAccept;
    const made = await acceptSaying([id], said, (on) =>
      saving && on.acceptProposalSaving
        ? acceptedSaving(said, on.acceptProposalSaving(id, note, read, by, Date.now()))
        : on.acceptProposal(id, note, read, by, Date.now()),
      read,
      here,
    );
    return made ? said : null;
  };
  /**
   * Accepts `id` with no question (RT9, #1949), resolving the open findings
   * it answers but those left open in its detail (#1929): Undo takes all back. Null when the next is not to be opened:
   * it was refused, or the save that followed was not whole, which the status
   * must go on saying, or it is a pattern, which opens in place of the case.
   */
  const acceptNow = async (id: string): Promise<ProposalAccepted | null> => {
    const here = sameFile();
    const by = recording.now() ?? (await named());
    if (by === null) return null;
    // The note is written into the finding as a reviewer's note is, in the
    // interface language of the moment: a text kept, not translated (FI13).
    const note = answeredOpen([id]).length > 0 ? t('proposalResolvedNote', { id }) : null;
    const { read, unread } = readOf([id], leftOpen([id]), readAs.current.of === id ? readAs.current.said : null);
    if (unread) {
      // Waiting only since the proposal was chosen: it is read from now on.
      readAs.current.said.set(unread.id, findingShown(unread));
      doc.say({ kind: 'notAccepted', ids: [id], changed: unread.id });
      return null;
    }
    if (review?.proposals.find((each) => each.id === id)?.pattern) {
      acceptPattern(id, note, read, by, here);
      return null;
    }
    const said = await acceptOne(id, note, read, by, here);
    return said && !saveNeedsSaying(said) ? said : null;
  };
  /** Once the dialog that asked has gone: the focus is on what it was of, never on a button that goes with the decision, nor on the tab's first. */
  const toDecided = (asked: { id: string } | null) => {
    if (asked) afterReturn(() => onReopened(asked.id));
  };
  /** Accepts `chain`, each built on the one before, as the dialog listed it (AU4, #1649), and leaves the findings `leave` open. */
  const acceptChain = async (chain: string[], leave: string[]): Promise<void> => {
    const here = asking?.here ?? sameFile();
    // Not given: nothing is accepted, and the dialog stays.
    const by = recording.now() ?? (await named());
    if (by === null) return;
    // As it is shown, before the review is read again.
    const { read, unread } = readOf(chain, leave, deciding?.read ?? null);
    setAsking(null);
    if (chain.length === 0) return;
    toDecided(asking);
    // Waiting only since the dialog opened: it is read as that opens again.
    if (unread) return doc.say({ kind: 'notAccepted', ids: chain, changed: unread.id });
    const notes = chain.map((each) => (answeredOpen([each]).length > 0 ? t('proposalResolvedNote', { id: each }) : null));
    const said: Extract<DocumentState, { kind: 'proposalAccepted' }> = { kind: 'proposalAccepted', ids: chain };
    const saving = saveOnAccept && savesOnAccept;
    void acceptSaying(chain, said, (on) =>
      saving && on.acceptChainSaving
        ? acceptedSaving(said, on.acceptChainSaving(chain, notes, read, by, Date.now()))
        : on.acceptChain(chain, notes, read, by, Date.now()),
      read,
      here,
    );
  };
  const rejectProposal = async (id: string, note: string, those: readonly string[] = []): Promise<ProposalRejected | null> => {
    const here = asking?.here ?? sameFile();
    const by = recording.now() ?? (await named());
    if (by === null) return null;
    setAsking(null);
    toDecided(asking);
    return once([id, ...those], null, () => rejecting(id, note, those, by, here));
  };
  /** Rejects `id`, and `those` built on it; answers what was rejected, or null when it was not. */
  const rejecting = async (id: string, note: string, those: readonly string[], by: string, here: () => Promise<boolean>): Promise<ProposalRejected | null> => {
    if (!(await here())) return null;
    if (proposalOpen === id) {
      // One that changes nothing is dropped as it closes: nothing to reject.
      const empty = proposing?.id === id && proposing.commands === 0;
      // The proposal open is closed first: the core does not reject it open.
      const closed = await proposal(heldTo(here, (on) => on.closeProposal(Date.now())), { kind: 'proposalClosed', id }, followEdit);
      if (closed !== 'applied' || empty) return null;
    }
    if (!(await here())) return null;
    const why = note.trim() === '' ? null : note;
    const result = await doc.changeReview(reviewHeldTo(here, (on) => on.rejectProposal(id, by, why, Date.now())));
    if (!(await here())) return null;
    if (result.result !== 'done') {
      doc.say({ kind: 'editRefused', code: result.code, about: null });
      return null;
    }
    // Those built on it, when the user chose to reject them too (AU4):
    // only those the core rejected are said so, and why another was not (#1799).
    const rejected = [id];
    const refused: { id: string; code: string }[] = [];
    for (const each of those) {
      const also = await doc.changeReview(reviewHeldTo(here, (on) => on.rejectProposal(each, by, why, Date.now())));
      if (!(await here())) return null;
      if (also.result === 'done') rejected.push(each);
      else refused.push({ id: each, code: also.code });
    }
    const said: ProposalRejected = { kind: 'proposalRejected', ids: rejected, ...(refused.length > 0 && { refused }) };
    doc.say(said);
    return said;
  };
  /** The findings the proposals `ids` answer, each once. */
  const answersOf = (ids: readonly string[]): string[] => [
    ...new Set(ids.flatMap((id) => review?.proposals.find((each) => each.id === id)?.answers ?? (proposing?.id === id ? proposing.answers : []))),
  ];
  /** The open findings the proposals `ids` answer, which accepting them may resolve. */
  const answeredOpen = (ids: readonly string[]): ReviewFinding[] => {
    const answers = answersOf(ids);
    // A challenge open again, its counter goal gone, waits as an open one does (CR7).
    return answers.flatMap((id) => review?.findings.filter((each) => each.id === id && findingOpen(each)) ?? []);
  };
  // The findings the user leaves open when a proposal is accepted (#1929), by
  // the proposal: chosen beside it, and kept while others are read.
  const [leaving, setLeaving] = useState<Readonly<Record<string, readonly string[]>>>({});
  const [leavingOf, setLeavingOf] = useState({ opened, reviews });
  if (leavingOf.opened !== opened || leavingOf.reviews !== reviews) {
    // Of the file or the review before: its proposals are not this one's.
    setLeavingOf({ opened, reviews });
    setLeaving({});
  }
  const leftOpen = (ids: readonly string[]): string[] => [...new Set(ids.flatMap((id) => leaving[id] ?? []))];
  // What the Review tab asks to show (RT9): the proposal chosen, the one
  // shown closed first, as the core opens none while one is open; or the
  // case. Asked again before it is shown, only what was asked last is.
  const previewWanted = useRef<{ id: string | null; node: string | null; decided?: ProposalDecided | ProposalReopened; undoes: boolean; here: () => Promise<boolean> } | null>(null);
  const previewRun = useRef<Promise<void> | null>(null);
  /** Counts the previews' runs: one of the file before leaves what is asked in the next to that file's. */
  const previewRuns = useRef(0);
  // What waits in the file before, for a diagram that may never come, holds
  // up nothing in the next (#1775).
  useEffect(() => {
    previewRuns.current += 1;
    previewRun.current = null;
    decideRun.current = null;
    starting.current = null;
    wantedNode.current = null;
    openedAfter.current = null;
    undoingDecision.current = null;
  }, [opened]);
  // Counted, for one on its way to give way to one asked since.
  const previewsAsked = useRef(0);
  /**
   * The proposal opened after a decision, at the revision it was shown at.
   * Until something is edited, the decision is the last thing the user did:
   * Undo is of that, not of a change of the proposal just opened (RT9).
   */
  const openedAfter = useRef<{ id: string; revision: number; decided: ProposalDecided; here: () => Promise<boolean> } | null>(null);
  const undoingDecision = useRef<object | null>(null);
  /**
   * Undoes the case's last change, only while the case is at the revision
   * `asked` still: moved since, nothing is undone, and that is said. Where that is an accept, the core opens its
   * proposals again with it, and what it resolved (#1949); not where an edit
   * made after it could still be made again, which opening them would lose:
   * Reopen is then there (PP12). None is previewed, so that the next Undo is
   * of the case too.
   */
  const undoCase = async (asked: number): Promise<boolean> => {
    const here = sameFile();
    let first: string | undefined;
    const outcome = await doc.undo(followEdit, asked, (ids) => {
      [first] = ids;
    });
    if (!(await here())) return false;
    if (outcome === 'unchanged') {
      // After what the edit made since says of itself.
      await doc.editsDrawn();
      doc.say({ kind: 'notUndone' });
    } else if (outcome === 'applied' && first !== undefined) onReopened(first);
    return outcome === 'applied';
  };
  /**
   * Undoes the accept the proposal shown was opened after, or opens again
   * the one rejected before it (#1655). Answers false when there is
   * neither, for Undo to do as it does; `notMade` once another file is open,
   * or where it took nothing back and Undo is to do nothing else (#1997).
   * `pressedLast` says whether nothing Undo takes back was done since the press.
   */
  const undoDecision = async (pressedLast: () => boolean = () => true): Promise<boolean | 'notMade'> => {
    // Undo pressed again before the first is answered takes back no more.
    if (undoingDecision.current) return 'notMade';
    const after = openedAfter.current;
    if (after === null) return false;
    const here = sameFile();
    // What was asked since, an edit or another proposal, is not what Undo is
    // to close: nothing but the closing itself. What an agent files is neither.
    const [asked, from] = [previewsAsked.current, doc.commanded()];
    const overtaken = (own: number) => asked !== previewsAsked.current || doc.commanded() !== from + own || !pressedLast();
    let late = false;
    const shownStill = async () => (await after.here()) && !(late = overtaken(1));
    const mine = {};
    undoingDecision.current = mine;
    try {
      // Of a file no longer open; nothing is undone in one opened since Undo was asked.
      if (!(await after.here())) {
        openedAfter.current = null;
        return (await here()) ? false : 'notMade';
      }
      const now = await doc.settledHistory(true);
      if (now === null && (await after.here())) {
        // What is next is not known, and stays to be undone.
        doc.say({ kind: 'editRefused', code: 'AF-REVIEW-011', about: null });
        return 'notMade';
      }
      openedAfter.current = null;
      if (!(await after.here())) return 'notMade';
      if (now?.proposal !== after.id || now.revision !== after.revision) return false;
      // The case's revision once it is closed: an edit made since is not what Undo was pressed for.
      let at: number | null = null;
      const close = async (on: Core): Promise<EditResult> => {
        const result = await on.closeProposal(Date.now());
        if (result.result === 'shown' || result.result === 'applied') {
          at = result.revision;
          doc.crossedByUndo(at);
        }
        return result;
      };
      const closed = await proposal(heldTo(shownStill, close), { kind: 'proposalClosed', id: after.id }, followEdit);
      if (late) {
        await doc.editsDrawn();
        doc.say(pressedLast() ? { kind: 'notUndone', crossed: true } : { kind: 'notUndone' });
        return 'notMade';
      }
      const takenBack = async (): Promise<boolean> => {
        if (closed !== 'applied' || at === null || !(await after.here())) return false;
        const [rejected] = after.decided.kind === 'proposalRejected' ? after.decided.ids : [];
        if (rejected === undefined) return undoCase(at);
        const refused = await reopen(rejected, true);
        if (refused) doc.say({ kind: 'editRefused', code: refused.code, about: null });
        // Another review opened meanwhile, it opened nothing again.
        return refused === null && (await after.here());
      };
      if (await takenBack()) return true;
      if (at !== null) doc.crossedByUndo(at, false);
      return 'notMade';
    } finally {
      // One of the file before leaves this file's own.
      if (undoingDecision.current === mine) undoingDecision.current = null;
    }
  };
  const preview = (id: string | null, node: string | null, decided?: ProposalDecided | ProposalReopened, undoes = false): Promise<void> => {
    previewsAsked.current += 1;
    previewWanted.current = { id, node, decided, undoes, here: sameFile() };
    if (previewRun.current) return previewRun.current;
    const mine = (previewRuns.current += 1);
    const running = (async () => {
      try {
        for (;;) {
          const decisions = decideRun.current;
          await decisions;
          const next = previewWanted.current;
          if (next === null || mine !== previewRuns.current) break;
          previewWanted.current = null;
          // Asked before the core is told anything: a decision asked since, the
          // wait for the others among it, goes first, and this is begun again.
          const decidedSince = () => {
            if (decisions === decideRun.current) return false;
            previewWanted.current ??= next;
            return true;
          };
          const { here } = next;
          if (!(await here())) continue;
          const on = core;
          if (!on) return;
          let shown: string | null;
          try {
            shown = (await on.history()).proposal ?? null;
          } catch {
            continue;
          }
          // Asked for something else meanwhile: nothing is closed or selected for this.
          if (!(await here()) || previewWanted.current !== null) continue;
          // Shown as asked already: its node selected now.
          if (shown === next.id) {
            const { diagram, history, proposalOpen } = drawn.current;
            // Not drawn yet, it is selected once it is (#1775).
            if (next.node && (!diagram || diagram.revision !== history?.revision || proposalOpen !== next.id)) wantedNode.current = { node: next.node, proposal: next.id };
            else if (next.node) showNode(next.node);
            continue;
          }
          // Its node, selected once what was asked for is shown.
          const wanted = next.node ? { node: next.node, proposal: next.id } : null;
          wantedNode.current = wanted;
          const forget = () => {
            if (wantedNode.current === wanted) wantedNode.current = null;
          };
          if (decidedSince()) {
            forget();
            continue;
          }
          if (shown !== null) {
            const closed = await proposal(heldTo(here, (each) => each.closeProposal(Date.now())), { kind: 'proposalClosed', id: shown }, followEdit);
            if (closed !== 'applied' || !(await here())) {
              forget();
              continue;
            }
          }
          // Asked for something else meanwhile: that, not this.
          if (previewWanted.current !== null) {
            forget();
            continue;
          }
          if (next.id === null) continue;
          if (decidedSince()) {
            forget();
            continue;
          }
          // Opened after a decision, what was decided is still said (RT9).
          const { decided } = next;
          const said: DocumentState | undefined = decided ? { kind: 'proposalShown', id: next.id, decided } : undefined;
          const id = next.id;
          openedAfter.current = null;
          const opened = await proposal(
            heldTo(here, async (each) => {
              const result = await each.openProposal(id);
              if (next.undoes && result.result === 'shown') doc.crossedByUndo(result.revision);
              if (decided && decided.kind !== 'proposalReopened' && result.result === 'shown') openedAfter.current = { id, revision: result.revision, decided, here };
              return result;
            }),
            said,
            followEdit,
          );
          if (opened !== 'applied') forget();
        }
      } finally {
        if (mine === previewRuns.current) previewRun.current = null;
      }
    })();
    previewRun.current = running;
    return running;
  };
  /**
   * Opens the decided proposal `id` again (#1655), with those accepted in
   * the same step, and previews it when it still applies to the case and
   * the user has not gone on to something else meanwhile. Answers the
   * refusal, or null. `undoes`: it is what Undo does.
   */
  const reopen = async (id: string, undoes = false): Promise<Extract<ReviewResult, { result: 'refused' }> | null> => {
    const here = sameFile();
    const asked = previewsAsked.current;
    const before = await core?.history().catch(() => null);
    if (!(await here())) return null;
    const status = review?.proposals.find((each) => each.id === id)?.status;
    const step = status?.status === 'accepted' ? status.revision : null;
    const result = await doc.changeReview(reviewHeldTo(here, (on) => on.reopenProposal(id)), { forgetsRedo: true, undoes });
    if (!(await here())) return null;
    if (result.result !== 'done') return result;
    const together = step === null ? [] : (review?.proposals ?? []).filter((each) => each.status.status === 'accepted' && each.status.revision === step).map((each) => each.id);
    const said: ProposalReopened = { kind: 'proposalReopened', ids: together.length > 0 ? together : [id] };
    doc.say(said);
    // Read now: the page's review is read after this.
    const again = (await core?.review().catch(() => null))?.proposals.find((each) => each.id === id);
    const now = await core?.history().catch(() => null);
    const goneOn = !(await here()) || asked !== previewsAsked.current || !before || !now || now.proposal !== null || now.revision !== before.revision;
    if (!goneOn && again?.state === 'current' && !again.checking && again.pattern === null) await preview(id, null, said, undoes);
    return null;
  };
  // A proposal from the Review tab (PP6, PP7, PP9, RT9).
  const proposalActions: ReviewActions['proposals'] = {
    preview,
    settle: doc.settleProposal,
    acceptNow,
    answeredOpen: (id) => answeredOpen([id]),
    leftOpen: (id) => leaving[id] ?? [],
    leaveOpen: (id, finding, leave) =>
      setLeaving((all) => {
        const others = (all[id] ?? []).filter((each) => each !== finding);
        return { ...all, [id]: leave ? [...others, finding] : others };
      }),
    rejectNow: (id) => rejectProposal(id, ''),
    acceptChain: (id) => setDeciding({ id, how: 'acceptChain' }),
    acceptNeeded: (id) => setDeciding({ id, how: 'acceptNeeded' }),
    reject: (id) => setDeciding({ id, how: 'reject' }),
    openPattern: (id) => openProposedPattern(id),
    setWhy: async (id, why) => {
      const result = await doc.changeReview(reviewHeldTo(sameFile(), (on) => on.setProposalWhy(id, why.trim() === '' ? null : why.trim())));
      if (result.result !== 'done') return reviewRefusal(result.code, result.arguments, t);
      // Said once done (#1054): the heading focus goes to says nothing new.
      doc.say({ kind: 'proposalWhySaved', id, cleared: why.trim() === '' });
      return null;
    },
    reopen: async (id) => {
      const refused = await reopen(id);
      return refused && reviewRefusal(refused.code, refused.arguments, t);
    },
    remake: async (id) => {
      const result = await doc.changeReview(reviewHeldTo(sameFile(), (on) => on.remakeProposal(id, Date.now())));
      if (result.result === 'done') {
        doc.say({ kind: 'proposalRemade', id });
        return null;
      }
      // Built on one rejected, removed or stale (AU4): that one, as it is.
      if (result.code === 'AF-REVIEW-033' && result.arguments.length >= 2) {
        return afterGoneWords(result.arguments[0], result.arguments[1], review?.proposals ?? [], t);
      }
      // The change that no longer applies, by its place, in words (PP7).
      const place = Number(result.arguments[1]);
      const made = review?.proposals.find((each) => each.id === id);
      const words = made ? proposalWords(made, t, termName)[place - 1] : undefined;
      if (result.code !== 'AF-REVIEW-014' || words === undefined) return reviewRefusal(result.code, result.arguments, t);
      const own = result.arguments[2];
      return own
        ? t('reviewRefusedNotMadeBecause', { place, change: words, reason: refusalText(own, null, t) })
        : t('reviewRefusedNotMadeAt', { place, change: words });
    },
    remove: async (id) => {
      // The open one is closed first; the core answers what is shown then.
      let code: string | null = null;
      const outcome = await proposal(
        heldTo(sameFile(), async (on) => {
          const result = await on.removeProposal(id, Date.now());
          if (result.result === 'refused') code = result.code;
          return result;
        }),
        undefined,
        followEdit,
      );
      if (outcome === 'applied') {
        doc.say({ kind: 'proposalRemoved', id });
        return { removed: true, refusal: null };
      }
      // Not made: refused, said; or the edit dropped or superseded, which says nothing (#1054).
      if (code === null) return { removed: false, refusal: null };
      const refused: string = code;
      return { removed: false, refusal: refused.startsWith('AF-REVIEW-') ? reviewRefusal(refused, [], t) : refusalText(refused, null, t) };
    },
  };
  return {
    proposalOpen,
    proposingShown,
    proposedMarks,
    deciding,
    setDeciding,
    startProposal,
    closeProposal,
    saveOnAccept,
    setSaveOnAccept,
    savesOnAccept,
    acceptChain,
    rejectProposal,
    answeredOpen,
    leftOpen,
    undoDecision,
    undoCase,
    proposalActions,
  };
}
