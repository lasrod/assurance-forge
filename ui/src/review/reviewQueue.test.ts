import { describe, expect, it } from 'vitest';
import type { Review, ReviewFinding, ReviewMark, ReviewProposal } from '../core/Core';
import { acceptedWith, checkedByNode, coverage, doneCount, elementGroups, nextProposal, nextToConfirm, noteOutOfDate, queue, toConfirm, waitingCounts, waitingGroups, type QueueOptions } from './reviewQueue';
import { challengeGroups } from './reviewQueue';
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
    amended: [],
    stillApplies: null,
    noLongerApplies: null,
    ...more,
  }) as ReviewFinding;

const proposal = (id: string, more: Partial<ReviewProposal> = {}): ReviewProposal =>
  ({
    id,
    answers: [],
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
  ({
    node: { id: node, identifier: node, kind: 'goal' },
    pass: 'wording',
    by: null,
    client: 'Claude Code',
    at: 0,
    sccgVersion: '0.11.0',
    state: state === 'stale' ? { state, changes: [{ change: 'statement' }] } : { state },
    profile: 'claim',
    ...more,
  }) as ReviewMark;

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
      proposal('P2', { answers: ['F1'] }),
      proposal('P3', { status: { status: 'rejected', at: 0, by: null, note: null } }),
      proposal('P4', { answers: ['F3'], status: { status: 'accepted', at: 0, by: null, revision: 2 } }),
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
      [proposal('P1', { answers: ['F1'] }), proposal('P2', { answers: ['F2'], status: { status: 'rejected', at: 0, by: null, note: null } })],
    );
    // P1 waits under a resolved finding; P2 is decided under an open one.
    expect(rows(queue(mixed, { ...all, showDone: true }))).toEqual(['P1', 'F2', 'F1', 'P2']);
  });

  it('puts a proposal that answers several under the first of them that waits, once, and finds it from each (#1929)', () => {
    const several = review(
      [finding('F1', 'G1', { status: { status: 'resolved', at: 0, by: null, note: null } }), finding('F2', 'G2'), finding('F3', 'G3')],
      [proposal('P1', { answers: ['F1', 'F3', 'F2'] })],
    );
    expect(rows(queue(several, all))).toEqual(['F2', 'F3', '  P1']);
    expect(rows(queue(several, { ...all, only: 'G2' }))).toEqual(['F2', '  P1']);
    const [p1] = several.proposals;
    const accepted = review(several.findings.slice(1), [{ ...p1!, status: { status: 'accepted', at: 1, by: null } } as ReviewProposal]);
    // Decided, it touches the element of each it answers.
    expect(rows(queue(accepted, { ...all, filter: 'proposals', showDone: true, only: 'G2' }))).toEqual(['P1']);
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
    // An agent with no name too, which the core stamps blank (#965).
    const unnamed = review([finding('F1', 'G1', { client: ' ' }), finding('F2', 'G2')], [proposal('P1', { client: ' ' })]);
    expect(rows(queue(unnamed, { ...all, filter: 'agents' }))).toEqual(['P1', 'F1']);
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
    expect(waitingCounts(shown)).toEqual({ all: 2, findings: 1, challenges: 0, proposals: 1, agents: 1 });
    expect(doneCount(shown)).toBe(2);
    expect(waitingCounts(null)).toEqual({ all: 0, findings: 0, challenges: 0, proposals: 0, agents: 0 });
    // On one element, as the list shows it.
    expect(waitingCounts(shown, 'G9')).toEqual({ all: 0, findings: 0, challenges: 0, proposals: 0, agents: 0 });
    expect(waitingCounts(shown, 'G1')).toEqual({ all: 1, findings: 1, challenges: 0, proposals: 0, agents: 0 });
  });
});

