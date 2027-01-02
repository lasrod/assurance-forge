import { describe, expect, it } from 'vitest';
import { translate, type MessageKey } from '../i18n/messages';
import type { OutlineRelation, Review } from '../core/Core';
import { activityOf, beingChecked, checkingNode, GONE_AFTER, holdsNotices, nodeChecks, nodesUnder, pickedUp, QUIET_AFTER, requestNodes, requestProgress, requestState, requestWhat, wholeCase, type AgentsLinkState, type RequestState } from './reviewRequest';
import { reviewStatusText } from './ReviewStatus';

const row = (id: string, level: number, reference = false, relation: OutlineRelation | null = reference ? 'supports' : null) => ({ id, level, reference, relation });

// G1 ─ S1 ─ G2 ─ Sn1
//           │    └ C1 (its own row; also under G3, as a reference)
//           └ G3 ─ Sn2
//                └ ↪ C1
// G9 (a second tree)
const ROWS = [
  row('G1', 1),
  row('S1', 2),
  row('G2', 3),
  row('Sn1', 4),
  row('C1', 4),
  row('G3', 3),
  row('Sn2', 4),
  row('C1', 4, true, 'inContextOf'),
  row('G9', 1),
];

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

describe('which nodes a review request covers (DL16)', () => {
  it('everything under a node, as the navigator nests it, in its order', () => {
    expect(nodesUnder(ROWS, 'G1')).toEqual(['S1', 'G2', 'Sn1', 'C1', 'G3', 'Sn2']);
    expect(nodesUnder(ROWS, 'G2')).toEqual(['Sn1', 'C1']);
    expect(nodesUnder(ROWS, 'Sn1')).toEqual([]);
    expect(nodesUnder(ROWS, 'unknown')).toEqual([]);
  });

  it('a node under it by a second parent, with what is under that node', () => {
    // C1 is G3's too: listed once, by its own row's place.
    expect(nodesUnder(ROWS, 'G3')).toEqual(['C1', 'Sn2']);
    const shared = [row('G1', 1), row('G2', 2), row('S2', 3), row('Sn1', 4), row('G3', 2), row('S2', 3, true)];
    expect(nodesUnder(shared, 'G3')).toEqual(['S2', 'Sn1']);
  });

  it('not a challenger, or a node joined by a neutral line, listed under it only so that its line has a row (#1291)', () => {
    // CG challenges G2 and G5 and is drawn beside G2, with its counter evidence; N is joined to G5 by a neutral line.
    const rows = [
      row('G1', 1),
      row('G2', 2),
      row('CG', 3, false, 'challenges'),
      row('CE', 4),
      row('G5', 2),
      row('Sn5', 3),
      row('CG', 3, true, 'challenges'),
      row('CG', 3, true, 'challengesLine'),
      row('N', 3, true, 'neutral'),
      row('N', 1),
    ];
    expect(nodesUnder(rows, 'G5')).toEqual(['Sn5']);
    // Where it is drawn, it is part of the branch, as before.
    expect(nodesUnder(rows, 'G2')).toEqual(['CG', 'CE']);
  });

  it('the element first, then what the scope adds', () => {
    expect(requestNodes(ROWS, [], 'G2', 'element')).toEqual(['G2']);
    expect(requestNodes(ROWS, [], 'G2', 'branch')).toEqual(['G2', 'Sn1', 'C1']);
    expect(requestNodes(ROWS, [], 'G2', 'case')).toEqual(['G1', 'S1', 'G2', 'Sn1', 'C1', 'G3', 'Sn2', 'G9']);
    expect(wholeCase(ROWS)).toHaveLength(8);
    // An ACP's description goes with the node its line leaves.
    const described = [{ id: 'ACP1', from: ['S1'] }, { id: 'ACP2', from: ['G2'] }];
    expect(requestNodes(ROWS, described, 'G2', 'element')).toEqual(['G2']);
    expect(requestNodes(ROWS, described, 'G2', 'branch')).toEqual(['G2', 'ACP2', 'Sn1', 'C1']);
    expect(requestNodes(ROWS, described, 'G2', 'case')).toEqual(['G1', 'S1', 'ACP1', 'G2', 'ACP2', 'Sn1', 'C1', 'G3', 'Sn2', 'G9']);
    expect(requestNodes(ROWS, described, 'ACP1', 'branch')).toEqual(['ACP1']);
    // One on lines from two nodes is in the branch of each, and once in the case.
    const shared = [{ id: 'ACP3', from: ['G2', 'G3'] }];
    expect(requestNodes(ROWS, shared, 'G2', 'branch')).toEqual(['G2', 'ACP3', 'Sn1', 'C1']);
    expect(requestNodes(ROWS, shared, 'G3', 'branch')).toEqual(['G3', 'ACP3', 'C1', 'Sn2']);
    expect(requestNodes(ROWS, shared, 'G2', 'case')).toEqual(['G1', 'S1', 'G2', 'ACP3', 'Sn1', 'C1', 'G3', 'Sn2', 'G9']);
  });
});

