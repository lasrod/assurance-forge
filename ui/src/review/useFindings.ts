// Filing and answering a review's findings (FI8, FI9), marking a pass as having
// found nothing (PK7), and deciding what a change affects (WC8).

import { useCallback, useEffect, useRef, useState } from 'react';
import type { Core, ElementDetails, Guidelines, History, Review, ReviewFinding, Doubt, ChangeReport, ChangeSuggestion, ChangeVerdict, PacketResult, ReviewResult } from '../core/Core';
import { useViewport } from '../canvas/useViewport';
import type { Language, MessageKey } from '../i18n/messages';
import { findingShown } from './findingShown';
import { FINDING_CHANGED, reviewRefusal, type Filing, type FindingRefusal } from './FindingDialog';
import type { PacketFor } from './PacketDialog';
import type { ReviewActions } from './ReviewPanel';
import { afterReturn } from '../design';
import { NOT_NAMED, namedFor, type Recording } from './useReviewer';
import { elementName } from '../i18n/problems';
import { confirmedNoLonger, toConfirm } from './reviewQueue';
import { findingOpen } from './challenges';
import type { CaseDocument } from '../document/useDocument';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Confirm all… as it is open: which opening of it, what was read, those unticked, and what came of the last press. */
interface ConfirmingAll {
  asked: object;
  findings: readonly ReviewFinding[];
  left: ReadonlySet<string>;
  refusal: string | null;
  /** The press is being answered. */
  busy: boolean;
  reviews: number;
  /** The finding the core named as changed, while the review read still has it as it was. */
  again: string | null;
}

/** No name was given (#1925): nothing was recorded, and what was asked stays as it was. */
const UNRECORDED: FindingRefusal = { code: 'notNamed', text: NOT_NAMED };

