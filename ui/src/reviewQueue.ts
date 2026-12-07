// The Review tab's one list (FI9, PP9 as amended): what waits on the user
// first, a proposal that answers a finding under that finding, and what is
// done behind Show done. Kind is a filter, not a place. A derived view of the
// review: nothing here is kept.

import type { Review, ReviewFinding, ReviewMark, ReviewProposal } from './core/Core';
import { touching } from './proposalWords';
import { allPassesFiled } from './reviewRequest';

/** Which items the list shows. */
export type ReviewFilter = 'all' | 'proposals' | 'findings' | 'agents' | 'checked';

/** How findings are ordered: by element in the argument's order, or by guideline. */
export type ReviewOrder = 'node' | 'guideline';

/** A row of the list: a finding or a proposal, at level 1, or 2 under the finding it answers. */
export type QueueItem = { kind: 'finding'; finding: ReviewFinding; level: 1 } | { kind: 'proposal'; proposal: ReviewProposal; level: 1 | 2 };

/** A finding waits on the user while open and its node is in the case. */
export const findingWaits = (finding: ReviewFinding) => finding.status.status === 'open' && finding.state.state !== 'orphaned';

/**
 * Whether an agent's word that a finding still applies (MF18) is shown: on an
 * open finding as it was filed. The Review tab and the Markdown export (RR10)
 * both say it under this rule.
 */
export function stillAppliesShown(finding: ReviewFinding): boolean {
  return finding.stillApplies !== null && finding.status.status === 'open' && finding.state.state === 'current';
}

/** A proposal waits on the user until accepted or rejected. */
export const proposalWaits = (proposal: ReviewProposal) => proposal.status.status === 'open';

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
    (showDone || findingWaits(finding)) && (filter !== 'agents' || finding.client !== null) && (only === null || finding.node.id === only);
  const proposalShown = (proposal: ReviewProposal) =>
    (showDone || proposalWaits(proposal)) &&
    (filter !== 'agents' || proposal.client !== null) &&
    (onNode === null || onNode.has(proposal.id) || touchesDecided(proposal, only, review.findings));
  const key = (finding: ReviewFinding): [number | string, number] =>
    order === 'node' ? [place.get(finding.node.id) ?? Number.MAX_SAFE_INTEGER, filed.get(finding.id) ?? 0] : [finding.guidelines[0] ?? '', filed.get(finding.id) ?? 0];
  const sorted = (findings: ReviewFinding[]) =>
    [...findings].sort((a, b) => {
      const [x, i] = key(a);
      const [y, j] = key(b);
      if (x !== y) return typeof x === 'number' && typeof y === 'number' ? x - y : String(x).localeCompare(String(y), 'en', { numeric: true });
      return i - j;
    });
  const findings = filter === 'proposals' ? [] : sorted(review.findings.filter(findingShown));
  const proposals = filter === 'findings' ? [] : review.proposals.filter(proposalShown);
  // Flat when one kind is asked for; nested under its finding otherwise.
  const nest = filter === 'all' || filter === 'agents';
  // A proposal is under the finding it answers when both wait or both are
  // done, so that what waits stays first; otherwise it stands in its own place.
  const parent = new Map(nest ? findings.map((finding) => [finding.id, finding] as const) : []);
  const under = (proposal: ReviewProposal) => {
    const finding = proposal.answers === null ? undefined : parent.get(proposal.answers);
    return finding !== undefined && findingWaits(finding) === proposalWaits(proposal) ? finding : undefined;
  };
  const rows: QueueItem[] = [];
  const loose = proposals.filter((proposal) => under(proposal) === undefined);
  const add = (finding: ReviewFinding) => {
    rows.push({ kind: 'finding', finding, level: 1 });
    for (const proposal of proposals) if (under(proposal) === finding) rows.push({ kind: 'proposal', proposal, level: 2 });
  };
  // What waits first: proposals that answer no finding shown, then findings.
  for (const proposal of loose.filter(proposalWaits)) rows.push({ kind: 'proposal', proposal, level: 1 });
  for (const finding of findings.filter(findingWaits)) add(finding);
  for (const finding of findings.filter((each) => !findingWaits(each))) add(finding);
  for (const proposal of loose.filter((each) => !proposalWaits(each))) rows.push({ kind: 'proposal', proposal, level: 1 });
  return rows;
}

/** A decided proposal touches the node as `touching` says an open one does: it names it, or answers one of its findings. */
function touchesDecided(proposal: ReviewProposal, node: string | null, findings: readonly ReviewFinding[]): boolean {
  if (node === null || proposalWaits(proposal)) return false;
  if (proposal.changes.some((change) => change.elements.some((element) => element.id === node))) return true;
  return proposal.answers !== null && findings.some((finding) => finding.id === proposal.answers && finding.node.id === node);
}