describe('a finding its agent withdrew (#997)', () => {
  it('waits no more, counts as done, and is listed after the rest of what is done, together', () => {
    const withdrawn = { status: 'withdrawn', at: 2 } as const;
    const shown = review(
      [
        finding('F1', 'G1', { client: 'a', status: withdrawn }),
        finding('F2', 'G1'),
        finding('F3', 'G1', { status: { status: 'resolved', at: 0, by: null, note: null } }),
        finding('F4', 'G1', { client: 'a', status: withdrawn }),
      ],
      [],
    );
    expect(waitingCounts(shown)).toEqual({ all: 1, findings: 1, challenges: 0, proposals: 0, agents: 0 });
    expect(doneCount(shown)).toBe(3);
    const ids = (showDone: boolean) =>
      queue(shown, { filter: 'all', showDone, order: 'node', nodeOrder: ['G1'], only: null }).map((row) => (row.kind === 'finding' ? row.finding.id : row.proposal.id));
    expect(ids(false)).toEqual(['F2']);
    expect(ids(true)).toEqual(['F2', 'F3', 'F1', 'F4']);
  });
});

describe('challenges (CR4, CR7, CR10 of the challenge round)', () => {
  const resolved = (outcome: 'fixed' | 'refuted' | 'recorded', more = {}) => ({ status: { status: 'resolved', at: 0, by: null, note: null, outcome, ...more } }) as Partial<ReviewFinding>;
  const shown = review(
    [
      finding('F1', 'G1', { doubt: 'undermining', client: 'a' }),
      finding('F2', 'G2', { doubt: 'rebutting' }),
      finding('F3', 'G1'),
      finding('F4', 'G2', { doubt: 'undercutting', ...resolved('fixed') }),
      finding('F5', 'G3', { doubt: 'rebutting', ...resolved('refuted', { note: 'Covered by T7.' }) }),
      finding('F6', 'G3', { doubt: 'undermining', ...resolved('recorded', { counterGoal: 'CG1' }) }),
      // Recorded, its counter goal gone since: open again.
      finding('F7', 'G1', { doubt: 'rebutting', ...resolved('recorded', { counterGoal: 'CG2' }), recordedGone: true }),
    ],
    [proposal('P1'), proposal('P2', { answers: ['F2'] })],
  );
  const options: QueueOptions = { ...all, filter: 'challenges' };
  const ids = (items: ReturnType<typeof queue>) => items.map((item) => (item.kind === 'finding' ? item.finding.id : item.proposal.id));

  it('lists only challenges, no proposal, and counts those open: one recorded whose counter goal is gone among them', () => {
    expect(ids(queue(shown, options))).toEqual(['F1', 'F7', 'F2']);
    expect(waitingCounts(shown)).toMatchObject({ challenges: 3, findings: 4 });
    // Open again, it waits under Findings as well.
    expect(ids(queue(shown, { ...all, filter: 'findings' }))).toEqual(['F1', 'F3', 'F7', 'F2']);
  });

  it('orders by kind of doubt, those without one last', () => {
    expect(ids(queue(shown, { ...options, order: 'doubt' }))).toEqual(['F7', 'F2', 'F1']);
    expect(ids(queue(shown, { ...all, filter: 'findings', order: 'doubt' }))).toEqual(['F7', 'F2', 'F1', 'F3']);
  });

  it('groups what Show done lists by how each ended, each always shown but Withdrawn and Element gone', () => {
    const grouped = challengeGroups(queue(shown, { ...options, showDone: true }));
    expect(grouped.map((group) => [group.state, ids(group.rows)])).toEqual([
      ['open', ['F1', 'F7', 'F2']],
      ['fixed', ['F4']],
      ['refuted', ['F5']],
      ['recorded', ['F6']],
    ]);
    const more = review(
      [
        finding('F1', 'G1', { doubt: 'rebutting', status: { status: 'withdrawn', at: 1 } }),
        finding('F2', 'G9', { doubt: 'rebutting', state: { state: 'orphaned' } }),
      ],
      [],
    );
    expect(challengeGroups(queue(more, { ...options, showDone: true })).map((group) => [group.state, ids(group.rows)])).toEqual([
      ['open', []],
      ['fixed', []],
      ['refuted', []],
      ['recorded', []],
      ['withdrawn', ['F1']],
      ['gone', ['F2']],
    ]);
  });
});

