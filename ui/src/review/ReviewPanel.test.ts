import { describe, expect, it } from 'vitest';
import type { Review, ReviewFinding, ReviewProposal } from '../core/Core';
import { diagramFor, endLabel, filedKey, refutationParts, findingTag, madeKey, noLongerAppliesKey, proposalChecking, proposalDescribed, proposalOffers, proposalTag, stillAppliesKey } from './ReviewPanel';
import { noLongerAppliesShown, queue, stillAppliesOffered, stillAppliesShown } from './reviewQueue';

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
  amended: [],
  stillApplies: null,
  noLongerApplies: null,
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

  const review = { revision: 1, sccgVersion: '0.11.0', findings: all, proposals: [], open: null, marks: [], requests: [], requestNodes: [], nextRequest: 'R1' } as Review;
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

describe('a finding a later review said still applies (MF18)', () => {
  const t = (key: string) => key;
  const said = { at: 1, by: null, client: 'claude-code' };
  it('names who said it, as who filed it is named', () => {
    expect(stillAppliesKey(null, 'claude-code')).toBe('reviewStillAppliesByAgent');
    expect(stillAppliesKey('Ana', 'claude-code')).toBe('reviewStillAppliesByAgentFor');
    expect(stillAppliesKey('Ana', null)).toBe('reviewStillAppliesBy');
    expect(stillAppliesKey(null, null)).toBe('reviewStillAppliesAnonymous');
  });
  it('is tagged while open and as filed, and not once resolved or changed', () => {
    expect(findingTag(finding('F1', 'G3', 'CL.1'), t as never)).toBeNull();
    expect(findingTag(finding('F1', 'G3', 'CL.1', { stillApplies: said }), t as never)).toBe('reviewStillAppliesTag');
    const resolved = { status: 'resolved', at: 2, by: null, note: null } as const;
    expect(findingTag(finding('F1', 'G3', 'CL.1', { stillApplies: said, status: resolved }), t as never)).toBe('reviewResolvedTag');
    const stale: ReviewFinding['state'] = { state: 'stale', changes: [{ change: 'statement' }] };
    expect(findingTag(finding('F1', 'G3', 'CL.1', { stillApplies: said, state: stale }), t as never)).toBe('reviewStaleFiledTag');
  });
  it('is said in the detail under the same rule', () => {
    expect(stillAppliesShown(finding('F1', 'G3', 'CL.1'))).toBe(false);
    expect(stillAppliesShown(finding('F1', 'G3', 'CL.1', { stillApplies: said }))).toBe(true);
    const resolved = { status: 'resolved', at: 2, by: null, note: null } as const;
    expect(stillAppliesShown(finding('F1', 'G3', 'CL.1', { stillApplies: said, status: resolved }))).toBe(false);
    const stale: ReviewFinding['state'] = { state: 'stale', changes: [{ change: 'statement' }] };
    expect(stillAppliesShown(finding('F1', 'G3', 'CL.1', { stillApplies: said, state: stale }))).toBe(false);
  });
});