/** How many of each kind wait on the user, for the filters' labels: on the node `only` alone when given, as the list shows them. */
export function waitingCounts(review: Review | null, only: string | null = null): Record<Exclude<ReviewFilter, 'checked'>, number> {
  const count = (filter: ReviewFilter) => queue(review, { filter, showDone: false, order: 'node', nodeOrder: [], only }).length;
  return { all: count('all'), findings: count('findings'), proposals: count('proposals'), agents: count('agents') };
}

/** How many items Show done would add. */
export function doneCount(review: Review | null): number {
  return (review?.findings.filter((each) => !findingWaits(each)).length ?? 0) + (review?.proposals.filter((each) => !proposalWaits(each)).length ?? 0);
}

/** How far the review has got: of the elements, how many were looked at, and what came of it. */
export interface Coverage {
  /** The elements of the argument. */
  elements: number;
  /**
   * Those checked as the request strip counts them (RP2): every pass of the
   * node's profile has a finding or is marked as having found nothing; a
   * profile with no passes, either. Over the whole review, not one request.
   */
  checked: number;
  /** Which those are, by id. */
  checkedNodes: ReadonlySet<string>;
  /** Those with a finding open. */
  withFindings: number;
  /** Those with a mark or an open finding made before the element last changed. */
  changedSince: number;
}

/**
 * How far the review has got. A profile's passes are those the core gives
 * with the active request (`requestNodes`), as the request strip counts by,
 * else `passesOf`'s, from the SCCG catalogue; null while neither is known,
 * and a node of that profile is then not counted as checked, as the strip
 * does not count a node before the core has said its passes. A node's
 * profile is its role's now, as the core says it with each finding and mark.
 */
export function coverage(review: Review | null, nodeOrder: readonly string[], passesOf: (profile: string) => readonly string[] | null): Coverage {
  const inCase = new Set(nodeOrder);
  const marks = review?.marks.filter((mark) => inCase.has(mark.node.id)) ?? [];
  const findings = review?.findings.filter((finding) => inCase.has(finding.node.id) && finding.state.state !== 'orphaned') ?? [];
  // The passes filed on each node, and its profile: a node with none is not reviewed.
  const filedOn = new Map<string, { profile: string | null; passes: Set<string | null> }>();
  for (const filing of [...marks, ...findings]) {
    const node = filedOn.get(filing.node.id) ?? { profile: null, passes: new Set<string | null>() };
    node.profile ??= filing.profile;
    node.passes.add(filing.pass);
    filedOn.set(filing.node.id, node);
  }
  const known = new Map((review?.requestNodes ?? []).flatMap((node) => (node.profile === null ? [] : [[node.profile, node.passes] as const])));
  const checked = new Set(
    [...filedOn.entries()]
      .filter(([, { profile, passes }]) => {
        const of = profile === null ? null : (known.get(profile) ?? passesOf(profile));
        return of !== null && allPassesFiled(of, passes);
      })
      .map(([node]) => node),
  );
  const withFindings = new Set(findings.filter((finding) => finding.status.status === 'open').map((finding) => finding.node.id));
  const changedSince = new Set([
    ...marks.filter((mark) => mark.state.state === 'stale').map((mark) => mark.node.id),
    ...findings.filter((finding) => finding.status.status === 'open' && finding.state.state === 'stale').map((finding) => finding.node.id),
  ]);
  return { elements: nodeOrder.length, checked: checked.size, checkedNodes: checked, withFindings: withFindings.size, changedSince: changedSince.size };
}

/** The marks by element, in the argument's order: the Checked filter's list. */
export function marksByNode(review: Review | null, nodeOrder: readonly string[], only: string | null): Array<{ node: string; marks: ReviewMark[] }> {
  const byNode = new Map<string, ReviewMark[]>();
  const inCase = new Set(nodeOrder);
  for (const mark of review?.marks ?? []) {
    // As `coverage` counts them: an element no longer in the case is not listed.
    if (!inCase.has(mark.node.id) || (only !== null && mark.node.id !== only)) continue;
    byNode.set(mark.node.id, [...(byNode.get(mark.node.id) ?? []), mark]);
  }
  const place = new Map(nodeOrder.map((id, index) => [id, index]));
  return [...byNode.entries()]
    .sort(([a], [b]) => (place.get(a) ?? Number.MAX_SAFE_INTEGER) - (place.get(b) ?? Number.MAX_SAFE_INTEGER))
    .map(([node, marks]) => ({ node, marks }));
}
