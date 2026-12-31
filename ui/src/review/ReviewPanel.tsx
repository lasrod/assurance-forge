// The Review tab (FI9 and PP9 of ARCHITECTURE.md, as amended): one list of
// what waits on the user, proposals to decide and open findings, a proposal
// that answers a finding under it, and what is done behind Show done. Kind is
// a filter, not a place; Checked lists the elements checked and being checked (RP2).
// The one chosen is shown whole beside the list; what can be done to it is in
// the tab's bar, beside its id, so that it stays in sight while the detail
// scrolls (RT9). Choosing a proposal that waits previews it on the diagram;
// choosing anything else goes back to the case. As the Glossary and
// Guidelines tabs, one pane at a time in a narrow dock. Challenges (CR10 of
// the challenge round) are a filter, their done grouped by how each ended;
// a challenge ends fixed, refuted with a reason, or recorded in the case as
// a counter goal (CR7), and one recorded whose counter goal is gone is open
// again.

import { composing } from '../shared/composing';
import { Fragment, useCallback, useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { useAsksFocus } from './asksFocus';
import { useBarFocus } from '../shell/barFocus';
import type { ChallengeEnding, ChallengeOutcome, Doubt, FindingChange, GuidelinePackage, NodeCoverage, Review, ReviewAssessment, ReviewFinding, ReviewMark, ReviewProposal } from '../core/Core';
import { Button, Checkbox, ChevronLeft, Field, HelpTip, ListBox, Menu, MenuItem, MenuSection, RadioGroup, ReferenceLink, Section, SegmentedControl, type ListGroup, type ListItem } from '../design';
import { findingOpen, isChallenge, type ChallengeEnd } from './challenges';
import { DOUBT_LABELS, FINDING_CHANGED, type FindingRefusal } from './FindingDialog';
import { alsoNames, findingSummary, problemParts } from '../shared/findingSummary';
import { codeList } from '../shared/codeList';
import type { Language, MessageKey } from '../i18n/messages';
import { elementName } from '../i18n/problems';
import { acceptedWords, answersTag, changeNumbers, newPatternName, newPatternVersion, proposalHeldWords, proposalLines, proposalRenamedWords, proposalSummary, staleTag, type TermName } from './proposalWords';
import { acceptNeededWords } from './ProposalBanner';
import { RecordedAs, ReviewingAs } from './ReviewerDialog';
import { ResolveAnswered } from './ResolveAnswered';
import { agentName } from '../agents/agentNames';
import { actionable, type Freshness } from '../shell/checking';
import { applyKeyShortcuts, isApplyShortcut } from '../shell/shortcuts';
import type { ProposalAccepted, ProposalDecided, ProposalRejected } from '../document/documentState';
import { CheckingSlot, checkingClass } from '../shell/CheckingNote';
import { caseText, langOf } from '../shared/caseText';
import {
  acceptedWith,
  confirmedNoLonger,
  nextProposal,
  nextToConfirm,
  noteOutOfDate,
  staleTagged,
  toConfirm,
  waitingGroups,
  challengeGroups,
  changedSince,
  elementGroups,
  checkedByNode,
  coverage,
  doneCount,
  findingWaits,
  proposalWaits,
  queue,
  noLongerAppliesShown,
  stillAppliesOffered,
  stillAppliesShown,
  waitingCounts,
  type ChallengeGroup,
  type QueueItem,
  type ReviewFilter,
  type ReviewOrder,
  type WaitingGroupKind,
} from './reviewQueue';
import { notJudgedNow } from './reviewRequest';
import { markReplaced, Stopped } from './assessments';
import { NOT_NAMED, type Recording } from './useReviewer';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export type { ReviewFilter, ReviewOrder } from './reviewQueue';

/** A finding or a proposal another panel asks the tab to choose and show. */
export interface ReviewReveal {
  kind: 'finding' | 'proposal';
  id: string;
  /**
   * Its node is selected on the diagram too, as choosing its row selects it:
   * for the agent notice's View, which comes from no node. A panel that
   * shows a node's findings and proposals leaves the selection alone.
   */
  select?: boolean;
  /** The filter to show it under; All when none is given. */
  filter?: ReviewFilter;
  /** Chosen where the tab is, its filters and pane left alone: a decision on it was taken back (#1929). */
  inPlace?: boolean;
  /** Only chosen: a proposal is not shown on the diagram, and the one that is stays. In place too, once an accept was undone (#1949). */
  only?: boolean;
}

/**
 * What the tab can do to a proposal (PP6, PP7). Accepting several and
 * Reject… ask in a dialog; the others answer why not, in words, or null.
 */
export interface ProposalActions {
  /**
   * Shows the proposal `id` on the diagram, closing the one shown first,
   * and selects `node` once it is shown; with null, goes back to the case
   * (RT9). Answered once what was asked last is shown.
   */
  preview: (id: string | null, node: string | null, decided?: ProposalDecided) => Promise<void>;
  /** Makes the one `id` again on the case before the others that wait to be (RS6); the review is then read again. */
  settle: (id: string) => Promise<void>;
  /**
   * Accepts with no question, as Undo takes it back, resolving the findings
   * it answers but those left open (RT9, #1949, #1929). Answers what was accepted, for the next to be
   * opened; null when it was refused, or its save was, or it was a pattern,
   * which opens in place of the case: nothing else is then to be opened.
   */
  acceptNow: (id: string) => Promise<ProposalAccepted | null>;
  /** The open findings the proposal `id` answers, which accepting it resolves but for those left open (#1929). */
  answeredOpen: (id: string) => readonly ReviewFinding[];
  /** Those of them the user leaves open, by id. */
  leftOpen: (id: string) => readonly string[];
  leaveOpen: (id: string, finding: string, leave: boolean) => void;
  /** Rejects with no question and no reason, for the next to be opened (#1649); null when it was refused. */
  rejectNow: (id: string) => Promise<ProposalRejected | null>;
  reject: (id: string) => void;
  /** Asks to accept the chain from `id`, it and those built on it in a line (AU4). */
  acceptChain: (id: string) => void;
  /** Asks to accept `id` with every one it is built on (#1649). */
  acceptNeeded: (id: string) => void;
  /** Opens a decided one again (#1655), previewed when it still applies; answers why not. */
  reopen: (id: string) => Promise<string | null>;
  remake: (id: string) => Promise<string | null>;
  /** The open one too: it is closed first (PP8). */
  remove: (id: string) => Promise<Removal>;
  /** Opens the new pattern an accepted proposal holds (TP18 b), asking first about the case open. */
  openPattern: (id: string) => void;
  /** Sets why a person's proposal is proposed (AU8); empty clears it. */
  setWhy: (id: string, why: string) => Promise<string | null>;
}

/**
 * What a removal came to (#1054): made, or not, and why not in words when
 * it was refused. An edit dropped or superseded is not made and says
 * nothing: the item stays, and stays chosen.
 */
export interface Removal {
  removed: boolean;
  refusal: string | null;
}

/**
 * What the tab can do to a finding; each answers why not, in words, or null.
 * One resolved or recorded is given as it was shown when that was asked, and
 * the refusal comes with its code: one changed since is then shown as it is (#1800).
 */
export interface ReviewActions {
  /** Opens the finding in the dialog; answers why it cannot, in words, or null. */
  edit: (finding: ReviewFinding) => string | null;
  resolve: (finding: ReviewFinding, note: string) => Promise<FindingRefusal | null>;
  /** Confirms the agent's word that it no longer applies, which resolves it (#1929). */
  confirmNoLonger: (finding: ReviewFinding) => Promise<FindingRefusal | null>;
  /** Asks which of these an agent said no longer apply are confirmed, all in one step (#1929). */
  confirmAll: (findings: readonly ReviewFinding[]) => void;
  /** Resolves a challenge as fixed or refuted, a refutation with its reason (CR7). */
  resolveChallenge: (finding: ReviewFinding, ending: ChallengeEnding, note: string) => Promise<FindingRefusal | null>;
  /**
   * Records a challenge in the case: a counter goal on its node, one undo step (CR7).
   * With `refuted`, it is refuted with `note` and recorded so (CR8): a second counter goal
   * stating the note challenges the first one's line, which is marked defeated.
   */
  recordChallenge: (finding: ReviewFinding, note: string, refuted?: boolean) => Promise<FindingRefusal | null>;
  reopen: (id: string) => Promise<string | null>;
  /** Says the finding still applies, as it and an agent's word on it were shown (FI4, #832). */
  confirm: (finding: ReviewFinding) => Promise<FindingRefusal | null>;
  remove: (id: string) => Promise<Removal>;
  /** Opens a guideline in the Guidelines tab, under the role the finding was filed against. */
  openGuideline: (id: string, role: string) => void;
  /**
   * Starts a proposal (milestone 4, step 2): answering the finding, its node
   * selected, or answering none. Null while one is open, when nothing else
   * in the review changes (PP8).
   */
  propose: ((finding: ReviewFinding | null) => void) | null;
  proposals: ProposalActions;
  /**
   * Export Findings… (CR9 of the challenge round): the findings the list
   * shows, in its order, with what it shows in words, as Markdown or CSV.
   */
  exportFindings?: (findings: readonly ReviewFinding[], shown: readonly string[], format: 'md' | 'csv') => void;
}

/** What the tab is told of the case and the catalogue, to say things in words. */
export interface ReviewWords {
  /** A check's published name: a pass of the profile, or the profile's one. */
  passName: (profile: string | null, pass: string | null) => string;
  /** A guideline's title, or null when the catalogue has none. */
  guidelineTitle: (id: string) => string | null;
  /** A guideline's short rule, behind a (?) by it in a finding's detail (#1031), or null when the catalogue has none. */
  guidelineRule?: (id: string) => string | null;
  /** The node's statement as the case says it now, or null. */
  statement: (node: string) => string | null;
  /** The `lang` of that statement (#1171): null for none, undefined when not known. */
  statementLanguage?: (node: string) => string | null | undefined;
  /** A term or category's name in the glossary shown, for a change in words. */
  termName: TermName;
  /** The catalogue's names of the data packages a guideline could not be judged without. */
  packages?: readonly GuidelinePackage[];
  /** A node as the interface names it ("Goal G7"), or null when the case does not draw it: a counter goal recorded (CR7). */
  nodeName?: (node: string) => string | null;
  /** The case's nodes drawn, by identifier to SACM id: those a finding's text also names are linked in its detail (#1031). */
  identifiers?: ReadonlyMap<string, string>;
}

/** The first node a proposal names that the diagram draws, by its id: the one selected when the proposal is chosen. */
export function firstDrawn(proposal: ReviewProposal): string | null {
  return proposal.changes.flatMap((change) => change.elements).find((element) => element.identifier !== null)?.id ?? null;
}

/**
 * Who filed a finding, in words: the reviewer, the agent (the MCP client
 * that filed it, MF8), both, or neither. An agent's finding says so (RA3).
 */
export function filedKey(reviewer: string | null, client: string | null): MessageKey {
  if (client) return reviewer ? 'reviewFiledByAgentFor' : 'reviewFiledByAgent';
  return reviewer ? 'reviewFiledBy' : 'reviewFiledAnonymous';
}

/** Who said a finding still applies (MF18), in words, as {@link filedKey} says who filed it. */
export function stillAppliesKey(reviewer: string | null, client: string | null): MessageKey {
  if (client) return reviewer ? 'reviewStillAppliesByAgentFor' : 'reviewStillAppliesByAgent';
  return reviewer ? 'reviewStillAppliesBy' : 'reviewStillAppliesAnonymous';
}

/** Who said a finding no longer applies (#832), in words, as {@link filedKey} says who filed it. */
export function noLongerAppliesKey(reviewer: string | null, client: string | null): MessageKey {
  if (client) return reviewer ? 'reviewNoLongerAppliesByAgentFor' : 'reviewNoLongerAppliesByAgent';
  return reviewer ? 'reviewNoLongerAppliesBy' : 'reviewNoLongerAppliesAnonymous';
}

/** Who made a proposal, in words, as {@link filedKey} says who filed a finding. */
export function madeKey(reviewer: string | null, client: string | null): MessageKey {
  if (client) return reviewer ? 'proposalMadeByAgentFor' : 'proposalMadeByAgent';
  return reviewer ? 'proposalMadeBy' : 'proposalMadeAnonymous';
}

/** A row's key in the list: its kind and id. */
export const itemKey = (kind: 'finding' | 'proposal', id: string) => `${kind}:${id}`;

/** A kind of doubt in a word, in a row of the list (CR4). */
export const DOUBT_TAGS: Record<Doubt, MessageKey> = {
  rebutting: 'doubtRebuttingTag',
  undercutting: 'doubtUndercuttingTag',
  undermining: 'doubtUnderminingTag',
};

/** How a challenge ended, in a word (CR7), and a finding confirmed as no longer applying (#1929). */
export const OUTCOME_TAGS: Record<ChallengeOutcome, MessageKey> = {
  fixed: 'challengeFixedTag',
  refuted: 'challengeRefutedTag',
  recorded: 'challengeRecordedTag',
  noLongerApplies: 'reviewConfirmedTag',
};

/** A group of the list by what it asks of the user, with its count (#1929). */
const WAITING_HEADINGS: Record<WaitingGroupKind, MessageKey> = {
  proposals: 'reviewGroupProposals',
  work: 'reviewGroupWork',
  confirm: 'reviewGroupConfirm',
  done: 'reviewGroupDone',
};

/** A group of the Challenges filter with Show done, with its count (CR10). */
const GROUP_HEADINGS: Record<ChallengeGroup['state'], MessageKey> = {
  open: 'challengeGroupOpen',
  confirm: 'reviewGroupConfirm',
  fixed: 'challengeGroupFixed',
  refuted: 'challengeGroupRefuted',
  recorded: 'challengeGroupRecorded',
  withdrawn: 'challengeGroupWithdrawn',
  gone: 'challengeGroupGone',
};

/** Why a finding is stale, in words (FI4). */
function changeText(change: FindingChange, t: T): string {
  switch (change.change) {
    case 'role':
      return t('reviewChangedRole');
    case 'identifier':
      return t('reviewChangedIdentifier');
    case 'statement':
      return t('reviewChangedStatement');
    case 'guideline':
      return change.replacedBy.length > 0 ? t('reviewChangedRetired', { id: change.id, replacements: change.replacedBy.join(t('listSeparator')) }) : t('reviewChangedUnpublished', { id: change.id });
    case 'profile':
      return t('reviewChangedProfile', { id: change.id });
    case 'pass':
      return t('reviewChangedPass');
  }
}

/**
 * Whether `proposal` is being made again on the case as it is after a
 * change of it (RS6), and has been for 300 ms or more (`checking`, RS10):
 * it says so, and nothing that needs it made again is offered until it is.
 * Before, it is shown as last judged, and what is done to it reaches the
 * core, which makes it again first.
 */
export const proposalChecking = (proposal: ReviewProposal, checking: boolean) => checking && proposal.checking && proposal.status.status === 'open';

/** A proposal's status in a word: waiting, previewing, accepted or rejected, and whether the case was edited since or it is being checked against the case. */
export function proposalTag(proposal: ReviewProposal, open: string | null, t: T, checking = false): string {
  const status = proposal.status.status;
  const word =
    proposal.id === open ? t('proposalPreviewingTag') : t(status === 'open' ? 'proposalWaitingTag' : status === 'accepted' ? 'proposalAcceptedTag' : 'proposalRejectedTag');
  const after = status === 'open' && proposal.after ? ` · ${t('proposalAfterTag', { id: proposal.after })}` : '';
  if (proposalChecking(proposal, checking) && proposal.id !== open) return `${word} · ${t('proposalCheckingTag')}${after}`;
  return (status === 'open' && proposal.state === 'stale' && proposal.id !== open ? `${word} · ${t(staleTag(proposal))}` : word) + after;
}

/**
 * A finding's status in a word, when it is not simply open. An open finding
 * as it was filed that a later review's agent said still applies (MF18)
 * says so; once its element changed, a person judges it again (FI4). An open
 * finding an agent said no longer applies says so too (#832).
 */
export function findingTag(finding: ReviewFinding, t: T): string | null {
  const shown = findingTagParts(finding, t);
  return shown.length > 0 ? shown.join(' · ') : null;
}

/** {@link findingTag}'s words, each apart. */
export function findingTagParts(finding: ReviewFinding, t: T): string[] {
  if (finding.state.state === 'orphaned') return [t('reviewOrphanedTag')];
  const said = stillAppliesShown(finding);
  const status = finding.status;
  const parts = [
    // Recorded, its counter goal gone: open again (CR7).
    finding.recordedGone
      ? t('challengeOpenAgainTag')
      : status.status === 'resolved'
        ? t(status.outcome ? OUTCOME_TAGS[status.outcome] : 'reviewResolvedTag')
        : status.status === 'withdrawn'
          ? t('reviewWithdrawnTag')
          : null,
    // A challenge confirmed so is fixed, on the agent's word (#1929).
    confirmedNoLonger(finding) && finding.doubt ? t('reviewConfirmedTag') : null,
    finding.amended.length > 0 ? t('reviewAmendedTag') : null,
    staleTagged(finding) ? t('reviewStaleFiledTag') : null,
    said ? t('reviewStillAppliesTag') : null,
    // An agent's word, not a status: the person resolves it (#832).
    noLongerAppliesShown(finding) ? t(noteOutOfDate(finding) ? 'reviewNoteOutOfDateTag' : 'reviewNoLongerAppliesTag') : null,
  ];
  return parts.filter((part): part is string => part !== null);
}

/**
 * A finding's marks, the second line of its row (#1031): its id, its
 * element's identifier, its guidelines, before SCCG 0.12 when they are
 * several (D2), its kind of doubt, its status as
 * {@link findingTag} says it, and new when an agent filed it and the user
 * has not chosen it yet. Not its element under that element's heading, in
 * the By-element order (`element` false).
 */
export function findingMarks(finding: ReviewFinding, t: T, unseen: boolean, element = true): string {
  return joinMarks(findingMarkParts(finding, t, unseen, element));
}

/** Marks joined as the row and Element Properties show them: the guidelines by ', ', the marks by ' · '. */
function joinMarks(parts: ReadonlyArray<string | { guidelines: readonly string[] }>): string {
  return parts.map((part) => (typeof part === 'string' ? part : codeList(part.guidelines))).join(' · ');
}

/**
 * A finding's marks as its row shows them, its description (#1117): the id
 * shown first but hidden from the accessibility tree, since the row's name
 * already says it (#1104). Element Properties keeps {@link findingMarks}.
 */
function findingRowMarks(finding: ReviewFinding, t: T, unseen: boolean, element: boolean): ReactNode {
  const rest = joinMarks(findingMarkParts(finding, t, unseen, element).slice(1));
  return (
    <>
      <span aria-hidden="true">{rest === '' ? finding.id : `${finding.id} · `}</span>
      {rest}
    </>
  );
}

/**
 * {@link findingMarks}'s marks, in their order, each apart, the guidelines
 * as one mark of their ids: the one rule for the Review tab's row and
 * Element Properties (#1098), which links each guideline.
 */
export function findingMarkParts(finding: ReviewFinding, t: T, unseen: boolean, element = true): Array<string | { guidelines: readonly string[] }> {
  const parts: Array<string | { guidelines: readonly string[] } | null> = [
    finding.id,
    element ? (finding.node.identifier ?? finding.filedAgainst.identifier) : null,
    finding.guidelines.length > 0 ? { guidelines: finding.guidelines } : null,
    // Several, saved before SCCG 0.12: a finding cites one since (D2).
    finding.guidelines.length > 1 ? t('reviewSeveralTag') : null,
    finding.doubt ? t(DOUBT_TAGS[finding.doubt]) : null,
    ...findingTagParts(finding, t),
    unseen ? t('reviewNewTag') : null,
  ];
  return parts.filter((part): part is string | { guidelines: readonly string[] } => part !== null && part !== '');
}

/** A proposal that can be shown on the diagram: one that waits and applies to the case as it is (PP3). */
export const previewable = (proposal: ReviewProposal) => proposal.status.status === 'open' && proposal.state === 'current' && proposal.pattern === null;

/**
 * What choosing the item `key` does to the diagram (RT9): a proposal that
 * can be previewed is, the one shown closed first; anything else, while a
 * proposal is shown, goes back to the case. Null: the diagram stays. While
 * an earlier choice is on its way (`asking`), the review read may not say
 * yet what it shows: what is wanted is asked for whatever it says.
 */
export function diagramFor(key: string, review: Review | null, asking = false): { preview: string } | 'case' | null {
  const open = review?.open ?? null;
  const proposal = key.startsWith('proposal:') ? review?.proposals.find((each) => itemKey('proposal', each.id) === key) : undefined;
  if (proposal && (proposal.id === open || previewable(proposal))) return proposal.id === open && !asking ? null : { preview: proposal.id };
  return open === null && !asking ? null : 'case';
}

/** What the bar offers for a proposal (RT9). */
export type ProposalOffer = 'reopen' | 'accept' | 'acceptChain' | 'remake' | 'reject' | 'why' | 'remove' | 'openPattern';

/**
 * What the bar offers for the proposal chosen, the one previewed or, while
 * none is, any (PP8): Accept (off for one built on another, or one that
 * changes nothing) and, for the first of a chain, the chain; for a stale
 * one, Check against the case now; Reject… while it waits; Say why… for a
 * person's while it waits and changes something, an agent's why being the
 * agent's (AU8); Remove
 * unless it is accepted.
 */
export function proposalOffers(proposal: ReviewProposal, open: string | null): ProposalOffer[] {
  if (open !== null && proposal.id !== open) return [];
  // A new pattern (TP18 b): accepted, it opens as a new pattern, and once
  // accepted it may be opened again; it is never stale.
  if (proposal.pattern) {
    const status = proposal.status.status;
    if (status === 'accepted') return proposal.reopens ? ['openPattern', 'reopen'] : ['openPattern'];
    return status === 'open' ? ['accept', 'reject', 'remove'] : ['reopen', 'remove'];
  }
  const waiting = proposal.status.status === 'open';
  const current = waiting && (proposal.id === open || proposal.state === 'current');
  const offers: ProposalOffer[] = [];
  if (proposal.reopens) offers.push('reopen');
  if (current) offers.push('accept');
  if (current && proposal.chain.length > 1) offers.push('acceptChain');
  if (waiting && !current) offers.push('remake');
  if (waiting) offers.push('reject');
  // Not while it changes nothing: closed so, it is dropped, and its why with it.
  if (waiting && proposal.client === null && proposal.changes.length > 0) offers.push('why');
  if (proposal.status.status !== 'accepted') offers.push('remove');
  return offers;
}

/**
 * The row to focus once the row `key` is removed (#1054): the one now in
 * its place, the next of its group, else the previous of its group, else
 * the nearest of its list. `lists` are the lists shown, each its groups of
 * rows' keys in order; a group of the Challenges filter is a list of its
 * own, so the row is never another's. Null when its list has no other row:
 * focus then goes to the first list's stop, or the tab's bar.
 */
export function rowAfterRemoval(lists: ReadonlyArray<ReadonlyArray<ReadonlyArray<string>>>, key: string): string | null {
  for (const list of lists) {
    const group = list.find((each) => each.includes(key));
    if (!group) continue;
    const at = group.indexOf(key);
    const inGroup = group[at + 1] ?? group[at - 1];
    if (inGroup !== undefined) return inGroup;
    const rows = list.flat();
    const place = rows.indexOf(key);
    return rows[place + 1] ?? rows[place - 1] ?? null;
  }
  return null;
}

/**
 * A row's label carrying the row's key, so that the row is found by its
 * key, not by its place in the lists (#1054): DATUM's list item has no
 * attribute of its own for it. The span adds nothing shown. `heard` leads
 * the row's name, unseen: a finding's id, which people refer to it by
 * (#1104), shown under the summary as the first of its marks.
 */
function rowLabel(key: string, text: ReactNode, heard?: string): ReactNode {
  return (
    <span data-row-key={key}>
      {heard !== undefined && <span className="af-visually-hidden">{heard}</span>}
      {text}
    </span>
  );
}

/** Whether `element` is drawn: not in a pane hidden, as one is while only the other is shown. */
function drawn(element: Element): boolean {
  return typeof element.checkVisibility === 'function' ? element.checkVisibility() : element.getClientRects().length > 0;
}

/**
 * What is asked of the item chosen in place: a finding's note to resolve it,
 * a challenge's ending and note (CR7), a proposal's why, or whether to
 * remove it.
 */
export type Asking = 'resolve' | 'challenge' | 'why' | 'remove' | null;

export function ReviewPanel({
  review,
  language,
  t,
  nodeOrder,
  reviewable,
  passesOf,
  passesLoading = false,
  selected,
  onShow,
  reviewer,
  recording,
  onName,
  actions,
  words,
  unseen = new Set(),
  onSeen,
  reveal = null,
  onRevealed,
  onChosen,
  request = null,
  freshness = 'current',
  proposalsChecking = false,
  caseRevision = null,
  reviews = 0,
  described = null,
}: {
  review: Review | null;
  language: Language;
  t: T;
  /** The nodes in the argument's order: the Argument Navigator's. */
  nodeOrder: readonly string[];
  /** Those of them a review can check: an away element is reviewed where it belongs (#1490). */
  reviewable: readonly string[];
  /** A review profile's passes, from the SCCG catalogue; null while it is not read: what Checked counts by (RP2). */
  passesOf: (profile: string) => readonly string[] | null;
  /** The catalogue is still being read: a count waiting on it is not said yet. */
  passesLoading?: boolean;
  /** The node selected on the diagram. */
  selected: string | null;
  onShow: (node: string) => void;
  /** The user's name for reviews, recorded with what they resolve; null for none. */
  reviewer: string | null;
  /** The same as it is when something is recorded, asked for while there is none (#1925). */
  recording: Recording;
  /** Asks to change it (RT10). */
  onName: () => void;
  actions: ReviewActions;
  words: ReviewWords;
  /** What an agent filed that the user has not chosen yet, by {@link itemKey}: marked new. */
  unseen?: ReadonlySet<string>;
  onSeen?: (key: string) => void;
  /** A finding or a proposal to choose and show, asked for by another panel. */
  reveal?: ReviewReveal | null;
  onRevealed?: () => void;
  /** The item chosen, by {@link itemKey}, or null. */
  onChosen?: (key: string | null) => void;
  /** The user's active review request, shown above the list (DL16). */
  request?: ReactNode;
  /**
   * Whether the review is of the revision on screen: while it is read
   * again, nothing is done to a finding or a proposal from it (RS10).
   */
  freshness?: Freshness;
  /**
   * Whether the open proposals have been being made again on the case for
   * 300 ms or more after a change of it (RS6): each still waiting says so,
   * and is not previewed, accepted or made again until it is made.
   */
  proposalsChecking?: boolean;
  /** The case's revision on screen: an edit or an undo after an accept is seen by it (RT9). */
  caseRevision?: number | null;
  /** Which review this is, by the count of those opened: what is asked of an item of one is not asked of another's (#1800). */
  reviews?: number;
  /**
   * The proposal previewed, and the relationships it gives other premises
   * that keep their description, by the identifier of what each is to
   * (#945): as an agent's answer lists them (AF-REVIEW-042).
   */
  described?: ProposalDescribed | null;
}) {
  // A review being read again may be of an older revision: what it offers waits for the new one.
  const acting = actionable(freshness);
  const checking = freshness === 'checking';
  const findings = review?.findings ?? [];
  const proposals = review?.proposals ?? [];
  const open = review?.open ?? null;
  const [filter, setFilter] = useState<ReviewFilter>('all');
  const [order, setOrder] = useState<ReviewOrder>('node');
  const [showDone, setShowDone] = useState(false);
  const [selectedOnly, setSelectedOnly] = useState(false);
  // The proposal shown when the tab is made is the one chosen.
  const [chosen, setChosen] = useState<string | null>(open ? itemKey('proposal', open) : null);
  const [pane, setPane] = useState<'list' | 'detail'>('list');
  // What is asked of the item chosen, and why what was done to it was
  // refused: of that item only, so forgotten as another is chosen. `of`: the
  // finding as it was shown when asked, or when last refused as changed
  // (#1800). `reviews`: the review it is of; another's has the same ids.
  const [asked, setAsked] = useState<{ key: string | null; asking: Asking; refusal: string | null; of?: ReviewFinding | null; reviews?: number }>({ key: null, asking: null, refusal: null });
  const findingNow = useRef<ReviewFinding | null>(null);
  const [note, setNote] = useState('');
  // How the challenge chosen ends, while that is asked (CR7).
  const [ending, setEnding] = useState<ChallengeEnd>('fixed');
  // Whether a refutation is also recorded in the case (CR8): off each time it is asked, kept while the ending changes.
  const [alsoRecord, setAlsoRecord] = useState(false);
  const asking = asked.key === chosen && asked.reviews === reviews ? asked.asking : null;
  const refusal = asked.key === chosen && asked.reviews === reviews ? asked.refusal : null;
  // What opened what is asked, for focus to go back to when it is
  // cancelled (#1043): of the item it was asked of, never another's (#1054),
  // as the bar's buttons are the same from item to item.
  const opener = useRef<{ key: string | null; element: HTMLElement } | null>(null);
  // `from` is the button pressed: WebKit does not focus one clicked, so what has focus does not say.
  const ask = (what: Asking, from?: Element | null) => {
    if (what !== null && !acting) return;
    if (what !== null) {
      const now = from ?? document.activeElement;
      opener.current = now instanceof HTMLElement && barFocus.bar.current?.contains(now) ? { key: chosen, element: now } : null;
    }
    setAsked({ key: chosen, asking: what, refusal: null, of: findingNow.current, reviews });
    if (what === 'resolve' || what === 'challenge') setNote('');
    if (what === 'challenge') {
      setEnding('fixed');
      setAlsoRecord(false);
    }
    // A proposal's why is changed from what it says now (AU8).
    if (what === 'why') setNote(proposals.find((each) => itemKey('proposal', each.id) === chosen)?.why ?? '');
  };
  /** Runs an action on the item chosen; a refusal is said beside it, and what was asked is done when it is not refused. */
  const chosenNow = useRef(chosen);
  useEffect(() => onChosen?.(chosen), [onChosen, chosen]);
  const running = useRef(new Set<string | null>());
  chosenNow.current = chosen;
  const run = (action: () => Promise<string | FindingRefusal | null>, done?: () => void) => {
    const key = chosen;
    // Pressed twice, it is done once: the second would be of a finding decided since (#1800).
    if (!acting || running.current.has(key)) return;
    barFocus.hold();
    running.current.add(key);
    const over = () => running.current.delete(key);
    const answer = action();
    answer.then(over, over);
    void answer.then((refused) => {
      const why = typeof refused === 'string' ? refused : (refused?.text ?? null);
      // Read again as it is: nobody said so with any other refusal.
      const changed = typeof refused === 'object' && refused?.code === FINDING_CHANGED;
      // No name was given (#1925): nothing was done, and what is asked stays as it was.
      if (why === NOT_NAMED) return;
      // Said of the item it was done to, if that is still the one chosen.
      if (chosenNow.current !== key) return;
      setAsked((before) => ({ key, asking: before.key === key && before.reviews === reviews && why !== null ? before.asking : null, refusal: why, of: changed ? findingNow.current : before.of, reviews }));
      if (why === null) done?.();
    });
  };
  // An action done from the bar that takes its own button away leaves focus
  // in the bar (Still applies, Reopen).
  const barFocus = useBarFocus();
  // What is asked at the top of a detail, closed by the person, leaves
  // focus on what is still there (#1043): done, on the item's heading;
  // cancelled, on what opened it; removed, on the list.
  const listPane = useRef<HTMLDivElement>(null);
  const detailPane = useRef<HTMLDivElement>(null);
  const asksFocus = useAsksFocus(() => detailPane.current?.querySelector<HTMLElement>('.af-review-asks'));
  const heading = () => detailPane.current?.querySelector<HTMLElement>('.af-finding > h3');
  // A row of the list, never a button in it (#1054): the one chosen, else the list's stop.
  const chosenRow = () => listPane.current?.querySelector<HTMLElement>('[role="option"][aria-selected="true"]');
  const listRow = () => listPane.current?.querySelector<HTMLElement>('[role="option"][tabindex="0"]');
  // The lists shown, each its groups of rows' keys, as the last render drew them.
  const shownLists = useRef<string[][][]>([]);
  /** The row of `key` in the lists shown, whether it is chosen or not: by the key its label carries ({@link rowLabel}). */
  const rowOf = (key: string | null) => {
    if (key === null) return null;
    const marked = [...(listPane.current?.querySelectorAll<HTMLElement>('[data-row-key]') ?? [])].find((each) => each.dataset.rowKey === key);
    return marked?.closest<HTMLElement>('[role="option"]') ?? null;
  };
  /** The key of the row `option`. */
  const keyOf = (option: Element): string | null => option.querySelector<HTMLElement>('[data-row-key]')?.dataset.rowKey ?? null;
  const barButton = () => barFocus.bar.current?.querySelector<HTMLElement>('button');
  // While only the detail is shown, the list is hidden: its Back button is there.
  const back = () => detailPane.current?.querySelector<HTMLElement>('.af-glossary-back');
  // The filter chosen, where nothing is left to review.
  const panelRoot = useRef<HTMLDivElement>(null);
  const filterStop = () => panelRoot.current?.querySelector<HTMLElement>('.af-glossary-bar input:checked') ?? panelRoot.current?.querySelector<HTMLElement>('.af-glossary-bar button');
  const focusAfter = {
    done: () => asksFocus(() => [heading(), chosenRow(), listRow(), barButton()]),
    cancelled: () => asksFocus(() => [opener.current?.key === chosen ? opener.current.element : null, barButton(), heading()]),
    // Once the item has gone from the review, with its row and its bar: the
    // row now in its place (#1054), chosen once the removal is done; never
    // the removed one's row, still drawn while the review catches up.
    removed: (gone: string | null, next: string | null) =>
      asksFocus(() => {
        const goneRow = rowOf(gone);
        const row = (place: HTMLElement | null | undefined) => (place && place !== goneRow ? place : null);
        const stop = [...(listPane.current?.querySelectorAll<HTMLElement>('[role="option"][tabindex="0"]') ?? [])].find((each) => each !== goneRow);
        return [row(rowOf(next)), row(chosenRow()), stop, barButton(), back(), filterStop()];
      }, true),
  };
  /**
   * Shows the list or the detail. While only one is shown (a narrow dock),
   * focus in the one hidden would fall to the page (#1054): it goes to the
   * detail's heading, or back to the row chosen.
   */
  const paneFocus = useRef<{ to: 'list' | 'detail'; holder: Element | null; restore?: HTMLElement } | null>(null);
  const showPane = (next: 'list' | 'detail') => {
    // The item's actions in the bar go with its detail.
    const leaving = (next === 'detail' ? [listPane.current] : [detailPane.current, barFocus.bar.current]).filter((each): each is HTMLDivElement => each !== null);
    const now = document.activeElement;
    // Also from what holds the pane, as WebKit leaves a clicked button unfocused and focuses the tab's panel.
    const inside = now !== null && leaving.some((part) => part.contains(now));
    const holder = now !== null && now !== document.body && leaving.some((part) => now.contains(part)) ? now : null;
    paneFocus.current = next !== pane && (inside || holder) ? { to: next, holder } : null;
    setPane(next);
  };
  useEffect(() => {
    const asked = paneFocus.current;
    paneFocus.current = null;
    if (asked === null || asked.to !== pane) return;
    const to = asked.to;
    // What held focus as a resize hid its pane, shown again (#1102).
    const restore = asked.restore;
    if (restore && restore.isConnected && drawn(restore)) {
      if (document.activeElement !== restore) restore.focus();
      if (document.activeElement === restore) return;
    }
    const now = document.activeElement;
    if (now && now !== document.body && now !== asked.holder && drawn(now)) return;
    for (const place of to === 'detail' ? [heading(), back()] : [chosenRow(), listRow()]) {
      if (!place) continue;
      place.focus();
      if (document.activeElement !== place) continue;
      // What is under the heading comes into sight with it, as an agent's reason: in a dock with room for little more (320 CSS px).
      if (to === 'detail') place.nextElementSibling?.scrollIntoView?.({ block: 'nearest' });
      return;
    }
  }, [pane]);
  /**
   * The dock become one pane by a resize or a zoom (#1102): the container
   * query hides the pane `pane` does not name, which Enter and Escape change
   * unseen while both are shown. Focus there would fall to the page: the
   * pane that holds it is shown instead, and it keeps it. What held focus is
   * remembered while it stays in the tab, as the pane hidden may have
   * dropped it to the page before the resize is heard.
   */
  const focusHeld = useRef<HTMLElement | null>(null);
  const paneNow = useRef(pane);
  paneNow.current = pane;
  const bar = barFocus.bar;
  // Observed whenever it is drawn: it is not while nothing is left to review,
  // and is drawn anew after (a callback ref, not an effect run once). The
  // same callback from render to render, which reads all else through refs:
  // a new one would observe anew at each render, and a new watch runs its
  // repair at once, with no resize.
  const resized = useRef<ResizeObserver | null>(null);
  const body = useCallback((at: HTMLDivElement | null) => {
    resized.current?.disconnect();
    resized.current = null;
    if (!at || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(() => {
      // A tab hidden or collapsed has no size to lay its panes out in: the
      // pane it shows is its own, not one the dock chose.
      const box = at.getBoundingClientRect();
      if (box.width === 0 || box.height === 0 || !drawn(at)) return;
      const held = focusHeld.current;
      if (!held || !held.isConnected || drawn(held)) return;
      // Focus gone on elsewhere is not the tab's.
      const now = document.activeElement;
      if (now !== held && now !== null && now !== document.body) return;
      const to = listPane.current?.contains(held) ? 'list' : detailPane.current?.contains(held) || bar.current?.contains(held) ? 'detail' : null;
      if (to === null || to === paneNow.current) return;
      paneFocus.current = { to, holder: null, restore: held };
      setPane(to);
    });
    observer.observe(at);
    resized.current = observer;
  }, [bar]);
  useEffect(() => () => resized.current?.disconnect(), []);
  // Following a selection of nothing shows nothing: no node has this id.
  const only = selectedOnly ? (selected ?? '') : null;

  // What the tab asked to show, and how many of its asks are not answered
  // yet: a proposal opened that the tab did not ask for was opened
  // elsewhere.
  const previewing = useRef(0);
  const askedFor = useRef<string | null>(null);
  const toDiagram = (id: string | null, node: string | null, decided?: ProposalDecided) => {
    previewing.current += 1;
    askedFor.current = id;
    return actions.proposals.preview(id, node, decided).finally(() => {
      previewing.current -= 1;
    });
  };
  // A proposal opened elsewhere (started from a finding, a node or the bar):
  // chosen, so that what can be done to it is in the bar.
  const lastOpen = useRef(open);
  useEffect(() => {
    const before = lastOpen.current;
    lastOpen.current = open;
    if (open === null || open === before || previewing.current > 0 || open === askedFor.current) return;
    askedFor.current = open;
    setOpenNext(null);
    setConfirmNext(null);
    setChosen(itemKey('proposal', open));
  }, [open]);

  /** The node an item is about, the one selected as it is chosen. */
  const nodeOf = (key: string): string | null => {
    if (key.startsWith('node:')) return key.slice('node:'.length);
    const finding = findings.find((each) => itemKey('finding', each.id) === key);
    if (finding) return finding.state.state === 'orphaned' ? null : finding.node.id;
    const proposal = proposals.find((each) => itemKey('proposal', each.id) === key);
    return proposal ? firstDrawn(proposal) : null;
  };
  /**
   * Chooses the item `key`: a proposal that waits is previewed, anything
   * else goes back to the case (RT9). With `select`, its node is selected,
   * once the proposal is shown when it is previewed. `decided` is what was
   * accepted or rejected just before, said with it.
   */
  const choose = (key: string, select: boolean, decided?: ProposalDecided): Promise<void> | undefined => {
    // A choice forgets the row a removal was to choose, and the proposal to open after an accept.
    setChooseNext(null);
    setOpenNext(null);
    setConfirmNext(null);
    setChosen(key);
    if (unseen.has(key)) onSeen?.(key);
    const node = select ? nodeOf(key) : null;
    // A review being checked previews nothing, since a proposal may be gone,
    // and may not say which is open: a finding or a node goes back to the
    // case, closing the proposal open if one is (the page asks the core); a
    // proposal is only chosen.
    // One being made again on the case, saying so, is not previewed either.
    const waits = proposals.some((each) => itemKey('proposal', each.id) === key && each.id !== open && proposalChecking(each, proposalsChecking));
    if (!acting || waits) {
      if (!key.startsWith('proposal:')) void toDiagram(null, node);
      else if (node && node !== selected) onShow(node);
      return;
    }
    const shown = diagramFor(key, review, previewing.current > 0);
    if (shown === null) {
      if (node && node !== selected) onShow(node);
      return;
    }
    // Its node is selected once what it is on is shown.
    return toDiagram(shown === 'case' ? null : shown.preview, node, decided);
  };
  // The row now in a removed one's place, chosen once the review read again
  // no longer holds the removed one (#1054): the removal's answer comes
  // before the review is read, and a choice made on the review as it was
  // would preview there, or be chosen and never previewed (RT9).
  const [chooseNext, setChooseNext] = useState<{ gone: string; next: string | null } | null>(null);
  useEffect(() => {
    if (chooseNext === null) return;
    const listed = (key: string) => shownLists.current.some((list) => list.some((group) => group.includes(key)));
    if (listed(chooseNext.gone)) return;
    setChooseNext(null);
    if (chooseNext.next !== null && listed(chooseNext.next)) choose(chooseNext.next, !selectedOnly);
    // The review read again, or a new removal, asks.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [review, chooseNext]);
  /**
   * Accept, or Reject, and open next (RT9): the proposal decided on, and the proposals
   * listed as it was. `said` is null until that is answered. The next is
   * chosen from the review read after it, and, if it waits to be made again
   * on the case as it now is, made so before the others and then chosen:
   * before, it may be shown as it no longer is (#1926).
   */
  const [openNext, setOpenNext] = useState<{ from: string; listed: string[]; said: ProposalDecided | null } | null>(null);
  // The one opened so, until it is shown: not accepted before it is seen.
  const [arriving, setArriving] = useState<string | null>(null);
  const deciding = useRef(false);
  const [underway, setUnderway] = useState(false);
  const listedProposals = () =>
    shownLists.current.flat(2).flatMap((key) => (key.startsWith('proposal:') ? [key.slice('proposal:'.length)] : []));
  const decideAndOpenNext = (id: string, decide: (id: string) => Promise<ProposalDecided | null>, onward = true) => {
    // A second click or press before the first is answered decides nothing more.
    if (deciding.current) return;
    deciding.current = true;
    setUnderway(true);
    const listed = listedProposals();
    // Not onward, it is decided and stays chosen (#1949).
    setOpenNext(onward ? { from: id, listed, said: null } : null);
    // The bar's button goes with what is decided: focus waits on its heading.
    heading()?.focus();
    void decide(id)
      .then(
        // Unless another item was chosen meanwhile, which is then kept.
        (said) => setOpenNext((now) => (now?.from === id && said ? { ...now, said } : null)),
        () => setOpenNext(null),
      )
      .finally(() => {
        deciding.current = false;
        setUnderway(false);
      });
  };
  /**
   * Confirm and open next (#1929): the finding confirmed, and those to
   * confirm listed as it was; `at` the review's revision then, and `done`
   * once the core has said so. The next is chosen from the review read
   * after it. The same for one said to still apply, which is no more to be
   * confirmed.
   */
  const [confirmNext, setConfirmNext] = useState<{ from: string; listed: string[]; at: number; done: boolean } | null>(null);
  const listedToConfirm = () =>
    shownLists.current.flat(2).flatMap((key) => (key.startsWith('finding:') ? [key.slice('finding:'.length)] : []));
  const decideOnWord = (from: ReviewFinding, decide: (finding: ReviewFinding) => Promise<FindingRefusal | null>, onward: boolean) => {
    // A second click or press before the first is answered decides nothing more.
    if (deciding.current) return;
    run(async () => {
      deciding.current = true;
      setUnderway(true);
      setConfirmNext(onward ? { from: from.id, listed: listedToConfirm(), at: review?.revision ?? 0, done: false } : null);
      // The bar's button goes with what is decided: focus waits on its heading, never on Reopen in its place.
      heading()?.focus();
      let done = false;
      try {
        const refused = await decide(from);
        done = refused === null;
        return refused;
      } finally {
        // Unless another item was chosen meanwhile, which is then kept.
        setConfirmNext((now) => (now?.from === from.id && done ? { ...now, done } : null));
        deciding.current = false;
        setUnderway(false);
      }
    });
  };
  useEffect(() => {
    if (confirmNext === null || !confirmNext.done || !acting) return;
    const from = findings.find((each) => each.id === confirmNext.from);
    if (from && toConfirm(from)) {
      // Not read again yet; or, read as changed again after it, taken back since.
      if ((review?.revision ?? 0) > confirmNext.at + 1) setConfirmNext(null);
      return;
    }
    // A proposal opened, or a text being written elsewhere: the user has gone on to something else.
    if (open !== null || writingElsewhere()) {
      setConfirmNext(null);
      return;
    }
    const next = nextToConfirm(confirmNext.listed, confirmNext.from, findings);
    if (next === null) {
      setConfirmNext(null);
      return;
    }
    const now = document.activeElement;
    if (now === null || now === document.body || panelRoot.current?.contains(now)) nextHeading.current = itemKey('finding', next);
    void choose(itemKey('finding', next), !selectedOnly);
    // The confirmation answered, or the review read again, asks.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [review, confirmNext, acting]);
  /** Whether a text is being written outside the tab. */
  const writingElsewhere = () => {
    const at = document.activeElement;
    return at instanceof HTMLElement && at.matches('input:not([type="radio"], [type="checkbox"]), textarea') && !panelRoot.current?.contains(at);
  };
  // The item to focus the heading of once it is chosen, by its key.
  const nextHeading = useRef<string | null>(null);
  useEffect(() => {
    if (openNext === null || openNext.said === null || !acting) return;
    // The case edited or the accept undone since, another proposal opened, or
    // a text being written elsewhere: the user has gone on to something else.
    const made = openNext.said.kind === 'proposalAccepted' ? openNext.said.made : undefined;
    if ((made !== undefined && caseRevision !== null && caseRevision > made) || (open !== null && open !== openNext.from) || writingElsewhere()) {
      setOpenNext(null);
      return;
    }
    const from = proposals.find((each) => each.id === openNext.from);
    if (from && proposalWaits(from)) return;
    // Which is next does not turn on whether any still applies.
    const next = nextProposal(openNext.listed, openNext.from, proposals);
    if (next === null) {
      setOpenNext(null);
      return;
    }
    // The review read again with it asks here again.
    if (proposals.some((each) => each.id === next && each.checking)) {
      void actions.proposals.settle(next);
      return;
    }
    // Focus gone on elsewhere is not the tab's to take.
    const now = document.activeElement;
    if (now === null || now === document.body || panelRoot.current?.contains(now)) nextHeading.current = itemKey('proposal', next);
    setArriving(next);
    void Promise.resolve(choose(itemKey('proposal', next), !selectedOnly, openNext.said)).finally(() => setArriving((each) => (each === next ? null : each)));
    // The accept answered, or the review read again, asks.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [review, openNext, acting]);
  useEffect(() => {
    if (nextHeading.current === null || chosen !== nextHeading.current) return;
    nextHeading.current = null;
    heading()?.focus();
    rowOf(chosen)?.scrollIntoView({ block: 'nearest' });
    // Only the choice made asks.
  }, [chosen]);
  // A finding or proposal asked for is chosen, and shown whatever the
  // filters; its node is selected when the reveal asks.
  useEffect(() => {
    if (!reveal) return;
    const finding = reveal.kind === 'finding' ? findings.find((each) => each.id === reveal.id) : undefined;
    const proposal = reveal.kind === 'proposal' ? proposals.find((each) => each.id === reveal.id) : undefined;
    if ((finding || proposal) && reveal.inPlace) {
      const key = itemKey(reveal.kind, reveal.id);
      if (reveal.only) {
        // Not previewed: the next Undo is still of the case (#1949).
        setChooseNext(null);
        setOpenNext(null);
        setConfirmNext(null);
        setChosen(key);
      } else void choose(key, !selectedOnly);
      // Undo's own button is gone with what it took back: focus goes on to the item.
      const now = document.activeElement;
      if (now === null || now === document.body || panelRoot.current?.contains(now)) {
        if (chosen === key) heading()?.focus();
        else nextHeading.current = key;
      }
    } else if (finding || proposal) {
      setFilter(reveal.filter ?? 'all');
      setSelectedOnly(false);
      if ((finding && !findingWaits(finding)) || (proposal && !proposalWaits(proposal))) setShowDone(true);
      const key = itemKey(reveal.kind, reveal.id);
      if (reveal.only) {
        setChosen(key);
        if (unseen.has(key)) onSeen?.(key);
      } else void choose(key, reveal.select === true);
      setPane('detail');
    }
    onRevealed?.();
    // Only a new reveal asks.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [reveal]);

  const rows = queue(review, { filter, showDone, order, nodeOrder, only });
  const counts = waitingCounts(review, only);
  const done = doneCount(review);
  // What Show done would add where nothing waits: under the filter and the
  // element chosen, not the whole review.
  const doneHere = rows.length === 0 && !showDone ? queue(review, { filter, showDone: true, order, nodeOrder, only }).length : 0;
  const covered = coverage(review, reviewable, passesOf, passesLoading);
  const checked = checkedByNode(covered, nodeOrder, only);
  const differing = new Set(review?.coverage?.filter((each) => each.differentData).map((each) => each.node));
  // Unknown while a checked element's passes are not read yet (RP2): not guessed.
  const checkedCount = covered.checked ?? '–';
  const finding = chosen?.startsWith('finding:') ? (findings.find((each) => itemKey('finding', each.id) === chosen) ?? null) : null;
  findingNow.current = finding;
  const proposal = chosen?.startsWith('proposal:') ? (proposals.find((each) => itemKey('proposal', each.id) === chosen) ?? null) : null;
  const checkedNode = chosen?.startsWith('node:') ? (checked.find((each) => `node:${each.node}` === chosen) ?? null) : null;
  const showFinding = (id: string) => {
    const picked = findings.find((each) => each.id === id);
    if (!picked) return;
    if (!findingWaits(picked)) setShowDone(true);
    setSelectedOnly(false);
    if (filter === 'proposals' || filter === 'checked' || (filter === 'agents' && picked.client === null) || (filter === 'challenges' && !isChallenge(picked))) setFilter('all');
    choose(itemKey('finding', id), false);
    setPane('detail');
  };
  const showProposal = (id: string) => {
    const picked = proposals.find((each) => each.id === id);
    if (!picked) return;
    if (!proposalWaits(picked)) setShowDone(true);
    setSelectedOnly(false);
    if (filter === 'findings' || filter === 'challenges' || filter === 'checked' || (filter === 'agents' && picked.client === null)) setFilter('all');
    // The link followed goes with its detail: focus goes on to what it opened.
    nextHeading.current = itemKey('proposal', id);
    choose(itemKey('proposal', id), false);
    setPane('detail');
  };
  const fresh = (key: string) => (unseen.has(key) ? t('reviewNewTag') : null);
  /** The heading of an element's rows in the By-element order (#1031): the element as the interface names it, as filed against once it is gone. */
  const groupHeading = (node: string | null, groupRows: readonly QueueItem[]): string => {
    if (node === null) return t('reviewNoElement');
    const filed = groupRows.find((row) => row.kind === 'finding');
    if (filed?.kind === 'finding') return elementName({ ...filed.finding.node, identifier: filed.finding.node.identifier ?? filed.finding.filedAgainst.identifier }, language);
    // Proposals alone: the element as the case names it, or as the proposal does; never a SACM id.
    const answered = findings.find((each) => each.node.id === node);
    if (answered) return elementName({ ...answered.node, identifier: answered.node.identifier ?? answered.filedAgainst.identifier }, language);
    const named = groupRows.flatMap((row) => (row.kind === 'proposal' ? row.proposal.changes.flatMap((change) => change.elements) : [])).find((element) => element.id === node);
    return words.nodeName?.(node) ?? named?.identifier ?? t('reviewNoElement');
  };
  const listed = (parts: Array<string | null>) => parts.filter((part): part is string => part !== null).join(' · ');

  /**
   * A row of the list as the list shows it. A finding's is two lines (#1031):
   * its problem's first sentence, and its marks (id, element, guidelines,
   * kind of doubt, status, new); who filed it is in the detail.
   */
  // By what they ask of the user while any is to be confirmed (#1929), whatever the order within.
  const waitingRows = filter !== 'checked' && filter !== 'proposals' && !(filter === 'challenges' && showDone) ? waitingGroups(rows) : null;
  // Else, by element, the rows stand under their element's heading (#1031).
  const grouped = filter !== 'checked' && !(filter === 'challenges' && showDone) && order === 'node' && waitingRows === null;
  const rowItem = (row: QueueItem): ListItem<string> =>
    row.kind === 'finding'
      ? {
          value: itemKey('finding', row.finding.id),
          label: rowLabel(itemKey('finding', row.finding.id), findingSummary(row.finding.problem), t('reviewRowId', { id: row.finding.id })),
          description: findingRowMarks(row.finding, t, unseen.has(itemKey('finding', row.finding.id)), !grouped),
        }
      : {
          value: itemKey('proposal', row.proposal.id),
          level: row.level,
          label: rowLabel(
            itemKey('proposal', row.proposal.id),
            <>
              {row.proposal.id} · {proposalSummary(row.proposal, t, words.termName)}
            </>,
          ),
          meta: listed([
            fresh(itemKey('proposal', row.proposal.id)),
            proposalTag(row.proposal, open, t, proposalsChecking),
            // One that answers several is under the first alone: which the others are is said too (#1929).
            row.level === 1 || filter === 'proposals' || row.proposal.answers.length > 1 ? answersTag(row.proposal.answers, t) : null,
            row.proposal.by,
            row.proposal.client ? t('reviewAgentTag', { client: agentName(row.proposal.client, t) }) : null,
          ]),
        };
  const items =
    filter === 'checked'
      ? checked.map((each) => {
          const filings = [...each.marks, ...each.findings, ...each.assessments];
          const notJudged = each.assessments.filter(notJudgedNow).length;
          const passes = [...new Set(filings.map((filing) => words.passName(filing.profile, filing.pass)))];
          return {
            value: `node:${each.node}`,
            label: rowLabel(`node:${each.node}`, `${elementName(filings[0].node, language)} — ${passes.join(t('listSeparator'))}`),
            meta: listed([
              // Filed in some passes, not all: not yet checked (RP2). Not
              // said while its passes are not known.
              each.check === 'being' ? t('reviewBeingCheckedTag') : null,
              notJudged > 0 ? t('reviewRowNotJudged', { count: notJudged }) : null,
              changedSince(each) ? t('reviewStaleTag') : null,
              differing.has(each.node) ? t('reviewDifferentData') : null,
            ]),
          };
        })
      : rows.map(rowItem);
  // With Show done, the Challenges filter groups its rows by how each ended (CR10).
  const groups = filter === 'challenges' && showDone ? challengeGroups(rows) : null;
  // By element, the rows stand under their element's heading, in one list (#1031).
  const elementRows = grouped ? elementGroups(rows, firstDrawn, findings) : null;
  const listGroups: ListGroup<string>[] | null = waitingRows
    ? waitingRows.map((group) => ({ id: group.kind, heading: t(WAITING_HEADINGS[group.kind], { count: group.rows.length }), items: group.rows.map(rowItem) }))
    : elementRows
      ? elementRows.map((group) => ({
          id: group.node ?? '',
          heading: groupHeading(group.node, group.rows),
          items: group.rows.map(rowItem),
        }))
      : null;
  const value = items.some((item) => item.value === chosen) ? chosen : null;
  // The lists drawn, each its groups, for the row now in a removed one's place (#1054).
  shownLists.current =
    filter === 'checked'
      ? [[items.map((item) => item.value)]]
      : groups
        ? groups.filter((group) => group.rows.length > 0).map((group) => [group.rows.map((row) => rowItem(row).value)])
        : listGroups
          ? [listGroups.map((group) => group.items.map((item) => item.value)).filter((group) => group.length > 0)]
          : [[items.map((item) => item.value)]];
  // What Export Findings… writes (CR9): the findings listed, in the order shown, groups and all.
  const listedFindings: ReviewFinding[] =
    filter === 'checked' ? [] : (groups ?? elementRows ?? [{ rows }]).flatMap((group) => group.rows).flatMap((row) => (row.kind === 'finding' ? [row.finding] : []));
  const listedToConfirmNow = listedFindings.filter(toConfirm);
  // The filter as the bar names it, counting the findings written: with Show done, more than wait.
  const written = listedFindings.length;
  const filterLabels: Record<ReviewFilter, string> = {
    all: t('reviewFilterAll', { count: written }),
    proposals: t('reviewFilterProposals', { count: written }),
    findings: t('reviewFilterFindings', { count: written }),
    challenges: t('reviewFilterChallenges', { count: written }),
    agents: t('reviewFilterAgents', { count: written }),
    checked: t('reviewFilterChecked', { checked: checkedCount, elements: covered.elements }),
  };
  const orderLabels: Record<ReviewOrder, MessageKey> = { node: 'reviewByNode', guideline: 'reviewByGuideline', doubt: 'reviewByDoubt' };
  const listedWords = [
    t('findingsShownFilter', { filter: filterLabels[filter] }),
    t(orderLabels[order]),
    ...(showDone ? [t('findingsShownDone')] : []),
    ...(only !== null ? [t('findingsShownOnly', { element: words.nodeName?.(only) ?? only })] : []),
  ];
  const empty = findings.length === 0 && proposals.length === 0 && (review?.marks.length ?? 0) === 0 && !review?.assessments?.length;

  // Checked against the case as it is, and previewed when it still applies (RT4).
  const check = (id: string) =>
    run(async () => {
      const why = await actions.proposals.remake(id);
      if (why === null) void toDiagram(id, null);
      return why;
    });
  // The button goes with the state it was for: focus goes to the heading.
  const reopen = (id: string) => {
    heading()?.focus();
    askedFor.current = id;
    previewing.current += 1;
    run(() =>
      actions.proposals.reopen(id).finally(() => {
        previewing.current -= 1;
      }),
    );
  };
  // While a proposal is shown nothing else in the review changes (PP8): a
  // finding's actions are there, unavailable, and say why when tried (RV1,
  // RV10 of docs/roadmap/ui-text.md).
  const paused = actions.propose === null;
  // Of the two, what the person can change comes first: the check ends by itself (RS10).
  const heldReason = paused ? t('previewingReason') : checking ? t('checking') : undefined;
  const more = (testId: string, held = false) => (
    <Button variant="ghost" unavailable={checking || held} reason={held ? heldReason : t('checking')} data-testid={testId}>
      {t('reviewMore')}
    </Button>
  );
  /** What can be done to the finding chosen, the commonest first (RT6). */
  const findingBar = (chosenFinding: ReviewFinding) => {
    const gone = chosenFinding.state.state === 'orphaned';
    const held = checking || paused;
    const confirming = toConfirm(chosenFinding);
    const toNext = confirming && nextToConfirm(listedToConfirm(), chosenFinding.id, findings) !== null;
    // One confirmed is not confirmed again before the next is shown.
    const waits = held || underway || confirmNext !== null;
    // What is asked of it is answered or cancelled first: one way of ending it at a time.
    const asked = asking !== null;
    const confirmReason = heldReason ?? t(asked ? 'reviewAskedFirst' : 'checking');
    const resolve = (from?: Element | null) => ask(isChallenge(chosenFinding) ? 'challenge' : 'resolve', from);
    return (
      <>
        {confirming ? (
          // An agent's word to confirm, or not (#1929): no question asked, as Undo takes it back.
          // The next one's button is in the same place: a double click confirms one, not the next unread.
          <>
            {toNext && (
              <Button
                variant={asked ? undefined : 'primary'}
                data-testid="review-confirm-next"
                aria-keyshortcuts={applyKeyShortcuts()}
                unavailable={waits || asked}
                reason={confirmReason}
                onClick={(event) => !waits && !asked && event.detail <= 1 && withName(() => decideOnWord(chosenFinding, actions.confirmNoLonger, true))}
              >
                {t('reviewConfirmNext')}
              </Button>
            )}
            <Button
              variant={toNext || asked ? undefined : 'primary'}
              data-testid="review-confirm-gone"
              aria-keyshortcuts={toNext ? undefined : applyKeyShortcuts()}
              unavailable={waits || asked}
              reason={confirmReason}
              onClick={(event) => !waits && !asked && event.detail <= 1 && withName(() => decideOnWord(chosenFinding, actions.confirmNoLonger, false))}
            >
              {t('reviewConfirmGone')}
            </Button>
          </>
        ) : findingOpen(chosenFinding) ? (
          // None of them leads: which is right is the user's to judge.
          <>
            {!gone && (
              <Button data-testid="review-propose" unavailable={held} reason={heldReason} onClick={() => acting && actions.propose?.(chosenFinding)}>
                {t('reviewProposeFix')}
              </Button>
            )}
            {/* A challenge ends one of three ways, asked in place (CR7). */}
            <Button data-testid="review-resolve-start" unavailable={held} reason={heldReason} onClick={(event) => !paused && resolve(event.currentTarget)}>
              {t('reviewResolveStart')}
            </Button>
          </>
        ) : chosenFinding.status.status === 'withdrawn' ? null : (
          <Button data-testid="review-reopen" unavailable={held} reason={heldReason} onClick={(event) => !paused && event.detail <= 1 && run(() => actions.reopen(chosenFinding.id))}>
            {t('reviewReopen')}
          </Button>
        )}
        {stillAppliesOffered(chosenFinding) && (
          // What it does is said once it is done (RV5). Also where an agent
          // said it no longer applies, for the person who disagrees (#832).
          <Button
            data-testid="review-confirm"
            unavailable={waits || asked}
            reason={confirmReason}
            // One to confirm is then done with: the next of them is opened, as after confirming.
            onClick={(event) => !waits && !asked && event.detail <= 1 && (confirming ? decideOnWord(chosenFinding, actions.confirm, toNext) : run(() => actions.confirm(chosenFinding)))}
          >
            {t('reviewStillApplies')}
          </Button>
        )}
        {/* No menu opens while previewing: its trigger is unavailable and says why (RV1;
            DATUM opens no menu from an unavailable trigger, lasrod/datum-ui#225). Always a
            menu's trigger, so it draws DATUM's menu button chevron (lasrod/datum-ui#281). */}
        <Menu
          label={t('reviewMore')}
          trigger={more('review-more', paused)}
          onAction={(id, anchor) => {
            if (!acting) return;
            if (id === 'resolve') resolve(anchor as Element | null);
            if (id === 'propose') actions.propose?.(chosenFinding);
            if (id === 'edit') setAsked({ key: chosen, asking: null, refusal: actions.edit(chosenFinding), reviews });
            if (id === 'remove') ask('remove', anchor as Element | null);
          }}
        >
          {confirming ? (
            <MenuItem id="resolve" unavailable={checking} reason={t('checking')}>
              {t('reviewResolveOther')}
            </MenuItem>
          ) : null}
          {confirming ? (
            <MenuItem id="propose" unavailable={checking} reason={t('checking')}>
              {t('reviewProposeFix')}
            </MenuItem>
          ) : null}
          <MenuItem id="edit" unavailable={checking} reason={t('checking')}>{t('reviewEdit')}</MenuItem>
          <MenuItem id="remove" danger unavailable={checking} reason={t('checking')}>
            {t('reviewRemoveMenu')}
          </MenuItem>
        </Menu>
      </>
    );
  };
  /** Whether the proposal chosen can be accepted alone, for Undo to take back: not a new pattern, which opens in place of the case. */
  const acceptsAlone = (each: ReviewProposal) => proposalOffers(each, open).includes('accept') && each.pattern === null && each.after === null && each.changes.length > 0;
  /** Whether Accept has the keys: of what is accepted alone, and of a new pattern where it is the last (#1948). */
  const acceptsByKey = (each: ReviewProposal) =>
    acceptsAlone(each) || (each.pattern !== null && each.after === null && proposalOffers(each, open).includes('accept') && nextProposal(listedProposals(), each.id, proposals) === null);
  /** And another opened after it: not the last. */
  const acceptsToNext = (each: ReviewProposal) => acceptsAlone(each) && nextProposal(listedProposals(), each.id, proposals) !== null;
  /**
   * Whether the proposal chosen can be rejected with no question and another
   * opened (#1649): not one others are built on, as its rejection leaves
   * them stale, and Reject… asks about them.
   */
  const rejectsToNext = (each: ReviewProposal) =>
    proposalOffers(each, open).includes('reject') && each.changes.length > 0 && each.pattern === null && each.builtOnIt.length === 0 && nextProposal(listedProposals(), each.id, proposals) !== null;
  /** What can be done to the proposal chosen (PP6, PP7, AU4). */
  const proposalBar = (chosenProposal: ReviewProposal) => {
    const offers = proposalOffers(chosenProposal, open);
    if (offers.length === 0) return null;
    const { id, after } = chosenProposal;
    const nothing = chosenProposal.changes.length === 0 && chosenProposal.pattern === null;
    // Being made again on the case: what needs it made waits for it.
    const waits = checking || (id !== open && proposalChecking(chosenProposal, proposalsChecking)) || arriving === id || openNext !== null || underway;
    const toNext = acceptsToNext(chosenProposal);
    const byKey = acceptsByKey(chosenProposal);
    const rejectsNext = rejectsToNext(chosenProposal);
    const needed = offers.includes('accept') && after !== null ? acceptedWith(id, proposals, open) : null;
    // `detail`: the second press of a double click on an "open next" lands on
    // whichever button of the next proposal is in its place, and does nothing.
    return (
      <>
        {toNext && (
          // No question asked, and the next one opened: for going through many (RT9).
          // The next one's button is in the same place: a double click accepts one, not the next unread.
          <Button variant="primary" data-testid="review-proposal-accept-next" aria-keyshortcuts={applyKeyShortcuts()} unavailable={waits} reason={t('checking')} onClick={(event) => !waits && event.detail <= 1 && withName(() => decideAndOpenNext(id, actions.proposals.acceptNow))}>
            {t('proposalAcceptNext')}
          </Button>
        )}
        {needed && (
          // In Accept's place, which one built on another cannot have alone (#1649).
          <Button variant="primary" data-testid="review-proposal-accept-needed" unavailable={waits} reason={t('checking')} onClick={(event) => event.detail <= 1 && !waits && actions.proposals.acceptNeeded(id)}>
            {acceptNeededWords(needed, t)}
          </Button>
        )}
        {offers.includes('accept') && !needed && (
          // At once too, the one accepted staying chosen (#1949). For the last it is the first button, where Accept
          // and open next was, with its keys (#1948). Not alone after another, nor with nothing to accept:
          // unavailable, saying why when tried (RV6).
          <Button
            variant={toNext ? undefined : 'primary'}
            data-testid="review-proposal-accept"
            aria-keyshortcuts={byKey && !toNext ? applyKeyShortcuts() : undefined}
            unavailable={waits || after !== null || nothing}
            reason={after !== null ? t('proposalAcceptAfterFirst', { id: after }) : nothing ? t('proposalAcceptNothing') : t('checking')}
            onClick={(event) => event.detail <= 1 && !waits && after === null && !nothing && withName(() => decideAndOpenNext(id, actions.proposals.acceptNow, false))}
          >
            {t('proposalAccept')}
          </Button>
        )}
        {offers.includes('openPattern') && (
          <Button variant="primary" data-testid="review-proposal-open-pattern" unavailable={checking} reason={t('checking')} onClick={(event) => event.detail <= 1 && !checking && actions.proposals.openPattern(id)}>
            {t('proposalOpenPattern')}
          </Button>
        )}
        {offers.includes('acceptChain') && (
          <Button data-testid="review-proposal-accept-chain" unavailable={waits} reason={t('checking')} onClick={(event) => event.detail <= 1 && !waits && actions.proposals.acceptChain(id)}>
            {t('proposalAcceptChain', { id, count: chosenProposal.chain.length - 1 })}
          </Button>
        )}
        {offers.includes('reopen') && (
          <Button data-testid="review-proposal-reopen" unavailable={checking} reason={t('checking')} onClick={(event) => event.detail <= 1 && !checking && reopen(id)}>
            {t('reviewReopen')}
          </Button>
        )}
        {offers.includes('remake') && (
          <Button variant="primary" data-testid="review-proposal-remake" unavailable={waits} reason={t('checking')} onClick={(event) => event.detail <= 1 && !waits && check(id)}>
            {t('proposalRemake')}
          </Button>
        )}
        {rejectsNext && (
          // Reject…, which asks why, is then under More: the bar keeps to one of the two.
          <Button data-testid="review-proposal-reject-next" unavailable={waits} reason={t('checking')} onClick={(event) => !waits && event.detail <= 1 && withName(() => decideAndOpenNext(id, actions.proposals.rejectNow))}>
            {t('proposalRejectNext')}
          </Button>
        )}
        {offers.includes('reject') && !rejectsNext && (
          <Button data-testid="review-proposal-reject" unavailable={checking} reason={t('checking')} onClick={(event) => event.detail <= 1 && acting && actions.proposals.reject(id)}>
            {t('proposalReject')}
          </Button>
        )}
        {offers.includes('remove') && (
          <Menu
            label={t('reviewMore')}
            trigger={more('review-proposal-more')}
            onAction={(action, anchor) => {
              if (action === 'remove') ask('remove', anchor as Element | null);
              if (action === 'why') ask('why', anchor as Element | null);
              if (action === 'reject' && acting) actions.proposals.reject(id);
            }}
          >
            {rejectsNext ? (
              <MenuItem id="reject" unavailable={checking} reason={t('checking')}>
                {t('proposalReject')}
              </MenuItem>
            ) : null}
            {offers.includes('why') ? (
              <MenuItem id="why" unavailable={checking} reason={t('checking')} data-testid="review-proposal-why-edit">
                {t('proposalWhyEdit')}
              </MenuItem>
            ) : null}
            <MenuItem id="remove" danger unavailable={checking} reason={t('checking')}>
              {t('proposalRemoveMenu')}
            </MenuItem>
          </Menu>
        )}
      </>
    );
  };
  const barFor = finding ? findingBar(finding) : proposal ? proposalBar(proposal) : null;
  const barId = finding?.id ?? proposal?.id ?? null;

  /** `then`, once there is a name to record it as (#1925): asked for first, so that what `then` does with the focus is after the dialog. */
  const withName = (then: () => void) => {
    if (recording.now() !== null) then();
    else void recording.ask().then((by) => by !== null && then());
  };
  /** What is asked of the item chosen, and a refusal, at the top of its detail, where the bar's actions put them. */
  const asks = (
    <ItemAsks
      asking={asking}
      refusal={refusal}
      id={barId ?? ''}
      kind={finding ? 'finding' : 'proposal'}
      note={note}
      onNote={setNote}
      t={t}
      reviewer={reviewer}
      onName={onName}
      onCancel={() => {
        focusAfter.cancelled();
        ask(null);
      }}
      checking={checking}
      onResolve={() => {
        if (!finding) return;
        withName(() => {
          focusAfter.done();
          run(() => actions.resolve(asked.of ?? finding, note));
        });
      }}
      ending={ending}
      onEnding={setEnding}
      alsoRecord={alsoRecord}
      onAlsoRecord={setAlsoRecord}
      challengedNode={finding ? elementName(finding.node, language) : ''}
      onEnd={() => {
        if (!finding) return;
        const of = asked.of ?? finding;
        withName(() => {
          focusAfter.done();
          run(() =>
            ending === 'recorded'
              ? actions.recordChallenge(of, note)
              : ending === 'refuted' && alsoRecord
                ? actions.recordChallenge(of, note, true)
                : actions.resolveChallenge(of, ending, note),
          );
        });
      }}
      onWhy={() => {
        if (!proposal) return;
        focusAfter.done();
        run(() => actions.proposals.setWhy(proposal.id, note));
      }}
      onRemove={() => {
        // The row now in its place is chosen, with the list shown, once it is removed (#1054).
        const next = chosen === null ? null : rowAfterRemoval(shownLists.current, chosen);
        focusAfter.removed(chosen, next);
        // The list is shown without the pane's focus: what the removal leaves focuses the row.
        const gone = chosen;
        // Only a removal made shows the list and chooses another row.
        let removed = false;
        const removing = (removal: Promise<Removal>) => async () => {
          const answer = await removal;
          removed = answer.removed;
          return answer.refusal;
        };
        const done = () => {
          if (!removed) return;
          setPane('list');
          if (gone !== null) setChooseNext({ gone, next });
        };
        if (finding) run(() => removing(actions.remove(finding.id))(), done);
        else if (proposal) run(() => removing(actions.proposals.remove(proposal.id))(), done);
      }}
    />
  );

  return (
    <div
      ref={panelRoot}
      className="af-review af-glossary"
      data-pane={pane}
      data-testid="review-panel"
      onKeyDownCapture={(event) => {
        // Enter held presses nothing more: the focus may have gone on to another button since.
        if (event.repeat && event.key === 'Enter' && event.target instanceof Element && event.currentTarget.contains(event.target) && event.target.closest('button')) {
          event.preventDefault();
          return;
        }
        // ⌘Enter or Ctrl+Enter anywhere in the tab, but where it applies text, or in a menu or dialog of the tab's.
        if (!isApplyShortcut(event.nativeEvent) || !(event.target instanceof Element) || !event.currentTarget.contains(event.target)) return;
        if (event.target.closest('textarea, select, [contenteditable], [role="menu"], [role="dialog"], input:not([type="radio"], [type="checkbox"])')) return;
        const leads = proposal ? (acceptsToNext(proposal) ? 'review-proposal-accept-next' : acceptsByKey(proposal) ? 'review-proposal-accept' : null) : finding && toConfirm(finding) ? 'review-confirm' : null;
        if (leads === null) return;
        // Not also a press of the button or row focused.
        event.preventDefault();
        event.stopPropagation();
        // Nor a decision beside one being asked about.
        if (event.repeat || asking !== null) return;
        const button = (id: string) => event.currentTarget.querySelector<HTMLElement>(`[data-testid="${id}"]`);
        const lead = leads === 'review-confirm' ? (button('review-confirm-next') ?? button('review-confirm-gone')) : button(leads);
        // On another action's button, or a link or button of the detail, it is not the one meant.
        const other = event.target.closest('button, a, summary');
        if (other && other !== lead && (barFocus.bar.current?.contains(other) || detailPane.current?.contains(other))) return;
        // Only the list is shown: what is decided on is read first, and a second press decides.
        if (listPane.current && detailPane.current && drawn(listPane.current) && !drawn(detailPane.current)) {
          showPane('detail');
          return;
        }
        lead?.click();
      }}
      onFocus={(event) => {
        if (event.target instanceof HTMLElement) focusHeld.current = event.target;
      }}
      onBlur={(event) => {
        // Gone on out of the tab, or to the page by a click on nothing, while
        // still drawn: not the tab's to keep. Dropped to the page as its pane
        // is hidden, or with the window, it is (#1102).
        const out = event.relatedTarget instanceof Node && !event.currentTarget.contains(event.relatedTarget);
        const away = event.relatedTarget === null && drawn(event.target) && document.activeElement !== event.target;
        if (out || away) focusHeld.current = null;
      }}
    >
      <div className="af-glossary-bar">
        <ReviewingAs name={reviewer} t={t} onChange={onName} />
        <SegmentedControl
          legend={t('reviewWhat')}
          showLegend={false}
          options={[
            { value: 'all', label: t('reviewFilterAll', { count: counts.all }) },
            { value: 'proposals', label: t('reviewFilterProposals', { count: counts.proposals }) },
            { value: 'findings', label: t('reviewFilterFindings', { count: counts.findings }) },
            { value: 'challenges', label: t('reviewFilterChallenges', { count: counts.challenges }) },
            { value: 'agents', label: t('reviewFilterAgents', { count: counts.agents }) },
            { value: 'checked', label: t('reviewFilterChecked', { checked: checkedCount, elements: covered.elements }) },
          ]}
          value={filter}
          onChange={(next) => {
            setFilter(next);
            setPane('list');
          }}
          data-testid="review-filter"
        />
        <div className="af-review-tools">
          <Menu
            label={t('reviewView')}
            trigger={
              <Button variant="ghost" data-testid="review-view">
                {showDone || selectedOnly ? t('reviewViewOn', { count: Number(showDone) + Number(selectedOnly) }) : t('reviewView')}
              </Button>
            }
          >
            <MenuSection
              label={t('reviewView')}
              selection="multiple"
              selected={[...(showDone ? ['done'] : []), ...(selectedOnly ? ['selected'] : [])]}
              onSelectionChange={(next) => {
                setShowDone(next.includes('done'));
                setSelectedOnly(next.includes('selected'));
              }}
            >
              <MenuItem id="done">{t('reviewShowDone', { count: done })}</MenuItem>
              <MenuItem id="selected">{t('reviewSelectedOnly')}</MenuItem>
            </MenuSection>
            <MenuSection title={t('reviewOrder')} label={t('reviewOrder')} selection="single" selected={[order]} onSelectionChange={(next) => next[0] && setOrder(next[0] as ReviewOrder)}>
              <MenuItem id="node">{t('reviewByNode')}</MenuItem>
              <MenuItem id="guideline">{t('reviewByGuideline')}</MenuItem>
              <MenuItem id="doubt">{t('reviewByDoubt')}</MenuItem>
            </MenuSection>
          </Menu>
          {actions.exportFindings && (
            // What the list shows, as it shows it (CR9); a list of checked elements or of proposals has no finding to write.
            <Menu
              label={t('findingsExport')}
              trigger={
                <Button variant="ghost" data-testid="review-export">
                  {t('findingsExport')}
                </Button>
              }
            >
              {(['md', 'csv'] as const).map((format) => (
                <MenuItem
                  key={format}
                  id={`export-${format}`}
                  unavailable={listedFindings.length === 0}
                  reason={listedFindings.length === 0 ? t('findingsExportNone') : undefined}
                  onAction={() => listedFindings.length > 0 && actions.exportFindings?.(listedFindings, listedWords, format)}
                >
                  {t(format === 'md' ? 'findingsExportMarkdown' : 'findingsExportCsv')}
                </MenuItem>
              ))}
            </Menu>
          )}
          <Button data-testid="review-propose-new" unavailable={paused} reason={heldReason} onClick={() => actions.propose?.(null)}>
            {t('proposalNew')}
          </Button>
          {listedToConfirmNow.length > 1 && (
            // Those the list shows (#1929): what a filter hides is not confirmed unseen.
            <Button
              data-testid="review-confirm-all"
              unavailable={checking || paused || asking !== null || underway || confirmNext !== null}
              reason={heldReason ?? t(asking !== null ? 'reviewAskedFirst' : 'checking')}
              onClick={() => !checking && acting && asking === null && !underway && confirmNext === null && actions.confirmAll(listedToConfirmNow)}
            >
              {t('confirmAll')}
            </Button>
          )}
        </div>
        {barFor && barId && (
          <div
            ref={barFocus.bar}
            className="af-review-item-actions"
            role="group"
            aria-label={t('reviewActionsFor', { id: barId })}
            data-testid="review-actions"
            // Decided one after another: its first button keeps its place (#1948).
            data-leads={(proposal !== null && proposalWaits(proposal)) || (finding !== null && toConfirm(finding)) || undefined}
            // The item's actions go with its detail: Escape there goes back to the list too (#1054), not what a menu of them closes.
            onKeyDown={(event) => {
              if (event.key === 'Escape' && !composing(event.nativeEvent) && pane === 'detail' && !event.defaultPrevented && event.currentTarget.contains(event.target as Node)) showPane('list');
            }}
          >
            <span className="af-review-item-id datum-mono" aria-hidden="true">
              {t('reviewActionsId', { id: barId })}
            </span>
            {barFor}
          </div>
        )}
        <CheckingSlot freshness={freshness} t={t} />
      </div>
      {request}
      {empty ? (
        <p className="datum-meta af-dock-empty">{t('reviewNone')}</p>
      ) : (
        <div ref={body} className="af-glossary-body">
          <div
            ref={listPane}
            className={checkingClass(freshness, 'af-glossary-list')}
            data-testid="review-list"
            onKeyDown={(event) => {
              if (event.key !== 'Enter' || composing(event.nativeEvent) || event.repeat || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
              // The row Enter is on: one focused but not chosen yet, as the list's first stop is before any choice, or another group's, is chosen first.
              const focused = event.target instanceof Element ? event.target.closest('[role="option"]') : null;
              const key = (focused ? keyOf(focused) : null) ?? value;
              if (key === null) return;
              if (key !== value) choose(key, !selectedOnly);
              showPane('detail');
            }}
            onDoubleClick={() => {
              if (value) showPane('detail');
            }}
          >
            {filter === 'checked' && (
              <p className="datum-meta af-review-coverage" data-testid="review-coverage">
                {[
                  t('reviewCoverage', { checked: checkedCount, count: covered.elements }),
                  t('reviewCoverageFindings', { count: covered.withFindings }),
                  t('reviewCoverageChanged', { count: covered.changedSince }),
                  ...(covered.notJudged > 0 ? [t('reviewCoverageNotJudged', { count: covered.notJudged })] : []),
                ].join(' · ')}
              </p>
            )}
            {items.length === 0 ? (
              filter === 'checked' ? (
                <p className="datum-meta af-dock-empty">{t('reviewNoneChecked')}</p>
              ) : (
                // Nothing waits: what is done is a button away (RV3).
                <div className="af-dock-empty af-review-none" data-testid="review-none-open">
                  <p className="datum-meta">{t('reviewNoneShown')}</p>
                  {doneHere > 0 && (
                    <Button variant="ghost" data-testid="review-show-done" onClick={() => setShowDone(true)}>
                      {t('reviewShowDone', { count: doneHere })}
                    </Button>
                  )}
                </div>
              )
            ) : groups ? (
              // Each group with its count, a list of its own (CR10).
              groups.map((group) => {
                // Beside those to confirm, the open ones are those that need work (#1929).
                const heading = t(group.state === 'open' && groups.some((each) => each.state === 'confirm') ? 'reviewGroupWork' : GROUP_HEADINGS[group.state], { count: group.rows.length });
                const groupItems = group.rows.map(rowItem);
                return (
                  <section key={group.state} className="af-review-group" data-testid="review-challenge-group" data-state={group.state} aria-label={heading}>
                    <h4 className="af-review-group-heading datum-meta">{heading}</h4>
                    {groupItems.length > 0 && (
                      <ListBox label={heading} items={groupItems} value={groupItems.some((item) => item.value === chosen) ? chosen : null} onChange={(key) => choose(key, !selectedOnly)} />
                    )}
                  </section>
                );
              })
            ) : listGroups ? (
              <ListBox label={t('review')} groups={listGroups} value={value} onChange={(key) => choose(key, !selectedOnly)} />
            ) : (
              <ListBox
                label={t('review')}
                items={items}
                value={value}
                // Choosing a row selects its node, as before; not while the
                // list follows the selection: it would change under the row.
                onChange={(key) => choose(key, !selectedOnly)}
              />
            )}
          </div>
          <div
            ref={detailPane}
            className="af-glossary-detail"
            data-testid="review-detail"
            onKeyDown={(event) => {
              const typing = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
              if (event.key === 'Escape' && !composing(event.nativeEvent) && pane === 'detail' && !typing) showPane('list');
            }}
          >
            <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={() => showPane('list')}>
              {t('glossaryBack')}
            </Button>
            {finding ? (
              <FindingDetail
                key={finding.id}
                finding={finding}
                review={review}
                language={language}
                t={t}
                words={words}
                actions={actions}
                asks={asks}
                onShow={onShow}
                onProposal={showProposal}
              />
            ) : proposal ? (
              <ProposalDetail
                key={proposal.id}
                proposal={proposal}
                open={open}
                language={language}
                t={t}
                words={words}
                asks={asks}
                onShow={onShow}
                onFinding={showFinding}
                findingKnown={(id) => findings.some((each) => each.id === id)}
                onProposal={showProposal}
                proposalKnown={(id) => proposals.some((each) => each.id === id)}
                answered={actions.proposals.answeredOpen(proposal.id)}
                left={actions.proposals.leftOpen(proposal.id)}
                onLeave={(id, leave) => actions.proposals.leaveOpen(proposal.id, id, leave)}
                allDecided={!proposals.some(proposalWaits)}
                checking={proposalsChecking}
                described={proposalDescribed(proposal, described)}
              />
            ) : checkedNode ? (
              <CheckedDetail snapshots={review?.snapshots?.filter((snapshot) => snapshot.node === checkedNode.node)} marks={checkedNode.marks} findings={checkedNode.findings} assessments={checkedNode.assessments} covered={review?.coverage?.find((each) => each.node === checkedNode.node)} cited={checkedNode.cited} language={language} t={t} words={words} onShow={onShow} />
            ) : (
              <p className="datum-meta">{t('reviewChoose')}</p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

/**
 * What the bar's actions ask of the item chosen, at the top of its detail:
 * the note a finding is resolved with, with who it is recorded as (RT10);
 * for a challenge, how it ended too, each ending's meaning behind its (?)
 * (CR7), and for a refutation whether it is also recorded in the case (CR8);
 * or whether to remove it; and why what was done was refused.
 */
export function ItemAsks({
  asking,
  refusal,
  id,
  kind,
  note,
  onNote,
  t,
  reviewer,
  onName,
  onCancel,
  onResolve,
  ending,
  onEnding,
  alsoRecord,
  onAlsoRecord,
  challengedNode,
  onEnd,
  onWhy,
  onRemove,
  checking,
}: {
  asking: Asking;
  refusal: string | null;
  id: string;
  kind: 'finding' | 'proposal';
  note: string;
  onNote: (note: string) => void;
  t: T;
  reviewer: string | null;
  onName: () => void;
  onCancel: () => void;
  onResolve: () => void;
  /** How the challenge chosen ends (CR7). */
  ending: ChallengeEnd;
  onEnding: (ending: ChallengeEnd) => void;
  /** A refutation is also recorded in the case (CR8): asked only while Refuted is chosen. */
  alsoRecord: boolean;
  onAlsoRecord: (also: boolean) => void;
  /** The challenge's node, as the interface names it: where recording puts the counter goal. */
  challengedNode: string;
  /** Ends the challenge as `ending` says. */
  onEnd: () => void;
  onWhy: () => void;
  onRemove: () => void;
  /** The review is being read again: what is asked waits for it (RS10). */
  checking: boolean;
}) {
  // How it was resolved is not written yet: asked for (#1929), of a person's own ending.
  const unsaid = note.trim() === '';
  // Tried without it: said at the field, until it is written.
  const [tried, setTried] = useState(false);
  useEffect(() => setTried(false), [asking, ending]);
  const needsNote = (missing: MessageKey) => ({ 'aria-required': true, error: tried && unsaid ? t(missing) : undefined, errorLabel: t('severityError') });
  /** Goes on where the note is written; else says so at the field, which has focus. */
  const withNote = (go: () => void) => {
    if (!unsaid) return go();
    setTried(true);
    noteField.current?.focus();
  };
  const noteField = useRef<HTMLInputElement>(null);
  const top = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (asking === 'resolve' || asking === 'why') noteField.current?.focus();
    // The ending is chosen first; its radio is the form's first stop.
    if (asking === 'challenge') top.current?.querySelector<HTMLInputElement>('input[type="radio"]:checked')?.focus();
    // Asked at the top of a detail scrolled down: brought into sight.
    if (asking !== null || refusal !== null) top.current?.scrollIntoView?.({ block: 'nearest' });
  }, [asking, refusal]);
  // A removal is confirmed from its Cancel, the safe one, as it is asked
  // (#1043); not again when it is refused: focus stays on Remove, to retry.
  useEffect(() => {
    if (asking === 'remove') top.current?.querySelector<HTMLButtonElement>('button')?.focus();
  }, [asking]);
  if (asking === null && refusal === null) return null;
  return (
    // Escape cancels what is asked, from a field too, as it closes the other overlays (#1054); not what a popup of it closes.
    <div
      ref={top}
      className="af-review-asks"
      onKeyDown={(event) => {
        if (event.key !== 'Escape' || composing(event.nativeEvent) || asking === null || event.defaultPrevented || !event.currentTarget.contains(event.target as Node)) return;
        event.preventDefault();
        event.stopPropagation();
        onCancel();
      }}
    >
      {asking === 'resolve' && (
        <form
          className="af-finding-resolve"
          onSubmit={(event) => {
            event.preventDefault();
            withNote(onResolve);
          }}
        >
          <Field ref={noteField} label={t('reviewResolveNote')} value={note} autoComplete="off" onChange={(event) => onNote(event.target.value)} {...needsNote('reviewResolveNoteNeeded')} data-testid="review-resolve-note" />
          <Button onClick={onCancel}>{t('cancel')}</Button>
          <Button type="submit" variant="primary" unavailable={checking} reason={t('checking')} data-testid="review-resolve">
            {t('reviewResolve')}
          </Button>
          <RecordedAs name={reviewer} t={t} onChange={onName} />
        </form>
      )}
      {asking === 'challenge' && (
        <form
          className="af-finding-resolve af-challenge-resolve"
          data-testid="review-challenge-resolve"
          onSubmit={(event) => {
            event.preventDefault();
            if (ending === 'recorded') onEnd();
            else withNote(onEnd);
          }}
        >
          <RadioGroup<ChallengeEnd>
            className="af-challenge-ending"
            legend={t('challengeEnding')}
            showLegend
            value={ending}
            onChange={onEnding}
            choices={[
              { value: 'fixed', label: t('challengeEndFixed'), toggletip: <HelpTip label={t('challengeEndFixedAbout')} text={t('challengeEndFixedTip')} data-testid="review-challenge-ending-tip-fixed" /> },
              { value: 'refuted', label: t('challengeEndRefuted'), toggletip: <HelpTip label={t('challengeEndRefutedAbout')} text={t('challengeEndRefutedTip')} data-testid="review-challenge-ending-tip-refuted" /> },
              { value: 'recorded', label: t('challengeEndRecorded'), toggletip: <HelpTip label={t('challengeEndRecordedAbout')} text={t('challengeEndRecordedTip', { node: challengedNode })} data-testid="review-challenge-ending-tip-recorded" /> },
            ]}
          />
          <Field
            ref={noteField}
            className="af-challenge-note"
            label={t(ending === 'refuted' ? 'challengeRefutedNote' : ending === 'recorded' ? 'reviewResolveNoteOptional' : 'reviewResolveNote')}
            value={note}
            autoComplete="off"
            onChange={(event) => onNote(event.target.value)}
            {...(ending === 'recorded' ? {} : needsNote(ending === 'refuted' ? 'challengeRefutedNoteNeeded' : 'reviewResolveNoteNeeded'))}
            data-testid="review-resolve-note"
          />
          {/* A refutation worth showing in the argument is recorded too (CR8), chosen each time: the note becomes the second counter goal's statement, so it comes after it. */}
          {ending === 'refuted' && (
            <Checkbox
              className="af-challenge-also-record"
              label={t('challengeAlsoRecord')}
              toggletip={<HelpTip label={t('challengeAlsoRecordAbout')} text={t('challengeAlsoRecordTip', { node: challengedNode })} data-testid="review-challenge-also-record-tip" />}
              checked={alsoRecord}
              data-testid="review-challenge-also-record"
              onChange={(event) => onAlsoRecord(event.target.checked)}
            />
          )}
          <Button onClick={onCancel}>{t('cancel')}</Button>
          {/* A refutation without a reason is a doubt set aside (CR7), and one fixed says how (#1929): the field says so when tried. One recorded says it in the case. */}
          <Button type="submit" variant="primary" unavailable={checking} reason={t('checking')} data-testid="review-challenge-end">
            {t(endLabel(ending, alsoRecord))}
          </Button>
          <RecordedAs name={reviewer} t={t} onChange={onName} />
        </form>
      )}
      {asking === 'why' && (
        <form
          className="af-finding-resolve"
          onSubmit={(event) => {
            event.preventDefault();
            onWhy();
          }}
        >
          <Field ref={noteField} label={t('proposalWhyField')} value={note} autoComplete="off" onChange={(event) => onNote(event.target.value)} data-testid="review-proposal-why-field" />
          <Button onClick={onCancel}>{t('cancel')}</Button>
          <Button type="submit" variant="primary" unavailable={checking} reason={t('checking')} data-testid="review-proposal-why-save">
            {t('proposalWhySave')}
          </Button>
        </form>
      )}
      {asking === 'remove' && (
        <div className="af-finding-actions">
          <span>{t(kind === 'finding' ? 'reviewRemoveAsk' : 'proposalRemoveAsk', { id })}</span>
          <Button onClick={onCancel}>{t('cancel')}</Button>
          <Button variant="danger" unavailable={checking} reason={t('checking')} data-testid={kind === 'finding' ? 'review-remove-confirm' : 'review-proposal-remove-confirm'} onClick={onRemove}>
            {t(kind === 'finding' ? 'reviewRemove' : 'proposalRemove')}
          </Button>
        </div>
      )}
      {refusal && (
        <p className="af-finding-refusal" role="alert">
          {refusal}
        </p>
      )}
    </div>
  );
}

/** A finding whole; what can be done to it is in the bar (RT9), and what that asks at the top. */
function FindingDetail({
  finding,
  review,
  language,
  t,
  words,
  actions,
  asks,
  onShow,
  onProposal,
}: {
  finding: ReviewFinding;
  review: Review | null;
  language: Language;
  t: T;
  words: ReviewWords;
  actions: ReviewActions;
  asks: ReactNode;
  onShow: (node: string) => void;
  onProposal: (id: string) => void;
}) {
  const gone = finding.state.state === 'orphaned';
  const statement = gone ? null : words.statement(finding.node.id);
  const answering = (review?.proposals ?? []).filter((each) => each.answers.includes(finding.id));
  const tag = findingTag(finding, t);
  const resolved = finding.status.status === 'resolved' ? finding.status : null;
  const recorded = resolved?.outcome === 'recorded' ? resolved.counterGoal : undefined;
  const counterGoal = recorded ? (words.nodeName?.(recorded) ?? recorded) : '';
  // A refutation also recorded in the case (CR8): its counter goals, each a link, while the case draws both.
  const refutation = resolved?.outcome === 'refuted' && resolved.counterGoal && resolved.counteredBy ? { counterGoal: resolved.counterGoal, counteredBy: resolved.counteredBy } : null;
  const refutationShown = refutation ? refutationParts(t('challengeRefutationInCase'), refutation, words.nodeName ?? (() => null)) : null;
  // An agent's word that it no longer applies (#832), to confirm or not, or that the user confirmed (#1929).
  const word = noLongerAppliesShown(finding) || confirmedNoLonger(finding) ? finding.noLongerApplies : null;
  // Focus comes to its heading as the one before is confirmed (#1929): what is decided on is then heard with it.
  const ids = useId();
  const deciding = word !== null && toConfirm(finding);
  const parts = problemParts(finding.problem);
  // The case's own nodes its problem and repair name, but its own (#1031).
  const named = alsoNames([finding.problem, finding.repair], gone ? null : finding.node.id, words.identifiers ?? new Map());
  const notices =
    finding.state.state === 'stale' ||
    gone ||
    (finding.stillApplies !== null && stillAppliesShown(finding)) ||
    finding.status.status !== 'open' ||
    refutation !== null;
  return (
    <article className="af-finding" data-testid="review-finding" data-doubt={finding.doubt}>
      {/* Where focus goes when what is asked of it is done (#1043). */}
      <h3 tabIndex={-1} aria-describedby={deciding ? `${ids}-problem ${ids}-reason` : undefined}>
        {finding.id}{' '}
        {gone ? (
          t('reviewOnNode', { node: elementName(finding.node, language) })
        ) : (
          <>
            {t('reviewOn')}{' '}
            <ReferenceLink className="af-finding-node" onClick={() => onShow(finding.node.id)} data-testid="review-finding-node">
              {elementName(finding.node, language)}
            </ReferenceLink>
          </>
        )}{' '}
        {tag && <span className="af-finding-tag">{tag}</span>}
      </h3>
      {asks}
      {word && (
        // First, as what the user decides on (#1929): said as the agent's word, with why, never as a fact.
        <div className="af-finding-notices" data-testid="review-finding-no-longer-applies" data-standing={word.standing}>
          <p className="datum-meta">
            {t(noLongerAppliesKey(word.by, word.client), {
              reviewer: word.by ?? '',
              client: agentName(word.client ?? '', t),
              time: new Date(word.at).toLocaleString(language),
            })}
          </p>
          <blockquote id={`${ids}-reason`} className="af-finding-text" data-testid="review-finding-no-longer-reason">
            {word.reason}
          </blockquote>
          {word.standing !== 'current' && (
            <p data-testid="review-finding-note-age">{t(word.standing === 'outOfDate' ? 'reviewNoteOutOfDate' : 'reviewNoteAgeUnknown')}</p>
          )}
        </div>
      )}
      {statement && (
        <p className="datum-meta af-review-statement">
          {t('reviewStatementNow')} <span data-testid="review-finding-statement">{caseText(statement, words.statementLanguage?.(finding.node.id))}</span>
        </p>
      )}
      {/* What a reader needs before the problem (#1031): whether it still holds, as an agent or the case says, and how it ended. */}
      {notices && (
        <div className="af-finding-notices" data-section="notices">
          {finding.state.state === 'stale' && (
            <div className="af-finding-stale" data-testid="review-finding-stale">
              <h4>{t('reviewStaleHeading')}</h4>
              <ul>
                {finding.state.changes.map((change) => (
                  <li key={JSON.stringify(change)}>{changeText(change, t)}</li>
                ))}
              </ul>
              <p className="datum-meta">{t('reviewFiledAgainst', { identifier: finding.filedAgainst.identifier })}</p>
              {finding.filedAgainst.statement.map((text) => (
                <blockquote key={`${text.lang ?? ''}:${text.text}`} lang={langOf(text.lang)}>
                  {text.text}
                </blockquote>
              ))}
            </div>
          )}
          {gone && <p data-testid="review-finding-orphaned">{t('reviewOrphanedText')}</p>}
          {finding.stillApplies && stillAppliesShown(finding) && (
            <p className="datum-meta" data-testid="review-finding-still-applies">
              {t(stillAppliesKey(finding.stillApplies.by, finding.stillApplies.client), {
                reviewer: finding.stillApplies.by ?? '',
                client: agentName(finding.stillApplies.client ?? '', t),
                time: new Date(finding.stillApplies.at).toLocaleString(language),
              })}
            </p>
          )}
          {finding.status.status === 'withdrawn' && (
            <p data-testid="review-finding-withdrawn">
              {t('reviewWithdrawnBy', { client: agentName(finding.client ?? '', t), time: new Date(finding.status.at).toLocaleString(language) })}
            </p>
          )}
          {finding.status.status === 'resolved' && (
            <p data-testid="review-finding-resolved" data-outcome={finding.status.outcome}>
              {t(finding.status.together ? (finding.status.by ? 'reviewConfirmedTogetherBy' : 'reviewConfirmedTogetherAnonymous') : resolvedKey(confirmedNoLonger(finding) ? 'noLongerApplies' : finding.status.outcome, finding.status.by !== null), {
                count: finding.status.together ?? 1,
                reviewer: finding.status.by ?? '',
                time: new Date(finding.status.at).toLocaleString(language),
              })}
              {finding.status.note && (
                <>
                  {' '}
                  <span className="af-finding-text">{finding.status.note}</span>
                </>
              )}
            </p>
          )}
          {recorded && (
            // The counter goal it is in the case (CR7); once gone, it is open again.
            <p data-testid="review-finding-counter-goal">
              {t('challengeCounterGoal')}:{' '}
              {finding.recordedGone ? (
                <span className="datum-mono">{counterGoal}</span>
              ) : (
                <ReferenceLink mono onClick={() => onShow(recorded)}>
                  {counterGoal}
                </ReferenceLink>
              )}
              {finding.recordedGone && (
                <>
                  {' '}
                  <span data-testid="review-finding-open-again">{t('challengeRecordedGone')}</span>
                </>
              )}
            </p>
          )}
          {refutation && (
            <p data-testid="review-finding-refutation" data-gone={refutationShown === null || undefined}>
              {refutationShown === null
                ? t('challengeRefutationGone')
                : refutationShown.map((part, index) =>
                    typeof part === 'string' ? (
                      part
                    ) : (
                      <ReferenceLink key={index} mono onClick={() => onShow(part.id)} data-testid={`review-finding-refutation-${part.slot === 'counterGoal' ? 'counter-goal' : 'countered-by'}`}>
                        {part.name}
                      </ReferenceLink>
                    ),
                  )}
            </p>
          )}
        </div>
      )}
      {/* The problem, its first sentence as the lead: what the row says, whole (#1031). */}
      <div className="af-finding-part" data-section="problem">
        <h4>{t('reviewProblemHeading')}</h4>
        {finding.doubt && (
          <p className="datum-meta" data-testid="review-finding-doubt" data-doubt={finding.doubt}>
            {t('reviewDoubtLine', { doubt: t(DOUBT_LABELS[finding.doubt]) })}
          </p>
        )}
        <p className="af-finding-text" data-testid="review-finding-problem">
          <span id={`${ids}-problem`} className="af-finding-lead" data-testid="review-finding-summary">
            {parts.lead}
          </span>
          {parts.rest}
        </p>
      </div>
      {finding.repair && (
        <div className="af-finding-part" data-section="repair">
          <h4>{t('reviewRepairHeading')}</h4>
          <p className="af-finding-text" data-testid="review-finding-repair">
            {finding.repair}
          </p>
        </div>
      )}
      <div className="af-finding-part" data-section="guidelines">
        <h4>{t('reviewGuidelinesHeading')}</h4>
        <ul className="af-review-guidelines" data-testid="review-finding-guidelines">
          {finding.guidelines.map((id) => {
            const rule = words.guidelineRule?.(id) ?? null;
            return (
              <li key={id}>
                <ReferenceLink mono onClick={() => actions.openGuideline(id, finding.filedAgainst.role)}>
                  {id}
                </ReferenceLink>
                {words.guidelineTitle(id) && <> {words.guidelineTitle(id)}</>}
                {rule && (
                  <>
                    {' '}
                    <HelpTip label={t('reviewGuidelineRuleAbout', { id })} text={rule} data-testid="review-finding-guideline-rule" />
                  </>
                )}
              </li>
            );
          })}
        </ul>
      </div>
      <div className="af-finding-part" data-section="elements">
        <h4>{t('reviewElementsHeading')}</h4>
        <p data-testid="review-finding-elements">
          {gone ? (
            <span className="datum-mono">{finding.filedAgainst.identifier}</span>
          ) : (
            <ReferenceLink mono onClick={() => onShow(finding.node.id)}>
              {finding.node.identifier ?? finding.filedAgainst.identifier}
            </ReferenceLink>
          )}
        </p>
        {named.length > 0 && (
          // The case's own nodes its text names, each a link (#1031).
          <p data-testid="review-finding-also-names">
            {t('reviewAlsoNames')}{' '}
            {named.map((node, index) => (
              <span key={node.id}>
                {index > 0 && t('listSeparator')}
                <ReferenceLink mono onClick={() => onShow(node.id)}>
                  {node.identifier}
                </ReferenceLink>
              </span>
            ))}
          </p>
        )}
      </div>
      <div data-section="filed">
        {finding.pass && <p className="datum-meta">{t('reviewFoundIn', { check: words.passName(finding.profile, finding.pass) })}</p>}
        <p className="datum-meta" data-testid="review-finding-filed">
          {t(filedKey(finding.reviewer, finding.client), {
            reviewer: finding.reviewer ?? '',
            client: agentName(finding.client ?? '', t),
            time: new Date(finding.filedAt).toLocaleString(language),
            version: finding.sccgVersion,
          })}
        </p>
      </div>
      {answering.length > 0 && (
        <p data-section="proposals" data-testid="review-finding-proposals">
          {t('proposalAnsweredBy')}:{' '}
          {answering.map((each) => (
            <span key={each.id}>
              <ReferenceLink mono onClick={() => onProposal(each.id)}>
                {each.id}
              </ReferenceLink>{' '}
              <span className="af-finding-tag">{proposalTag(each, review?.open ?? null, t)}</span>{' '}
            </span>
          ))}
        </p>
      )}
      {finding.amended.length > 0 && (
        // What it said before each amendment by its agent (#997), latest first; collapsed (#1031).
        <Section title={t('reviewHistoryHeading')} level={4} defaultOpen={false} className="af-finding-amended" data-section="history" data-testid="review-finding-amended">
          {[...finding.amended].reverse().map((was) => (
            <div key={`${was.at}:${was.problem}`} data-testid="review-finding-earlier">
              <p className="datum-meta">
                {t('reviewAmendedEntry', { client: agentName(was.client ?? '', t), time: new Date(was.at).toLocaleString(language) })}
              </p>
              <blockquote className="af-finding-text">{was.problem}</blockquote>
              {was.repair && (
                <blockquote className="af-finding-text">
                  {t('reviewRepairHeading')}: {was.repair}
                </blockquote>
              )}
              {was.guidelines.join(',') !== finding.guidelines.join(',') && <p className="datum-meta datum-mono">{codeList(was.guidelines)}</p>}
            </div>
          ))}
        </Section>
      )}
    </article>
  );
}

/** A slot of {@link refutationParts}: a counter goal, by its id and the name the interface gives it. */
export interface RefutationSlot {
  slot: 'counterGoal' | 'counteredBy';
  id: string;
  name: string;
}

/**
 * The words of a refutation recorded in the case (CR8), `template` with its
 * two slots, `{counterGoal}` and `{counteredBy}`, as text and the counter
 * goals in the order the language puts them; null when the case no longer
 * draws both (`nameOf` answers null), which is then said instead.
 */
export function refutationParts(template: string, ids: { counterGoal: string; counteredBy: string }, nameOf: (id: string) => string | null): (string | RefutationSlot)[] | null {
  const names = { counterGoal: nameOf(ids.counterGoal), counteredBy: nameOf(ids.counteredBy) };
  if (names.counterGoal === null || names.counteredBy === null) return null;
  return template
    .split(/(\{counterGoal\}|\{counteredBy\})/)
    .filter((part) => part !== '')
    .map((part) => {
      if (part === '{counterGoal}') return { slot: 'counterGoal', id: ids.counterGoal, name: names.counterGoal! };
      if (part === '{counteredBy}') return { slot: 'counteredBy', id: ids.counteredBy, name: names.counteredBy! };
      return part;
    });
}

/** The label of the button that ends a challenge: as it ends, a refutation also recorded saying so (CR8). */
export function endLabel(ending: ChallengeEnd, alsoRecord: boolean): MessageKey {
  switch (ending) {
    case 'fixed':
      return 'challengeResolveFixed';
    case 'refuted':
      return alsoRecord ? 'challengeResolveRefutedRecorded' : 'challengeResolveRefuted';
    case 'recorded':
      return 'challengeResolveRecorded';
  }
}

/** How a resolved finding ended, in words: a challenge by its ending (CR7), with who resolved it when named. */
function resolvedKey(outcome: ChallengeOutcome | undefined, named: boolean): MessageKey {
  switch (outcome) {
    case 'fixed':
      return named ? 'challengeFixedBy' : 'challengeFixedAnonymous';
    case 'refuted':
      return named ? 'challengeRefutedBy' : 'challengeRefutedAnonymous';
    case 'recorded':
      return named ? 'challengeRecordedBy' : 'challengeRecordedAnonymous';
    case 'noLongerApplies':
      return named ? 'reviewConfirmedBy' : 'reviewConfirmedAnonymous';
    default:
      return named ? 'reviewResolvedBy' : 'reviewResolvedAnonymous';
  }
}

/** The proposal previewed, and the relationships it gives other premises that keep their description (#945). */
export interface ProposalDescribed {
  id: string;
  identifiers: readonly string[];
}

/**
 * What the detail of `proposal` says it keeps (#945): the relationships the
 * proposal previewed gives other premises that keep their description, when
 * it is that one and still waits. Of any other nothing is known: it is not
 * made on the case until it is previewed.
 */
export function proposalDescribed(proposal: ReviewProposal, described: ProposalDescribed | null): readonly string[] {
  if (!described || described.id !== proposal.id || proposal.status.status !== 'open') return [];
  return described.identifiers;
}

/** A proposal whole: who made it, what it answers, its changes in words with what they write; what can be done to it is in the bar (RT9). */
function ProposalDetail({
  proposal,
  open,
  language,
  t,
  words,
  asks,
  onShow,
  onFinding,
  findingKnown,
  onProposal,
  proposalKnown,
  answered,
  left,
  onLeave,
  allDecided = false,
  checking = false,
  described = [],
}: {
  proposal: ReviewProposal;
  /** The open findings it answers, and those of them the user leaves open when it is accepted (#1929). */
  answered: readonly ReviewFinding[];
  left: readonly string[];
  onLeave: (finding: string, leave: boolean) => void;
  /** The proposal previewed, if one is. */
  open: string | null;
  /** Whether the proposals being made again on the case say so (RS6). */
  checking?: boolean;
  language: Language;
  t: T;
  words: ReviewWords;
  asks: ReactNode;
  onShow: (node: string) => void;
  onFinding: (id: string) => void;
  findingKnown: (id: string) => boolean;
  onProposal: (id: string) => void;
  proposalKnown: (id: string) => boolean;
  /** No proposal waits any more, which is why no other was opened (#1948). */
  allDecided?: boolean;
  /** Previewed: the relationships it gives other premises that keep their description (#945). */
  described?: readonly string[];
}) {
  const when = (at: number) => new Date(at).toLocaleString(language);
  const status = proposal.status.status;
  const previewing = proposal.id === open;
  const remaking = proposalChecking(proposal, checking) && !previewing;
  const stale = status === 'open' && proposal.state === 'stale' && !previewing && !remaking;
  const lines = proposal.pattern ? [] : proposalLines(proposal, t, words.termName);
  const numbers = lines.map((line) => changeNumbers(line, t));
  return (
    <article className="af-finding" data-testid="review-proposal">
      <h3 tabIndex={-1}>
        {t('proposalShown', { id: proposal.id })}{' '}
        <span className="af-finding-tag">
          {proposalTag(proposal, open, t, checking)}
          {/* Its tag ends "after P1": what that means, behind a (?) (RV7). */}
          {status === 'open' && proposal.after && (
            <HelpTip label={t('proposalBuiltOnAbout', { id: proposal.after })} text={t('proposalBuiltOn', { id: proposal.after })} data-testid="review-proposal-after-tip" />
          )}
        </span>
      </h3>
      {asks}
      {/* The one to decide first, a click away (RT9). */}
      {status === 'open' && proposal.after && proposalKnown(proposal.after) && (
        <p data-testid="review-proposal-built-on">
          {t('proposalBuiltOnRow')}{' '}
          <ReferenceLink mono onClick={() => onProposal(proposal.after ?? '')}>
            {proposal.after}
          </ReferenceLink>
        </p>
      )}
      {proposal.answers.length > 0 && (
        <p data-testid="review-proposal-answers">
          {t(proposal.answers.length === 1 ? 'proposalAnswers' : 'proposalAnswersMany')}{' '}
          {proposal.answers.map((id, index) => (
            <Fragment key={id}>
              {index > 0 && t('listSeparator')}
              {findingKnown(id) ? (
                <ReferenceLink mono onClick={() => onFinding(id)}>
                  {id}
                </ReferenceLink>
              ) : (
                <span className="datum-mono">{id}</span>
              )}
            </Fragment>
          ))}
        </p>
      )}
      {/* What accepting it resolves, seen and chosen before: Accept asks nothing (#1949, #1929). */}
      {status === 'open' && !stale && <ResolveAnswered findings={answered} left={left} t={t} onLeave={onLeave} />}
      <p className="datum-meta">
        {t(madeKey(proposal.by, proposal.client), { reviewer: proposal.by ?? '', client: agentName(proposal.client ?? '', t), time: when(proposal.madeAt) })}
        {proposal.editedAt !== null && <> {t('proposalEdited', { time: when(proposal.editedAt) })}</>}
      </p>
      {/* Why, as whoever proposed it wrote it (AU8). */}
      {proposal.why && (
        <div data-testid="review-proposal-why">
          <h4>{t('proposalWhyHeading')}</h4>
          <blockquote className="af-proposal-quote">{proposal.why}</blockquote>
        </div>
      )}
      {status === 'accepted' && proposal.status.status === 'accepted' && (
        <p data-testid="review-proposal-accepted">
          {acceptedWords(proposal.status, t, language)}
        </p>
      )}
      {proposal.status.status === 'rejected' && (
        <p data-testid="review-proposal-rejected">
          {t(proposal.status.by ? 'proposalRejectedBy' : 'proposalRejectedAnonymous', { reviewer: proposal.status.by ?? '', time: when(proposal.status.at) })}
          {proposal.status.note && (
            <>
              {' '}
              <span className="af-finding-text">{proposal.status.note}</span>
            </>
          )}
        </p>
      )}
      {status !== 'open' && allDecided && <p data-testid="review-proposal-all-decided">{t('proposalAllDecided')}</p>}
      {remaking && (
        <p className="af-checking-note datum-meta" data-testid="review-proposal-checking">
          {t('proposalCheckingText')}
        </p>
      )}
      {stale && (
        <p className="af-finding-stale" data-testid="review-proposal-stale">
          {/* A linked file read otherwise, or with no name from here, is said alone: the case did not change (SF6, SF8). */}
          {staleTag(proposal) === 'proposalStaleTag' && t('proposalStaleText')}
          {proposalHeldWords(proposal, t, words.termName) && (
            <>
              {' '}
              <span data-testid="review-proposal-held">{proposalHeldWords(proposal, t, words.termName)}</span>
            </>
          )}
        </p>
      )}
      {status === 'open' &&
        proposalRenamedWords(proposal, t).map((line, index) => (
          <p key={index} className="datum-meta" data-testid="review-proposal-renamed">
            {line}
          </p>
        ))}
      {/* A relationship it gives other premises keeps its description: said, and why it matters behind a (?) (#945). */}
      {described.length > 0 && (
        <p className="datum-meta" data-testid="review-proposal-described">
          {t(described.length > 1 ? 'proposalDescribedMany' : 'proposalDescribed', { identifiers: described.join(t('listSeparator')) })}{' '}
          <HelpTip label={t('proposalDescribedAbout')} text={t('proposalDescribedText')} data-testid="review-proposal-described-tip" />
        </p>
      )}
      {proposal.pattern ? (
        // A new pattern (T8): what its file says of itself, in place of
        // changes, of which it has none.
        <div data-testid="review-proposal-pattern">
          <h4>{t('proposalPatternHeading')}</h4>
          {/* Its name and intent in their language (#1190); an identifier in its name's place keeps the interface's. */}
          <p lang={proposal.pattern.name !== null ? langOf(proposal.pattern.nameLanguage) : undefined}>{newPatternName(proposal.pattern, proposal.id).text}</p>
          {proposal.pattern.identifier && (
            <p className="datum-meta">
              {newPatternVersion(proposal.pattern, t)}
            </p>
          )}
          {proposal.pattern.intent && (
            <blockquote className="af-proposal-quote" lang={langOf(proposal.pattern.intentLanguage)}>
              {proposal.pattern.intent}
            </blockquote>
          )}
        </div>
      ) : (
        <h4>{t('proposalChangesHeading', { count: proposal.changes.length })}</h4>
      )}
      {proposal.pattern ? null : proposal.changes.length === 0 ? (
        <p className="datum-meta">{t('proposalNoChanges')}</p>
      ) : (
        // Numbered by the changes each line says, as whatever else names one of them counts them; the indent
        // holds the widest of one run, and a longer number is in the line (#1816).
        <ol
          className="af-proposal-changes"
          data-testid="review-proposal-changes"
          style={{ paddingInlineStart: `${Math.max(3, ...numbers.map(({ shown, apart }) => (apart ? 0 : shown.length + 2)))}ch` }}
        >
          {lines.map((line, index) => (
            // No marker of the list's for several changes: its words say them, and `""`, unlike none, keeps it a list in Safari.
            <li key={index} value={line.changes[0]} style={line.changes.length > 1 ? { listStyleType: '""' } : undefined}>
              {line.changes.length > 1 && (
                <>
                  <span className={`af-proposal-number${numbers[index]?.apart ? '' : ' af-proposal-number-before'}`} aria-hidden="true">
                    {numbers[index]?.shown}.{' '}
                  </span>
                  <span className="af-visually-hidden">{t('proposalChangesSaid', { numbers: numbers[index]?.said ?? '' })} </span>
                </>
              )}
              {line.parts.map((part, at) =>
                typeof part === 'string' ? (
                  <span key={at}>{part}</span>
                ) : 'node' in part ? (
                  <ReferenceLink key={at} mono onClick={() => onShow(part.node)}>
                    {part.label}
                  </ReferenceLink>
                ) : (
                  // A text it quotes, a pattern's name, in its language (WCAG 3.1.2, #1190).
                  <span key={at} lang={langOf(part.language)}>
                    {part.text}
                  </span>
                ),
              )}
              {line.quotes.map((quote, at) => (
                <Fragment key={at}>
                  {/* Which text it is, where a name and a statement are both there (#1779). */}
                  {quote.field && <span className="datum-meta af-proposal-field">{quote.field}</span>}
                  <blockquote className="af-proposal-quote" data-testid="review-proposal-quote" lang={langOf(quote.language)}>
                    {quote.text}
                  </blockquote>
                </Fragment>
              ))}
            </li>
          ))}
        </ol>
      )}
    </article>
  );
}

/** What was looked at on one element and found nothing: each check, by whom, and whether the element changed since. */
/**
 * An element of the Checked filter: each filing that counts towards its
 * check (RP2), its marks and its findings, with who filed each and when; a
 * finding that counts by being cited again, with who cited it and when.
 */
function CheckedDetail({
  snapshots,
  marks,
  findings,
  assessments,
  covered,
  cited,
  language,
  t,
  words,
  onShow,
}: {
  snapshots: Review['snapshots'];
  marks: readonly ReviewMark[];
  /** The findings that count towards its check (RP2). */
  findings: readonly ReviewFinding[];
  /** Its guidelines assessed one by one that count (D3). */
  assessments: readonly ReviewAssessment[];
  /** Its passes as the core has them: how many guidelines each has, and whether they were judged on different data (#1834). */
  covered: NodeCoverage | undefined;
  /** The ids of the findings that count by being cited again (MF18). */
  cited: ReadonlySet<string>;
  language: Language;
  t: T;
  words: ReviewWords;
  onShow: (node: string) => void;
}) {
  const passes = covered?.passes ?? [];
  const marked = marks.filter((mark) => !markReplaced(mark, assessments));
  const first = marks[0] ?? findings[0] ?? assessments[0];
  const who = (each: { by: string | null; client: string | null }) => (each.client ? t('reviewAgentTag', { client: agentName(each.client, t) }) : (each.by ?? t('reviewReviewerNone')));
  const notJudged = (pass: string | null) => assessments.some((each) => each.pass === pass && notJudgedNow(each));
  // The passes assessed one guideline at a time, each by the last of its assessments; a pass marked is said by its mark.
  const assessed = [...new Set(assessments.map((each) => each.pass))].flatMap((pass) => {
    if (marked.some((mark) => mark.pass === pass)) return [];
    const these = assessments.filter((each) => each.pass === pass);
    const last = these.reduce((latest, each) => (each.at > latest.at ? each : latest));
    // An open finding is its guideline's assessment too, as the core counts it.
    const guidelines = passes.find((each) => each.pass === pass)?.guidelines;
    return [{ pass, last, who: [...new Set(these.map(who))].join(t('listSeparator')), assessed: guidelines?.filter((each) => each.assessed !== null).length ?? these.filter((each) => each.state.state === 'current').length, total: guidelines?.length ?? these.length, stale: these.some((each) => each.state.state === 'stale') }];
  });
  // A pass's guidelines that could not be judged, under its line; `said`: the line says already that the element changed since.
  const stoppedIn = (pass: string | null, said: boolean) => {
    const these = assessments.filter((each) => each.pass === pass && each.code === 'cannot_judge');
    if (these.length === 0) return null;
    return (
      <ul>
        {these.map((each) => (
          <li key={each.guideline} data-testid="review-checked-not-judged">
            {t('reviewCheckedNotJudgedLine', { guideline: each.guideline })} · <Stopped assessment={each} packages={words.packages ?? []} t={t} />
            {each.state.state === 'stale' && !said && <span className="af-finding-tag"> {t('reviewStaleTag')}</span>}
            {each.reason && <p className="datum-meta">{each.reason}</p>}
          </li>
        ))}
      </ul>
    );
  };
  return (
    <article className="af-finding" data-testid="review-checked">
      <h3 tabIndex={-1}>
        <ReferenceLink onClick={() => onShow(first.node.id)}>{elementName(first.node, language)}</ReferenceLink>
      </h3>
      {covered?.differentData && (
        <p className="datum-meta" data-testid="review-different-data">
          {t('reviewDifferentDataLine')}
          <HelpTip label={t('reviewDifferentDataAbout')} text={t('reviewDifferentDataTip')} data-testid="review-different-data-tip" />
        </p>
      )}
      {snapshots?.map((snapshot, index) => (
        <details key={index} data-testid="review-availability">
          <summary>
            {[
              t('mdPackageAvailability'),
              ...(covered && snapshot.passes.length > 0 ? [snapshot.passes.map((pass) => words.passName(covered.profile, pass)).join(t('listSeparator'))] : snapshots.length > 1 ? [t('reviewNoPassNow')] : []),
              `SCCG ${snapshot.sccgVersion}`,
            ].join(' · ')}
          </summary>
          {snapshot.notPerformed && <p>{t('mdNotPerformed')} · {snapshot.notPerformed}</p>}
          <ul>
            {snapshot.packages.map((item) => (
              <li key={item.id}>
                <span lang="en">{words.packages?.find((p) => p.id === item.id)?.displayName ?? item.id}</span>
                {' · '}{item.state === 'available' ? t('packetAvailable') : item.state === 'partial' ? t('packetPartial')
                  : item.state === 'empty' ? t('packetEmpty') : item.state === 'not_implemented' ? t('packetNotImplemented') : item.state}
                {Object.entries(item.omitted).map(([field, count]) => <span key={field}> ({field} × {count})</span>)}
              </li>
            ))}
          </ul>
        </details>
      ))}
      <ul>
        {marked.map((mark) => (
          <li key={`${mark.profile ?? ''}:${mark.pass ?? ''}`}>
            {t(notJudged(mark.pass) ? 'reviewCheckedElseLine' : 'reviewCheckedLine', {
              check: words.passName(mark.profile, mark.pass),
              who: who(mark),
              time: new Date(mark.at).toLocaleString(language),
            })}
            {mark.state.state === 'stale' && <span className="af-finding-tag"> {t('reviewStaleTag')}</span>}
            {stoppedIn(mark.pass, mark.state.state === 'stale')}
          </li>
        ))}
        {assessed.map((each) => (
          <li key={`assessed:${each.pass ?? ''}`}>
            {t('reviewCheckedAssessedLine', {
              check: words.passName(each.last.profile, each.pass),
              assessed: each.assessed,
              total: each.total,
              who: each.who,
              time: new Date(each.last.at).toLocaleString(language),
            })}
            {each.stale && <span className="af-finding-tag"> {t('reviewStaleTag')}</span>}
            {stoppedIn(each.pass, each.stale)}
          </li>
        ))}
        {findings.map((finding) => {
          // Counted by its citation, or by an agent's word that it no
          // longer applies (#832): when it was said, and by whom.
          const said = cited.has(finding.id) ? (finding.stillApplies ?? finding.noLongerApplies) : null;
          const client = said ? said.client : finding.client;
          const name = said ? said.by : finding.reviewer;
          return (
            <li key={finding.id}>
              {t('reviewCheckedFindingLine', {
                check: words.passName(finding.profile, finding.pass),
                id: finding.id,
                who: client ? t('reviewAgentTag', { client: agentName(client, t) }) : (name ?? t('reviewReviewerNone')),
                time: new Date(said ? said.at : finding.filedAt).toLocaleString(language),
              })}
              {/* Its tags, joined as a row's are. */}
              {(said || staleTagged(finding)) && (
                <span className="af-finding-tag">
                  {' '}
                  {[said ? t(finding.stillApplies ? 'reviewStillAppliesTag' : 'reviewNoLongerAppliesTag') : null, staleTagged(finding) ? t('reviewStaleFiledTag') : null]
                    .filter((tag): tag is string => tag !== null)
                    .join(' · ')}
                </span>
              )}
            </li>
          );
        })}
      </ul>
    </article>
  );
}