describe('coverage', () => {
  // A profile of one pass, `wording`.
  const onePass = (profile: string) => (profile === 'claim' ? ['wording'] : null);
  const inWording = { pass: 'wording' } as const;

  it('counts the elements checked, those with findings and those changed since', () => {
    const shown = review(
      [
        finding('F1', 'G2', inWording),
        finding('F2', 'G3', { ...inWording, state: { state: 'stale', changes: [{ change: 'statement' }] } }),
        finding('F3', 'G9', { ...inWording, state: { state: 'orphaned' } }),
      ],
      [],
      [mark('G1'), mark('G2', 'stale'), mark('G9')],
    );
    const covered = coverage(shown, ['G1', 'G2', 'G3', 'G4'], onePass);
    expect({ ...covered, nodes: [...covered.nodes.keys()] }).toEqual({ elements: 4, checked: 3, nodes: ['G1', 'G2', 'G3'], withFindings: 2, changedSince: 2, notJudged: 0 });
  });

  // #850: "checked" means one thing in the Review tab, the request strip and
  // the diagram (which draws the strip's): every pass of the node's profile
  // now filed since the node was last asked for, or since the review began.
  const passes = ['wording', 'scope', 'support', 'context'];
  const fourPasses = (profile: string) => (profile === 'claim_review' ? passes : profile === 'evidence_review' ? [] : null);
  const order = ['G1', 'G3', 'Sn1', 'N1'];
  const requestNodes = [
    { id: 'G3', profile: 'claim_review', passes },
    { id: 'Sn1', profile: 'evidence_review', passes: [] },
  ];
  const claim = { profile: 'claim_review' } as const;
  const request = (id: string, nodes: string[], at: number, status: Review['requests'][number]['status'] = { status: 'active' }) =>
    ({ id, scope: 'element', nodes, by: null, at, status }) as Review['requests'][number];
  const both = (findings: ReviewFinding[], marks: ReviewMark[], requests: Review['requests'] = [], at = 0) => {
    const shown = { ...review(findings, [], marks), requestNodes, requests } as Review;
    return { tab: coverage(shown, order, fourPasses).checked, strip: requestProgress({ nodes: ['G3', 'Sn1'], at }, shown).checked.size };
  };
  const one = [finding('F1', 'G3', { ...claim, pass: 'wording' })];
  const all = [...one, finding('F2', 'G3', { ...claim, pass: 'support' })];
  const marks = [mark('G3', 'current', { ...claim, pass: 'scope' }), mark('G3', 'current', { ...claim, pass: 'context' })];

  it('counts a node checked only once every pass of its profile has filed, as the request strip does', () => {
    // One finding in one pass of G3's four: being checked, not checked (the issue's case).
    expect(both(one, [])).toEqual({ tab: 0, strip: 0 });
    // Three passes more, two marked and one with a finding: checked.
    expect(both(all, marks)).toEqual({ tab: 1, strip: 1 });
    // A profile without passes: at its first filing.
    expect(both(all, [...marks, mark('Sn1', 'current', { profile: 'evidence_review', pass: null })])).toEqual({ tab: 2, strip: 2 });
    // A node with no profile is never checked.
    expect(coverage(review([finding('F3', 'N1', { profile: null })], []), order, fourPasses).nodes.size).toBe(0);
    // The passes the core gives with the request count before the catalogue is read, as the strip's do.
    expect(coverage({ ...review(all, [], marks), requestNodes } as Review, order, () => null).checked).toBe(1);
  });

  it('counts only what was filed since the node was last asked for, as the strip and the diagram do', () => {
    const at = (time: number) => ({ filedAt: time });
    const r1 = [finding('F1', 'G3', { ...claim, pass: 'wording', ...at(1100) }), finding('F2', 'G3', { ...claim, pass: 'support', ...at(1100) })];
    const r1Marks = [mark('G3', 'current', { ...claim, pass: 'scope', at: 1200 }), mark('G3', 'current', { ...claim, pass: 'context', at: 1200 })];
    // R1 asked for G3 at 1000 and checked it.
    expect(both(r1, r1Marks, [request('R1', ['G3'], 1000)], 1000)).toEqual({ tab: 1, strip: 1 });
    // R2 asks for G3 again at 2000: what R1 filed is not R2's, in either.
    const asked = [request('R1', ['G3'], 1000, { status: 'replaced', at: 2000 }), request('R2', ['G3'], 2000)];
    expect(both(r1, r1Marks, asked, 2000)).toEqual({ tab: 0, strip: 0 });
    // One pass since: being checked in the tab, not checked in either.
    const since = [...r1, finding('F3', 'G3', { ...claim, pass: 'wording', ...at(2100) })];
    expect(both(since, r1Marks, asked, 2000)).toEqual({ tab: 0, strip: 0 });
    expect(coverage({ ...review(since, [], r1Marks), requestNodes, requests: asked } as Review, order, fourPasses).nodes.get('G3')?.check).toBe('being');
    // A node never asked for counts from the start of the review.
    expect(coverage({ ...review(all, [], marks), requestNodes, requests: [request('R1', ['Sn1'], 5000)] } as Review, order, fourPasses).checked).toBe(1);
  });

  it('leaves out what was filed under the node’s earlier role, or in a pass its profile no longer has', () => {
    const role: Pick<ReviewFinding, 'state'> = { state: { state: 'stale', changes: [{ change: 'role' }] } };
    const pass: Pick<ReviewFinding, 'state'> = { state: { state: 'stale', changes: [{ change: 'pass' }] } };
    // A claim's four passes, one of them filed before the node's role changed.
    expect(both([finding('F1', 'G3', { ...claim, pass: 'wording', ...role }), all[1]], marks)).toEqual({ tab: 0, strip: 0 });
    expect(both([finding('F1', 'G3', { ...claim, pass: 'wording', ...pass }), all[1]], marks)).toEqual({ tab: 0, strip: 0 });
    // A pass the profile does not have.
    expect(both([finding('F1', 'G3', { ...claim, pass: 'gone' }), all[1]], marks)).toEqual({ tab: 0, strip: 0 });
    // A profile with no passes: only a filing made under it, in no pass.
    const evidence = { profile: 'evidence_review' } as const;
    expect(both([], [mark('Sn1', 'current', { ...evidence, pass: 'wording' })])).toEqual({ tab: 0, strip: 0 });
    expect(both([], [mark('Sn1', 'current', { ...evidence, pass: null, ...role })])).toEqual({ tab: 0, strip: 0 });
    expect(both([], [mark('Sn1', 'current', { ...evidence, pass: null })])).toEqual({ tab: 1, strip: 1 });
  });

  it('says the count is unknown while the catalogue is read, then leaves out an element whose passes it lacks, never calling it being checked', () => {
    const loading = coverage(review(all, [], marks), order, () => null, true);
    expect(loading.checked).toBeNull();
    expect(loading.nodes.get('G3')?.check).toBe('unknown');
    // Read, or unavailable: what is known is counted, and the rest left out.
    const sn1 = mark('Sn1', 'current', { profile: 'evidence_review', pass: null });
    const evidenceOnly = (profile: string) => (profile === 'evidence_review' ? [] : null);
    expect(coverage(review(all, [], [...marks, sn1]), order, evidenceOnly, false).checked).toBe(1);
    expect(coverage(review(all, [], [...marks, sn1]), order, evidenceOnly, true).checked).toBeNull();
    expect(coverage(review(all, [], marks), order, () => null, false).checked).toBe(0);
  });

  it('keeps a node checked when a later request for it is cancelled, picked up or not', () => {
    const r1 = all.map((each) => ({ ...each, filedAt: 1100 }));
    const r1Marks = marks.map((each) => ({ ...each, at: 1200 }));
    const cancelled = [request('R1', ['G3'], 1000, { status: 'replaced', at: 2000 }), request('R2', ['G3'], 2000, { status: 'withdrawn', at: 2100 })];
    const shown = { ...review(r1, [], r1Marks), requestNodes, requests: cancelled } as Review;
    expect(coverage(shown, order, fourPasses).checked).toBe(1);
    expect(checkedByNode(coverage(shown, order, fourPasses), order, null).map((each) => each.node)).toEqual(['G3']);
  });

  it('says "changed since" of the filings the list shows, not of those left out', () => {
    const role: Pick<ReviewMark, 'state'> = { state: { state: 'stale', changes: [{ change: 'role' }] } };
    // A mark from G1's earlier role: not listed, so not changed since either.
    const shown = review(all, [], [...marks, mark('G1', 'current', { ...claim, pass: 'scope', ...role })]);
    const covered = coverage(shown, order, fourPasses);
    expect(checkedByNode(covered, order, null).map((each) => each.node)).toEqual(['G3']);
    expect(covered.changedSince).toBe(0);
    // A mark stale by the statement alone still counts, and is changed since.
    const stale = coverage(review(all, [], [marks[0], mark('G3', 'stale', { ...claim, pass: 'context' })]), order, fourPasses);
    expect(stale.checked).toBe(1);
    expect(stale.changedSince).toBe(1);
  });

  it('marks a finding that counts by being cited again since, not by when it was filed', () => {
    const asked = [request('R1', ['G3'], 1000)];
    const cited = finding('F1', 'G3', { ...claim, pass: 'wording', filedAt: 500, stillApplies: { at: 1500, by: null, client: 'Claude Code' } } as Partial<ReviewFinding>);
    const fresh = finding('F2', 'G3', { ...claim, pass: 'support', filedAt: 1100 });
    const shown = { ...review([cited, fresh], [], []), requestNodes, requests: asked } as Review;
    const g3 = coverage(shown, order, fourPasses).nodes.get('G3')!;
    expect(g3.findings.map((each) => each.id)).toEqual(['F1', 'F2']);
    expect([...g3.cited]).toEqual(['F1']);
  });

  it('lists the elements checked and being checked, by findings alone too, in the argument order', () => {
    const findingsOnly = passes.map((each, index) => finding(`F${index}`, 'G3', { ...claim, pass: each }));
    const shown = review([...findingsOnly, finding('F9', 'G1', { ...claim, pass: 'scope' })], [], [mark('Sn1', 'current', { profile: 'evidence_review', pass: null })]);
    const covered = coverage(shown, order, fourPasses);
    expect(covered.checked).toBe(2);
    expect(checkedByNode(covered, order, null).map((each) => [each.node, each.check, each.findings.length, each.marks.length])).toEqual([
      ['G1', 'being', 1, 0],
      ['G3', 'checked', 4, 0],
      ['Sn1', 'checked', 0, 1],
    ]);
    expect(checkedByNode(covered, order, 'G3').map((each) => each.node)).toEqual(['G3']);
  });
});