describe('a finding an agent said no longer applies (#832)', () => {
  const t = (key: string) => key;
  const said = { at: 1, by: null, client: 'claude-code', reason: 'Fixed.', against: null, standing: 'current' as const };
  const resolved = { status: 'resolved', at: 2, by: null, note: null } as const;
  const stale: ReviewFinding['state'] = { state: 'stale', changes: [{ change: 'statement' }] };
  it('names who said it, as who filed it is named', () => {
    expect(noLongerAppliesKey(null, 'claude-code')).toBe('reviewNoLongerAppliesByAgent');
    expect(noLongerAppliesKey('Ana', 'claude-code')).toBe('reviewNoLongerAppliesByAgentFor');
    expect(noLongerAppliesKey('Ana', null)).toBe('reviewNoLongerAppliesBy');
    expect(noLongerAppliesKey(null, null)).toBe('reviewNoLongerAppliesAnonymous');
  });
  it('is tagged and said while open, stale or not, and not once resolved', () => {
    expect(findingTag(finding('F1', 'G3', 'CL.1', { noLongerApplies: said }), t as never)).toBe('reviewNoLongerAppliesTag');
    // Its node changed since: the usual reason a finding no longer applies.
    expect(findingTag(finding('F1', 'G3', 'CL.1', { noLongerApplies: said, state: stale }), t as never)).toBe('reviewNoLongerAppliesTag');
    expect(findingTag(finding('F1', 'G3', 'CL.1', { noLongerApplies: { ...said, standing: 'outOfDate' }, state: stale }), t as never)).toBe('reviewStaleFiledTag · reviewNoteOutOfDateTag');
    expect(findingTag(finding('F1', 'G3', 'CL.1', { noLongerApplies: said, status: resolved }), t as never)).toBe('reviewResolvedTag');
    expect(noLongerAppliesShown(finding('F1', 'G3', 'CL.1'))).toBe(false);
    expect(noLongerAppliesShown(finding('F1', 'G3', 'CL.1', { noLongerApplies: said, state: stale }))).toBe(true);
    expect(noLongerAppliesShown(finding('F1', 'G3', 'CL.1', { noLongerApplies: said, status: resolved }))).toBe(false);
  });
  it('is history on a recorded challenge open again as its counter goal is gone, unless said since (CR7)', () => {
    const recorded = { status: 'resolved', at: 2, by: null, note: null, outcome: 'recorded', counterGoal: 'CG1' } as const;
    const gone = finding('F1', 'G3', 'CL.1', { noLongerApplies: said, status: recorded, recordedGone: true });
    // Open again, but the word is what it was resolved on: not live, so not tagged.
    expect(noLongerAppliesShown(gone)).toBe(false);
    expect(findingTag(gone, t as never)).not.toContain('reviewNoLongerAppliesTag');
    // Said after the recording: the word is live.
    expect(noLongerAppliesShown({ ...gone, noLongerApplies: { ...said, at: 3 } })).toBe(true);
  });
  it('offers Still applies for the live word, but not where the node is gone', () => {
    expect(stillAppliesOffered(finding('F1', 'G3', 'CL.1'))).toBe(false);
    expect(stillAppliesOffered(finding('F1', 'G3', 'CL.1', { noLongerApplies: said }))).toBe(true);
    expect(stillAppliesOffered(finding('F1', 'G3', 'CL.1', { state: stale }))).toBe(true);
    expect(stillAppliesOffered(finding('F1', 'G3', 'CL.1', { noLongerApplies: said, status: resolved }))).toBe(false);
    // Its node gone, confirming it is always refused: not offered.
    expect(stillAppliesOffered(finding('F1', 'G3', 'CL.1', { noLongerApplies: said, state: { state: 'orphaned' } }))).toBe(false);
  });
});

const proposal = (id: string, extra: Partial<ReviewProposal> = {}): ReviewProposal =>
  ({
    id,
    answers: [],
    changes: [{}],
    by: null,
    client: null,
    madeAt: 0,
    editedAt: null,
    status: { status: 'open' },
    state: 'current',
    checking: false, reopens: false,
    held: null,
    renamed: [],
    after: null,
    chain: [],
    builtOnIt: [],
    pattern: null,
    why: null,
    ...extra,
  }) as ReviewProposal;

describe('a finding its agent amended or withdrew (#997)', () => {
  const t = (key: string) => key;
  const earlier = { at: 1, client: 'a', guidelines: ['CL.1'], problem: 'Was.', repair: null };

  it('is tagged amended, withdrawn, or both', () => {
    expect(findingTag(finding('F1', 'G3', 'CL.1', { amended: [earlier] }), t as never)).toBe('reviewAmendedTag');
    expect(findingTag(finding('F1', 'G3', 'CL.1', { status: { status: 'withdrawn', at: 2 } }), t as never)).toBe('reviewWithdrawnTag');
    expect(findingTag(finding('F1', 'G3', 'CL.1', { amended: [earlier], status: { status: 'withdrawn', at: 2 } }), t as never)).toBe('reviewWithdrawnTag · reviewAmendedTag');
  });
});

describe('a challenge ended (CR7)', () => {
  const t = (key: string) => key;
  const recorded = { status: 'resolved', at: 1, by: null, note: null, outcome: 'recorded', counterGoal: 'CG1' } as const;

  it('is tagged by how it ended, and open again once its counter goal is gone', () => {
    const challenge = (more: Partial<ReviewFinding>) => finding('F1', 'G3', 'SU.1', { doubt: 'rebutting', ...more });
    expect(findingTag(challenge({ status: { status: 'resolved', at: 1, by: null, note: null, outcome: 'fixed' } }), t as never)).toBe('challengeFixedTag');
    expect(findingTag(challenge({ status: { status: 'resolved', at: 1, by: null, note: 'No.', outcome: 'refuted' } }), t as never)).toBe('challengeRefutedTag');
    expect(findingTag(challenge({ status: recorded }), t as never)).toBe('challengeRecordedTag');
    expect(findingTag(challenge({ status: recorded, recordedGone: true }), t as never)).toBe('challengeOpenAgainTag');
    // A finding resolved before the round: resolved, as before.
    expect(findingTag(finding('F2', 'G3', 'CL.1', { status: { status: 'resolved', at: 1, by: null, note: null } }), t as never)).toBe('reviewResolvedTag');
  });
});

