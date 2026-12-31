// The Review tab's one list (FI9, PP9 as amended): what waits on the user
// first, a proposal that answers a finding under that finding, and what is
// done behind Show done. Kind is a filter, not a place. A derived view of the
// review: nothing here is kept. Challenges (CR10 of the challenge round) are
// a filter too, their done grouped by how each ended.

import type { Review, ReviewFinding, ReviewProposal } from '../core/Core';
import type { MessageKey } from '../i18n/messages';
import { challengeState, CHALLENGE_STATES, DOUBTS, findingOpen, isChallenge, type ChallengeState } from './challenges';
import { touching } from './proposalWords';
import { nodeChecks, notJudgedNow, type NodeChecked } from './reviewRequest';

/** Which items the list shows. */
export type ReviewFilter = 'all' | 'proposals' | 'findings' | 'challenges' | 'agents' | 'checked';

/** How findings are ordered: by element in the argument's order, by guideline, or by kind of doubt (CR10). */
export type ReviewOrder = 'node' | 'guideline' | 'doubt';

/** The deepest a proposal is indented under those it is built on: what DATUM's list draws. */
const DEEPEST = 4;

/**
 * A row of the list: a finding or a proposal, at level 1, or 2 under the
 * finding it answers; under the Proposals filter, one deeper than the
 * proposal it is built on (#1649).
 */
export type QueueItem = { kind: 'finding'; finding: ReviewFinding; level: 1 } | { kind: 'proposal'; proposal: ReviewProposal; level: 1 | 2 | 3 | 4 };

/**
 * A finding waits on the user while open and its node is in the case: a
 * challenge recorded whose counter goal is gone is open again (CR7).
 */
export const findingWaits = (finding: ReviewFinding) => findingOpen(finding) && finding.state.state !== 'orphaned';

/**
 * Whether an agent's word that a finding still applies (MF18) is shown: on an
 * open finding as it was filed. The Review tab and the Markdown export (RR10)
 * both say it under this rule.
 */
export function stillAppliesShown(finding: ReviewFinding): boolean {
  return finding.stillApplies !== null && finding.status.status === 'open' && finding.state.state === 'current';
}

/**
 * Whether an agent's word that a finding no longer applies (#832) is shown,
 * as a live word for the person to act on: on an open finding, stale or not.
 * Resolving keeps the word as what the finding was resolved on, history and
 * not shown; so a recorded challenge whose counter goal is gone, open again
 * (CR7), shows only a word said since it was recorded. The Review tab, its
 * Still applies and the exports follow this rule.
 */
export function noLongerAppliesShown(finding: ReviewFinding): boolean {
  const said = finding.noLongerApplies;
  if (said === null) return false;
  if (finding.status.status === 'open') return true;
  return finding.recordedGone === true && finding.status.status === 'resolved' && said.at > finding.status.at;
}

/**
 * Whether Still applies is offered on a finding (RV5): where its node
 * changed since it was filed, or where an agent's live word says it no
 * longer applies, for the person who disagrees (#832). Never where its node
 * is gone: there is nothing for it to still apply to.
 */
export function stillAppliesOffered(finding: ReviewFinding): boolean {
  return finding.state.state !== 'orphaned' && (finding.state.state === 'stale' || noLongerAppliesShown(finding));
}

/** Whether an agent's live word is of an element that has changed since (#1929): the finding then needs work. */
export function noteOutOfDate(finding: ReviewFinding): boolean {
  return noLongerAppliesShown(finding) && finding.noLongerApplies?.standing === 'outOfDate';
}

/**
 * Whether a finding waits to be confirmed as no longer applying (#1929): an
 * agent's word says so, and the element has not changed since, or it is not
 * known whether it has. Any other that waits needs work.
 */
export const toConfirm = (finding: ReviewFinding) => findingWaits(finding) && noLongerAppliesShown(finding) && !noteOutOfDate(finding);

/** Whether a finding was resolved by confirming an agent's word that it no longer applies (#1929): a challenge too, which ends as fixed. */
export const confirmedNoLonger = (finding: ReviewFinding) =>
  finding.recordedGone !== true && finding.status.status === 'resolved' && (finding.status.confirmed === true || finding.status.outcome === 'noLongerApplies');