export function useFindings({
  core,
  opened,
  diagram,
  review,
  reviews,
  history,
  onTakenBack,
  onConfirmedAll,
  selectedElement,
  detailsBehind,
  recording,
  passName,
  nodeName,
  guidelines,
  openGuideline,
  followEdit,
  language,
  t,
  doc,
}: Pick<CaseDocument, 'opened' | 'diagram'> & {
  core: CaseDocument['core'];
  review: Review | null;
  /** Which review `review` is, by the count of those opened. */
  reviews: number;
  history: History | null;
  /** A decision on the finding `id` was taken back: it is shown again. */
  onTakenBack: (id: string) => void;
  /** The finding `id` was the first of those confirmed together: it is shown chosen, with the focus where the tab had it. */
  onConfirmedAll: (id: string) => void;
  selectedElement: ElementDetails | null;
  detailsBehind: boolean;
  /** Who it is recorded as, asked for while no name is set (#1925). */
  recording: Recording;
  passName: (profile: string | null | undefined, pass: string | null) => string;
  nodeName: (id: string) => string;
  guidelines: Guidelines | 'unavailable' | null;
  openGuideline: (id: string, role: string) => void;
  followEdit: ReturnType<typeof useViewport>['followEdit'];
  language: Language;
  t: T;
  doc: Pick<CaseDocument, 'say' | 'done' | 'changeReview' | 'recordChallenge' | 'sameReview' | 'settledHistory' | 'editsDrawn'>;
}) {
  /** The name asked for while none is set; null records nothing. Asked only then: with one, what is recorded begins at once, in turn with an Undo pressed next. */
  const named = () => namedFor(recording, doc.sameReview(reviews));
  // The node a finding is being filed on (FI8), with what is chosen already.
  const [filing, setFiling] = useState<Filing | null>(null);
  // Who started the filing open, told once whether it filed a finding (#1150).
  const filingEnded = useRef<((filed: boolean) => void) | null>(null);
  const endFiling = (filed: boolean) => {
    const ended = filingEnded.current;
    filingEnded.current = null;
    ended?.(filed);
    setFiling(null);
  };
  useEffect(() => {
    endFiling(false);
  }, [opened]);
  // Another review: its finding of that id is not the one edited (#1800).
  useEffect(() => {
    setFiling((now) => (now?.edit === undefined ? now : null));
  }, [reviews]);
  const reviewNow = useRef(review);
  reviewNow.current = review;
  /** `run`, given to the core only while the review shown is the one open: it may wait its turn behind another being opened. */
  const held = (run: (on: Core) => Promise<ReviewResult>) => {
    const here = doc.sameReview(reviews);
    return async (on: Core): Promise<ReviewResult> => ((await here()) ? run(on) : { result: 'refused', code: 'AF-REVIEW-011', arguments: [] });
  };
  const startFiling = (ids: string[], problem: string, ended?: (filed: boolean) => void) => {
    const profile = selectedElement?.sccg?.profile;
    if (!selectedElement || !profile || detailsBehind) {
      ended?.(false);
      return;
    }
    filingEnded.current?.(false);
    filingEnded.current = ended ?? null;
    setFiling({
      node: selectedElement.id,
      name: elementName({ id: selectedElement.id, identifier: selectedElement.identifier, kind: selectedElement.acpDescription ? null : selectedElement.kind }, language),
      profile,
      guidelines: ids,
      problem,
    });
  };
  // A finding open in a pass marked as having found nothing takes the mark
  // away (PK7), however it came to be open there: said in the status, from
  // what the core says it took away.
  const sayUnmarked = (result: ReviewResult, profile: string | null = null) => {
    if (result.result !== 'done') return;
    const [taken] = result.unmarked;
    if (!taken) return;
    // The mark of a node challenged with nothing found (CR6) is no check's (#1800).
    if (taken.challenge) {
      doc.say({ kind: 'challengeMarkTaken', node: nodeName(taken.node) });
      return;
    }
    const mark = review?.marks.find((each) => each.node.id === taken.node && each.pass === taken.pass);
    const name = mark ? elementName(mark.node, language) : taken.node;
    const of = profile ?? review?.findings.find((finding) => finding.node.id === taken.node)?.profile ?? null;
    doc.say({ kind: 'markTaken', node: name, pass: passName(of, taken.pass) });
  };
  const fileFinding = async (ids: string[], problem: string, repair: string, doubt: Doubt | null): Promise<FindingRefusal | null> => {
    if (!filing) return null;
    const fix = repair.trim() === '' ? null : repair;
    const { edit: editing, shown } = filing;
    // An edit is not recorded as anyone's.
    const by = editing ? null : (recording.now() ?? (await named()));
    if (!editing && by === null) return UNRECORDED;
    // With a kind of doubt, a challenge (CR4 of the challenge round).
    const result = await doc.changeReview(
      editing && shown
        ? held((on) => on.editFinding(editing, shown, ids, problem, fix, Date.now()))
        : (on) =>
            doubt
              ? on.fileChallenge(filing.node, ids, problem, fix, doubt, by, Date.now())
              : on.fileFinding(filing.node, ids, problem, fix, by, Date.now()),
    );
    // Changed since the edit began: saved again, it is that of the finding as it is now (#1800).
    if (result.result === 'refused' && result.code === FINDING_CHANGED) {
      const now = reviewNow.current?.findings.find((each) => each.id === editing);
      if (now) setFiling((open) => (open === filing ? { ...filing, shown: findingShown(now) } : open));
      // An agent's word said since, which saving takes away (#1929): the form covers the tab, so it is read here.
      const word = now && findingOpen(now) ? now.noLongerApplies : null;
      if (now && word && word.reason !== shown?.noLongerApplies?.reason) return { code: result.code, text: t('reviewRefusedWordSince', { id: now.id, reason: word.reason }) };
    }
    if (result.result === 'refused') return { code: result.code, text: reviewRefusal(result.code, result.arguments, t) };
    sayUnmarked(result, filing.profile);
    endFiling(true);
    return null;
  };
  // A node's review packet (PK6), and its passes marked as having found
  // nothing (PK7).
  const [packetFor, setPacketFor] = useState<PacketFor | null>(null);
  useEffect(() => {
    setPacketFor(null);
  }, [opened]);
  const openPacket = () => {
    if (!selectedElement || detailsBehind) return;
    setPacketFor({ node: selectedElement.id, name: selectedName() });
  };
  const fetchPacket = useCallback(
    (node: string, intent: string | null) =>
      core ? core.packet(node, intent) : Promise.resolve<PacketResult>({ result: 'refused', code: 'AF-REVIEW-010', arguments: [] }),
    [core],
  );
  // The selected node's name, as the review packet and a mark's status line say it.
  const selectedName = () =>
    selectedElement ? elementName({ id: selectedElement.id, identifier: selectedElement.identifier, kind: selectedElement.acpDescription ? null : selectedElement.kind }, language) : '';
  const marking = async (node: string, name: string, pass: string | null, on: boolean): Promise<string | null> => {
    // The node is the one selected: the packet's dialog is modal, and Element Properties shows the selected one's passes (#1305).
    const profile = selectedElement?.sccg?.profile;
    const by = on ? (recording.now() ?? (await named())) : null;
    if (on && by === null) return NOT_NAMED;
    const result = await doc.changeReview((runs) => (on ? runs.markNothingFound(node, pass, by, Date.now()) : runs.removeMark(node, pass)));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    const shown = { node: name, pass: passName(profile, pass) };
    const notJudged = (review?.assessments ?? []).filter((each) => each.node.id === node && each.pass === pass && each.code === 'cannot_judge' && each.state.state === 'current').length;
    doc.say(on ? { kind: 'markSet', ...shown, notJudged } : { kind: 'markRemoved', ...shown });
    return null;
  };
  /** Removes the assessment of one guideline of a node, which is then not assessed (D3); answers why not, in words. */
  const unassess = async (node: string, name: string, guideline: string): Promise<string | null> => {
    const result = await doc.changeReview((runs) => runs.removeAssessment(node, guideline));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    doc.say({ kind: 'assessmentRemoved', node: name, guideline });
    return null;
  };
  // What a person decides of a report a change affects (WC8), kept in the review.
  const decideOn = async (report: ChangeReport, verdict: ChangeVerdict, reason: string): Promise<string | null> => {
    const by = recording.now() ?? (await named());
    if (by === null) return NOT_NAMED;
    const result = await doc.changeReview((runs) => runs.decideChange(report.artifact, report.question, verdict, reason.trim() === '' ? null : reason.trim(), by, Date.now()));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    doc.say({ kind: 'changeDecided', name: report.name || report.artifact, verdict });
    return null;
  };
  const undecideOn = async (report: ChangeReport): Promise<string | null> => {
    const result = await doc.changeReview((runs) => runs.undecideChange(report.artifact, report.question));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    doc.say({ kind: 'changeDecided', name: report.name || report.artifact, verdict: null });
    return null;
  };
  // Each of the suggestion read: another in its place is refused.
  const acceptOn = async (report: ChangeReport, { at, verdict }: ChangeSuggestion): Promise<string | null> => {
    const by = recording.now() ?? (await named());
    if (by === null) return NOT_NAMED;
    const result = await doc.changeReview((runs) => runs.acceptSuggestion(report.artifact, report.question, at, by, Date.now()));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    doc.say({ kind: 'changeDecided', name: report.name || report.artifact, verdict });
    return null;
  };
  const dismissOn = async (report: Pick<ChangeReport, 'artifact' | 'question' | 'name'>, { at }: ChangeSuggestion): Promise<string | null> => {
    const result = await doc.changeReview((runs) => runs.dismissSuggestion(report.artifact, report.question, at));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    doc.say({ kind: 'suggestionDismissed', name: report.name || report.artifact });
    return null;
  };
  // What the Review tab does to a finding (FI9); each answers why not, in words.
  // AF-REVIEW-047 and 051 name a node by its id second: said by its name.
  const refusal = (code: string, args: readonly string[]) =>
    reviewRefusal(code, code === 'AF-REVIEW-047' || code === 'AF-REVIEW-051' ? args.map((each, index) => (index === 1 ? nodeName(each) : each)) : args, t);
  // The user's decisions on findings, which Undo takes back (#1929): whether
  // one was made since the page was opened, and the last on its way.
  const decided = useRef(false);
  const deciding = useRef<Promise<ReviewResult> | null>(null);
  /** The one that was not made and used up the Undo pressed for it: the next Undo goes on (#1997). */
  const usedUp = useRef<Promise<ReviewResult> | null>(null);
  /** What had been done once it was asked, as `done` counts. */
  const decidedAt = useRef(0);
  const { done } = doc;
  /** The decision on its way, for an Undo to know as it is pressed that it is for it: null where something was done after it, which Undo is then of (#1997). */
  const onItsWay = useCallback(() => (decidedAt.current === done() ? deciding.current : null), [done]);
  const answered = async (run: Parameters<typeof doc.changeReview>[0]): Promise<ReviewResult> => {
    decided.current = true;
    const result = doc.changeReview(run);
    deciding.current = result;
    decidedAt.current = done();
    try {
      return await result;
    } finally {
      if (deciding.current === result) deciding.current = null;
    }
  };
  const refusedOf = (result: ReviewResult): FindingRefusal | null => (result.result === 'refused' ? { code: result.code, text: refusal(result.code, result.arguments) } : null);
  /** Runs a decision that resolves the finding `id`, recorded as the user's (#1925): said once done, with Undo beside it (#1929). */
  const resolving = async (id: string, run: (on: Core, by: string) => Promise<ReviewResult>, noLonger = false): Promise<FindingRefusal | null> => {
    const by = recording.now() ?? (await named());
    if (by === null) return UNRECORDED;
    const result = await answered(held((on) => run(on, by)));
    if (result.result === 'refused') return refusedOf(result);
    const left = (reviewNow.current?.findings ?? []).filter((each) => each.id !== id && toConfirm(each)).length;
    doc.say({ kind: 'findingResolved', id, ...(noLonger ? { left } : {}) });
    return null;
  };
  // Confirm all… (#1929, step 2): those asked of, as they were read, and why
  // the last press confirmed none.
  const [confirmingAll, setConfirmingAll] = useState<ConfirmingAll | null>(null);
  const confirmAll = async (chosen: readonly ReviewFinding[]): Promise<void> => {
    const [first] = chosen;
    const mine = confirmingAll?.asked;
    if (first === undefined || mine === undefined || deciding.current) return;
    // Closed since, or asked anew: what comes of this is not that dialog's.
    const inIt = (change: (asked: ConfirmingAll) => ConfirmingAll | null) => setConfirmingAll((asked) => (asked?.asked === mine ? change(asked) : asked));
    const each = chosen.map((finding) => ({ id: finding.id, shown: findingShown(finding) }));
    const by = recording.now() ?? (await named());
    // Not given: nothing is confirmed, and the dialog stays.
    if (by === null) return;
    inIt((asked) => ({ ...asked, busy: true, refusal: null }));
    const result = await answered(held((on) => on.confirmTogether(each, by, Date.now()))).catch((error: unknown) => {
      inIt((asked) => ({ ...asked, busy: false }));
      throw error;
    });
    const now = reviewNow.current?.findings ?? [];
    if (result.result === 'refused') {
      inIt((asked) => {
        // Those still to confirm, as they are now, for the user to read
        // again: one that is not as it was read is not ticked for them.
        const again = now.filter((finding) => toConfirm(finding) && asked.findings.some((was) => was.id === finding.id));
        const read = (finding: ReviewFinding) => asked.findings.some((was) => was.id === finding.id && JSON.stringify(findingShown(was)) === JSON.stringify(findingShown(finding)));
        // The one the core names is not ticked either, though the review read here does not have it as it is yet.
        const [named] = result.code === FINDING_CHANGED ? result.arguments : [];
        const unread = again.find((finding) => finding.id === named && read(finding))?.id ?? null;
        return { ...asked, busy: false, findings: again, again: unread, left: new Set([...asked.left, ...again.filter((finding) => finding.id === named || !read(finding)).map((finding) => finding.id)]), refusal: refusal(result.code, result.arguments) };
      });
      return;
    }
    // The button that asked may have gone with them: the focus is on one of them.
    if (confirmingNow.current?.asked === mine) afterReturn(() => onConfirmedAll(first.id));
    inIt(() => null);
    const left = now.filter((finding) => !chosen.some((was) => was.id === finding.id) && toConfirm(finding)).length;
    doc.say({ kind: 'findingResolved', id: first.id, left, ...(chosen.length > 1 ? { together: chosen.length } : {}) });
  };
  // Read again, the one named is shown as it is now, and not ticked.
  useEffect(() => {
    setConfirmingAll((asked) => {
      if (!asked?.again || asked.reviews !== reviews) return asked;
      const { again: id, findings, left } = asked;
      const was = findings.find((each) => each.id === id);
      const now = review?.findings.find((each) => each.id === id && toConfirm(each));
      if (was && now && JSON.stringify(findingShown(was)) === JSON.stringify(findingShown(now))) return asked;
      return { ...asked, again: null, left: new Set([...left, id]), findings: findings.flatMap((each) => (each.id !== id ? [each] : now ? [now] : [])) };
    });
  }, [review, reviews]);
  const confirmingNow = useRef(confirmingAll);
  confirmingNow.current = confirmingAll;
  // The decision Undo takes back next (#1929), as the core orders them among
  // the case's own edits.
  const takesBack = history?.takesBack ?? null;
  /** Says that Undo took nothing back, after what was done since says of itself. */
  const notUndone = async (): Promise<'notMade'> => {
    await deciding.current?.catch(() => null);
    await doc.editsDrawn();
    doc.say({ kind: 'notUndone' });
    return 'notMade';
  };
  /**
   * Takes back the decision on a finding that Undo takes back next, asked of
   * the core once what is on its way is answered. False when there is none,
   * for Undo to do as it does: a change of the case, or of a proposal shown,
   * was made since. True once it is taken back, and `notMade` where it was
   * refused, not answered or is not to be, which is said: Undo never goes on to another change than the one it was pressed
   * for. With `only`, that finding's decision and no other's; and only while
   * nothing was done since the press, as `last` says. `going` is the
   * decision that was on its way at the press: an Undo that waited its turn
   * is still used up by it where it was refused meanwhile (#1997).
   */
  const takeBack = async (only?: string, last: () => boolean = () => true, going: Promise<ReviewResult> | null = deciding.current): Promise<boolean | 'notMade'> => {
    if (!decided.current && takesBack === null) return false;
    // Pressed for one that was then not made: there is nothing of it to take back.
    if (going !== null && usedUp.current !== going && (await going.catch(() => null))?.result !== 'done') {
      usedUp.current = going;
      doc.say({ kind: 'notTakenBack', id: null });
      return 'notMade';
    }
    const here = doc.sameReview(reviews);
    const past = await doc.settledHistory(true).catch(() => null);
    // Not answered: what is next is not known.
    if (past === null) {
      doc.say({ kind: 'editRefused', code: 'AF-REVIEW-011', about: null });
      return 'notMade';
    }
    const id = past.takesBack ?? null;
    if (!last() || (only !== undefined && id !== only)) return notUndone();
    if (id === null) return false;
    let late = false;
    const result = await doc.changeReview(
      async (on) => {
        const same = await here();
        late = !last();
        return same && !late ? on.takeBackFinding(id) : { result: 'refused', code: 'AF-REVIEW-011', arguments: [] };
      },
      { forgetsUndo: true },
    );
    if (late) return notUndone();
    if (result.result === 'refused') {
      doc.say(result.code === FINDING_CHANGED ? { kind: 'notTakenBack', id: result.arguments[0] ?? id } : { kind: 'editRefused', code: result.code, about: null });
      return 'notMade';
    }
    // With every mark it took, as an edit's words are.
    const together = result.takenBack ?? 1;
    doc.say({ kind: 'findingTakenBack', id, ...(together > 1 ? { together } : {}), ...(result.unmarked.length > 0 ? { marksTaken: result.unmarked } : {}) });
    onTakenBack(id);
    return true;
  };
  const findingActions: Omit<ReviewActions, 'propose' | 'proposals' | 'exportFindings'> = {
    edit: (finding) => {
      // The node's profile now: what the core checks new guidelines against.
      const profile = finding.profile;
      // What was confirmed is of what it said (AF-REVIEW-081).
      if (confirmedNoLonger(finding)) return refusal('AF-REVIEW-081', [finding.id]);
      if (!profile || !guidelines || guidelines === 'unavailable') return t('reviewEditNoProfile');
      filingEnded.current?.(false);
      filingEnded.current = null;
      setFiling({
        node: finding.node.id,
        name: elementName(finding.node, language),
        profile,
        guidelines: finding.guidelines,
        problem: finding.problem,
        repair: finding.repair ?? '',
        edit: finding.id,
        shown: findingShown(finding),
      });
      return null;
    },
    resolve: (finding, note) => resolving(finding.id, (on, by) => on.resolveFinding(finding.id, findingShown(finding), by, note.trim() === '' ? null : note, Date.now())),
    // The agent's word shown is the one confirmed: another in its place is refused (#1929).
    confirmNoLonger: (finding) =>
      resolving(finding.id, (on, by) => on.confirmNoLonger(finding.id, findingShown(finding), by, Date.now()), true),
    confirmAll: (chosen) => setConfirmingAll({ asked: {}, findings: chosen, left: new Set(), refusal: null, busy: false, reviews, again: null }),
    // A challenge's three endings (CR7 of the challenge round): fixed or
    // refuted in the review, recorded as a counter goal in the case, one
    // undo step, which the diagram then shows selected.
    resolveChallenge: (finding, ending, note) => resolving(finding.id, (on, by) => on.resolveChallenge(finding.id, findingShown(finding), ending, by, note.trim() === '' ? null : note, Date.now())),
    // Refuted and also recorded in the case (CR8): the same, refuted with its note.
    recordChallenge: async (finding, note, refuted) => {
      if (!diagram) return { code: 'AF-REVIEW-010', text: t('reviewRefusedUnavailable') };
      const by = recording.now() ?? (await named());
      if (by === null) return UNRECORDED;
      if (!(await doc.sameReview(reviews)())) return { code: 'AF-REVIEW-011', text: t('reviewNotAnswered') };
      const refused = await doc.recordChallenge(finding.id, findingShown(finding), by, note.trim() === '' ? null : note, diagram.revision, followEdit, refuted);
      return refused ? { code: refused.code, text: refusal(refused.code, refused.arguments) } : null;
    },
    reopen: async (id) => {
      const result = await answered(held((on) => on.reopenFinding(id)));
      sayUnmarked(result);
      return refusedOf(result)?.text ?? null;
    },
    // Said once done (RV5 of the UI text plan).
    confirm: async (finding) => {
      const { id } = finding;
      const result = await answered(held((on) => on.confirmFinding(id, findingShown(finding))));
      if (result.result === 'refused') return refusedOf(result);
      // A mark it took is the more urgent news.
      if (result.result === 'done' && result.unmarked.length > 0) sayUnmarked(result);
      else doc.say({ kind: 'findingConfirmed', id });
      return null;
    },
    // Said once done (#1054), as focus goes on to another row; a mark it took is the more urgent news.
    remove: async (id) => {
      const result = await doc.changeReview((on) => on.removeFinding(id));
      if (result.result === 'refused') return { removed: false, refusal: refusal(result.code, result.arguments) };
      if (result.result === 'done' && result.unmarked.length > 0) sayUnmarked(result);
      else doc.say({ kind: 'findingRemoved', id });
      return { removed: true, refusal: null };
    },
    openGuideline: (id, role) => openGuideline(id, role),
  };
  return {
    filing,
    startFiling,
    endFiling,
    fileFinding,
    packetFor,
    closePacket: () => setPacketFor(null),
    openPacket,
    fetchPacket,
    selectedName,
    marking,
    unassess,
    decideOn,
    undecideOn,
    acceptOn,
    dismissOn,
    findingActions,
    takesBack,
    takeBack,
    onItsWay,
    // Of the review it was asked of alone (#1783).
    confirmingAll: confirmingAll?.reviews === reviews ? confirmingAll : null,
    confirmAll,
    closeConfirmAll: () => setConfirmingAll(null),
    /** Leaves the finding `id` out of those to confirm, or takes it in again. */
    leaveOut: (id: string, out: boolean) =>
      setConfirmingAll((asked) => {
        if (!asked || asked.busy) return asked;
        const left = new Set(asked.left);
        if (out) left.add(id);
        else left.delete(id);
        return { ...asked, left };
      }),
  };
}