describe('a refutation also recorded in the case (CR8)', () => {
  const t = (key: string) => key;

  it('says so on the button that ends it, and only for a refutation', () => {
    expect(endLabel('refuted', false)).toBe('challengeResolveRefuted');
    expect(endLabel('refuted', true)).toBe('challengeResolveRefutedRecorded');
    // Kept while another ending is chosen, and then not said.
    expect(endLabel('fixed', true)).toBe('challengeResolveFixed');
    expect(endLabel('recorded', true)).toBe('challengeResolveRecorded');
  });

  it('puts its two counter goals where the language puts them, and says when they are gone', () => {
    const ids = { counterGoal: 'claim_1', counteredBy: 'claim_2' };
    const names: Record<string, string> = { claim_1: 'Goal CG1', claim_2: 'Goal CG2' };
    const named = (id: string) => names[id] ?? null;
    expect(refutationParts('In the case: {counterGoal} countered by {counteredBy}', ids, named)).toEqual([
      'In the case: ',
      { slot: 'counterGoal', id: 'claim_1', name: 'Goal CG1' },
      ' countered by ',
      { slot: 'counteredBy', id: 'claim_2', name: 'Goal CG2' },
    ]);
    expect(refutationParts('ケース内：{counterGoal}（{counteredBy} が反論）', ids, named)).toEqual([
      'ケース内：',
      { slot: 'counterGoal', id: 'claim_1', name: 'Goal CG1' },
      '（',
      { slot: 'counteredBy', id: 'claim_2', name: 'Goal CG2' },
      ' が反論）',
    ]);
    // Either gone: not shown by an internal id.
    expect(refutationParts('{counterGoal} {counteredBy}', ids, (id) => (id === 'claim_1' ? 'Goal CG1' : null))).toBeNull();
  });

  it('is tagged refuted, never open again, whatever became of its counter goals', () => {
    const refuted = { status: 'resolved', at: 1, by: null, note: 'Tested.', outcome: 'refuted', counterGoal: 'CG1', counteredBy: 'CG2' } as const;
    expect(findingTag(finding('F1', 'G3', 'SU.1', { doubt: 'rebutting', status: refuted }), t as never)).toBe('challengeRefutedTag');
  });
});

describe('choosing an item shows it on the diagram or goes back to the case (RT9)', () => {
  const proposals = [
    proposal('P1'),
    proposal('P2', { state: 'stale' }),
    proposal('P3', { status: { status: 'accepted', at: 1, by: null, revision: 2 } }),
    proposal('P4', { status: { status: 'rejected', at: 1, by: null, note: null } }),
    proposal('P5', { after: 'P1' }),
  ];
  const reviewWith = (open: string | null) => ({ revision: 1, sccgVersion: '0.11.0', findings: [finding('F1', 'G1', 'CL.1')], proposals, open, marks: [], requests: [], requestNodes: [], nextRequest: 'R1' }) as Review;

  it('previews a proposal that waits and applies, one built on another too', () => {
    expect(diagramFor('proposal:P1', reviewWith(null))).toEqual({ preview: 'P1' });
    expect(diagramFor('proposal:P5', reviewWith(null))).toEqual({ preview: 'P5' });
    // Another shown is closed first, by the one who asks.
    expect(diagramFor('proposal:P1', reviewWith('P5'))).toEqual({ preview: 'P1' });
  });

  it('leaves the diagram as it is for the one shown, and for anything else while none is', () => {
    expect(diagramFor('proposal:P1', reviewWith('P1'))).toBeNull();
    for (const key of ['proposal:P2', 'proposal:P3', 'proposal:P4', 'finding:F1', 'node:G1']) expect(diagramFor(key, reviewWith(null))).toBeNull();
  });

  it('goes back to the case for a stale, accepted or rejected proposal, a finding or a checked element', () => {
    for (const key of ['proposal:P2', 'proposal:P3', 'proposal:P4', 'finding:F1', 'node:G1']) expect(diagramFor(key, reviewWith('P1'))).toBe('case');
  });

  it('asks for what is wanted whatever the review says, while an earlier choice is on its way', () => {
    // The review read may not show the earlier choice yet.
    expect(diagramFor('proposal:P1', reviewWith('P1'), true)).toEqual({ preview: 'P1' });
    expect(diagramFor('finding:F1', reviewWith(null), true)).toBe('case');
  });
});

