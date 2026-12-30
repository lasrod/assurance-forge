// Challenges in the interface (the challenge round, CR4, CR7, CR10 of
// docs/roadmap/challenge-round.md): a finding that says its kind of doubt,
// and how it ended. A derived view of the review: nothing here is kept.

import type { ChallengeOutcome, Doubt, ReviewFinding } from '../core/Core';

/** How a challenge ends (CR7): never as confirmed no longer to apply, which is recorded as fixed (#1929). */
export type ChallengeEnd = Exclude<ChallengeOutcome, 'noLongerApplies'>;

/** The three kinds of doubt, in the order they are offered and the View menu orders by (CR4). */
export const DOUBTS: readonly Doubt[] = ['rebutting', 'undercutting', 'undermining'];

/** A finding with a kind of doubt is a challenge (CR4). */
export const isChallenge = (finding: ReviewFinding): boolean => finding.doubt !== undefined;

/**
 * Whether a finding is open as the user sees it: open, or recorded in the
 * case with its counter goal no longer there, which the core works out at
 * each revision (CR7, `recordedGone`).
 */
export const findingOpen = (finding: ReviewFinding): boolean => finding.status.status === 'open' || finding.recordedGone === true;

/** Where a challenge stands (CR10): open, one of its three endings, or withdrawn by its agent. */
export type ChallengeState = 'open' | 'fixed' | 'refuted' | 'recorded' | 'withdrawn';

/** The groups Show done lists challenges in, in their order (CR10). */
export const CHALLENGE_STATES: readonly ChallengeState[] = ['open', 'fixed', 'refuted', 'recorded', 'withdrawn'];

/**
 * Where the challenge `finding` stands. A challenge is resolved only with
 * an ending (AF-REVIEW-050); one without is counted fixed.
 */
export function challengeState(finding: ReviewFinding): ChallengeState {
  if (findingOpen(finding)) return 'open';
  if (finding.status.status === 'withdrawn') return 'withdrawn';
  if (finding.status.status !== 'resolved') return 'open';
  const outcome = finding.status.outcome ?? 'fixed';
  return outcome === 'noLongerApplies' ? 'fixed' : outcome;
}

/** A node as the core reads its role: its kind, and whether it is an away element. */
interface RoledNode {
  id: string;
  kind: string;
  away?: unknown;
}

/**
 * The SCCG role of `node` as the core reads it (`af_sccg::role`): a Goal a
 * challenge line leaves is a challenge, its counter goal; an away node, or
 * a kind no profile reviews, has none.
 */
export function sccgRole(node: RoledNode, edges: readonly { from: string; kind: string }[]): string | null {
  if (node.away) return null;
  switch (node.kind) {
    case 'goal':
      return edges.some((edge) => edge.from === node.id && edge.kind === 'challenge') ? 'challenge' : 'claim';
    case 'strategy':
      return 'strategy';
    case 'solution':
      return 'evidence';
    case 'context':
    case 'assumption':
    case 'justification':
      return node.kind;
    default:
      return null;
  }
}

/**
 * Whether an agent is asked to challenge `node` (CR6, #1024): the profile
 * of its role has SU.1, as the core gives the catalogue: SCCG 0.12.0's
 * profiles of an assumption, a justification and a context among them. A
 * counter goal's has not: the core would refuse it (AF-REVIEW-048).
 */
export function challengeable(
  node: RoledNode,
  edges: readonly { from: string; kind: string }[],
  profiles: readonly { roles: readonly string[]; guidelineIds: readonly string[] }[] | null,
): boolean {
  const role = sccgRole(node, edges);
  return role !== null && (profiles ?? []).some((profile) => profile.roles.includes(role) && profile.guidelineIds.includes('SU.1'));
}
