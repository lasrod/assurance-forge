import { createElement, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { ProblemElement, ProposalChange, ReviewFinding, ReviewProposal } from '../core/Core';
import { translate } from '../i18n/messages';
import { reviewRefusal } from './FindingDialog';
import { acceptedOn, acceptedWords, answersTag, afterGoneWords, changeNumbers, changeWords, proposalHeldWords, proposalLines, proposalRenamedWords, proposalSummary, proposalWords, staleTag, touching, type ProposalLine } from './proposalWords';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
/** As a pattern file says them (R24, #838). */
const enPattern = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values, true);
const jaPattern = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values, true);
const node = (id: string, identifier: string | null = id): ProblemElement => ({ id, identifier, kind: identifier ? 'goal' : null });
const change = (command: string, elements: ProblemElement[], extra: Partial<ProposalChange> = {}): ProposalChange => ({
  command,
  kind: null,
  field: null,
  patternTopic: null,
  artifactField: null,
  multiplicity: null,
  asContext: false,
  theCase: false,
  texts: [],
  textLanguages: [],
  replaced: null,
  elements,
  created: [],
  patternValues: [],
  patternInstances: [],
  ...extra,
});
const noTerms = () => null;

const proposal = (id: string, changes: ProposalChange[], extra: Partial<ReviewProposal> = {}): ReviewProposal => ({
  id,
  answers: [],
  changes,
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
    expect(changeWords(change('connect', [node('G9'), node('G7')], { asContext: true }), en, noTerms)).toBe('Connects G9 under G7 as context');
    expect(changeWords(change('connectChild', [node('G7'), node('Sn2')]), en, noTerms)).toBe('Connects Sn2 under G7');
    expect(changeWords(change('connectChild', [node('G7'), node('G9')], { asContext: true }), ja, noTerms)).toBe('G9 を G7 のコンテキストとしてつなぐ');
    expect(changeWords(change('setSupportedByContract', [node('G2')]), en, noTerms)).toBe('Changes whether G2 is to be supported by contract');
    expect(changeWords(change('setSupportedByContract', [node('G2')]), ja, noTerms)).toBe('G2 の契約による支持予定の印を変更');
    expect(changeWords(change('setDefeated', [node('G2')]), en, noTerms)).toBe('Changes whether G2 is defeated');
    expect(changeWords(change('setDefeated', [node('G2')]), ja, noTerms)).toBe('G2 の反駁済みの印を変更');
    expect(changeWords(change('setDefeated', [node('I1'), node('G1'), node('G2')]), en, noTerms)).toBe('Changes whether the line from G1 to G2 is defeated');
    expect(changeWords(change('setDefeated', [node('I1'), node('G1'), node('G2')]), ja, noTerms)).toBe('G1 から G2 への線の反駁済みの印を変更');
  });

  it('names a line by the nodes it runs from and to, not its relationship', () => {
    expect(changeWords(change('removeLine', [node('I2', null), node('G2'), node('G4')]), en, noTerms)).toBe('Removes the line from G2 to G4');
    expect(changeWords(change('challenge', [node('I2', null), node('G2'), node('G4')], { kind: 'goal' }), en, noTerms)).toBe(
      'Challenges the line from G2 to G4 with a new Goal',
    );
    expect(changeWords(change('challenge', [node('G2')], { kind: 'solution' }), en, noTerms)).toBe('Challenges G2 with a new Solution');
  });

  it('names the line whose description is set by its nodes (W109, #1603)', () => {
    const line = [node('I2', null), node('G4'), node('G5'), node('G6')];
    expect(changeWords(change('setText', line, { field: 'statement', texts: ['Why.'] }), en, noTerms)).toBe('Sets the description of G4’s line to G5 and G6');
    expect(changeWords(change('setText', line, { field: 'statement', texts: ['Why.'] }), ja, noTerms)).toBe('G4 から G5、G6 への線の説明を設定');
    // What it had is on no diagram: a text replaced or removed is said (#1603).
    expect(changeWords(change('setText', line, { field: 'statement', texts: ['Why.'], replaced: 'Because.' }), en, noTerms)).toBe(
      'Replaces the description of G4’s line to G5 and G6, which says Because.',
    );
    expect(changeWords(change('setText', line, { field: 'statement', texts: [''], replaced: 'Because.' }), en, noTerms)).toBe(
      'Removes the description of G4’s line to G5 and G6, which says Because.',
    );
  });

  it('names the line whose declaration is cleared as a refusal names it (#940)', () => {
    const line = [node('I2', null), node('G4'), node('G5'), node('G6')];
    expect(changeWords(change('clearDeclaration', line), en, noTerms)).toBe('Clears the declaration of G4’s line to G5 and G6: it is asserted');
    expect(changeWords(change('clearDeclaration', line), ja, noTerms)).toBe('G4 から G5、G6 への線の宣言を解除し、主張に戻す');
  });

  it('names the language the texts with none are given, in the interface language (#1195)', () => {
    expect(changeWords(change('tagUntagged', [], { texts: ['de'] }), en, noTerms)).toBe('Tags the texts with no language as German (de)');
    expect(changeWords(change('tagUntagged', [], { texts: ['de'] }), ja, noTerms)).toBe('言語のないテキストをドイツ語（de）としてタグ付けする');
  });

  it('names the language tagged once: its tag is not quoted as a text the case is given (#1195)', () => {
    const tagged = proposal('P1', [change('tagUntagged', [], { texts: ['de'] })]);
    expect(proposalLines(tagged, en, noTerms)).toEqual([{ changes: [1], parts: ['Tags the texts with no language as German (de)'], quotes: [] }]);
  });

  it('says a statement’s text moved to another language, swapped or replacing, or removed, the languages named, not quoted (#1307)', () => {
    const at = [node('G2')];
    expect(changeWords(change('setStatementLanguage', at, { texts: ['en', 'de', 'refuse'] }), en, noTerms)).toBe('Says the English text of G2 is in German');
    expect(changeWords(change('setStatementLanguage', at, { texts: ['en', 'de', 'swap'] }), en, noTerms)).toBe('Swaps the English text and the German text of G2');
    expect(changeWords(change('setStatementLanguage', at, { texts: ['fr', 'en', 'replace'] }), en, noTerms)).toBe('Moves the French text of G2 to English, replacing its English text');
    expect(changeWords(change('setStatementLanguage', at, { texts: ['', 'en', 'replace'] }), en, noTerms)).toBe('Moves the text in no language of G2 to English, replacing its English text');
    expect(changeWords(change('removeStatementText', at, { texts: ['de'] }), en, noTerms)).toBe('Removes the German text of G2');
    expect(changeWords(change('removeStatementText', at, { texts: [''] }), ja, noTerms)).toBe('G2の言語のないテキストを削除する');
    expect(proposalLines(proposal('P1', [change('setStatementLanguage', at, { texts: ['en', 'de', 'swap'] })]), en, noTerms)[0].quotes).toEqual([]);
  });

  it('says a choice’s label emptied in a case is removed in every language with its bound, in a pattern that language alone (#1779)', () => {
    const choice: ProblemElement = { id: 'c1', identifier: 'G1’s choice', kind: 'choice' };
    const emptied = (language: string | null) => change('setText', [choice], { field: 'statement', texts: [''], textLanguages: [language] });
    const rest = 'of G1’s choice from the case, with its texts in every other language and how many alternatives must be supported';
    expect(changeWords(emptied('en'), en, noTerms)).toBe(`Removes the English text ${rest}`);
    expect(changeWords(emptied(null), en, noTerms)).toBe(`Removes the text in no language ${rest}`);
    expect(changeWords(emptied('en'), enPattern, noTerms)).toBe('Removes the English text of G1’s choice from the pattern');
    expect(changeWords(emptied(null), enPattern, noTerms)).toBe('Removes the text in no language of G1’s choice from the pattern');
    expect(changeWords(emptied('en'), ja, noTerms)).toContain('他のすべての言語のテキスト');
    expect(changeWords(emptied('en'), jaPattern, noTerms)).toBe('パターンからG1’s choiceの英語のテキストを削除する');
    // Any other node loses that text alone.
    expect(changeWords(change('setText', [node('G2')], { field: 'statement', texts: [''], textLanguages: ['en'] }), en, noTerms)).toBe('Removes the English text of G2');
  });

  it('says a further description added, set or removed, numbered as Element Properties labels it, quoting its text alone (#1364)', () => {
    const at = [node('G1')];
    expect(changeWords(change('addDescription', at, { texts: ['Scope'] }), en, noTerms)).toBe('Adds a description to G1');
    expect(changeWords(change('setDescriptionText', at, { texts: ['範囲', '1'] }), en, noTerms)).toBe('Sets description 2 of G1');
    expect(changeWords(change('setDescriptionText', at, { texts: ['範囲', '1'] }), ja, noTerms)).toBe('G1の説明 2 を設定する');
    expect(changeWords(change('removeDescription', at, { texts: ['2'] }), en, noTerms)).toBe('Removes description 3 of G1');
    // What it had is on no diagram, and a number may be another's later: the text is said (#1750).
    const of1 = (texts: string[]) => change(texts.length === 1 ? 'removeDescription' : 'setDescriptionText', at, { texts, textLanguages: ['en', null], replaced: 'Old scope' });
    expect(changeWords(of1(['1']), en, noTerms)).toBe('Removes description 2 of G1, which says Old scope');
    expect(changeWords(of1(['1']), ja, noTerms)).toBe('G1の説明 2（Old scope）を削除する');
    expect(changeWords(of1(['New', '1']), en, noTerms)).toBe('Replaces description 2 of G1, which says Old scope');
    expect(changeWords(of1(['', '1']), en, noTerms)).toBe('Removes a text of description 2 of G1, which says Old scope');
    // A line break in it is a space, as in every text quoted.
    const lines = change('setDescriptionText', at, { texts: ['', '1'], textLanguages: ['en', null], replaced: 'Limit 1\n0 failures' });
    expect(changeWords(lines, en, noTerms)).toBe('Removes a text of description 2 of G1, which says Limit 1 0 failures');
    expect(changeWords({ ...lines, command: 'removeDescription', texts: ['1'] }, en, noTerms)).toBe('Removes description 2 of G1, which says Limit 1 0 failures');
    // Where that text is not known, a removal is still said as one.
    const unsaid = change('setDescriptionText', at, { texts: ['', '1'], textLanguages: ['en', null] });
    expect(changeWords(unsaid, en, noTerms)).toBe('Removes a text of description 2 of G1');
    expect(changeWords(unsaid, ja, noTerms)).toBe('G1の説明 2 のテキストを削除する');
    expect(proposalLines(proposal('P1', [of1(['1'])]), en, noTerms)[0].parts).toContainEqual({ text: 'Old scope', language: 'en' });
    const set = proposal('P1', [change('setDescriptionText', at, { texts: ['範囲', '1'], textLanguages: ['ja', null] })]);
    expect(proposalLines(set, en, noTerms)[0].quotes).toEqual([{ text: '範囲', language: 'ja' }]);
    expect(proposalLines(proposal('P1', [change('removeDescription', at, { texts: ['1'] })]), en, noTerms)[0].quotes).toEqual([]);
  });

  it('says an away element’s own text is cleared, quoting nothing (W95, #742)', () => {
    const at = [node('Sn1')];
    expect(changeWords(change('clearAwayText', at), en, noTerms)).toBe('Clears the own text of Sn1 in the file, keeping what it cites');
    expect(changeWords(change('clearAwayText', at), ja, noTerms)).toBe('Sn1のファイル内の自身の文を削除し、引用先の文を残す');
    expect(proposalLines(proposal('P1', [change('clearAwayText', at)]), en, noTerms)[0].quotes).toEqual([]);
  });

  it('says which ball a line is given, or that it loses it, and a label set (W55, W56)', () => {
    const line = [node('I2', null), node('S1'), node('G2')];
    expect(changeWords(change('setMultiplicity', line, { multiplicity: 'many' }), en, noTerms)).toBe('Puts a solid ball (many) on the line from S1 to G2');
    expect(changeWords(change('setMultiplicity', line, { multiplicity: 'optional' }), en, noTerms)).toBe(
      'Puts a hollow ball (optional) on the line from S1 to G2',
    );
    expect(changeWords(change('setMultiplicity', line), en, noTerms)).toBe('Removes the ball from the line from S1 to G2');
    expect(changeWords(change('setMultiplicity', line, { multiplicity: 'many' }), ja, noTerms)).toBe('S1 から G2 への線に黒丸（複数）を付ける');
    expect(changeWords(change('setText', [node('G2')], { field: 'multiplicityLabel' }), en, noTerms)).toBe('Sets the multiplicity label of G2');
    // A pattern's description (T2, W77, W78).
    expect(changeWords(change('setText', [node('G2')], { field: 'participant' }), en, noTerms)).toBe('Sets the participant description of G2');
    expect(changeWords(change('setPatternText', [], { patternTopic: 'knownUses' }), en, noTerms)).toBe('Sets the pattern’s Known uses');
    expect(changeWords(change('setPatternText', [], { patternTopic: 'intent' }), ja, noTerms)).toBe('パターンの意図を設定');
    expect(changeWords(change('setPatternText', []), en, noTerms)).toBe('Changes the case');
  });

  it('says a node the view does not draw is not in the case', () => {
    expect(changeWords(change('setText', [node('_x1', null)], { field: 'name' }), en, noTerms)).toBe('Sets the name of a node the case does not have');
  });

  it('says a node an earlier change of the proposal added is one it adds', () => {
    const changes = [change('add', [node('G1')], { kind: 'goal', created: ['_g5'] }), change('add', [node('_g5', null)], { kind: 'solution' })];
    expect(proposalWords(proposal('P1', changes), en, noTerms)).toEqual(['Adds a new Goal under G1', 'Adds a new Solution under the node added by change 1']);
  });

  it('names a term from the glossary, and says one it does not have without a name', () => {
    const terms = (id: string) => (id === 't1' ? 'braking' : null);
    expect(changeWords(change('removeTerm', [node('t1', null)]), en, terms)).toBe('Removes the term braking');
    expect(changeWords(change('removeTerm', [node('t2', null)]), en, terms)).toBe('Changes a term');
    expect(changeWords(change('addTermContext', [node('G3'), node('t1', null)]), en, terms)).toBe('Adds the term braking as context of G3');
  });

  it('names a resource removed by its id, which nothing draws (W52)', () => {
    const removed = change('removeResource', [node('RES_old', null)]);
    expect(changeWords(removed, en, noTerms)).toBe('Removes a resource nothing cites (RES_old)');
    expect(changeWords(removed, ja, noTerms)).toBe('どこからも引用されていないリソース（RES_old）を削除');
  });

  it('names an artifact removed by its id, which nothing draws (W103, #1380)', () => {
    const removed = change('removeArtifact', [node('ART_old', null)]);
    expect(changeWords(removed, en, noTerms)).toBe('Removes an artifact nothing in this file cites (ART_old)');
    expect(changeWords(removed, ja, noTerms)).toBe('このファイルで引用されていない成果物（ART_old）を削除');
  });

  it('names what the evidence cites by its id, which nothing draws (W101, #1380)', () => {
    const cited = change('citeEvidence', [node('Sn2'), node('ART_report', null)]);
    expect(changeWords(cited, en, noTerms)).toBe('Makes the evidence Sn2 cite an artifact or resource the file holds (ART_report)');
    expect(changeWords(cited, ja, noTerms)).toBe('エビデンス Sn2 にファイルの成果物またはリソース（ART_report）を引用させる');
  });

  it('names what the evidence stops citing by its id, which stays in the file (W104, #1380)', () => {
    const stopped = change('stopCiting', [node('Sn2'), node('ART_report', null)]);
    expect(changeWords(stopped, en, noTerms)).toBe('Makes the evidence Sn2 stop citing an artifact or resource, which stays in the file (ART_report)');
    expect(changeWords(stopped, ja, noTerms)).toBe('エビデンス Sn2 による成果物またはリソース（ART_report）の引用をやめる。それはファイルに残る');
  });

  it('says what a report covers, and that it stops (W106, #1489)', () => {
    const covers = change('setCovers', [node('ART_fit', null)], { texts: ['Brake control unit', '4.2', 'brake-control-unit'], textLanguages: ['en', null, null] });
    expect(changeWords(covers, en, noTerms)).toBe('Records “Brake control unit” (key brake-control-unit), version 4.2, as covered by the report ART_fit');
    expect(changeWords(covers, ja, noTerms)).toBe('報告書 ART_fit の対象を「Brake control unit」（キー brake-control-unit）（版 4.2）とする');
    const stops = change('setCovers', [node('ART_fit', null)], { texts: ['Brake control unit', '', 'brake-control-unit'], textLanguages: ['en', null, null] });
    expect(changeWords(stops, en, noTerms)).toBe('Records “Brake control unit” (key brake-control-unit) as no longer covered by the report ART_fit');
    expect(changeWords(stops, ja, noTerms)).toBe('報告書 ART_fit の対象から「Brake control unit」（キー brake-control-unit）を外す');
  });

  it('says which of the version and the date of what the evidence cites is set (W53)', () => {
    const version = change('setEvidenceArtifact', [node('Sn2')], { artifactField: 'version', texts: ['rev C'] });
    const date = change('setEvidenceArtifact', [node('Sn2')], { artifactField: 'date', texts: ['2026-12-03'] });
    expect(changeWords(version, en, noTerms)).toBe('Sets the version of what the evidence Sn2 cites');
    expect(changeWords(date, en, noTerms)).toBe('Sets the date of what the evidence Sn2 cites');
    expect(changeWords(date, ja, noTerms)).toBe('エビデンス Sn2 が引用するものの日付を設定');
    // A first one makes the Artifact, which nothing draws: said.
    const made = change('setEvidenceArtifact', [node('Sn7')], { artifactField: 'version', texts: ['rev C'], created: ['ART_new'] });
    expect(changeWords(made, en, noTerms)).toBe('Gives the evidence Sn7 a new artifact, with a version');
    expect(changeWords({ ...made, artifactField: 'date' }, ja, noTerms)).toBe('エビデンス Sn7 に新しいアーティファクトを日付付きで追加');
  });

  it('says the owner and the approval status of what the evidence cites (#1416)', () => {
    const owner = change('setEvidenceArtifact', [node('Sn2')], { artifactField: 'owner', texts: ['Test team'] });
    expect(changeWords(owner, en, noTerms)).toBe('Sets the owner of what the evidence Sn2 cites');
    expect(changeWords({ ...owner, artifactField: 'status' }, ja, noTerms)).toBe('エビデンス Sn2 が引用するものの承認状況を設定');
    expect(changeWords({ ...owner, artifactField: 'status', created: ['ART_new'] }, en, noTerms)).toBe('Gives the evidence Sn2 a new artifact, with an approval status');
  });

  it('says the name of what the evidence cites is set, or makes the artifact (#1362)', () => {
    const named = change('setEvidenceArtifact', [node('Sn2')], { artifactField: 'name', texts: ['Independent Assessment 13'] });
    expect(changeWords(named, en, noTerms)).toBe('Sets the name of what the evidence Sn2 cites');
    expect(changeWords(named, ja, noTerms)).toBe('エビデンス Sn2 が引用するものの名前を設定');
    const made = { ...named, created: ['ART_new'] };
    expect(changeWords(made, en, noTerms)).toBe('Gives the evidence Sn2 a new artifact, with a name');
    expect(changeWords(made, ja, noTerms)).toBe('エビデンス Sn2 に新しいアーティファクトを名前付きで追加');
  });

  it('says a command it does not know as a change of the case', () => {
    expect(changeWords(change('somethingNew', []), en, noTerms)).toBe('Changes the case');
  });

  it('names the pattern, not the case, in a pattern file, in each language and wherever it is said (#838)', () => {
    const unknown = change('somethingNew', []);
    expect(changeWords(unknown, enPattern, noTerms)).toBe('Changes the pattern');
    expect(changeWords(unknown, jaPattern, noTerms)).toBe('パターンを変更');
    // A node neither the pattern nor an earlier change has.
    expect(changeWords(change('remove', [node('lost', null)]), enPattern, noTerms)).toBe('Removes a node the pattern does not have and what is under it');
    expect(changeWords(change('remove', [node('lost', null)]), jaPattern, noTerms)).toBe('パターンにないノード とその下を削除');
    const made = proposal('P1', [change('add', [node('G1')], { kind: 'goal', created: ['g_new'] }), unknown]);
    expect(proposalWords(made, enPattern, noTerms)).toEqual(['Adds a new Goal under G1', 'Changes the pattern']);
    expect(proposalLines(made, enPattern, noTerms)[1]).toEqual({ changes: [2], parts: ['Changes the pattern'], quotes: [] });
    expect(proposalSummary(proposal('P2', [unknown]), enPattern, noTerms)).toBe('Changes the pattern');
    // Why it is stale, and its ids now.
    const held = (code: string, ...args: string[]) => proposal('P3', [], { state: 'stale', held: { code, arguments: ['P3', ...args] } });
    expect(proposalHeldWords(held('AF-REVIEW-030', 'claim_3', 'G3'), enPattern, noTerms)).toBe('G3 changed in the pattern after this was proposed, and this proposal changes it too.');
    expect(proposalHeldWords(held('AF-REVIEW-014', '3', 'AF-EDIT-001'), enPattern, noTerms)).toBe('Change 3 can no longer be made on the pattern.');
    expect(proposalHeldWords(held('AF-REVIEW-017'), enPattern, noTerms)).toBe('It would now change nothing in the pattern.');
    expect(proposalHeldWords(held('AF-REVIEW-017'), jaPattern, noTerms)).toBe('この提案は、現在のパターンでは何も変更しません。');
    // Made with a linked file not read now as it was (module files plan SF6).
    expect(proposalHeldWords(held('AF-REVIEW-044', 'steering.sacm'), en, noTerms)).toBe(
      'It was made with steering.sacm, which is not read now as it was: it changed, is missing, or has not been read again.',
    );
    // Citing one with no name from the folder the case was saved to (#1823).
    expect(proposalHeldWords(held('AF-REVIEW-077', 'steering.sacm'), en, noTerms)).toBe(
      'It cites steering.sacm, which has no name from the folder you saved to. Reject it and propose the change again.',
    );
    expect(proposalHeldWords(held('AF-REVIEW-077', 'steering.sacm'), ja, noTerms)).toContain('steering.sacm');
    expect(staleTag(held('AF-REVIEW-077', 'steering.sacm'))).toBe('proposalUnnamedTag');
    expect(reviewRefusal('AF-REVIEW-077', ['P3', 'steering.sacm'], en)).toBe(
      'P3 cites steering.sacm, which has no name from the folder you saved to. Reject it and propose the change again.',
    );
    const renamed = proposal('P4', [], { renamed: [{ was: 'g_new', is: 'g_new_2', wasIdentifier: 'G6', isIdentifier: 'G7' }] });
    expect(proposalRenamedWords(renamed, enPattern)).toEqual(['Made again on the pattern as it is: G6 is now G7.']);
    // Outside a pattern file, the case, as before.
    expect(changeWords(unknown, ja, noTerms)).toBe('ケースを変更');
    expect(proposalHeldWords(held('AF-REVIEW-017'), en, noTerms)).toBe('It would now change nothing in the case.');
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

  it('says a new pattern’s name with the care every text of a file gets (#1779)', () => {
    const pattern = (name: string | null, identifier: string | null) =>
      renderToStaticMarkup(createElement('p', null, proposalSummary(proposal('P1', [], { pattern: { name, nameLanguage: 'en', identifier, version: '1', intent: null, intentLanguage: null } }), en, noTerms)));
    expect(pattern('Hazard\n\targument\u202E', null)).toBe('<p><span>New pattern: <span lang="en">Hazard argument</span></span></p>');
    expect(pattern(null, 'hazard\nargument')).toBe('<p>New pattern: hazard argument</p>');
  });

  it('says each text of the case it quotes in its own language (#1190)', () => {
    const html = (shown: ReactNode) => renderToStaticMarkup(createElement('p', null, shown));
    const pattern = (name: string | null, nameLanguage: string | null) =>
      proposal('P1', [], { pattern: { name, nameLanguage, identifier: 'befehle', version: '1', intent: null, intentLanguage: null } });
    expect(html(proposalSummary(pattern('Argument über Befehle', 'de'), en, noTerms))).toBe('<p><span>New pattern: <span lang="de">Argument über Befehle</span></span></p>');
    expect(html(proposalSummary(pattern(null, null), en, noTerms))).toBe('<p>New pattern: befehle</p>');
    const term = change('removeTerm', [node('t1', null)]);
    const terms = () => ({ name: 'Einsatzbereich', language: 'de' });
    expect(html(proposalSummary(proposal('P1', [term, term]), en, terms))).toBe('<p><span>Removes the term <span lang="de">Einsatzbereich</span>, and 1 more</span></p>');
  });

  it('shows a text that holds the character of a quoted text’s place without it (#1190)', () => {
    const place = String.fromCharCode(0xe000, 0xe001, 0xe00b);
    const removal = change('removePattern', [node('p1', null)], { texts: ['Braking', `2${place}`] });
    expect(renderToStaticMarkup(createElement('p', null, proposalSummary(proposal('P1', [removal]), en, noTerms)))).toBe('<p><span>Removes the pattern “<span>Braking</span>” (version 2) from the case</span></p>');
  });
});