describe('the By-element order’s groups (#1031)', () => {
  const groups = (shown: ReturnType<typeof queue>, findings: readonly ReviewFinding[]) =>
    elementGroups(shown, () => null, findings).map((group) => `${group.node ?? '-'}: ${rows(group.rows).map((row) => row.trim()).join(' ')}`);

  it('puts a proposal under the element of the finding it answers, also where it stands loose', () => {
    const f3 = finding('F3', 'G2');
    const p1 = proposal('P1', { answers: ['F3'] });
    // Under its finding: nested.
    const nested = review([f3], [p1]);
    expect(groups(queue(nested, all), nested.findings)).toEqual(['G2: F3 P1']);
    // Accepted while its finding stays open: loose, still under G2.
    const loose = review([f3], [{ ...p1, status: { status: 'accepted', at: 1, by: null } } as ReviewProposal]);
    expect(groups(queue(loose, { ...all, showDone: true }), loose.findings)).toEqual(['G2: F3 P1']);
    // Proposals alone: the finding not listed, the proposal still under its element.
    expect(groups(queue(nested, { ...all, filter: 'proposals' }), nested.findings)).toEqual(['G2: P1']);
    // Answering no finding, and naming nothing drawn: no element.
    const none = review([f3], [proposal('P2')]);
    expect(groups(queue(none, all), none.findings)).toEqual(['-: P2', 'G2: F3']);
  });
});