describe('what a request covers, and how far it has come (DL16)', () => {
  it('names the request and what it covers', () => {
    expect(requestWhat({ scope: 'element', nodes: ['G2'] }, 'Goal G2', t)).toBe('Goal G2');
    expect(requestWhat({ scope: 'branch', nodes: ['G2', 'Sn1', 'C1'] }, 'Goal G2', t)).toBe('Goal G2 and the 2 under it');
    expect(requestWhat({ scope: 'branch', nodes: ['G2', 'Sn1'] }, 'Goal G2', t)).toBe('Goal G2 and the one under it');
    expect(requestWhat({ scope: 'case', nodes: ['G1', 'G2'] }, 'Goal G2', t)).toBe('the whole case');
  });

  it('in Japanese', () => {
    const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
    expect(requestWhat({ scope: 'branch', nodes: ['G2', 'Sn1', 'C1'] }, 'ゴール G2', ja)).toBe('ゴール G2 とその下の 2 件');
  });

  const element = (id: string) => ({ id, identifier: id, kind: 'goal' as const });
  const mark = (node: string, at: number, pass: string | null = null) => ({ node: element(node), at, pass, state: { state: 'current' }, profile: null }) as Review['marks'][number];
  const finding = (node: string, filedAt: number, pass: string | null = null, cited: number | null = null) =>
    ({
      node: element(node),
      filedAt,
      pass,
      status: { status: 'open' },
      state: { state: 'current' },
      profile: null,
      stillApplies: cited === null ? null : { at: cited, by: null, client: null },
    }) as Review['findings'][number];
  // G2 a claim of four passes; Sn1 and C1 of profiles with none; N1 a neutral node, with no profile.
  const CLAIM = ['p1', 'p2', 'p3', 'p4'];
  const requestNodes: Review['requestNodes'] = [
    { id: 'G2', profile: 'claim_review', passes: CLAIM },
    { id: 'Sn1', profile: 'evidence_review', passes: [] },
    { id: 'C1', profile: 'context_review', passes: [] },
    { id: 'N1', profile: null, passes: [] },
  ];

  it('a node of a profile with no passes is checked at its first finding or mark since the request, by anyone (RP2)', () => {
    const ask = { nodes: ['Sn1', 'C1'], at: 1000 };
    const review = {
      requestNodes,
      // Before the request: not this one's.
      marks: [mark('Sn1', 999), mark('C1', 1000)],
      findings: [finding('Sn1', 999), finding('G9', 2000)],
    };
    const before = requestProgress(ask, review);
    expect([...before.checked]).toEqual(['C1']);
    expect(before.done).toBe(false);
    expect(before.findings).toBe(0);
    const after = requestProgress(ask, { ...review, findings: [...review.findings, finding('Sn1', 1500)] });
    expect([...after.checked]).toEqual(['Sn1', 'C1']);
    expect(after.done).toBe(true);
    expect(after.findings).toBe(1);
    expect(after.lastFiled).toBe(1500);
  });

  it('a node of a profile with passes is checked only once every pass has filed: before that, being checked (RP2)', () => {
    const ask = { nodes: ['G2'], at: 1000 };
    const progress = (marks: Review['marks'], findings: Review['findings']) => requestProgress(ask, { requestNodes, marks, findings });
    // One pass of four: being checked, not checked, and not done.
    const one = progress([], [finding('G2', 1100, 'p1')]);
    expect([...one.checked]).toEqual([]);
    expect([...one.being]).toEqual(['G2']);
    expect(one.done).toBe(false);
    // A pass filed before the request does not count.
    const three = progress([mark('G2', 1200, 'p2'), mark('G2', 900, 'p3')], [finding('G2', 1100, 'p1'), finding('G2', 1300, 'p1')]);
    expect([...three.being]).toEqual(['G2']);
    expect(three.findings).toBe(2);
    // Each pass filed: by a finding, a mark, or a citation of an earlier finding (MF18).
    const all = progress([mark('G2', 1200, 'p2'), mark('G2', 1250, 'p3')], [finding('G2', 1100, 'p1'), finding('G2', 500, 'p4', 1400)]);
    expect([...all.checked]).toEqual(['G2']);
    expect([...all.being]).toEqual([]);
    expect(all.done).toBe(true);
    expect(all.findings).toBe(1);
    expect(all.lastFiled).toBe(1400);
  });

  it('counts a pass that said an earlier finding no longer applies as filed, as a citation is (#832)', () => {
    const ask = { nodes: ['G2'], at: 1000 };
    const said = { ...finding('G2', 500, 'p4'), id: 'F9', noLongerApplies: { at: 1400, by: null, client: 'codex', reason: 'Fixed.' } } as Review['findings'][number];
    const all = requestProgress(ask, { requestNodes, marks: [mark('G2', 1200, 'p2'), mark('G2', 1250, 'p3')], findings: [finding('G2', 1100, 'p1'), said] });
    expect([...all.checked]).toEqual(['G2']);
    expect(all.findings).toBe(1);
    expect(all.lastFiled).toBe(1400);
    expect(nodeChecks({ requestNodes, marks: [], findings: [said] }, () => null, [ask]).get('G2')?.cited.has(said.id)).toBe(true);
  });

  it('counts a pass as filed once each guideline of it is assessed, a cannot_judge too, so it finishes the request (D3, L6c)', () => {
    const ask = { nodes: ['G2'], at: 1000 };
    const assessment = (pass: string, at: number, code: 'no_finding' | 'cannot_judge') =>
      ({ node: element('G2'), pass, at, guideline: 'CL.5', code, state: { state: 'current' }, profile: null }) as NonNullable<Review['assessments']>[number];
    // p4 left with only a guideline that could not be judged, every other pass filed.
    const marks = [mark('G2', 1200, 'p2'), mark('G2', 1250, 'p3')];
    const findings = [finding('G2', 1100, 'p1')];
    const coverage = [{ node: 'G2', profile: 'claim_review', passes: [{ pass: 'p4', guidelines: [{ guideline: 'CL.5', assessed: null }], completed: false, clean: false }], differentData: false }];
    const open = requestProgress(ask, { requestNodes, marks, findings, coverage });
    expect([...open.being]).toEqual(['G2']);
    const all = requestProgress(ask, { requestNodes, marks, findings, coverage, assessments: [assessment('p4', 1500, 'cannot_judge')] });
    expect([...all.checked]).toEqual(['G2']);
    expect(all.done).toBe(true);
    expect(all.lastFiled).toBe(1500);
    // One assessed before the request does not count.
    const before = requestProgress(ask, { requestNodes, marks, findings, coverage, assessments: [assessment('p4', 900, 'no_finding')] });
    expect(before.done).toBe(false);
  });

  it('counts no finding its reviewer withdrew: it checks no pass and is not filed (#997)', () => {
    const ask = { nodes: ['Sn1'], at: 1000 };
    const withdrawn = { ...finding('Sn1', 1500), status: { status: 'withdrawn', at: 1600 } } as Review['findings'][number];
    const progress = requestProgress(ask, { requestNodes, marks: [], findings: [withdrawn] });
    expect([...progress.checked]).toEqual([]);
    expect(progress.findings).toBe(0);
    expect(progress.done).toBe(false);
  });

  it('leaves out a node no packet is of, and counts none until the core has said the passes', () => {
    const progress = requestProgress({ nodes: ['Sn1', 'N1', 'Gone'], at: 0 }, { requestNodes, marks: [mark('Sn1', 1)], findings: [finding('N1', 2)] });
    expect(progress.nodes).toEqual(['Sn1']);
    expect([...progress.checked]).toEqual(['Sn1']);
    expect(progress.done).toBe(true);
    expect(progress.findings).toBe(0);
    // Nothing that can be reviewed is never done.
    expect(requestProgress({ nodes: ['N1'], at: 0 }, { requestNodes, marks: [], findings: [] }).done).toBe(false);
    expect(requestProgress({ nodes: ['Sn1'], at: 0 }, null)).toMatchObject({ nodes: [], done: false, filed: false });
  });
});

