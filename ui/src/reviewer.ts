// The reviewer's name (FI5 of docs/roadmap/milestone-4-findings.md): what a
// finding is filed under, kept per user as the problem filters are (PL8).
// No name is a choice too: a finding then names nobody.

const REVIEWER_KEY = 'assurance-forge.reviewer.v1';

export function loadReviewer(): string {
  try {
    const stored = localStorage.getItem(REVIEWER_KEY);
    return typeof stored === 'string' ? stored : '';
  } catch {
    // No storage: no name.
    return '';
  }
}

export function saveReviewer(name: string): void {
  try {
    if (name.trim() === '') localStorage.removeItem(REVIEWER_KEY);
    else localStorage.setItem(REVIEWER_KEY, name);
  } catch {
    // Not kept: the name holds for this session only.
  }
}