describe('the next proposal to decide on (RT9)', () => {
  const listed = ['P13', 'P8', 'P12', 'P9'];
  const waiting = (id: string, after: string | null = null, more: Partial<ReviewProposal> = {}) => proposal(id, { after, ...more });

  it('is the next down the list, wrapping to its top', () => {
    const all = listed.map((id) => waiting(id));
    expect(nextProposal(listed, 'P8', all)).toBe('P12');
    expect(nextProposal(listed, 'P9', all)).toBe('P13');
  });

  it('passes over one built on another still to be decided, and comes back to it', () => {
    // P13 is listed before P8, which it is built on; P12 is another built on P8: a fork.
    const all = [waiting('P13', 'P8'), waiting('P8'), waiting('P12', 'P8'), waiting('P9')];
    expect(nextProposal(listed, 'P9', all)).toBe('P8');
    expect(nextProposal(listed, 'P8', all)).toBe('P12');
    const accepted = [waiting('P13'), waiting('P8', null, { status: { status: 'accepted', by: null, at: 0, revision: null } }), waiting('P12', null, { status: { status: 'accepted', by: null, at: 0, revision: null } }), waiting('P9')];
    expect(nextProposal(listed, 'P12', accepted)).toBe('P9');
    expect(nextProposal(listed, 'P9', accepted)).toBe('P13');
  });

  it('is a stale one too, and never one decided, gone or not listed', () => {
    expect(nextProposal(listed, 'P8', [waiting('P8'), waiting('P12', null, { state: 'stale' })])).toBe('P12');
    expect(nextProposal(listed, 'P8', [waiting('P8'), waiting('P12', null, { status: { status: 'rejected', by: null, at: 0, note: null } }), waiting('P20')])).toBeNull();
    expect(nextProposal(listed, 'P8', [waiting('P8'), waiting('P12', 'P7')])).toBeNull();
  });
});