/** That it was, as a tag says it: with how many it was confirmed together, where with others. */
export const confirmedTag = (finding: ReviewFinding, t: (key: MessageKey, values?: Record<string, string | number>) => string) => {
  const together = finding.status.status === 'resolved' ? finding.status.together : undefined;
  return together ? t('reviewConfirmedTogetherTag', { count: together }) : t('reviewConfirmedTag');
};

/**
 * Whether a finding is tagged as filed against its element as it was: not
 * while it is to be confirmed, where the change is what the agent's word is
 * likely of, and reads as one made since that word (#1929).
 */
export const staleTagged = (finding: ReviewFinding) => finding.state.state === 'stale' && !toConfirm(finding);

/** The next of the findings to confirm after `from`: down those listed as shown (`listed`, ids), wrapping, as {@link nextProposal}; null for none. */
export function nextToConfirm(listed: readonly string[], from: string, findings: readonly ReviewFinding[]): string | null {
  const at = listed.indexOf(from);
  const onward = [...listed.slice(at + 1), ...listed.slice(0, Math.max(at, 0))];
  return onward.find((id) => id !== from && findings.some((finding) => finding.id === id && toConfirm(finding))) ?? null;
}

/** A proposal waits on the user until accepted or rejected. */
export const proposalWaits = (proposal: ReviewProposal) => proposal.status.status === 'open';

/**
 * The proposal to decide on after `from` (RT9): the next that waits down the
 * list `listed` (proposals' ids as shown), wrapping to its top, passing over
 * one built on another still to be decided, or on one that is gone, as it
 * cannot be accepted. One built on `from` counts as ready: `from` is
 * accepted, or about to be. A stale one is not passed over. Null for none.
 */
export function nextProposal(listed: readonly string[], from: string, proposals: readonly ReviewProposal[]): string | null {
  const at = listed.indexOf(from);
  const onward = [...listed.slice(at + 1), ...listed.slice(0, Math.max(at, 0))];
  const ready = (id: string) => {
    const proposal = proposals.find((each) => each.id === id);
    return proposal !== undefined && id !== from && proposalWaits(proposal) && (proposal.after === null || proposal.after === from);
  };
  return onward.find(ready) ?? null;
}

/**
 * What `id` is accepted with (#1649): every proposal it is built on, the
 * first built on none, then `id`, each built on the one before. Null when
 * it is built on none, or one of them cannot be accepted: decided, gone,
 * stale, or changing nothing. `open` is the one previewed, which its own
 * edits do not make stale.
 */
export function acceptedWith(id: string, proposals: readonly ReviewProposal[], open: string | null): string[] | null {
  const line: string[] = [];
  for (let next: string | null = id; next !== null; ) {
    const proposal = proposals.find((each) => each.id === next);
    if (!proposal || line.includes(proposal.id)) return null;
    if (!proposalWaits(proposal) || (proposal.state !== 'current' && proposal.id !== open) || proposal.pattern !== null || proposal.changes.length === 0) return null;
    line.unshift(proposal.id);
    next = proposal.after;
  }
  return line.length > 1 ? line : null;
}

export interface QueueOptions {
  filter: ReviewFilter;
  /** Resolved findings, those whose element is gone, and accepted or rejected proposals too. */
  showDone: boolean;
  order: ReviewOrder;
  /** The nodes in the argument's order. */
  nodeOrder: readonly string[];
  /** Only what is on this node, or touches it; null for all. */
  only: string | null;
}