describe('how far a challenge request has come (CR6, CR10 of the challenge round)', () => {
  const element = (id: string) => ({ id, identifier: id, kind: 'goal' as const });
  const challenge = (id: string, node: string, filedAt: number, more: Partial<Review['findings'][number]> = {}) =>
    ({ id, node: element(node), filedAt, pass: null, doubt: 'rebutting', status: { status: 'open' }, state: { state: 'current' }, profile: null, stillApplies: null, noLongerApplies: null, ...more }) as Review['findings'][number];
  const challenged = (node: string, at: number) => ({ node: element(node), at, pass: null, state: { state: 'current' }, profile: null }) as Review['marks'][number];
  // What the core says of each node: challenged or not; C1 has no SU.1 and is not counted.
  const requestNodes: Review['requestNodes'] = [
    { id: 'G2', profile: 'claim_review', passes: [], challenged: true },
    { id: 'Sn1', profile: 'evidence_review', passes: [], challenged: false },
    { id: 'C1', profile: 'context_review', passes: [] },
  ];
  const ask = { nodes: ['G2', 'Sn1', 'C1'], at: 1000 };

  it('counts the nodes the core says can be challenged, those challenged, and the challenges open on them', () => {
    const progress = requestProgress(
      ask,
      {
        requestNodes,
        marks: [],
        challenged: [challenged('Sn1', 900)],
        findings: [
          challenge('F1', 'G2', 1100),
          // Open, though filed before the request: it still waits.
          challenge('F2', 'Sn1', 500),
          challenge('F3', 'Sn1', 1200, { status: { status: 'resolved', at: 1300, by: null, note: 'No.', outcome: 'refuted' } }),
          challenge('F4', 'G2', 1150, { status: { status: 'resolved', at: 1300, by: null, note: null, outcome: 'recorded', counterGoal: 'CG1' }, recordedGone: true }),
          challenge('F5', 'G2', 1150, { state: { state: 'orphaned' } }),
          challenge('F6', 'C1', 1100),
          // No doubt: a finding, not a challenge.
          { ...challenge('F7', 'G2', 1100), doubt: undefined },
        ],
      },
      'challenge',
    );
    expect(progress.nodes).toEqual(['G2', 'Sn1']);
    expect([...progress.checked]).toEqual(['G2']);
    expect([...progress.being]).toEqual([]);
    expect(progress.done).toBe(false);
    // F1, F4 and F3: G2's and Sn1's since the request; F5's node is gone but it was filed.
    expect(progress.findings).toBe(4);
    // F1, F2 and F4 (open again); F5's element is gone.
    expect(progress.open).toBe(3);
    expect(progress.lastFiled).toBe(1200);
  });

  it('is done once every node is challenged; as a review it counts no challenge open', () => {
    const all = requestNodes.map((node) => (node.challenged === undefined ? node : { ...node, challenged: true }));
    expect(requestProgress(ask, { requestNodes: all, marks: [], findings: [] }, 'challenge').done).toBe(true);
    expect(requestProgress(ask, { requestNodes, marks: [], findings: [challenge('F1', 'G2', 1100)] }).open).toBe(0);
  });
});

