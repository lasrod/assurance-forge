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
  client: null,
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

  it('names the agents apart from the people, and says which findings an agent filed (MF8)', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: { ...review, findings: [finding('F1', 'g1', { client: 'claude-code' }), finding('F2', 'g2')] },
      order: ['g1', 'g2'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      changeWords: () => '',
      t: t as never,
    });
    expect(text).toContain('mdReviewers(names=Ana)  \nmdAgents(names=claude-code)\n');
    expect(text).toContain('  - mdFiledByAgent(client=claude-code)');
    expect(text.split('mdFiledByAgent').length).toBe(2);
  });

  it('lists marks by their own profile, stale ones marked, orphaned ones last; a proposal started and unchanged is left out', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: {
        ...review,
        findings: [],
        open: 'P1',
        proposals: [
          { id: 'P1', answers: null, changes: [], by: null, client: null, madeAt: 0, editedAt: null, status: { status: 'open' }, state: 'current' },
        ],
        marks: [
          { node: { id: 'g1', identifier: 'G1', kind: 'goal' }, pass: 'wording', by: 'Bo', client: null, at: 0, sccgVersion: '0.11.0', state: { state: 'stale', changes: [] }, profile: 'claim_review' },
          { node: { id: 'gone', identifier: 'G9', kind: null }, pass: 'wording', by: null, client: null, at: 0, sccgVersion: '0.11.0', state: { state: 'orphaned' }, profile: null },
        ],
      },
      order: ['g1'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (profile, pass) => `${profile}:${pass}`,
      changeWords: () => '',
      t: t as never,
    });
    expect(text).toContain('mdNothingFound(pass=claim_review:wording) (mdStale)');
    expect(text).toContain('## mdOrphaned');
    expect(text).toContain('— G9');
    expect(text).not.toContain('**P1**');
  });

  it('escapes the ids a report brings, which a hand-edited report may give', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: { ...review, findings: [finding('F*1', 'g1')] },
      order: ['g1'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? '',
      changeWords: () => '',
      t: t as never,
    });
    expect(text).toContain('**F\\*1**');
  });
});
