import { describe, expect, it } from 'vitest';
import type { Review, ReviewFinding, ReviewMark, ReviewProposal } from './core/Core';
import { coverage, doneCount, marksByNode, queue, waitingCounts, type QueueOptions } from './reviewQueue';
import { requestProgress } from './reviewRequest';

const finding = (id: string, node: string, more: Partial<ReviewFinding> = {}): ReviewFinding =>
  ({
    id,
    node: { id: node, identifier: node, kind: 'goal' },
    guidelines: ['CL.1'],
    pass: null,
    problem: 'x',
    repair: null,
    reviewer: null,
    client: null,
    filedAt: 0,
    editedAt: null,
    sccgVersion: '0.11.0',
    filedAgainst: { role: 'claim', identifier: node, statement: [] },
    profile: 'claim',
    status: { status: 'open' },
    state: { state: 'current' },
    stillApplies: null,
    ...more,
  }) as ReviewFinding;

const proposal = (id: string, more: Partial<ReviewProposal> = {}): ReviewProposal =>
  ({
    id,
    answers: null,
    changes: [],
    by: null,
    client: null,
    madeAt: 0,
    editedAt: null,
    status: { status: 'open' },
    state: 'current',
    held: null,
    renamed: [],
    ...more,
  }) as ReviewProposal;

const mark = (node: string, state: 'current' | 'stale' = 'current', more: Partial<ReviewMark> = {}): ReviewMark =>
  ({ node: { id: node, identifier: node, kind: 'goal' }, pass: 'wording', by: null, client: 'Claude Code', at: 0, sccgVersion: '0.11.0', state: { state }, profile: 'claim', ...more }) as ReviewMark;

const review = (findings: ReviewFinding[], proposals: ReviewProposal[], marks: ReviewMark[] = []): Review =>
  ({ revision: 1, sccgVersion: '0.11.0', findings, proposals, open: null, marks }) as Review;

const all: QueueOptions = { filter: 'all', showDone: false, order: 'node', nodeOrder: ['G1', 'G2', 'G3'], only: null };
const rows = (items: ReturnType<typeof queue>) => items.map((item) => `${'  '.repeat(item.level - 1)}${item.kind === 'finding' ? item.finding.id : item.proposal.id}`);

describe('queue', () => {
  const shown = review(
    [
      finding('F1', 'G3'),
      finding('F2', 'G1', { client: 'Claude Code' }),
      finding('F3', 'G2', { status: { status: 'resolved', at: 0, by: null, note: null } }),
      finding('F4', 'G2', { state: { state: 'orphaned' } }),
    ],
    [
      proposal('P1', { client: 'Claude Code' }),
      proposal('P2', { answers: 'F1' }),
      proposal('P3', { status: { status: 'rejected', at: 0, by: null, note: null } }),
      proposal('P4', { answers: 'F3', status: { status: 'accepted', at: 0, by: null, revision: 2 } }),
    ],
  );

  it('puts what waits first: proposals answering no finding, then findings with their proposals under them', () => {
    expect(rows(queue(shown, all))).toEqual(['P1', 'F2', 'F1', '  P2']);
  });

  it('shows what is done after, when asked', () => {
    expect(rows(queue(shown, { ...all, showDone: true }))).toEqual(['P1', 'F2', 'F1', '  P2', 'F3', '  P4', 'F4', 'P3']);
  });

  it('nests a proposal under its finding only when both wait or both are done', () => {
    const mixed = review(
      [finding('F1', 'G1', { status: { status: 'resolved', at: 0, by: null, note: null } }), finding('F2', 'G2')],
      [proposal('P1', { answers: 'F1' }), proposal('P2', { answers: 'F2', status: { status: 'rejected', at: 0, by: null, note: null } })],
    );
    // P1 waits under a resolved finding; P2 is decided under an open one.
    expect(rows(queue(mixed, { ...all, showDone: true }))).toEqual(['P1', 'F2', 'F1', 'P2']);
  });

  it('shows nothing when it follows a selection of nothing', () => {
    expect(rows(queue(shown, { ...all, only: '' }))).toEqual([]);
  });

  it('lists one kind flat, and orders findings by guideline when asked', () => {
    expect(rows(queue(shown, { ...all, filter: 'proposals' }))).toEqual(['P1', 'P2']);
    expect(rows(queue(shown, { ...all, filter: 'findings' }))).toEqual(['F2', 'F1']);
    const byGuideline = review([finding('F1', 'G1', { guidelines: ['ST.2'] }), finding('F2', 'G3', { guidelines: ['CL.1'] })], []);
    expect(rows(queue(byGuideline, { ...all, filter: 'findings', order: 'guideline' }))).toEqual(['F2', 'F1']);
  });

  it('keeps what agents filed for From agents', () => {
    expect(rows(queue(shown, { ...all, filter: 'agents' }))).toEqual(['P1', 'F2']);
  });

  it('keeps what is on the selected element, or touches it, decided or not', () => {
    // P2 answers F1, which is on G3.
    expect(rows(queue(shown, { ...all, only: 'G3' }))).toEqual(['F1', '  P2']);
    expect(rows(queue(shown, { ...all, only: 'G1' }))).toEqual(['F2']);
    // P4, accepted, answers F3, which is on G2.
    expect(rows(queue(shown, { ...all, only: 'G2', showDone: true }))).toEqual(['F3', '  P4', 'F4']);
  });
});