describe('the state of a review request, derived from the review and what agents did on it (RP1, RP3, step 2)', () => {
  const ask = { id: 'R2', nodes: ['G2', 'Sn1'], at: 10_000 };
  const requestNodes: Review['requestNodes'] = [
    { id: 'G2', profile: 'claim_review', passes: ['p1', 'p2'] },
    { id: 'Sn1', profile: 'evidence_review', passes: [] },
  ];
  const node = (id: string) => ({ id, identifier: id, kind: 'goal' as const });
  const progress = (findings: Array<[string, number, string | null]> = []) =>
    requestProgress(ask, {
      requestNodes,
      marks: [],
      findings: findings.map(([id, filedAt, pass]) => ({ node: node(id), filedAt, pass, status: { status: 'open' }, state: { state: 'current' }, profile: null, stillApplies: null, noLongerApplies: null }) as unknown as Review['findings'][number]),
    });
  const link = (more: Partial<AgentsLinkState> = {}): AgentsLinkState => ({ on: true, listening: true, pairing: null, paired: false, activity: null, ...more });
  const did = (pickedUp: number, last = pickedUp) => ({ pickedUp, last });

  it('waits until an agent calls for it or files since the request', () => {
    expect(requestState(ask, progress(), link(), 20_000)).toEqual({ state: 'waiting' });
    expect(pickedUp(ask, progress(), null)).toBe(false);
    expect(pickedUp(ask, progress(), did(10_000))).toBe(true);
    expect(requestState(ask, progress(), link({ activity: did(10_000) }), 20_000)).toEqual({ state: 'working' });
    expect(pickedUp(ask, progress([['G2', 11_000, 'p1']]), null)).toBe(true);
  });

  it('takes only what the core said of this request: not an earlier one, nor one asked before it', () => {
    const activity = { request: 'R2', asked: 10_000, client: 'claude-code', title: null, pickedUp: 12_000, last: 13_000, node: 'G2' };
    expect(activityOf(ask, activity)).toBe(activity);
    expect(activityOf(ask, { ...activity, request: 'R1' })).toBeNull();
    // R2 again, from a report opened in place of the review: asked at
    // another time, so another R2, whether before or after this one.
    expect(activityOf({ id: 'R2', at: 9_000 }, activity)).toBeNull();
    expect(activityOf({ id: 'R2', at: 14_000 }, activity)).toBeNull();
    expect(activityOf(ask, null)).toBeNull();
  });

  it('is in progress while the last call for it is within two minutes, and quiet after, by the minute', () => {
    expect(requestState(ask, progress(), link({ activity: did(11_000, 12_000) }), 12_000 + QUIET_AFTER)).toEqual({ state: 'working' });
    expect(requestState(ask, progress(), link({ activity: did(12_000) }), 12_000 + QUIET_AFTER + 1)).toEqual({ state: 'quiet', minutes: 2 });
    expect(requestState(ask, progress(), link({ activity: did(12_000) }), 12_000 + 4 * 60_000 + 30_000)).toEqual({ state: 'quiet', minutes: 4 });
    // A filing is activity too.
    expect(requestState(ask, progress([['G2', 30_000, 'p1']]), link({ activity: did(12_000) }), 30_000 + 60_000)).toEqual({ state: 'working' });
  });

  it('says the node being checked while it is worked on or quiet, until that node is checked', () => {
    const working = { state: 'working' } as const;
    expect(checkingNode(working, progress(), 'G2')).toBe('G2');
    expect(checkingNode({ state: 'quiet', minutes: 3 }, progress(), 'G2')).toBe('G2');
    // One pass of two filed: still being checked.
    expect(checkingNode(working, progress([['G2', 11_000, 'p1']]), 'G2')).toBe('G2');
    // Both: checked, and no longer said.
    expect(
      checkingNode(
        working,
        progress([
          ['G2', 11_000, 'p1'],
          ['G2', 12_000, 'p2'],
        ]),
        'G2',
      ),
    ).toBeNull();
    expect(checkingNode(working, progress(), null)).toBeNull();
    // A node the request does not count, or a state that is not worked on.
    expect(checkingNode(working, progress(), 'G9')).toBeNull();
    for (const state of [{ state: 'waiting' }, { state: 'off' }, { state: 'unreachable' }, { state: 'unpaired' }, { state: 'done' }] as const)
      expect(checkingNode(state, progress(), 'G2')).toBeNull();
  });

  it('marks each node an agent is on as being checked before anything is filed, until it is checked (#2040)', () => {
    const working = { state: 'working' } as const;
    const being = (...args: Parameters<typeof beingChecked>) => [...beingChecked(...args)];
    expect(being(working, progress(), 'review', ['G2', 'G9'])).toEqual(['G2']);
    expect(being({ state: 'quiet', minutes: 3 }, progress(), 'review', ['G2'])).toEqual(['G2']);
    expect(being({ state: 'quiet', minutes: GONE_AFTER - 1 }, progress(), 'review', ['G2'])).toEqual(['G2']);
    expect(being({ state: 'quiet', minutes: GONE_AFTER }, progress(), 'review', ['G2'])).toEqual([]);
    expect(being(working, progress(), 'review', [])).toEqual([]);
    const checked = progress([
      ['G2', 11_000, 'p1'],
      ['G2', 12_000, 'p2'],
    ]);
    expect(being(working, checked, 'review', ['G2'])).toEqual([]);
    // What was filed in part stays, whether or not its agent is heard.
    const part = progress([['G2', 11_000, 'p1']]);
    expect(being(working, part, 'review', [])).toEqual(['G2']);
    expect(being({ state: 'off' }, part, 'review', [])).toEqual(['G2']);
    for (const state of [{ state: 'off' }, { state: 'unreachable' }, { state: 'unpaired' }] as const) expect(being(state, progress(), 'review', ['G2'])).toEqual([]);
    expect(being(working, progress(), 'challenge', ['G2'])).toEqual([]);
  });

  it('says the agents are off, not listening or not paired, as known; done before any', () => {
    expect(requestState(ask, progress(), link({ on: false }), 20_000)).toEqual({ state: 'off' });
    expect(requestState(ask, progress(), link({ listening: false }), 20_000)).toEqual({ state: 'unreachable' });
    // Dialing before it was ever paired: the agent has yet to be given the code.
    expect(requestState(ask, progress(), link({ listening: false, pairing: { state: 'dialing' } }), 20_000)).toEqual({ state: 'waiting' });
    expect(requestState(ask, progress(), link({ listening: false, pairing: { state: 'dialing' }, paired: true }), 20_000)).toEqual({ state: 'unpaired' });
    expect(requestState(ask, progress(), link({ listening: false, pairing: { state: 'blocked' } }), 20_000)).toEqual({ state: 'unpaired' });
    expect(requestState(ask, progress(), link({ pairing: { state: 'refused' } }), 20_000)).toEqual({ state: 'unpaired' });
    expect(requestState(ask, progress(), link({ pairing: { state: 'connected' }, activity: did(15_000) }), 20_000)).toEqual({ state: 'working' });
    const done = progress([
      ['G2', 11_000, 'p1'],
      ['G2', 12_000, 'p2'],
      ['Sn1', 13_000, null],
    ]);
    expect(done.done).toBe(true);
    expect(requestState(ask, done, link({ on: false }), 20_000)).toEqual({ state: 'done' });
  });

  it('holds the notices of what is filed only while it waits or is worked on (RP11)', () => {
    expect(holdsNotices({ state: 'waiting' })).toBe(true);
    expect(holdsNotices({ state: 'working' })).toBe(true);
    for (const state of [{ state: 'quiet', minutes: 3 }, { state: 'off' }, { state: 'unreachable' }, { state: 'unpaired' }, { state: 'done' }] as const)
      expect(holdsNotices(state)).toBe(false);
    expect(holdsNotices(null)).toBe(false);
  });
});