it('says which findings a proposal answers (#1929)', () => {
  expect(answersTag([], en)).toBeNull();
  expect(answersTag(['F1'], en)).toBe('for finding F1');
  expect(answersTag(['F1', 'F2'], en)).toBe('for findings F1, F2');
});

describe('the open proposals that touch a node (PP9)', () => {
  const finding = { id: 'F1', node: { id: 'G3', identifier: 'G3', kind: 'goal' } } as ReviewFinding;
  const onG3 = proposal('P1', [change('setText', [node('G3')], { field: 'statement' })]);
  const answering = proposal('P2', [change('remove', [node('Sn1')])], { answers: ['F9', 'F1'] });
  const elsewhere = proposal('P3', [change('remove', [node('Sn1')])]);
  const rejected = proposal('P4', [change('remove', [node('G3')])], { status: { status: 'rejected', at: 0, by: null, note: null } });

  it('are those naming it or answering one of its findings, and only the open', () => {
    expect(touching([onG3, answering, elsewhere, rejected], [finding], 'G3').map((each) => each.id)).toEqual(['P1', 'P2']);
    expect(touching([onG3, answering, elsewhere, rejected], [finding], 'Sn1').map((each) => each.id)).toEqual(['P2', 'P3']);
  });
});

describe('the accepted proposals that changed a node (#1947)', () => {
  const at = Date.UTC(2026, 11, 31, 14, 2);
  const accepted = (id: string, changes: ProposalChange[], when: number, more: Partial<ReviewProposal> = {}) => proposal(id, changes, { status: { status: 'accepted', at: when, by: 'Ana', revision: 2 }, ...more } as Partial<ReviewProposal>);

  it('are those naming or making it whose accept stands, the newest first', () => {
    const list = [
      accepted('P1', [change('setText', [node('G3')], { field: 'statement' })], at),
      accepted('P2', [change('add', [node('G1')], { kind: 'goal', created: ['G3'] })], at + 1),
      accepted('P3', [change('remove', [node('Sn1')])], at + 2),
      accepted('P4', [change('setText', [node('G3')], { field: 'statement' })], at + 3, { reopens: true }),
      proposal('P5', [change('setText', [node('G3')], { field: 'statement' })]),
    ];
    expect(acceptedOn(list, 'G3').map((each) => each.id)).toEqual(['P2', 'P1']);
  });

  it('says who accepted it and when, or when alone', () => {
    const when = new Date(at).toLocaleString('en');
    expect(acceptedWords({ status: 'accepted', at, by: 'Ana', revision: 2 }, en, 'en')).toBe(`Accepted by Ana, ${when}.`);
    expect(acceptedWords({ status: 'accepted', at, by: null, revision: 2 }, en, 'en')).toBe(`Accepted ${when}.`);
  });
});