describe('counts', () => {
  it('counts what waits by kind, and what is done', () => {
    const shown = review(
      [finding('F1', 'G1'), finding('F2', 'G1', { client: 'a', status: { status: 'resolved', at: 0, by: null, note: null } })],
      [proposal('P1', { client: 'a' }), proposal('P2', { status: { status: 'rejected', at: 0, by: null, note: null } })],
    );
    expect(waitingCounts(shown)).toEqual({ all: 2, findings: 1, proposals: 1, agents: 1 });
    expect(doneCount(shown)).toBe(2);
    expect(waitingCounts(null)).toEqual({ all: 0, findings: 0, proposals: 0, agents: 0 });
    // On one element, as the list shows it.
    expect(waitingCounts(shown, 'G9')).toEqual({ all: 0, findings: 0, proposals: 0, agents: 0 });
    expect(waitingCounts(shown, 'G1')).toEqual({ all: 1, findings: 1, proposals: 0, agents: 0 });
  });
});

describe('coverage', () => {
  // A profile with no passes: checked at its first filing (RP2).
  const passless = (profile: string) => (profile === 'claim' ? [] : null);

  it('counts the elements checked, those with findings and those changed since', () => {
    const shown = review(
      [finding('F1', 'G2'), finding('F2', 'G3', { state: { state: 'stale', changes: [{ change: 'statement' }] } }), finding('F3', 'G9', { state: { state: 'orphaned' } })],
      [],
      [mark('G1'), mark('G2', 'stale'), mark('G9')],
    );
    expect(coverage(shown, ['G1', 'G2', 'G3', 'G4'], passless)).toEqual({ elements: 4, checked: 3, checkedNodes: new Set(['G1', 'G2', 'G3']), withFindings: 2, changedSince: 2 });
  });

  // #850: "checked" means one thing. A claim's four passes must all have
  // filed, as the request strip and the diagram count it (RP2).
  it('counts a node checked only once every pass of its profile has filed, as the request strip does', () => {
    const passes = ['wording', 'scope', 'support', 'context'];
    const fourPasses = (profile: string) => (profile === 'claim_review' ? passes : profile === 'evidence_review' ? [] : null);
    const order = ['G1', 'G3', 'Sn1', 'N1'];
    const requestNodes = [
      { id: 'G3', profile: 'claim_review', passes },
      { id: 'Sn1', profile: 'evidence_review', passes: [] },
    ];
    const both = (findings: ReviewFinding[], marks: ReviewMark[]) => {
      const shown = { ...review(findings, [], marks), requestNodes } as Review;
      return { tab: coverage(shown, order, fourPasses).checked, strip: requestProgress({ nodes: ['G3', 'Sn1'], at: 0 }, shown).checked.size };
    };
    const claim = { profile: 'claim_review' } as const;
    // One finding in one pass of G3's four: being checked, not checked (the issue's case).
    const one = [finding('F1', 'G3', { ...claim, pass: 'wording' })];
    expect(both(one, [])).toEqual({ tab: 0, strip: 0 });
    // Three passes more, two marked and one with a finding: checked.
    const all = [...one, finding('F2', 'G3', { ...claim, pass: 'support' })];
    const marks = [mark('G3', 'current', { ...claim, pass: 'scope' }), mark('G3', 'current', { ...claim, pass: 'context' })];
    expect(both(all, marks)).toEqual({ tab: 1, strip: 1 });
    // A profile without passes: at its first filing.
    expect(both(all, [...marks, mark('Sn1', 'current', { profile: 'evidence_review', pass: null })])).toEqual({ tab: 2, strip: 2 });
    // A node with no profile is never checked; nor one whose passes are not known yet.
    expect(coverage(review([finding('F3', 'N1', { profile: null })], []), order, fourPasses).checked).toBe(0);
    expect(coverage(review(all, [], marks), order, () => null).checked).toBe(0);
    // The passes the core gives with the request count before the catalogue is read, as the strip's do.
    expect(coverage({ ...review(all, [], marks), requestNodes } as Review, order, () => null).checkedNodes).toEqual(new Set(['G3']));
  });

  it('lists the marks by element in the argument order', () => {
    const shown = review([], [], [mark('G3'), mark('G1'), mark('G3'), mark('G9')]);
    expect(marksByNode(shown, ['G1', 'G2', 'G3'], null).map((each) => [each.node, each.marks.length])).toEqual([
      ['G1', 1],
      ['G3', 2],
    ]);
    expect(marksByNode(shown, ['G1', 'G2', 'G3'], 'G1').map((each) => each.node)).toEqual(['G1']);
  });
});