/** The list's rows, in the order shown. The `checked` filter has none: it lists marks. */
export function queue(review: Review | null, options: QueueOptions): QueueItem[] {
  if (!review || options.filter === 'checked') return [];
  const { filter, showDone, order, nodeOrder, only } = options;
  const place = new Map(nodeOrder.map((id, index) => [id, index]));
  const filed = new Map(review.findings.map((finding, index) => [finding.id, index]));
  const onNode = only === null ? null : new Set(touching(review.proposals, review.findings, only).map((proposal) => proposal.id));
  const findingShown = (finding: ReviewFinding) =>
    (showDone || findingWaits(finding)) &&
    (filter !== 'agents' || finding.client !== null) &&
    (filter !== 'challenges' || isChallenge(finding)) &&
    (only === null || finding.node.id === only);
  const proposalShown = (proposal: ReviewProposal) =>
    (showDone || proposalWaits(proposal)) &&
    (filter !== 'agents' || proposal.client !== null) &&
    (onNode === null || onNode.has(proposal.id) || touchesDecided(proposal, only, review.findings));
  const at = (finding: ReviewFinding) => place.get(finding.node.id) ?? Number.MAX_SAFE_INTEGER;
  // By kind of doubt, in the order the kinds are offered, a finding with none last; then by element.
  const doubtRank = (finding: ReviewFinding) => (finding.doubt ? DOUBTS.indexOf(finding.doubt) : DOUBTS.length);
  const key = (finding: ReviewFinding): Array<number | string> =>
    order === 'node'
      ? [at(finding), filed.get(finding.id) ?? 0]
      : order === 'doubt'
        ? [doubtRank(finding), at(finding), filed.get(finding.id) ?? 0]
        : [finding.guidelines[0] ?? '', filed.get(finding.id) ?? 0];
  const sorted = (findings: ReviewFinding[]) =>
    [...findings].sort((a, b) => {
      const x = key(a);
      const y = key(b);
      for (let index = 0; index < x.length; index += 1) {
        const [p, q] = [x[index]!, y[index]!];
        if (p === q) continue;
        return typeof p === 'number' && typeof q === 'number' ? p - q : String(p).localeCompare(String(q), 'en', { numeric: true });
      }
      return 0;
    });
  const findings = filter === 'proposals' ? [] : sorted(review.findings.filter(findingShown));
  // A kind of finding asked for lists findings alone.
  const proposals = filter === 'findings' || filter === 'challenges' ? [] : review.proposals.filter(proposalShown);
  // Flat when one kind is asked for; nested under its finding otherwise.
  const nest = filter === 'all' || filter === 'agents';
  // A proposal is under the finding it answers when both wait or both are
  // done, so that what waits stays first; otherwise it stands in its own place.
  const parent = new Map(nest ? findings.map((finding) => [finding.id, finding] as const) : []);
  const under = (proposal: ReviewProposal) => {
    // Of several it answers, the first that is so: it is one row, not one under each (#1929).
    // Nor is one that waits under a finding only to be confirmed: it is work left.
    return proposal.answers.map((id) => parent.get(id)).find((finding) => finding !== undefined && findingWaits(finding) === proposalWaits(proposal) && !toConfirm(finding));
  };
  const rows: QueueItem[] = [];
  const loose = proposals.filter((proposal) => under(proposal) === undefined);
  const add = (finding: ReviewFinding) => {
    rows.push({ kind: 'finding', finding, level: 1 });
    for (const proposal of proposals) if (under(proposal) === finding) rows.push({ kind: 'proposal', proposal, level: 2 });
  };
  // Proposals alone: each followed by those built on it, so that down the
  // list each can be accepted after those above it (#1649). Under one that
  // waits as it does; built on one not listed, it stands in its own place.
  if (filter === 'proposals') {
    const parentOf = (proposal: ReviewProposal) => proposals.find((each) => each.id === proposal.after && proposalWaits(each) && proposalWaits(proposal));
    const place = (proposal: ReviewProposal, depth: number) => {
      rows.push({ kind: 'proposal', proposal, level: Math.min(depth, DEEPEST) as 1 | 2 | 3 | 4 });
      for (const each of proposals) if (parentOf(each) === proposal) place(each, depth + 1);
    };
    const first = proposals.filter((each) => parentOf(each) === undefined);
    for (const proposal of [...first.filter(proposalWaits), ...first.filter((each) => !proposalWaits(each))]) place(proposal, 1);
    return rows;
  }
  // What waits first: proposals that answer no finding shown, then findings, those only to be confirmed last.
  for (const proposal of loose.filter(proposalWaits)) rows.push({ kind: 'proposal', proposal, level: 1 });
  for (const finding of findings.filter((each) => findingWaits(each) && !toConfirm(each))) add(finding);
  for (const finding of findings.filter(toConfirm)) add(finding);
  // Done: resolved or gone, then those their agent withdrew, together (#997).
  const withdrawn = (finding: ReviewFinding) => finding.status.status === 'withdrawn';
  for (const finding of findings.filter((each) => !findingWaits(each) && !withdrawn(each))) add(finding);
  for (const finding of findings.filter(withdrawn)) add(finding);
  for (const proposal of loose.filter((each) => !proposalWaits(each))) rows.push({ kind: 'proposal', proposal, level: 1 });
  return rows;
}

/** What a group of the list asks of the user (#1929): a proposal to decide, a finding that needs work, one to confirm, or nothing. */
export type WaitingGroupKind = 'proposals' | 'work' | 'confirm' | 'done';