describe('a proposal’s lines in its detail (PP10 as amended)', () => {
  const said = (lines: ProposalLine[]) =>
    lines.map((line) => ({ words: line.parts.map((part) => (typeof part === 'string' ? part : 'node' in part ? `[${part.label}]` : `<${part.text}>`)).join(''), quotes: line.quotes.map((quote) => quote.text) }));

  it('makes a node it adds and the texts it sets on it one line, quoting them', () => {
    const lines = proposalLines(
      proposal('P1', [
        change('add', [node('G3')], { kind: 'goal', created: ['claim_2'] }),
        change('setText', [node('claim_2', null)], { field: 'identifier', texts: ['G6'] }),
        change('setText', [node('claim_2', null)], { field: 'statement', texts: ['The brake applies only on demand.'] }),
        change('setText', [node('G1')], { field: 'statement', texts: ['The braking function is acceptably safe.'] }),
        change('add', [node('claim_2', null)], { kind: 'solution', created: ['sn_1'] }),
      ]),
      en,
      noTerms,
    );
    expect(said(lines)).toEqual([
      { words: 'Adds a new Goal under [G3] (G6)', quotes: ['The brake applies only on demand.'] },
      { words: 'Sets the statement of [G1]', quotes: ['The braking function is acceptably safe.'] },
      { words: 'Adds a new Solution under G6 (new)', quotes: [] },
    ]);
  });

  describe('the statement of a node it adds (#1776)', () => {
    const at = [node('claim_2', null)];
    const add = change('add', [node('G3')], { kind: 'goal', created: ['claim_2'] });
    const writes = (text: string, ...language: Array<string | null>) => change('setText', at, { field: 'statement', texts: [text], textLanguages: language });
    const moves = (from: string, to: string, whenHeld = 'refuse') => change('setStatementLanguage', at, { texts: [from, to, whenHeld] });
    const removes = (language: string) => change('removeStatementText', at, { texts: [language] });
    /** Every line: its words, then each text it quotes with its language. */
    const list = (...changes: ProposalChange[]) =>
      proposalLines(proposal('P1', [add, ...changes]), en, noTerms).map(({ parts, quotes }) => [parts.map((part) => (typeof part === 'string' ? part : 'node' in part ? part.label : part.text)).join(''), ...quotes.map(({ text, language }) => [text, language])]);
    const adds = 'Adds a new Goal under G3';
    const sets = 'Sets the statement of the node added by change 1';
    const [a, b, c] = [writes('A', 'en'), writes('B', 'en'), writes('C', 'ja')];

    it('is quoted in every language on the line that adds it, but for a text written over or emptied', () => {
      expect(list(a, c)).toEqual([[adds, ['A', 'en'], ['C', 'ja']]]);
      expect(list(a, c, b)).toEqual([[adds, ['C', 'ja'], ['B', 'en']]]);
      expect(list(a, c, writes('', 'en'))).toEqual([[adds, ['C', 'ja']]]);
      expect(list(writes('A', null), writes('B', null))).toEqual([[adds, ['B', null]]]);
    });

    it('is a line of its own once a text is moved to another language', () => {
      const moved = 'Says the English text of the node added by change 1 is in Japanese';
      expect(list(a, moves('en', 'ja'), b, c)).toEqual([[adds, ['A', 'en']], [moved], [sets, ['B', 'en']], [sets, ['C', 'ja']]]);
      expect(list(a, c, moves('en', 'ja', 'swap'), b)).toEqual([
        [adds, ['A', 'en'], ['C', 'ja']],
        ['Swaps the English text and the Japanese text of the node added by change 1'],
        [sets, ['B', 'en']],
      ]);
    });

    it('reads otherwise where the order leaves another statement', () => {
      const removed = 'Removes the English text of the node added by change 1';
      const kept = list(a, removes('en'), b);
      const gone = list(a, b, removes('en'));
      expect(kept).toEqual([[adds, ['A', 'en']], [removed], [sets, ['B', 'en']]]);
      expect(gone).toEqual([[adds, ['B', 'en']], [removed]]);
      // Emptied after that, the words name the language too.
      expect(list(a, c, removes('ja'), writes('', 'en'))).toEqual([[adds, ['A', 'en'], ['C', 'ja']], ['Removes the Japanese text of the node added by change 1'], [removed]]);
    });

    it('is a line of its own after the untagged texts are tagged, only where it had one', () => {
      const tag = change('tagUntagged', [], { texts: ['ja'] });
      const tagged = 'Tags the texts with no language as Japanese (ja)';
      expect(list(a, tag, b)).toEqual([[adds, ['B', 'en']], [tagged]]);
      expect(list(writes('A', null), tag, writes('B', null))).toEqual([[adds, ['A', null]], [tagged], [sets, ['B', null]]]);
    });

    it('is written over by none whose language is not known', () => {
      expect(list(writes('A'), writes('B'))).toEqual([[adds, ['A', undefined], ['B', undefined]]]);
      expect(list(writes('A'), writes(''), b)).toEqual([[adds, ['A', undefined]], ['Removes a text of the node added by change 1'], [sets, ['B', 'en']]]);
    });

    it('starts afresh where the id is made again', () => {
      const names = (identifier: string) => change('setText', at, { field: 'identifier', texts: [identifier] });
      const remove = change('remove', at);
      expect(list(a, names('G6'), remove, { ...add }, b, names('G7'), moves('en', 'ja'))).toEqual([
        [`${adds} (G6)`, ['A', 'en']],
        ['Removes G6 (new) and what is under it'],
        [`${adds} (G7)`, ['B', 'en']],
        ['Says the English text of G7 (new) is in Japanese'],
      ]);
    });

    it('leaves the name, one text whatever its language (LG6), the last', () => {
      const name = (text: string, language: string) => change('setText', at, { field: 'name', texts: [text], textLanguages: [language] });
      expect(list(name('Braking', 'en'), name('制動', 'ja'), a)).toEqual([[adds, ['制動', 'ja'], ['A', 'en']]]);
    });

    it('keeps the words apart at a line break, and never drops a text with nothing to show', () => {
      expect(list(writes('Limit 1\n0 failures\r\n\tin all', 'en'))).toEqual([[adds, ['Limit 1 0 failures in all', 'en']]]);
      const unseen = String.fromCodePoint(0xe000);
      expect(list(writes(unseen, 'en'))).toEqual([[adds, ['\uFFFD', 'en']]]);
      const described = change('setDescriptionText', [node('G1')], { texts: [unseen, '1'], textLanguages: ['en', null] });
      expect(proposalLines(proposal('P1', [described]), en, noTerms)).toEqual([
        { changes: [1], parts: ['Sets description 2 of ', { node: 'G1', label: 'G1' }], quotes: [{ text: '\uFFFD', language: 'en' }] },
      ]);
      const line = change('setText', [node('rel', null), node('G1'), node('G2')], { field: 'statement', texts: [unseen], textLanguages: ['en'], replaced: 'Old\ntext' });
      expect(changeWords(line, en, noTerms)).toMatch(/^Replaces .*Old text/);
    });
  });

  it('names a node it adds without an identifier by the change that adds it (#1779)', () => {
    const changes = [
      change('add', [node('G3')], { kind: 'goal', created: ['claim_2'] }),
      change('setText', [node('claim_2', null)], { field: 'statement', texts: ['A'], textLanguages: ['en'] }),
      change('add', [node('G3')], { kind: 'goal', created: ['claim_3'] }),
      change('setUndeveloped', [node('claim_2', null)]),
      change('setUndeveloped', [node('claim_3', null)]),
    ];
    const made = proposal('P1', changes);
    // The second is the third change, though the second line of the list (#1816).
    expect(said(proposalLines(made, en, noTerms)).map(({ words }) => words)).toEqual([
      'Adds a new Goal under [G3]',
      'Adds a new Goal under [G3]',
      'Changes whether the node added by change 1 is undeveloped',
      'Changes whether the node added by change 3 is undeveloped',
    ]);
    expect(said(proposalLines(made, ja, noTerms))[3]?.words).toContain('変更 3 で追加するノード');
    // As the report and a refusal say it.
    expect(proposalWords(made, en, noTerms)[4]).toBe('Changes whether the node added by change 3 is undeveloped');
    expect(proposalLines(made, en, noTerms).map(({ changes }) => changes)).toEqual([[1, 2], [3], [4], [5]]);
  });

  it('numbers a line by every change it says, runs of them as ranges (#1816)', () => {
    const at = (id: string) => [node(id, null)];
    const lines = proposalLines(
      proposal('P1', [
        change('add', [node('G3')], { kind: 'goal', created: ['claim_2'] }),
        change('setText', at('claim_2'), { field: 'identifier', texts: ['G6'] }),
        change('setText', at('claim_2'), { field: 'name', texts: ['Braking'] }),
        change('add', [node('G3')], { kind: 'goal', created: ['claim_3'] }),
        change('setText', at('claim_2'), { field: 'statement', texts: ['A'], textLanguages: ['en'] }),
        change('setText', at('claim_3'), { field: 'statement', texts: ['B'], textLanguages: ['en'] }),
        change('remove', [node('G1')]),
      ]),
      en,
      noTerms,
    );
    expect(lines.map((line) => changeNumbers(line, en).shown)).toEqual(['1\u20133, 5', '4, 6', '7']);
    expect(lines.map((line) => changeNumbers(line, en).said)).toEqual(['1 to 3, 5', '4, 6', '7']);
    expect(lines.map((line) => changeNumbers(line, en).apart)).toEqual([true, true, false]);
    expect(changeNumbers(lines[0], ja)).toEqual({ shown: '1\u20133、5', said: '1 から 3、5', apart: true });
  });

  it('gives an id made again to the change that made it last (#1816)', () => {
    const at = [node('claim_2', null)];
    const made = proposal('P1', [
      change('add', [node('G3')], { kind: 'goal', created: ['claim_2'] }),
      change('setText', at, { field: 'identifier', texts: ['G6'] }),
      change('remove', at),
      change('addAcp', [node('r1'), node('g', 'G2'), node('s', 'S1')], { created: ['claim_2', 'tv'] }),
      change('setText', at, { field: 'statement', texts: ['The split is complete.'], textLanguages: ['en'] }),
    ]);
    expect(said(proposalLines(made, en, noTerms))).toEqual([
      { words: 'Adds a new Goal under [G3] (G6)', quotes: [] },
      { words: 'Removes G6 (new) and what is under it', quotes: [] },
      { words: 'Adds an assurance claim point to the line from [G2] to [S1]', quotes: [] },
      { words: 'Sets the statement of the node added by change 4', quotes: ['The split is complete.'] },
    ]);
    expect(proposalWords(made, en, noTerms)[4]).toBe('Sets the statement of the node added by change 4');
  });

  it('tells the nodes one change adds from each other (#1816)', () => {
    const made = proposal('P1', [
      change('usePattern', [node('G1')], { texts: ['Hazards', '', ''], created: ['pkg', 'rel', 'claim_a', 'claim_b', 'claim_c'] }),
      change('setUndeveloped', [node('claim_b', null)]),
      change('move', [node('claim_c', null), node('claim_b', null)]),
    ]);
    const words = ['Changes whether new node A of change 1 is undeveloped', 'Moves new node B of change 1 under new node A of change 1'];
    expect(proposalWords(made, en, noTerms).slice(1)).toEqual(words);
    expect(said(proposalLines(made, en, noTerms)).slice(1).map((line) => line.words)).toEqual(words);
    expect(proposalWords(made, ja, noTerms)[1]).toContain('変更 1 で追加するノード A');
    // One named alone is one of several all the same.
    const alone = proposal('P1', made.changes.slice(0, 2));
    expect(proposalWords(alone, en, noTerms)[1]).toBe('Changes whether a node added by change 1 is undeveloped');
    expect(proposalWords(alone, ja, noTerms)[1]).toContain('変更 1 で追加するノードの 1 つ');
    // After Z: AA.
    const ids = Array.from({ length: 53 }, (_, at) => `claim_${at}`);
    const many = proposal('P1', [change('instantiate', [node('G1')], { created: ids }), ...ids.map((id) => change('setUndeveloped', [node(id, null)]))]);
    const last = proposalWords(many, en, noTerms);
    expect([last[26], last[27], last[52], last[53]].map((words) => words?.match(/node (\w+)/)?.[1])).toEqual(['Z', 'AA', 'AZ', 'BA']);
  });

  it('says a text is removed where what it was, or its language, is not known (#1816)', () => {
    const line = change('setText', [node('rel', null), node('G1'), node('G2')], { field: 'statement', texts: [''] });
    expect(changeWords(line, en, noTerms)).toMatch(/^Removes the description of /);
    expect(changeWords({ ...line, texts: ['New'] }, en, noTerms)).toMatch(/^Sets the description of /);
    const empties = change('setText', [node('G1')], { field: 'statement', texts: [''] });
    expect(changeWords(empties, en, noTerms)).toBe('Removes a text of G1');
    expect(changeWords(change('setText', [{ ...node('C1'), kind: 'choice' }], { field: 'statement', texts: [''] }), en, noTerms)).toMatch(/^Removes a text of C1 from the case, with its texts in every other language/);
  });

  it('says which text is the name and which the statement, where a line quotes both (#1779)', () => {
    const at = [node('claim_2', null)];
    const add = change('add', [node('G3')], { kind: 'goal', created: ['claim_2'] });
    const name = change('setText', at, { field: 'name', texts: ['Braking'], textLanguages: ['en'] });
    const statement = change('setText', at, { field: 'statement', texts: ['制動は必須である。'], textLanguages: ['ja'] });
    const fields = (...changes: ProposalChange[]) => proposalLines(proposal('P1', [add, ...changes]), en, noTerms)[0]?.quotes.map(({ text, field }) => [text, field]);
    expect(fields(statement, name)).toEqual([
      ['Braking', 'Name'],
      ['制動は必須である。', 'Statement'],
    ]);
    // Its statements in two languages, each with its own.
    const second = change('setText', at, { field: 'statement', texts: ['Braking is a must.'], textLanguages: ['en'] });
    expect(fields(name, statement, second)).toEqual([
      ['Braking', 'Name'],
      ['制動は必須である。', 'Statement, Japanese'],
      ['Braking is a must.', 'Statement, English'],
    ]);
    expect(fields(name)).toEqual([['Braking', undefined]]);
    expect(fields(statement)).toEqual([['制動は必須である。', undefined]]);
  });

  it('says a text of characters drawn as nothing is there (#1779)', () => {
    const quoted = (text: string) => proposalLines(proposal('P1', [change('setText', [node('G1')], { field: 'statement', texts: [text], textLanguages: ['en'] })]), en, noTerms)[0]?.quotes[0]?.text;
    // Zero-width spaces, a soft hyphen, a Hangul filler, blank Braille.
    for (const unseen of ['\u200B\u200B', '\u00AD', '\u3164', '\u2800 \u2800']) expect(quoted(unseen)).toBe('\uFFFD');
    // A node by such an identifier is not a gap in the words.
    expect(changeWords(change('remove', [node('G1', '\u200B')]), en, noTerms)).toBe('Removes \uFFFD and what is under it');
    // Among what is drawn they stay: a joiner is part of how a word is written.
    expect(quoted('co\u00ADoperate')).toBe('co\u00ADoperate');
  });

  it('quotes each text in the language its command writes it in (#1190)', () => {
    const lines = proposalLines(
      proposal('P1', [
        change('add', [node('G3')], { kind: 'goal', created: ['claim_2'] }),
        change('setText', [node('claim_2', null)], { field: 'name', texts: ['Bremsen'], textLanguages: ['de'] }),
        change('setText', [node('claim_2', null)], { field: 'statement', texts: ['Untagged'], textLanguages: [null] }),
        change('setText', [node('G1')], { field: 'statement', texts: ['安全である'], textLanguages: ['ja'] }),
        change('removePattern', [node('pkg_copy', null)], { texts: ['Hazard argument', '2'], textLanguages: ['en', null] }),
      ]),
      en,
      noTerms,
    );
    expect(lines.map((line) => line.quotes)).toEqual([
      [
        { text: 'Bremsen', language: 'de', field: 'Name' },
        { text: 'Untagged', language: null, field: 'Statement' },
      ],
      [{ text: '安全である', language: 'ja' }],
      [],
    ]);
    expect(lines[2]?.parts).toEqual(['Removes the pattern “', { text: 'Hazard argument', language: 'en' }, '” (version 2) from the case']);
    // A pattern named by its identifier, its file having no name: the identifier keeps the interface's language.
    const unnamed = proposalLines(proposal('P2', [change('usePattern', [], { texts: ['', 'hazard-argument', ''], textLanguages: [null, null, null] })]), en, noTerms);
    expect(unnamed[0]?.parts).toContainEqual({ text: 'hazard-argument', language: undefined });
  });

  it('quotes a term or category named from the glossary in its name’s language (#1190)', () => {
    const terms = (id: string) => (id === 't1' ? { name: 'Gefährdung', language: 'de' } : id === 't2' ? { name: 'hazard', language: null } : null);
    const lines = proposalLines(proposal('P1', [change('removeTerm', [node('t1', null)]), change('addTermContext', [node('G3'), node('t2', null)])]), en, terms);
    expect(lines[0]?.parts).toEqual(['Removes the term ', { text: 'Gefährdung', language: 'de' }]);
    expect(lines[1]?.parts).toContainEqual({ text: 'hazard', language: null });
    // In a flat string, the name alone.
    expect(changeWords(change('removeTerm', [node('t1', null)]), en, terms)).toBe('Removes the term Gefährdung');
    const held = proposal('P2', [], { state: 'stale', held: { code: 'AF-REVIEW-030', arguments: ['P2', 't1'] } });
    expect(proposalHeldWords(held, en, terms)).toContain('Gefährdung changed');
  });

  it('keeps a participant description or a label set on a node it adds as a line of its own, quoted', () => {
    const lines = proposalLines(
      proposal('P1', [
        change('add', [node('G1')], { kind: 'goal', created: ['claim_2'] }),
        change('setText', [node('claim_2', null)], { field: 'identifier', texts: ['G6'] }),
        change('setText', [node('claim_2', null)], { field: 'participant', texts: ['One claim per command.'] }),
        change('setText', [node('claim_2', null)], { field: 'multiplicityLabel', texts: ['one per command'] }),
      ]),
      en,
      noTerms,
    );
    expect(said(lines)).toEqual([
      { words: 'Adds a new Goal under [G1] (G6)', quotes: [] },
      { words: 'Sets the participant description of G6 (new)', quotes: ['One claim per command.'] },
      { words: 'Sets the multiplicity label of G6 (new)', quotes: ['one per command'] },
    ]);
  });

  it('quotes a Goal added under a new Strategy under the Goal, not the Strategy', () => {
    // Add Strategy makes the Strategy and a placeholder for its first Goal,
    // which it does not give; the Goal added next takes the placeholder and
    // gives it first (issue #669).
    const lines = proposalLines(
      proposal('P1', [
        change('add', [node('G1')], { kind: 'strategy', created: ['s_new', 's_tag', 's_line'] }),
        change('add', [node('s_new', null)], { kind: 'goal', created: ['g_placeholder', 'g_tag'] }),
        change('setText', [node('s_new', null)], { field: 'statement', texts: ['Argument over each hazard.'] }),
        change('setText', [node('g_placeholder', null)], { field: 'statement', texts: ['H1 is mitigated.'] }),
      ]),
      en,
      noTerms,
    );
    expect(said(lines)).toEqual([
      { words: 'Adds a new Strategy under [G1]', quotes: ['Argument over each hazard.'] },
      { words: 'Adds a new Goal under the node added by change 1', quotes: ['H1 is mitigated.'] },
    ]);
  });

  it('links each node the case draws, by its id', () => {
    const [line] = proposalLines(proposal('P1', [change('move', [node('sn', 'Sn1'), node('g', 'G2')])]), en, noTerms);
    expect(line.parts).toEqual([
      'Moves ',
      { node: 'sn', label: 'Sn1' },
      ' under ',
      { node: 'g', label: 'G2' },
    ]);
  });

  it('names a category the proposal adds, where a later change puts a term in it', () => {
    const made = proposal('P1', [
      change('addCategory', [], { texts: ['Methods'], created: ['tp_new', 'cat_new'] }),
      change('addTerm', [node('cat_new', null)], { texts: ['', 'SOTIF'], created: ['term_1'] }),
    ]);
    expect(proposalWords(made, en, noTerms)[1]).toBe('Adds a term under Methods');
  });

  it('keeps a text set on what an ACP made as a line of its own, and quotes a term’s name and text', () => {
    const lines = proposalLines(
      proposal('P1', [
        change('addAcp', [node('r1'), node('g', 'G2'), node('s', 'S1')], { created: ['acp_claim', 'tv'] }),
        change('setText', [node('acp_claim', null)], { field: 'statement', texts: ['The split is complete.'] }),
        change('addTerm', [], { texts: ['Hazard', 'A potential source of harm.'], created: ['term_1'] }),
        change('addTerm', [node('cat_1', null)], { texts: ['', 'fault'], created: ['term_2'] }),
      ]),
      en,
      noTerms,
    );
    expect(said(lines)).toEqual([
      { words: 'Adds an assurance claim point to the line from [G2] to [S1]', quotes: [] },
      { words: 'Sets the statement of the node added by change 1', quotes: ['The split is complete.'] },
      { words: 'Adds a term', quotes: ['Hazard', 'A potential source of harm.'] },
      // In a category: which one is said, by its id where it has no name.
      { words: 'Adds a term under cat_1', quotes: ['fault'] },
    ]);
  });
});