describe('the Proposals filter’s order (#1649)', () => {
  const proposals = { ...all, filter: 'proposals' as const };
  // P13 is filed, and listed, before P17, which it is built on; P24 too: a fork.
  const fork = [proposal('P13', { after: 'P17' }), proposal('P9', { after: null }), proposal('P17', { after: null }), proposal('P24', { after: 'P17' }), proposal('P28', { after: 'P24' })];

  it('puts each after the one it is built on, indented under it', () => {
    expect(rows(queue(review([], fork), proposals))).toEqual(['P9', 'P17', '  P13', '  P24', '    P28']);
    // All keeps its own order.
    expect(rows(queue(review([], fork), all))).toEqual(['P13', 'P9', 'P17', 'P24', 'P28']);
  });

  it('lists every one: built on one decided or gone, in its own place; indented no deeper than is drawn', () => {
    const rejected = fork.map((each) => (each.id === 'P17' ? { ...each, status: { status: 'rejected', at: 1, by: null, note: null } as ReviewProposal['status'] } : each));
    expect(rows(queue(review([], rejected), proposals))).toEqual(['P13', 'P9', 'P24', '  P28']);
    expect(rows(queue(review([], rejected), { ...proposals, showDone: true }))).toEqual(['P13', 'P9', 'P24', '  P28', 'P17']);
    const long = ['P1', 'P2', 'P3', 'P4', 'P5'].map((id, index) => proposal(id, { after: index === 0 ? null : `P${index}` }));
    expect(queue(review([], long), proposals).map((row) => row.level)).toEqual([1, 2, 3, 4, 4]);
  });

  it('keeps one built on another under the element of that one', () => {
    const shown = queue(review([], fork), proposals);
    const nodes: Record<string, string> = { P9: 'G1', P17: 'G2', P13: 'G3', P24: 'G4', P28: 'G5' };
    expect(elementGroups(shown, (each) => nodes[each.id]!, []).map((group) => `${group.node}: ${group.rows.length}`)).toEqual(['G1: 1', 'G2: 4']);
  });
});