/**
 * The rows by what they ask of the user (#1929), in the list's order; null
 * when none is to be confirmed, where every finding needs work and the list
 * is as it was. A proposal under its finding is of its finding's group.
 */
export function waitingGroups(rows: readonly QueueItem[]): Array<{ kind: WaitingGroupKind; rows: QueueItem[] }> | null {
  if (!rows.some((row) => row.kind === 'finding' && toConfirm(row.finding))) return null;
  const groups: Array<{ kind: WaitingGroupKind; rows: QueueItem[] }> = (['proposals', 'work', 'confirm', 'done'] as const).map((kind) => ({ kind, rows: [] }));
  let last: WaitingGroupKind = 'proposals';
  for (const row of rows) {
    if (row.kind === 'finding') last = !findingWaits(row.finding) ? 'done' : toConfirm(row.finding) ? 'confirm' : 'work';
    else if (row.level === 1) last = proposalWaits(row.proposal) ? 'proposals' : 'done';
    groups.find((group) => group.kind === last)?.rows.push(row);
  }
  return groups.filter((group) => group.rows.length > 0);
}

/** A group of the By-element order (#1031): the element its rows are about, by SACM id, or null for proposals that name no element drawn. */
export interface ElementGroup {
  node: string | null;
  rows: QueueItem[];
}

/**
 * The rows of the By-element order under their elements (#1031): a finding
 * under its element; a proposal under the element of the finding it
 * answers, of `findings`, whether it stands under that finding or not; any
 * other under the first element it names that is drawn (`proposalNode`). One
 * indented stays under the element of the row it is indented under.
 * The groups come in the order of their first rows, so what waits stays
 * first and the argument's order holds among them; within a group, the rows
 * keep the list's order.
 */
export function elementGroups(rows: readonly QueueItem[], proposalNode: (proposal: ReviewProposal) => string | null, findings: readonly ReviewFinding[]): ElementGroup[] {
  const groups = new Map<string | null, QueueItem[]>();
  let last: string | null = null;
  const answered = (proposal: ReviewProposal) => {
    const known = proposal.answers.map((id) => findings.find((each) => each.id === id));
    return known.find((finding) => finding !== undefined && finding.state.state !== 'orphaned')?.node.id ?? null;
  };
  for (const row of rows) {
    const node: string | null = row.kind === 'finding' ? row.finding.node.id : row.level > 1 ? last : (answered(row.proposal) ?? proposalNode(row.proposal));
    if (row.level === 1) last = node;
    const group = groups.get(node);
    if (group) group.push(row);
    else groups.set(node, [row]);
  }
  return [...groups.entries()].map(([node, each]) => ({ node, rows: each }));
}

/** A decided proposal touches the node as `touching` says an open one does: it names it, or answers one of its findings. */
function touchesDecided(proposal: ReviewProposal, node: string | null, findings: readonly ReviewFinding[]): boolean {
  if (node === null || proposalWaits(proposal)) return false;
  if (proposal.changes.some((change) => change.elements.some((element) => element.id === node))) return true;
  return findings.some((finding) => proposal.answers.includes(finding.id) && finding.node.id === node);
}

/** How many of each kind wait on the user, for the filters' labels: on the node `only` alone when given, as the list shows them. */
export function waitingCounts(review: Review | null, only: string | null = null): Record<Exclude<ReviewFilter, 'checked'>, number> {
  const count = (filter: ReviewFilter) => queue(review, { filter, showDone: false, order: 'node', nodeOrder: [], only }).length;
  return { all: count('all'), findings: count('findings'), challenges: count('challenges'), proposals: count('proposals'), agents: count('agents') };
}

/** A group of the Challenges filter with Show done (CR10): where its challenges stand, and its rows. */
export interface ChallengeGroup {
  /** Where they stand; `confirm` for those open that wait to be confirmed as no longer applying (#1929), `gone` for those open whose element is no longer in the case (FI4). */
  state: ChallengeState | 'confirm' | 'gone';
  rows: QueueItem[];
}

/**
 * The Challenges filter's rows with Show done, grouped by where each stands
 * (CR10): open, fixed, refuted and recorded, each listed with its count even
 * when none; those to confirm, those open whose element is gone, and
 * withdrawn, only when one is. In the list's order within each.
 */
