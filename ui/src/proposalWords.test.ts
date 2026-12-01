import { describe, expect, it } from 'vitest';
import type { ProblemElement, ProposalChange, ReviewFinding, ReviewProposal } from './core/Core';
import { translate } from './i18n/messages';
import { changeWords, proposalSummary, proposalWords, touching } from './proposalWords';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
const node = (id: string, identifier: string | null = id): ProblemElement => ({ id, identifier, kind: identifier ? 'goal' : null });
const change = (command: string, elements: ProblemElement[], extra: Partial<ProposalChange> = {}): ProposalChange => ({
  command,
  kind: null,
  field: null,
  elements,
  created: [],
  ...extra,
});
const noTerms = () => null;

const proposal = (id: string, changes: ProposalChange[], extra: Partial<ReviewProposal> = {}): ReviewProposal => ({
  id,
  answers: null,
  changes,
  by: null,
  client: null,
  madeAt: 0,
  editedAt: null,
  status: { status: 'open' },
  state: 'current',
  ...extra,
});

describe('a proposal’s changes in words (PP10)', () => {
  it('names the nodes as the view draws them', () => {
    expect(changeWords(change('setText', [node('G3')], { field: 'statement' }), en, noTerms)).toBe('Sets the statement of G3');
    expect(changeWords(change('add', [node('G3')], { kind: 'solution' }), en, noTerms)).toBe('Adds a new Solution under G3');
    expect(changeWords(change('add', [], { kind: 'goal' }), en, noTerms)).toBe('Adds a new Goal at the top level');
    expect(changeWords(change('remove', [node('Sn3')]), en, noTerms)).toBe('Removes Sn3 and what is under it');
    expect(changeWords(change('move', [node('G4'), node('S1')]), en, noTerms)).toBe('Moves G4 under S1');
    expect(changeWords(change('move', [node('G4')]), en, noTerms)).toBe('Moves G4 to the top level');
    expect(changeWords(change('connect', [node('C2'), node('G7')]), en, noTerms)).toBe('Connects C2 also under G7');
  });

  it('names a line by the nodes it runs from and to, not its relationship', () => {
    expect(changeWords(change('removeLine', [node('I2', null), node('G2'), node('G4')]), en, noTerms)).toBe('Removes the line from G2 to G4');
    expect(changeWords(change('challenge', [node('I2', null), node('G2'), node('G4')], { kind: 'goal' }), en, noTerms)).toBe(
      'Challenges the line from G2 to G4 with a new Goal',
    );
    expect(changeWords(change('challenge', [node('G2')], { kind: 'solution' }), en, noTerms)).toBe('Challenges G2 with a new Solution');
  });

  it('says a node the view does not draw is not in the case', () => {
    expect(changeWords(change('setText', [node('_x1', null)], { field: 'name' }), en, noTerms)).toBe('Sets the name of a node the case does not have');
  });

  it('says a node an earlier change of the proposal added is one it adds', () => {
    const changes = [change('add', [node('G1')], { kind: 'goal', created: ['_g5'] }), change('add', [node('_g5', null)], { kind: 'solution' })];
    expect(proposalWords(proposal('P1', changes), en, noTerms)).toEqual(['Adds a new Goal under G1', 'Adds a new Solution under a node this proposal adds']);
  });

  it('names a term from the glossary, and says one it does not have without a name', () => {
    const terms = (id: string) => (id === 't1' ? 'braking' : null);
    expect(changeWords(change('removeTerm', [node('t1', null)]), en, terms)).toBe('Removes the term braking');
    expect(changeWords(change('removeTerm', [node('t2', null)]), en, terms)).toBe('Changes a term');
    expect(changeWords(change('addTermContext', [node('G3'), node('t1', null)]), en, terms)).toBe('Adds the term braking as context of G3');
  });

  it('says a command it does not know as a change of the case', () => {
    expect(changeWords(change('somethingNew', []), en, noTerms)).toBe('Changes the case');
  });

  it('in Japanese', () => {
    expect(changeWords(change('setText', [node('G3')], { field: 'statement' }), ja, noTerms)).toBe('G3 の記述を設定');
  });
});

describe('a proposal’s summary', () => {
  it('is its first change and how many more', () => {
    const set = change('setText', [node('G3')], { field: 'statement' });
    expect(proposalSummary(proposal('P1', []), en, noTerms)).toBe('No changes yet');
    expect(proposalSummary(proposal('P1', [set]), en, noTerms)).toBe('Sets the statement of G3');
    expect(proposalSummary(proposal('P1', [set, set, set]), en, noTerms)).toBe('Sets the statement of G3, and 2 more');
  });
});

describe('the open proposals that touch a node (PP9)', () => {
  const finding = { id: 'F1', node: { id: 'G3', identifier: 'G3', kind: 'goal' } } as ReviewFinding;
  const onG3 = proposal('P1', [change('setText', [node('G3')], { field: 'statement' })]);
  const answering = proposal('P2', [change('remove', [node('Sn1')])], { answers: 'F1' });
  const elsewhere = proposal('P3', [change('remove', [node('Sn1')])]);
  const rejected = proposal('P4', [change('remove', [node('G3')])], { status: { status: 'rejected', at: 0, by: null, note: null } });

  it('are those naming it or answering one of its findings, and only the open', () => {
    expect(touching([onG3, answering, elsewhere, rejected], [finding], 'G3').map((each) => each.id)).toEqual(['P1', 'P2']);
    expect(touching([onG3, answering, elsewhere, rejected], [finding], 'Sn1').map((each) => each.id)).toEqual(['P2', 'P3']);
  });
});