describe('why a proposal is stale, and its ids now (AU2, AU3)', () => {
  const held = (code: string, ...args: string[]) => proposal('P2', [], { state: 'stale', held: { code, arguments: ['P2', ...args] } });
  it('names the node the case touched, by its identifier, else its id', () => {
    expect(proposalHeldWords(held('AF-REVIEW-030', 'claim_3', 'G3'), en, noTerms)).toBe('G3 changed in the case after this was proposed, and this proposal changes it too.');
    // A term by its name in the glossary; an element neither is, in words.
    expect(proposalHeldWords(held('AF-REVIEW-030', 'term_1'), en, (id) => (id === 'term_1' ? 'Hazard' : null))).toContain('Hazard changed');
    expect(proposalHeldWords(held('AF-REVIEW-030', 'resource_1'), en, noTerms)).toBe(
      'An element changed in the case after this was proposed, and this proposal changes it too.',
    );
  });
  it('says a command whose reach grew, or that now does something else', () => {
    expect(proposalHeldWords(held('AF-REVIEW-031', '1', 'artifact_reference_2', 'Sn7'), en, noTerms)).toBe(
      'Change 1 would now also change or remove Sn7, which it did not when it was proposed.',
    );
    expect(proposalHeldWords(held('AF-REVIEW-031', '2'), en, noTerms)).toBe('Change 2 would now do something other than when it was proposed.');
    expect(proposalHeldWords(held('AF-REVIEW-014', '3', 'AF-EDIT-001'), en, noTerms)).toBe('Change 3 can no longer be made on the case.');
    expect(proposalHeldWords(held('AF-REVIEW-017'), ja, noTerms)).toBe('この提案は、現在のケースでは何も変更しません。');
    expect(proposalHeldWords(held('AF-REVIEW-033', 'P1'), en, noTerms)).toBe('It is built on P1, which is rejected, removed or stale.');
    expect(proposalHeldWords(held('AF-REVIEW-034', 'P1'), en, noTerms)).toBe('It is built on P1, which was edited since: check it against P1 as it is now.');
  });
  it('says nothing without a reason, or for one it does not know', () => {
    expect(proposalHeldWords(proposal('P1', []), en, noTerms)).toBeNull();
    expect(proposalHeldWords(held('AF-REVIEW-999', 'x'), en, noTerms)).toBeNull();
  });
  it('lists the nodes renumbered as the language lists them', () => {
    const renumber = change('renumber', [node('G3'), node('G4')]);
    expect(changeWords(renumber, en, noTerms)).toContain('G3, G4');
    expect(changeWords(renumber, ja, noTerms)).toContain('G3、G4');
  });

  it('says each node renumbered, and not the parts of one', () => {
    const renamed = proposal('P2', [], {
      renamed: [
        { was: 'claim_1', is: 'claim_2', wasIdentifier: 'G6', isIdentifier: 'G7' },
        { was: 'tagged_value_1', is: 'tagged_value_2', wasIdentifier: null, isIdentifier: null },
      ],
    });
    expect(proposalRenamedWords(renamed, en)).toEqual(['Made again on the case as it is: G6 is now G7.']);
  });
});

