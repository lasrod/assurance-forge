// The reviewer's name (FI5 of docs/architecture/review-findings.md): what a
// finding is filed under, kept per user as the problem filters are (PL8). It
// is required (#1925): none is kept as none, for the user to be asked, and
// never written over with an empty one.

import type { Review } from '../core/Core';

const REVIEWER_KEY = 'assurance-forge.reviewer.v1';

/** The name kept; null for none, or for one of nothing but spaces. */
export function loadReviewer(): string | null {
  try {
    return localStorage.getItem(REVIEWER_KEY)?.trim() || null;
  } catch {
    // No storage: no name.
    return null;
  }
}

export function saveReviewer(name: string): void {
  try {
    localStorage.setItem(REVIEWER_KEY, name);
  } catch {
    // Not kept: the name holds for this session only.
  }
}

/** Who reviewed, by the names `review` holds, in order: not its agents, which are named apart (RA3, MF8). */
export function reviewersOf(review: Pick<Review, 'findings' | 'marks' | 'assessments' | 'requests' | 'decisions' | 'proposals'>): string[] {
  const names = new Set<string>();
  const add = (name: string | null | undefined) => {
    if (name) names.add(name);
  };
  for (const finding of review.findings) {
    add(finding.reviewer);
    if (finding.status.status === 'resolved') add(finding.status.by);
    // Who said it still applies (MF18) reviewed it, as the JSON report keeps; and who said it no longer does (#832).
    add(finding.stillApplies?.by);
    add(finding.noLongerApplies?.by);
  }
  for (const mark of [...review.marks, ...(review.assessments ?? [])]) add(mark.by);
  for (const request of review.requests) add(request.by);
  for (const { decision } of review.decisions ?? []) add(decision.by);
  for (const proposal of review.proposals) {
    add(proposal.by);
    if (proposal.status.status !== 'open') add(proposal.status.by);
  }
  return [...names].sort();
}
