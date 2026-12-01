import { describe, expect, it } from 'vitest';
import type { Review, ReviewFinding } from './core/Core';
import { reviewMarkdown } from './reviewMarkdown';

const t = (key: string, values: Record<string, string | number> = {}) =>
  `${key}${Object.keys(values).length ? `(${Object.entries(values).map(([k, v]) => `${k}=${v}`).join(',')})` : ''}`;

const finding = (id: string, node: string, more: Partial<ReviewFinding> = {}): ReviewFinding => ({
  id,
  node: { id: node, identifier: node.toUpperCase(), kind: 'goal' },
  guidelines: ['CL.1'],
  pass: 'wording',
  problem: 'Vague *claim*.',
  repair: null,
  reviewer: 'Ana',
  filedAt: 0,
  editedAt: null,
  sccgVersion: '0.11.0',
  filedAgainst: { role: 'claim', identifier: node.toUpperCase(), statement: [] },
  profile: 'claim_review',
  status: { status: 'open' },
  state: { state: 'current' },
  ...more,
});

const review: Review = {
  revision: 3,
  sccgVersion: '0.11.0',
  findings: [
    finding('F2', 'g2'),
    finding('F1', 'g1', { repair: 'Say which.', status: { status: 'resolved', at: 1, by: 'Bo', note: null } }),
    finding('F3', 'gone', { state: { state: 'orphaned' } }),
  ],
  proposals: [],
  open: null,
  marks: [],
};

describe('reviewMarkdown', () => {
  it('lists findings by node in the argument order, escapes the reviewer’s text, and puts orphaned ones last', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review,
      order: ['g1', 'g2'],
      nodeText: (id) => (id === 'g1' ? 'The brake is safe' : null),
      guidelineTitle: (id) => (id === 'CL.1' ? 'Atomic claim' : null),
      passName: (_, pass) => pass ?? 'all',
      changeWords: () => '',
      t: t as never,
    });
    expect(text.indexOf('## G1: The brake is safe')).toBeLessThan(text.indexOf('## G2'));
    expect(text).toContain('Vague \\*claim\\*.');
    expect(text).toContain('**F1** (mdResolved, wording): CL.1 Atomic claim');
    expect(text).toContain('mdReviewers(names=Ana, Bo)');
    expect(text.indexOf('## mdOrphaned')).toBeGreaterThan(text.indexOf('## G2'));
    expect(text.endsWith('\n')).toBe(true);
  });
});