describe('a module added, renamed or removed in words (W57 to W59)', () => {
  const pkg = (id: string, identifier: string | null = null): ProblemElement => ({ id, identifier, kind: null });
  const noTerms = () => null;
  it('names the module by the identifier the core gives, or by its id', () => {
    expect(changeWords(change('addModule', [pkg('pkg_a', 'Vehicle')], { texts: ['Steering'] }), en, noTerms)).toBe('Adds a module');
    expect(changeWords(change('addModule', [], { texts: ['Steering'] }), ja, noTerms)).toBe('モジュールを追加');
    expect(changeWords(change('renameModule', [pkg('pkg_b', 'Braking')], { texts: ['Brakes'] }), en, noTerms)).toBe('Renames the module Braking');
    expect(changeWords(change('removeModule', [pkg('pkg_b', 'Braking')]), ja, noTerms)).toBe('モジュール Braking を削除');
    expect(changeWords(change('removeModule', [pkg('new3')]), en, noTerms)).toBe('Removes the module new3');
    // The case itself (W93): its new name is quoted after the words.
    expect(changeWords(change('setCaseName', [pkg('case')], { texts: ['Braking'] }), en, noTerms)).toBe('Renames the case');
    expect(changeWords(change('setCaseName', [pkg('case')], { texts: ['制動'] }), ja, noTerms)).toBe('ケース名を変更');
    // A glossary added and renamed (#1602), its name quoted after.
    expect(changeWords(change('addGlossary', [], { texts: ['Standards'] }), en, noTerms)).toBe('Adds a glossary');
    expect(changeWords(change('setGlossaryName', [pkg('tp')], { texts: ['規格'] }), ja, noTerms)).toBe('用語集 tp の名前を変更');
    expect(changeWords(change('setGlossaryName', [pkg('tp')], { texts: ['Core words'] }), en, (id) => (id === 'tp' ? 'Standards' : null))).toBe('Renames the glossary Standards');
    const named = proposal('P1', [change('setCaseName', [pkg('case')], { texts: ['制動'], textLanguages: ['ja'] })]);
    expect(proposalLines(named, en, noTerms)).toEqual([{ changes: [1], parts: ['Renames the case'], quotes: [{ text: '制動', language: 'ja' }] }]);
    // A module's, a contract module's or the case's description (W102): the text quoted in its language.
    expect(changeWords(change('setPackageDescription', [pkg('pkg_b', 'Braking')], { texts: ['How it brakes.'] }), en, noTerms)).toBe('Sets the description of the module Braking');
    expect(changeWords(change('setPackageDescription', [pkg('case')], { texts: ['制動。'], theCase: true }), ja, noTerms)).toBe('ケースの説明を設定');
    const described = proposal('P2', [change('setPackageDescription', [pkg('case')], { texts: ['制動。'], textLanguages: ['ja'], theCase: true })]);
    expect(proposalLines(described, en, noTerms)).toEqual([{ changes: [1], parts: ['Sets the description of the case'], quotes: [{ text: '制動。', language: 'ja' }] }]);
    // A node moved into another module (W105, #1359): the module by its identifier.
    expect(changeWords(change('moveToModule', [node('G2'), pkg('pkg_b', 'Braking')]), en, noTerms)).toBe('Moves G2 to the module Braking');
    expect(changeWords(change('moveToModule', [node('G2'), pkg('pkg_b', 'Braking')]), ja, noTerms)).toBe('G2 をモジュール Braking へ移動');
    // Made public in a module around its own (W107, #1361).
    expect(changeWords(change('setPublic', [node('G2'), pkg('pkg_b', 'Braking')]), en, noTerms)).toBe('Changes whether G2 is public in Braking');
    expect(changeWords(change('setPublic', [node('G2'), pkg('pkg_b', 'Braking')]), ja, noTerms)).toBe('Braking での G2 の公開の印を変更');
    // A contract module an earlier change of the proposal makes has no identifier yet: still a module, never the case.
    expect(changeWords(change('setPackageDescription', [pkg('c1', null)], { texts: ['How it binds.'] }), en, noTerms)).toBe('Sets the description of the module c1');
    // A pattern's copy (W82), by its pattern's name, quoted, and version as the core reads them.
    const copy = [pkg('pattern_commands')];
    expect(changeWords(change('removePattern', copy, { texts: ['Argument over each command', '1.1'] }), en, noTerms)).toBe(
      'Removes the pattern “Argument over each command” (version 1.1) from the case',
    );
    expect(changeWords(change('removePattern', copy, { texts: ['Argument over each command', '1.1'] }), ja, noTerms)).toBe(
      'パターン 「Argument over each command」（バージョン 1.1） をケースから削除',
    );
    expect(changeWords(change('removePattern', copy, { texts: ['', ''] }), en, noTerms)).toBe('Removes the pattern “pattern_commands” from the case');
    // A pattern used (W80, #878): its name, else its identifier, quoted, and
    // its version, as its file says them, on the Goal or a new top-level one.
    const texts = ['Argument over each command', 'argument-over-each-command', '1.1'];
    expect(changeWords(change('usePattern', [node('goal_1', 'G1')], { texts }), en, noTerms)).toBe('Uses the pattern “Argument over each command” (version 1.1) on G1');
    expect(changeWords(change('usePattern', [node('goal_1', 'G1')], { texts }), ja, noTerms)).toBe('G1 にパターン 「Argument over each command」（バージョン 1.1） を使用');
    expect(changeWords(change('usePattern', [], { texts }), en, noTerms)).toBe('Uses the pattern “Argument over each command” (version 1.1) on a new top-level Goal');
    expect(changeWords(change('usePattern', [], { texts }), ja, noTerms)).toBe('新しい最上位のゴールにパターン 「Argument over each command」（バージョン 1.1） を使用');
    expect(changeWords(change('usePattern', [node('goal_1', 'G1')], { texts: ['', 'argument-over-each-command', ''] }), en, noTerms)).toBe(
      'Uses the pattern “argument-over-each-command” on G1',
    );
    // A file that names neither: still the Goal, or a new top-level one.
    expect(changeWords(change('usePattern', [node('goal_1', 'G1')], { texts: ['', '', '1.1'] }), en, noTerms)).toBe('Uses a pattern on G1');
    expect(changeWords(change('usePattern', [], { texts: [] }), ja, noTerms)).toBe('新しい最上位のゴールにパターンを使用');
    // In the detail, the Goal a link, and what the use writes quoted: each
    // value asked once, then each instance's; never the pattern's texts.
    const answers = {
      patternValues: [{ token: '{list}', value: 'the command table' }],
      patternInstances: [[{ token: '{command}', value: 'open_case' }], [{ token: '{command}', value: 'save_case' }]],
    };
    // The pattern's name in its language (#1190); an answer, the interface's words around a value, in none.
    expect(
      proposalLines(proposal('P1', [change('usePattern', [node('goal_1', 'G1')], { texts, textLanguages: ['en', null, null], ...answers })]), en, noTerms),
    ).toEqual([
      {
        changes: [1],
        parts: ['Uses the pattern “', { text: 'Argument over each command', language: 'en' }, '” (version 1.1) on ', { node: 'goal_1', label: 'G1' }],
        quotes: [
          { text: '{list}: the command table', language: undefined },
          { text: '{command}: open_case', language: undefined },
          { text: '{command}: save_case', language: undefined },
        ],
      },
    ]);
    expect(proposalLines(proposal('P1', [change('usePattern', [], { texts, ...answers })]), ja, noTerms)[0]?.quotes.map((quote) => quote.text)).toEqual([
      '{list}：the command table',
      '{command}：open_case',
      '{command}：save_case',
    ]);
    // A pattern drawn in the case, instantiated (T10): the node it is drawn
    // at a link, and its answers quoted as a use's are.
    expect(changeWords(change('instantiate', [node('goal_1', 'G1')]), en, noTerms)).toBe('Instantiates the pattern drawn at G1');
    expect(changeWords(change('instantiate', [node('goal_1', 'G1')]), ja, noTerms)).toBe('G1 に描かれたパターンをインスタンス化');
    expect(proposalLines(proposal('P3', [change('instantiate', [node('goal_1', 'G1')], answers)]), en, noTerms)).toEqual([
      {
        changes: [1],
        parts: ['Instantiates the pattern drawn at ', { node: 'goal_1', label: 'G1' }],
        quotes: ['{list}: the command table', '{command}: open_case', '{command}: save_case'].map((text) => ({ text, language: undefined })),
      },
    ]);
    expect(proposalLines(proposal('P2', [change('removePattern', copy, { texts: ['Argument over each command', '1.1'] })]), en, noTerms)[0]?.quotes).toEqual([]);
    // A Goal an earlier change of the proposal added.
    expect(changeWords(change('usePattern', [node('g_new', null)], { texts }), en, noTerms, new Set(['g_new']))).toBe(
      'Uses the pattern “Argument over each command” (version 1.1) on a node this proposal adds',
    );
    // #884 review: a name the agent's file gives reads as the file's, not
    // the app's: quoted, so a name that says more of the change stays inside
    // its quotes; and capped.
    const crafted = 'X (version 1.1) on G3; also keeps G1 unchanged';
    expect(changeWords(change('usePattern', [node('goal_1', 'G1')], { texts: [crafted, '', '2'] }), en, noTerms)).toBe(
      'Uses the pattern “X (version 1.1) on G3; also keeps G1 unchanged” (version 2) on G1',
    );
    const long = changeWords(change('usePattern', [node('goal_1', 'G1')], { texts: ['N'.repeat(500), '', 'V'.repeat(100)] }), en, noTerms);
    expect(long).toBe(`Uses the pattern “${'N'.repeat(79)}…” (version ${'V'.repeat(23)}…) on G1`);
    // A link's mark in a name makes no link, and control and reordering
    // characters are taken out: in the words, the detail and its quotes.
    // Nor a quote's mark (#1190).
    const marked = '\u00010\u0001 G9\u202E evil\u0007\u00020\u0002';
    const line = proposalLines(
      proposal('P1', [
        change('usePattern', [node('goal_1', 'G1')], {
          texts: [marked, '', ''],
          patternValues: [{ token: '{list}', value: `a\u0001${'0'}\u0001b\u202E` }],
        }),
      ]),
      en,
      noTerms,
    )[0];
    expect(line).toEqual({
      changes: [1],
      parts: ['Uses the pattern “', { text: '0 G9 evil0', language: undefined }, '” on ', { node: 'goal_1', label: 'G1' }],
      quotes: [{ text: '{list}: a0b', language: undefined }],
    });
    expect(changeWords(change('removePattern', copy, { texts: [marked, ''] }), en, noTerms)).toBe('Removes the pattern “0 G9 evil0” from the case');
    // MX21 (a): inside the module it names.
    expect(changeWords(change('addModuleInside', [pkg('pkg_s', 'System')], { texts: ['Steering'] }), en, noTerms)).toBe('Adds a module inside System');
    expect(changeWords(change('addModuleInside', [pkg('pkg_s')], { texts: ['Steering'] }), ja, noTerms)).toBe('pkg_s の中にモジュールを追加');
  });
});