describe('what a proposal is accepted with (#1649)', () => {
  const change = [{ command: 'setText' }] as unknown as ReviewProposal['changes'];
  const one = (id: string, after: string | null, more: Partial<ReviewProposal> = {}) => proposal(id, { after, changes: change, pattern: null, ...more });
  const fork = [one('P17', null), one('P24', 'P17'), one('P25', 'P17'), one('P28', 'P24')];

  it('is every one it is built on, the first first, also in a fork', () => {
    expect(acceptedWith('P28', fork, null)).toEqual(['P17', 'P24', 'P28']);
    expect(acceptedWith('P25', fork, null)).toEqual(['P17', 'P25']);
    expect(acceptedWith('P17', fork, null)).toBeNull();
  });

  it('is nothing while one of them cannot be accepted', () => {
    const having = (more: Partial<ReviewProposal>) => fork.map((each) => (each.id === 'P17' ? { ...each, ...more } : each));
    expect(acceptedWith('P28', having({ state: 'stale' }), null)).toBeNull();
    expect(acceptedWith('P28', having({ state: 'stale' }), 'P17')).not.toBeNull();
    expect(acceptedWith('P28', having({ changes: [] }), null)).toBeNull();
    expect(acceptedWith('P28', having({ status: { status: 'rejected', by: null, at: 1, note: null } }), null)).toBeNull();
    expect(acceptedWith('P28', fork.slice(1), null)).toBeNull();
  });
});

describe('what waits to be confirmed (#1929)', () => {
  const word = (standing: 'current' | 'outOfDate' | 'unknown') => ({ noLongerApplies: { at: 5, by: null, client: 'Claude Code', reason: 'Fixed.', against: null, standing } });
  const shown = review(
    [
      finding('F1', 'G1', word('current')),
      finding('F2', 'G2'),
      finding('F3', 'G1', word('outOfDate')),
      finding('F4', 'G3', word('unknown')),
      finding('F5', 'G3', { ...word('current'), status: { status: 'resolved', at: 6, by: null, note: null, outcome: 'noLongerApplies' } }),
    ],
    [proposal('P1', { answers: ['F1'] }), proposal('P2', { answers: ['F2'] })],
  );
  const each = (id: string) => shown.findings.find((one) => one.id === id)!;

  it('is a word of the element as it is, or of unknown age; one out of date needs work', () => {
    expect(shown.findings.filter(toConfirm).map((one) => one.id)).toEqual(['F1', 'F4']);
    expect(noteOutOfDate(each('F3'))).toBe(true);
    expect(noteOutOfDate(each('F4'))).toBe(false);
    // Its element gone, it waits on no one.
    expect(toConfirm(finding('F9', 'G1', { ...word('current'), state: { state: 'orphaned' } }))).toBe(false);
  });

  it('comes after what needs work, in groups, a proposal for one to confirm staying work', () => {
    const groups = (showDone: boolean) => waitingGroups(queue(shown, { ...all, showDone }))?.map((group) => [group.kind, ...rows(group.rows)]);
    expect(groups(false)).toEqual([
      ['proposals', 'P1'],
      ['work', 'F3', 'F2', '  P2'],
      ['confirm', 'F1', 'F4'],
    ]);
    expect(groups(true)?.at(-1)).toEqual(['done', 'F5']);
    // None to confirm: the list is as it was.
    expect(waitingGroups(queue(review([finding('F2', 'G2')], []), all))).toBeNull();
  });

  it('goes on down the rows shown, wrapping, past what needs work', () => {
    expect(nextToConfirm(['F3', 'F2', 'F1', 'F4'], 'F1', shown.findings)).toBe('F4');
    expect(nextToConfirm(['F3', 'F2', 'F1', 'F4'], 'F4', shown.findings)).toBe('F1');
    expect(nextToConfirm(['F3', 'F2', 'F1'], 'F1', shown.findings)).toBeNull();
  });
});