describe('the status bar says the state in words (RP1, RP3)', () => {
  const shown = (state: RequestState) => reviewStatusText({ id: 'R2', state, checked: 3, total: 5 }, t);
  it('distinguishes pickup, a cited file request and a reported read for both kinds', () => {
    for (const kind of ['review', 'challenge'] as const) {
      const start = { id: 'R1', kind, state: { state: 'working' } as const, checked: 0, total: 57, last: 1 };
      const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
      expect(reviewStatusText(start, t)).toContain('started');
      expect(reviewStatusText(start, ja)).toContain('開始');
      const file = { ...start, node: 'Sn4', reading: 'requested' as const };
      expect(reviewStatusText(file, t)).toContain('Reading file for Sn4');
      expect(reviewStatusText(file, ja)).toContain('Sn4 のファイルを確認中');
      const report = { ...file, reading: 'reported' as const };
      expect(reviewStatusText(report, t)).toContain('Agent reports reading file for Sn4');
      expect(reviewStatusText(report, ja)).toContain('エージェントの報告');
      expect(reviewStatusText({ ...report, state: { state: 'quiet', minutes: 5 } }, t)).toContain('last activity 5 min ago');
    }
  });
  it('does not say an agent started when only a person has filed', () => {
    const byHand = { id: 'R1', checked: 0, total: 5 };
    expect(reviewStatusText({ ...byHand, state: { state: 'working' } }, t)).toBe('Review R1: 0 of 5 checked');
    expect(reviewStatusText({ ...byHand, state: { state: 'quiet', minutes: 3 } }, t)).toBe('Review R1: 0 of 5 checked, last activity 3 min ago');
  });
  it('in English', () => {
    expect(shown({ state: 'waiting' })).toBe('Review R2: waiting for your agent');
    expect(shown({ state: 'working' })).toBe('Review R2: 3 of 5 checked');
    expect(shown({ state: 'quiet', minutes: 4 })).toBe('Review R2: 3 of 5 checked, last activity 4 min ago');
    expect(shown({ state: 'off' })).toBe('Review R2: agents are off');
    expect(shown({ state: 'unreachable' })).toBe("Review R2: agents can't connect");
    expect(shown({ state: 'unpaired' })).toBe('Review R2: pairing lost');
    expect(shown({ state: 'done' })).toBe('Review R2 finished: 3 of 5 checked');
  });
  it('in Japanese', () => {
    const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
    expect(reviewStatusText({ id: 'R2', state: { state: 'quiet', minutes: 4 }, checked: 3, total: 5 }, ja)).toBe(
      'レビュー R2：5 件中 3 件を確認済み、最後の動きは 4 分前',
    );
  });
});