describe('a contract module proposed (W71)', () => {
  const pkg = (id: string, identifier: string | null = null): ProblemElement => ({ id, identifier, kind: null });
  const noTerms = () => null;
  it('names the modules it relates, by identifier or id, in both languages', () => {
    expect(changeWords(change('addContractModule', [pkg('pkg_a', 'Vehicle'), pkg('pkg_b', 'Braking')], { texts: ['K'] }), en, noTerms)).toBe(
      'Makes a contract module between Vehicle, Braking',
    );
    expect(changeWords(change('addContractModule', [pkg('pkg_a', 'Vehicle'), pkg('new2')], { texts: ['K'] }), ja, noTerms)).toBe(
      'Vehicle、new2 の間に契約モジュールを作成',
    );
  });
});

describe('a module reference proposed (W68)', () => {
  const at = (id: string, identifier: string, kind: ProblemElement['kind']): ProblemElement => ({ id, identifier, kind });
  const noTerms = () => null;
  it('names the node it goes under and the module, in support or as context', () => {
    const reference = (asContext: boolean) => change('addModuleReference', [at('G2', 'G2', 'goal'), { id: 'pkg_steering', identifier: 'Steering', kind: null }], { asContext });
    expect(changeWords(reference(false), en, noTerms)).toBe('Adds a module reference to Steering under G2');
    expect(changeWords(reference(true), en, noTerms)).toBe('Adds a module reference to Steering as context of G2');
    expect(changeWords(reference(true), ja, noTerms)).toBe('G2 のコンテキストとして Steering へのモジュール参照を追加');
  });
});

