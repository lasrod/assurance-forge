import { describe, expect, it } from 'vitest';
import type { Review, ReviewFinding } from './core/Core';
import { filedKey, madeKey } from './ReviewPanel';
import { queue } from './reviewQueue';

const finding = (id: string, node: string, guideline: string, extra: Partial<ReviewFinding> = {}): ReviewFinding => ({
  id,
  node: { id: node, identifier: node, kind: 'goal' },
  guidelines: [guideline],
  pass: null,
  problem: 'p',
  repair: null,
  reviewer: null,
  client: null,
  filedAt: 0,
  editedAt: null,
  sccgVersion: '0.11.0',
  filedAgainst: { role: 'claim', identifier: node, statement: [] },
  profile: 'claim_review',
  status: { status: 'open' },
  state: { state: 'current' },
  ...extra,
});

describe('the Review tab’s order (FI9)', () => {
  const all = [
    finding('F1', 'G3', 'CL.10'),
    finding('F2', 'G2', 'CL.2'),
    finding('F3', 'G3', 'CL.1', { status: { status: 'resolved', at: 1, by: null, note: null } }),
    finding('F4', 'G9', 'AR.1', { state: { state: 'orphaned' } }),
  ];
  const nodes = ['G1', 'G2', 'G3'];

  const review = { revision: 1, sccgVersion: '0.11.0', findings: all, proposals: [], open: null, marks: [] } as Review;
  const ids = (showDone: boolean, order: 'node' | 'guideline') =>
    queue(review, { filter: 'findings', showDone, order, nodeOrder: nodes, only: null }).map((row) => (row.kind === 'finding' ? row.finding : null));

  it('orders by element in the argument’s order, then as filed; what is done after, when shown', () => {
    expect(ids(false, 'node').map((each) => each?.id)).toEqual(['F2', 'F1']);
    expect(ids(true, 'node').map((each) => each?.id)).toEqual(['F2', 'F1', 'F3', 'F4']);
  });

  it('orders by guideline, numbers as numbers, what waits first', () => {
    expect(ids(true, 'guideline').map((each) => each?.guidelines[0])).toEqual(['CL.2', 'CL.10', 'AR.1', 'CL.1']);
  });
});

describe('who filed a finding or made a proposal (MF8, RA3)', () => {
  it('names the agent that filed it, beside the reviewer when there is one', () => {
    expect(filedKey(null, 'claude-code')).toBe('reviewFiledByAgent');
    expect(filedKey('Ana', 'claude-code')).toBe('reviewFiledByAgentFor');
    expect(filedKey('Ana', null)).toBe('reviewFiledBy');
    expect(filedKey(null, null)).toBe('reviewFiledAnonymous');
    expect(madeKey(null, 'claude-code')).toBe('proposalMadeByAgent');
    expect(madeKey('Ana', 'claude-code')).toBe('proposalMadeByAgentFor');
    expect(madeKey('Ana', null)).toBe('proposalMadeBy');
    expect(madeKey(null, null)).toBe('proposalMadeAnonymous');
  });
});