export function challengeGroups(rows: readonly QueueItem[]): ChallengeGroup[] {
  const groups: ChallengeGroup[] = CHALLENGE_STATES.flatMap((state): ChallengeGroup['state'][] => (state === 'open' ? [state, 'confirm'] : state === 'withdrawn' ? [state, 'gone'] : [state])).map((state) => ({ state, rows: [] }));
  for (const row of rows) {
    if (row.kind !== 'finding') continue;
    // Open with its element gone, it waits on no one (FI4): a group of its own.
    const ended = challengeState(row.finding);
    const state = ended !== 'open' ? ended : row.finding.state.state === 'orphaned' ? 'gone' : toConfirm(row.finding) ? 'confirm' : 'open';
    groups.find((group) => group.state === state)?.rows.push(row);
  }
  return groups.filter((group) => (group.state !== 'confirm' && group.state !== 'withdrawn' && group.state !== 'gone') || group.rows.length > 0);
}

/** How many items Show done would add. */
export function doneCount(review: Review | null): number {
  return (review?.findings.filter((each) => !findingWaits(each)).length ?? 0) + (review?.proposals.filter((each) => !proposalWaits(each)).length ?? 0);
}

/** How far the review has got: of the elements, how many were checked, and what came of it. */
export interface Coverage {
  /** The elements of the argument a review can check (#1490). */
  elements: number;
  /**
   * Those checked (`nodeChecks`, RP2): every pass of the node's profile now
   * filed since it was last asked for in a request, or since the review
   * began. Null while the catalogue is being read and an element's passes
   * wait on it, so the count cannot be said yet; once it is read, or could
   * not be, an element whose passes are still not known is left out.
   */
  checked: number | null;
  /** Each element with a filing that counts towards its check, by id, with its check. */
  nodes: ReadonlyMap<string, NodeChecked>;
  /** Those with a finding open. */
  withFindings: number;
  /**
   * Those of `nodes` with a mark or an open finding that counts towards its
   * check and was made before the element last changed (`changedSince`).
   */
  changedSince: number;
  /** Those of `nodes` with a guideline that could not be judged. */
  notJudged: number;
}

/** Whether what counts towards a node's check holds a mark, an assessment or an open finding made before the node last changed. */
export function changedSince(node: Pick<NodeChecked, 'marks' | 'findings' | 'assessments'>): boolean {
  return [...node.marks, ...node.assessments].some((mark) => mark.state.state === 'stale') || node.findings.some((finding) => findingOpen(finding) && finding.state.state === 'stale');
}

/**
 * How far the review has got, by the rule the request strip counts by
 * (`nodeChecks`). `passesOf` gives a profile's passes from the SCCG
 * catalogue, for a node the active request does not hold; null when it
 * does not have them. `reviewable`: the elements a review can check, each
 * once. `loading`: the catalogue is still being read.
 */
export function coverage(
  review: Review | null,
  reviewable: readonly string[],
  passesOf: (profile: string) => readonly string[] | null,
  loading = false,
): Coverage {
  const inCase = new Set(reviewable);
  const findings = review?.findings.filter((finding) => inCase.has(finding.node.id) && finding.state.state !== 'orphaned') ?? [];
  const nodes = new Map([...nodeChecks(review, passesOf).entries()].filter(([node]) => inCase.has(node)));
  const checks = [...nodes.values()].map((node) => node.check);
  const withFindings = new Set(findings.filter(findingOpen).map((finding) => finding.node.id));
  return {
    elements: reviewable.length,
    checked: loading && checks.includes('unknown') ? null : checks.filter((check) => check === 'checked').length,
    nodes,
    withFindings: withFindings.size,
    changedSince: [...nodes.values()].filter(changedSince).length,
    notJudged: [...nodes.values()].filter((node) => node.assessments.some(notJudgedNow)).length,
  };
}

/**
 * The Checked filter's list: the elements `coverage` holds (those checked,
 * those being checked, and those whose passes are not known yet), each with
 * what counts towards its check, in the argument's order; `only`, one.
 */
export function checkedByNode(covered: Coverage, nodeOrder: readonly string[], only: string | null): Array<{ node: string } & NodeChecked> {
  const listed = new Set<string>();
  return nodeOrder
    .filter((node) => covered.nodes.has(node) && (only === null || node === only) && !listed.has(node) && listed.add(node))
    .map((node) => ({ node, ...covered.nodes.get(node)! }));
}