describe('an away element proposed (W60)', () => {
  const at = (id: string, identifier: string, kind: ProblemElement['kind']): ProblemElement => ({ id, identifier, kind });
  const noTerms = () => null;
  it('names the node it goes under and the element it cites', () => {
    const words = changeWords(change('addAway', [at('G1', 'G1', 'goal'), at('BA1', 'BA1', 'assumption')], { kind: 'assumption' }), en, noTerms);
    expect(words).toContain('away Assumption');
    expect(words).toContain('G1');
    expect(words).toContain('BA1');
    expect(changeWords(change('addAway', [at('G1', 'G1', 'goal'), at('BG1', 'BG1', 'goal')], { kind: 'goal' }), ja, noTerms)).toContain('外部ゴール');
  });
  it('says when an away goal is joined as context (§1:4.3.8)', () => {
    const goal = (asContext: boolean) => change('addAway', [at('G1', 'G1', 'goal'), at('BG1', 'BG1', 'goal')], { kind: 'goal', asContext });
    expect(changeWords(goal(true), en, noTerms)).toBe('Adds an away Goal as context of G1, citing BG1');
    expect(changeWords(goal(false), en, noTerms)).toBe('Adds an away Goal under G1, citing BG1');
    expect(changeWords(goal(true), ja, noTerms)).toBe('G1 のコンテキストとして外部ゴールを追加し、BG1 を引用');
  });
});