describe('what the bar offers for a proposal (RT9)', () => {
  it('offers Accept, Reject and Remove for one that waits, the chain for the first of one', () => {
    expect(proposalOffers(proposal('P1'), null)).toEqual(['accept', 'reject', 'why', 'remove']);
    expect(proposalOffers(proposal('P1', { chain: ['P1', 'P2'] }), null)).toEqual(['accept', 'acceptChain', 'reject', 'why', 'remove']);
    // Previewed, the same: it is closed first.
    expect(proposalOffers(proposal('P1'), 'P1')).toEqual(['accept', 'reject', 'why', 'remove']);
  });

  it("offers Say why… for a person's that waits, never for an agent's (AU8)", () => {
    expect(proposalOffers(proposal('P1', { client: 'Claude Code', why: 'Because.' }), null)).toEqual(['accept', 'reject', 'remove']);
    // One with no name too, which the core stamps blank (#965).
    expect(proposalOffers(proposal('P1', { client: ' ', why: 'Because.' }), null)).toEqual(['accept', 'reject', 'remove']);
    expect(proposalOffers(proposal('P1', { status: { status: 'rejected', at: 1, by: null, note: null } }), null)).not.toContain('why');
    // Nor while it changes nothing: closed so, it is dropped with its why.
    expect(proposalOffers(proposal('P1', { changes: [] }), 'P1')).not.toContain('why');
  });

  it('offers Check against the case now for a stale one, and nothing to undo an accept', () => {
    expect(proposalOffers(proposal('P2', { state: 'stale' }), null)).toEqual(['remake', 'reject', 'why', 'remove']);
    expect(proposalOffers(proposal('P3', { status: { status: 'accepted', at: 1, by: null, revision: 2 } }), null)).toEqual([]);
    expect(proposalOffers(proposal('P4', { status: { status: 'rejected', at: 1, by: null, note: null } }), null)).toEqual(['remove']);
  });

  it('offers nothing while another is shown (PP8)', () => {
    expect(proposalOffers(proposal('P1'), 'P2')).toEqual([]);
  });
});

describe('a proposal being made again on the case after a change (RS6)', () => {
  const t = (key: string) => key;
  it('is shown as last judged until that has taken 300 ms, then says it is being checked', () => {
    const waiting = proposal('P1', { checking: true, reopens: false, state: 'stale' });
    expect(proposalChecking(waiting, false)).toBe(false);
    expect(proposalTag(waiting, null, t as never, false)).toBe('proposalWaitingTag · proposalStaleTag');
    expect(proposalChecking(waiting, true)).toBe(true);
    expect(proposalTag(waiting, null, t as never, true)).toBe('proposalWaitingTag · proposalCheckingTag');
  });
  it('says a linked file changed, not the case, for one made with a linked file read otherwise (SF6)', () => {
    const linked = proposal('P1', { state: 'stale', held: { code: 'AF-REVIEW-044', arguments: ['P1', 'steering.sacm'] } });
    expect(proposalTag(linked, null, t as never, false)).toBe('proposalWaitingTag · proposalLinkedTag');
  });
  it('is not being checked once made again, nor when decided', () => {
    expect(proposalChecking(proposal('P1'), true)).toBe(false);
    expect(proposalChecking(proposal('P1', { checking: true, reopens: false, status: { status: 'rejected', at: 0, by: null, note: null } }), true)).toBe(false);
  });
});

describe('a relationship a proposal gives other premises keeps its description (#945)', () => {
  const kept = { id: 'P1', identifiers: ['G1'] };

  it('is said in the detail of the proposal previewed, while it waits', () => {
    expect(proposalDescribed(proposal('P1'), kept)).toEqual(['G1']);
  });

  it('is not said of another, of none previewed, or once decided', () => {
    expect(proposalDescribed(proposal('P2'), kept)).toEqual([]);
    expect(proposalDescribed(proposal('P1'), null)).toEqual([]);
    expect(proposalDescribed(proposal('P1', { status: { status: 'accepted', at: 1, by: null, revision: 2 } }), kept)).toEqual([]);
    expect(proposalDescribed(proposal('P1', { status: { status: 'rejected', at: 1, by: null, note: null } }), kept)).toEqual([]);
  });
});
