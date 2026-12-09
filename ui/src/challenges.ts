// Challenges in the interface (the challenge round, CR4, CR7, CR10 of
// docs/roadmap/challenge-round.md): a finding that says its kind of doubt,
// and how it ended. A derived view of the review: nothing here is kept.

import type { Doubt, ReviewFinding } from './core/Core';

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
  return finding.status.status === 'resolved' ? (finding.status.outcome ?? 'fixed') : 'open';
}