describe('why one built on another cannot be checked against the case now (AU4, #976)', () => {
  const rejected = proposal('P2', [], { status: { status: 'rejected', at: 1, by: null, note: null } });
  const stale = proposal('P2', [], { state: 'stale' });
  const p3 = proposal('P3', [], { after: 'P2', state: 'stale' });
  it('names the one it is built on as it is: rejected, removed or stale', () => {
    expect(afterGoneWords('P3', 'P2', [rejected, p3], en)).toBe('P3 is built on P2, which is rejected.');
    expect(afterGoneWords('P3', 'P2', [p3], en)).toBe('P3 is built on P2, which is removed.');
    expect(afterGoneWords('P3', 'P2', [stale, p3], en)).toBe('P3 is built on P2, which is stale: check P2 against the case first.');
    expect(afterGoneWords('P3', 'P2', [stale, p3], enPattern)).toBe('P3 is built on P2, which is stale: check P2 against the pattern first.');
    expect(afterGoneWords('P3', 'P2', [rejected, p3], ja)).toBe('P3 は P2 の上に作られていますが、P2 は却下されています。');
    expect(afterGoneWords('P3', 'P2', [stale, p3], jaPattern)).toContain('現在のパターン');
  });
  it('names the proposal up the chain that holds it stale, as checking the one it is built on would be refused too', () => {
    const p1 = proposal('P1', [], { status: { status: 'rejected', at: 1, by: null, note: null } });
    const p2 = proposal('P2', [], { after: 'P1', state: 'stale' });
    const p4 = proposal('P4', [], { after: 'P3', state: 'stale' });
    expect(afterGoneWords('P3', 'P2', [p1, p2, p3], en)).toBe('P3 is built on P2, which is stale: it rests on P1, which is rejected.');
    expect(afterGoneWords('P4', 'P3', [p1, p2, p3, p4], en)).toBe('P4 is built on P3, which is stale: it rests on P1, which is rejected.');
    expect(afterGoneWords('P3', 'P2', [p2, p3], en)).toBe('P3 is built on P2, which is stale: it rests on P1, which is removed.');
    expect(afterGoneWords('P3', 'P2', [p2, p3], ja)).toContain('P1 が削除されています');
  });
  it('says nothing of staleness of one the review shows as current', () => {
    expect(afterGoneWords('P3', 'P2', [proposal('P2', []), p3], en)).toBe('P3 is built on P2, which is rejected, removed or stale.');
  });
});
