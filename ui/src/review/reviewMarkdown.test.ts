import { describe, expect, it } from 'vitest';
import type { ProblemElement, ProposalChange, Review, ReviewFinding, ReviewProposal } from '../core/Core';
import { translate } from '../i18n/messages';
import { reviewMarkdown } from './reviewMarkdown';

// The separator as it is in English, so the lists read as lists.
const t = (key: string, values: Record<string, string | number> = {}) =>
  key === 'listSeparator' ? ', ' : `${key}${Object.keys(values).length ? `(${Object.entries(values).map(([k, v]) => `${k}=${v}`).join(',')})` : ''}`;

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
  amended: [],
  stillApplies: null,
  noLongerApplies: null,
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
  requestNodes: [],
  open: null,
  marks: [],
  requests: [],
  nextRequest: 'R1',
};

describe('reviewMarkdown', () => {
  it('shows optional package omissions even without a blocked assessment', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: { ...review, marks: [{ node: { id: 'acp', identifier: 'ACP1', kind: null }, pass: null, profile: null, by: null, at: 1, client: 'c', state: { state: 'current' } }] as never, snapshots: [{
        node: 'g1', sccgVersion: '0.15.0', notPerformed: null, packages: [], passes: [],
      }, {
        node: 'g1', sccgVersion: '0.15.0', notPerformed: null,
        packages: [{ id: 'PROJECT_GLOSSARY', state: 'partial', omitted: { terms: 2 } }], passes: ['wording', 'support'],
      }], coverage: [{ node: 'g1', profile: 'claim_review', differentData: true, passes: [] }, { node: 'acp', profile: 'claim_review', differentData: true, passes: [] }, { node: 'g2', profile: 'claim_review', differentData: false, passes: [] }] },
      order: ['g1', 'g2'], nodeText: () => null, guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all', termName: () => null, time: String, t: t as never,
    });
    expect(text).toContain('mdPackageAvailability · g1 · SCCG 0.15.0\n\nreviewNoPassNow');
    expect(text).toContain('partial (terms × 2)');
    expect(text).toMatch(/mdJudgedOn\(passes=wording.*support\)/);
    expect(text).toContain('## G1\n\n- **reviewDifferentDataLine**');
    expect(text).toContain('- **reviewDifferentDataLine** — ACP1');
    // Not of G2, whose passes had the same data.
    expect(text.split('reviewDifferentDataLine')).toHaveLength(3);
  });

  it('lists findings by node in the argument order, escapes the reviewer’s text, and puts orphaned ones last', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review,
      order: ['g1', 'g2'],
      nodeText: (id) => (id === 'g1' ? 'The brake is safe' : null),
      guidelineTitle: (id) => (id === 'CL.1' ? 'Atomic claim' : null),
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text.indexOf('## G1: The brake is safe')).toBeLessThan(text.indexOf('## G2'));
    expect(text).toContain('Vague \\*claim\\*.');
    expect(text).toContain('**F1** (mdResolved, wording): CL.1 Atomic claim');
    expect(text).toContain('mdReviewers(names=Ana, Bo)');
    expect(text.indexOf('## mdOrphaned')).toBeGreaterThan(text.indexOf('## G2'));
    expect(text.endsWith('\n')).toBe(true);
  });

  it('names the agents apart from the people, and says what an agent filed, marked or made (FI5)', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: {
        ...review,
        findings: [finding('F1', 'g1', { client: 'claude-code' }), finding('F2', 'g2', { reviewer: null, client: 'codex' }), finding('F3', 'g2', { reviewer: 'Bo' })],
        marks: [{ node: { id: 'g1', identifier: 'G1', kind: 'goal' }, pass: 'structure', by: null, client: 'claude-code', at: 0, sccgVersion: '0.11.0', state: { state: 'current' }, profile: 'claim_review' }],
        proposals: [
          { id: 'P1', answers: ['F1'], changes: [{ command: 'x', elements: [{ id: 'g1', identifier: 'G1', kind: 'goal' }], texts: [], created: [] }] as never, by: null, client: 'claude-code', madeAt: 0, editedAt: null, status: { status: 'open' }, state: 'current', checking: false, reopens: false, held: null, renamed: [], after: null, chain: [], builtOnIt: [], pattern: null, why: null },
          // Started and unchanged: dropped, so its agent is not counted.
          { id: 'P2', answers: [], changes: [], by: 'Cy', client: 'gemini', madeAt: 0, editedAt: null, status: { status: 'open' }, state: 'current', checking: false, reopens: false, held: null, renamed: [], after: null, chain: [], builtOnIt: [], pattern: null, why: null },
        ],
        open: 'P2',
      },
      order: ['g1', 'g2'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('mdReviewers(names=Ana, Bo)  \nmdAgents(names=claude-code, codex)\n');
    // The person named through an agent is read with it.
    expect(text).toContain('  - mdFiledByAgentFor(reviewer=Ana,client=claude-code)');
    expect(text).toContain('  - mdFiledByAgent(client=codex)');
    expect(text).toContain('mdNothingFound(pass=structure) (mdMarkedByAgent(client=claude-code))');
    expect(text).toContain('  - mdMadeByAgent(client=claude-code)');
    expect(text).not.toContain('gemini');
    expect(text).not.toContain('Cy');
  });

  it('says a finding its agent withdrew is withdrawn, and what an amended one said before (#997)', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: {
        ...review,
        findings: [
          finding('F1', 'g1', {
            reviewer: null,
            client: 'claude',
            status: { status: 'withdrawn', at: 4 },
            amended: [{ at: 2, client: 'claude', guidelines: ['CL.2'], problem: 'Was *vague*.', repair: 'Said *this*.' }],
          }),
        ],
      },
      order: ['g1'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('mdWithdrawn');
    expect(text).not.toContain('mdResolved');
    expect(text).toContain(['  - mdEarlier(client=claude,time=t2): Was \\*vague\\*.', '    - mdRepair: Said \\*this\\*.', '    - CL.2'].join('\n'));
  });

  it('tags a finding saved citing several guidelines as from before SCCG 0.12, as the Review tab does (D2)', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: { ...review, findings: [finding('F1', 'g1', { guidelines: ['CL.1', 'CL.2'] }), finding('F2', 'g2')] },
      order: ['g1', 'g2'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('- **F1** (mdOpen, reviewSeveralTag, wording): CL.1; CL.2');
    expect(text).toContain('- **F2** (mdOpen, wording): CL.1');
  });

  it('names an agent with no name as one, never as a person (#965)', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: {
        ...review,
        findings: [finding('F1', 'g1', { reviewer: null, client: ' ', stillApplies: { at: 5, by: null, client: ' ' } })],
        marks: [{ node: { id: 'g1', identifier: 'G1', kind: 'goal' }, pass: 'structure', by: null, client: ' ', at: 0, sccgVersion: '0.11.0', state: { state: 'current' }, profile: 'claim_review' }],
        proposals: [
          { id: 'P1', answers: [], changes: [{ command: 'x', elements: [{ id: 'g1', identifier: 'G1', kind: 'goal' }], texts: [], created: [] }] as never, by: null, client: ' ', madeAt: 0, editedAt: null, status: { status: 'open' }, state: 'current', checking: false, reopens: false, held: null, renamed: [], after: null, chain: [], builtOnIt: [], pattern: null, why: null },
        ],
      },
      order: ['g1'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('mdAgents(names=agentsUnnamed)');
    expect(text).toContain('  - mdFiledByAgent(client=agentsUnnamedAfterAgent)');
    expect(text).toContain('mdStillAppliesByAgent(reviewer=,client=agentsUnnamedAfterAgent,time=t5)');
    expect(text).toContain('(mdMarkedByAgent(client=agentsUnnamedAfterAgent))');
    expect(text).toContain('  - mdMadeByAgent(client=agentsUnnamedAfterAgent)');
  });

  it('says why each proposal is proposed, as its maker wrote it, escaped (AU8)', () => {
    const made = (id: string, why: string | null) => ({
      id,
      answers: [],
      changes: [{ command: 'x', elements: [{ id: 'g1', identifier: 'G1', kind: 'goal' }], texts: [], created: [] }] as never,
      by: null,
      client: id === 'P1' ? 'claude-code' : null,
      madeAt: 0,
      editedAt: null,
      status: { status: 'open' as const },
      state: 'current' as const,
      checking: false, reopens: false,
      held: null,
      renamed: [],
      after: null,
      chain: [],
      builtOnIt: [],
      pattern: null,
      why,
    });
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: { ...review, findings: [], proposals: [made('P1', 'The *log* names it.\nSee HL-3.'), made('P2', null)] },
      order: ['g1'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('  - mdWhy: The \\*log\\* names it. See HL-3.\n');
    expect(text.match(/mdWhy/g)).toHaveLength(1);
  });

  it('lists marks by their own profile, stale ones marked, orphaned ones last; a proposal started and unchanged is left out', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: {
        ...review,
        findings: [],
        open: 'P1',
        proposals: [
          { id: 'P1', answers: [], changes: [], by: null, client: null, madeAt: 0, editedAt: null, status: { status: 'open' }, state: 'current', checking: false, reopens: false, held: null, renamed: [], after: null, chain: [], builtOnIt: [], pattern: null, why: null },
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
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('mdNothingFound(pass=claim\\_review:wording) (mdStale)');
    expect(text).toContain('## mdOrphaned');
    expect(text).toContain('— G9');
    expect(text).not.toContain('**P1**');
  });

  it('names a new pattern proposed by what its file says of itself (T8)', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: {
        ...review,
        findings: [],
        proposals: [
          {
            id: 'P1',
            answers: [],
            changes: [],
            by: null,
            client: 'claude-code',
            madeAt: 0,
            editedAt: null,
            status: { status: 'accepted', at: 1, by: 'Ana', revision: null },
            state: 'current',
            checking: false, reopens: false,
            held: null,
            renamed: [],
            after: null,
            chain: [],
            builtOnIt: [],
            pattern: { name: 'Argument over each command', identifier: 'argument-over-each-\u202Ecommand', version: '1.1', intent: null, nameLanguage: null, intentLanguage: null },
            // A lone carriage return ends a line in Markdown too: no line of its own (#1779).
            why: 'One.\r  2. Removes G7',
          },
        ],
      },
      order: ['g1'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain(
      '- **P1** (mdAccepted)\n  - proposalSummaryPattern(name=Argument over each command)\n  - proposalPatternVersion(identifier=argument-over-each-command,version=1.1)\n',
    );
    expect(text).toContain(': One.   2. Removes G7\n');
    expect(text).not.toContain('\r');
  });

  it('escapes the ids a report brings, which a hand-edited report may give', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: { ...review, findings: [finding('F*1', 'g1')] },
      order: ['g1'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? '',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('**F\\*1**');
  });

  it('lists the review requests, in the order asked, with how each ended (DL16)', () => {
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: {
        ...review,
        findings: [],
        requests: [
          { id: 'R1', scope: 'branch', nodes: ['g1', 'g2'], by: 'Cy', at: 1, status: { status: 'replaced', at: 2 } },
          { id: 'R2', scope: 'element', nodes: ['g2'], by: null, at: 2, status: { status: 'active' } },
        ],
      },
      order: ['g1', 'g2'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      identifierOf: (id) => id.toUpperCase(),
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('## mdRequests');
    expect(text).toContain('- **R1** (mdRequestReplaced, mdRequestBranch, mdAskedBy(name=Cy)): G1, G2');
    expect(text).toContain('- **R2** (mdRequestActive, mdRequestElement): G2');
    expect(text).toContain('mdReviewers(names=Cy)');
  });

  it('says who said an open finding no longer applies, when and why, and names them at the top (#832)', () => {
    const input = (more: { t: never; time: (at: number) => string }) =>
      reviewMarkdown({
        caseName: 'brake.sacm.xmi',
        review: {
          ...review,
          findings: [
            finding('F1', 'g1', { noLongerApplies: { at: 5, by: 'Dee', client: 'codex', reason: 'G1 names the *hazard* now.', against: null, standing: 'current' } }),
            // Not said once resolved: the person decided.
            finding('F2', 'g1', { noLongerApplies: { at: 6, by: null, client: 'cursor', reason: 'Gone.', against: null, standing: 'current' }, status: { status: 'resolved', at: 8, by: 'Bo', note: null } }),
          ],
        },
        order: ['g1'],
        nodeText: () => null,
        guidelineTitle: () => null,
        passName: (_, pass) => pass ?? 'all',
        termName: () => null,
        ...more,
      });
    const text = input({ t: t as never, time: (at) => `t${at}` });
    expect(text).toContain('- **F1** (mdOpen, mdSaidNoLonger, wording): CL.1');
    expect(text).toContain('  - mdNoLongerAppliesByAgentFor(reviewer=Dee,client=codex,time=t5): G1 names the \\*hazard\\* now.\n');
    expect(text).toContain('- **F2** (mdResolved, wording)');
    expect(text).not.toContain('time=t6');
    expect(text).toContain('mdAgents(names=codex, cursor)');
    const en = input({ t: ((key: never, values?: Record<string, string | number>) => translate('en', key, values)) as never, time: () => '10 Dec 2026' });
    expect(en).toContain('- **F1** (open, said no longer to apply, wording)');
    expect(en).toContain('  - No longer applies, said by Dee through the agent codex, 10 Dec 2026: G1 names the \\*hazard\\* now.\n');
    const ja = input({ t: ((key: never, values?: Record<string, string | number>) => translate('ja', key, values)) as never, time: () => '2026/12/10' });
    expect(ja).toContain('  - Dee がエージェント codex を通じて 2026/12/10 に、もう該当しないと報告: G1 names the \\*hazard\\* now.\n');
  });

  it('says a confirmed finding no longer applies, with the agent’s reason, and an open one’s word out of date (#1929)', () => {
    const word = (reason: string, standing: 'current' | 'outOfDate') => ({ at: 6, by: null, client: 'cursor', reason, against: null, standing });
    const text = reviewMarkdown({
      caseName: 'brake.sacm.xmi',
      review: {
        ...review,
        findings: [
          finding('F1', 'g1', { noLongerApplies: word('Gone.', 'current'), status: { status: 'resolved', at: 8, by: 'Bo', note: null, outcome: 'noLongerApplies' } }),
          finding('F2', 'g1', { noLongerApplies: word('Old.', 'outOfDate') }),
          finding('F3', 'g1', { doubt: 'undermining', noLongerApplies: word('Was so.', 'outOfDate'), status: { status: 'resolved', at: 8, by: 'Bo', note: null, outcome: 'fixed', confirmed: true } }),
          finding('F4', 'g1', { noLongerApplies: word('Split.', 'current'), status: { status: 'resolved', at: 8, by: 'Bo', note: null, outcome: 'noLongerApplies', confirmed: true, together: 3 } }),
        ],
      },
      order: ['g1'],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: (_, pass) => pass ?? 'all',
      termName: () => null,
      time: (at) => `t${at}`,
      t: t as never,
    });
    expect(text).toContain('- **F1** (reviewConfirmedTag, wording): CL.1');
    expect(text).toContain('client=cursor,time=t6): Gone.\n');
    expect(text).toContain('- **F3** (challengeFixedTag, reviewConfirmedTag, doubtUnderminingTag, wording)');
    expect(text).toContain('): Was so. (reviewNoteOutOfDate)');
    // Confirmed with two others in one step.
    expect(text).toContain('- **F4** (reviewConfirmedTogetherTag(count=3), wording): CL.1');
    expect(text).toContain('- **F2** (mdOpen, reviewNoteOutOfDateTag, wording): CL.1');
  });

  it('says who cited an open finding as filed again, and when, and names the citers at the top (MF18)', () => {
    const input = (more: { t: never; time: (at: number) => string }) =>
      reviewMarkdown({
        caseName: 'brake.sacm.xmi',
        review: {
          ...review,
          findings: [
            finding('F1', 'g1', { stillApplies: { at: 5, by: null, client: 'claude-code' } }),
            finding('F2', 'g1', { stillApplies: { at: 6, by: 'Dee', client: 'codex' } }),
            // Not said once resolved or changed since, as in the Review tab: a
            // person judges it again. Its citers still reviewed.
            finding('F3', 'g2', { stillApplies: { at: 7, by: 'Eve', client: 'gemini' }, status: { status: 'resolved', at: 8, by: 'Bo', note: null } }),
            finding('F4', 'g2', { stillApplies: { at: 9, by: null, client: 'cursor' }, state: { state: 'stale', changes: [{ change: 'statement' }] } }),
          ],
        },
        order: ['g1', 'g2'],
        nodeText: () => null,
        guidelineTitle: () => null,
        passName: (_, pass) => pass ?? 'all',
        termName: () => null,
        ...more,
      });
    const text = input({ t: t as never, time: (at) => `t${at}` });
    // On the finding, under what it says, as the Review tab's detail has it.
    expect(text).toContain(
      ['- **F1** (mdOpen, mdCitedAgain, wording): CL.1', '  - mdProblem: Vague \\*claim\\*.', '  - mdStillAppliesByAgent(reviewer=,client=claude-code,time=t5)', ''].join('\n'),
    );
    expect(text).toContain('- **F2** (mdOpen, mdCitedAgain, wording): CL.1');
    expect(text).toContain('  - mdStillAppliesByAgentFor(reviewer=Dee,client=codex,time=t6)');
    expect(text).toContain('- **F3** (mdResolved, wording)');
    expect(text).toContain('- **F4** (mdOpen, mdStaleFiled, wording)');
    expect(text).not.toContain('time=t7');
    expect(text).not.toContain('time=t9');
    expect(text).toContain('mdReviewers(names=Ana, Bo, Dee, Eve)  \nmdAgents(names=claude-code, codex, cursor, gemini)\n');

    // In the interface's words, English and Japanese.
    const en = input({ t: ((key: never, values?: Record<string, string | number>) => translate('en', key, values)) as never, time: () => '7 Dec 2026' });
    expect(en).toContain('- **F1** (open, cited again, wording)');
    expect(en).toContain('  - Still applies, said by the agent claude-code, 7 Dec 2026\n');
    expect(en).toContain('  - Still applies, said by Dee through the agent codex, 7 Dec 2026\n');
    expect(en).toContain('Agents: claude-code, codex, cursor, gemini');
    const ja = input({ t: ((key: never, values?: Record<string, string | number>) => translate('ja', key, values)) as never, time: () => '2026/12/7' });
    expect(ja).toContain('- **F1** (未解決、再び指摘、wording)');
    expect(ja).toContain('  - エージェント claude-code が 2026/12/7 に、まだ該当すると確認\n');
    expect(ja).toContain('  - Dee がエージェント codex を通じて 2026/12/7 に、まだ該当すると確認\n');
  });

  it('says a proposal’s changes in order, a node an earlier change added named as added, in the case and in a pattern file', () => {
    const goal = { id: 'g1', identifier: 'G1', kind: 'goal' } as const;
    const added = { id: 'g_new', identifier: null, kind: null };
    const change = (command: string, elements: ProblemElement[], extra: Partial<ProposalChange> = {}): ProposalChange => ({
      command,
      kind: null,
      field: null,
      patternTopic: null,
      replaced: null,
      artifactField: null,
      multiplicity: null,
      asContext: false,
      theCase: false,
      texts: [],
      textLanguages: [],
      elements,
      created: [],
      patternValues: [],
      patternInstances: [],
      ...extra,
    });
    const proposal: ReviewProposal = {
      id: 'P1',
      answers: [],
      changes: [
        change('add', [goal], { kind: 'goal', created: ['g_new'] }),
        change('setText', [added], { field: 'statement', texts: ['The brake holds.'] }),
        // Neither the case nor an earlier change has it.
        change('remove', [{ id: 'lost', identifier: null, kind: null }]),
        // Two Goals added with identifiers: named by them, as the Review tab's detail names them.
        change('add', [goal], { kind: 'goal', created: ['g9'] }),
        change('setText', [{ id: 'g9', identifier: null, kind: null }], { field: 'identifier', texts: ['G9'] }),
        change('add', [{ id: 'g9', identifier: null, kind: null }], { kind: 'goal', created: ['g10'] }),
        change('setText', [{ id: 'g10', identifier: null, kind: null }], { field: 'identifier', texts: ['G10'] }),
        change('setText', [{ id: 'g10', identifier: null, kind: null }], { field: 'statement', texts: ['The pedal is read.'] }),
      ],
      by: 'Ana',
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
    };
    const markdown = (pattern: boolean) =>
      reviewMarkdown({
        caseName: 'brake.sacm.xmi',
        review: { ...review, findings: [], proposals: [proposal] },
        order: ['g1'],
        nodeText: () => null,
        guidelineTitle: () => null,
        passName: (_, pass) => pass ?? 'all',
        termName: () => null,
        time: (at) => `t${at}`,
        t: ((key: never, values?: Record<string, string | number>) => translate('en', key, values, pattern)) as never,
      });
    // Each finding it answers is named (#1929).
    proposal.answers = ['F1', 'F2'];
    expect(markdown(false)).toContain('- **P1** (open), answers F1, F2\n');
    proposal.answers = [];
    expect(markdown(false)).toContain(
      ['- **P1** (open)', '  1. Adds a new Goal under G1', '  2. Sets the statement of the node added by change 1', '  3. Removes a node the case does not have and what is under it', ''].join('\n'),
    );
    expect(markdown(false)).toContain(
      [
        '  4. Adds a new Goal under G1',
        '  5. Sets the identifier of G9 (new)',
        '  6. Adds a new Goal under G9 (new)',
        '  7. Sets the identifier of G10 (new)',
        '  8. Sets the statement of G10 (new)',
        '',
      ].join('\n'),
    );
    expect(markdown(true)).toContain('  3. Removes a node the pattern does not have and what is under it\n');
  });

  it('says what was decided of a report a change affects, for what, why and by whom (#1489)', () => {
    const decided: Review = {
      ...review,
      findings: [],
      decisions: [
        {
          report: 'ART',
          name: 'Fault test FIT-07',
          change: 'Baseline 4.3',
          about: [{ key: 'bcu', name: 'Brake unit', examined: ['4.2'], now: '4.3' }],
          decision: { verdict: 'stillValid', reason: 'Logging *only*.', by: 'Bo', at: 5, suggestedBy: 'Claude Code' },
        },
        { report: 'ART2', name: null, change: 'Baseline 4.3', about: [{ key: 'bcu', name: null, examined: ['4.1', '4.2'], now: '4.3' }], decision: { verdict: 'needsUpdate', reason: null, by: null, at: 6, suggestedBy: null } },
      ],
      suggestions: [
        { report: 'ART3', name: 'DFA-03', change: 'Baseline 4.4', about: [{ key: 'bcu', name: null, examined: ['4.2'], now: '4.4' }], question: 'q', suggestion: { verdict: 'stillValid', reason: 'Supplies *kept*.', client: 'Other agent', at: 7 } },
      ],
    };
    const markdown = reviewMarkdown({
      caseName: 'Case',
      review: decided,
      order: [],
      nodeText: () => null,
      guidelineTitle: () => null,
      passName: () => '',
      termName: () => null,
      time: (at) => `T${at}`,
      t,
    });
    expect(markdown).toContain(
      [
        '## mdDecisions',
        '',
        '- **Fault test FIT-07** (changesStillValid, Baseline 4.3): Brake unit changesFromTo(from=4.2,to=4.3)',
        '  - changesReason: Logging \\*only\\*.',
        '  - changesSuggestedBy(client=Claude Code)',
        '  - changesAcceptedBy(name=Bo,when=T5)',
        '- **ART2** (changesNeedsUpdate, Baseline 4.3): bcu changesFromTo(from=4.1, 4.2,to=4.3)',
        '  - changesDecidedAt(name=,when=T6)',
      ].join('\n'),
    );
    // One that waits is there too, for whichever change, and its agent among them.
    expect(markdown).toContain(
      ['## mdSuggestions', '', '- **DFA-03** (changesStillValid, Baseline 4.4): bcu changesFromTo(from=4.2,to=4.4)', '  - changesReason: Supplies \\*kept\\*.', '  - changesSuggestedBy(client=Other agent), T7'].join('\n'),
    );
    expect(markdown).toContain('mdAgents(names=Claude Code, Other agent)');
    expect(markdown).toContain('mdReviewers(names=Bo)');
  });
});
