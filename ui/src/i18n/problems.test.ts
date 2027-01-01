import { describe, expect, it } from 'vitest';
import type { Problem } from '../core/Core';
import { problemMeta, problemTip, wordProblem, wordProblemQuoting } from './problems';
import { slot } from '../shared/slots';

const element = (id: string, identifier: string | null, kind: Problem['elements'][number]['kind']) => ({ id, identifier, kind });

const problem = (fields: Partial<Problem>): Problem => ({
  source: 'gsn',
  severity: 'error',
  code: 'AF-GSN-004',
  requirement: 'GSN3-CORE-015',
  template: null,
  arguments: [],
  elements: [],
  relationship: null,
  line: null,
  column: null,
  repairs: [],
  ...fields,
});

describe('problem words', () => {
  it('names the elements of a GSN problem by kind and identifier, in either language', () => {
    const contextual = problem({
      elements: [element('g', 'G1', 'goal'), element('a', 'A1', 'assumption')],
    });
    expect(wordProblem(contextual, 'en')).toBe(
      'Goal G1 is supported by Assumption A1, but in GSN a Context, Assumption or Justification is joined by InContextOf, not SupportedBy.',
    );
    expect(wordProblem(contextual, 'ja')).toContain('ゴール G1 は 前提 A1 に支持されています');
  });

  it('words a review finding by its id and its problem, open and stale (FI10)', () => {
    const finding = problem({
      source: 'review',
      severity: 'warning',
      code: 'AF-REVIEW-101',
      requirement: 'CL.1',
      arguments: [
        { name: 'finding', value: { type: 'text', value: 'F1' } },
        { name: 'problem', value: { type: 'text', value: 'Vague.' } },
      ],
      elements: [element('g', 'G3', 'goal')],
    });
    expect(wordProblem(finding, 'en')).toBe('Finding F1 on Goal G3: Vague.');
    expect(wordProblem(finding, 'ja')).toBe('ゴール G3 への指摘 F1：Vague.');
    const stale = { ...finding, code: 'AF-REVIEW-102' };
    expect(wordProblem(stale, 'en')).toBe('Finding F1 on Goal G3, which has changed since it was filed: Vague.');
    expect(wordProblem(stale, 'ja')).not.toContain('{');
    // One an agent filed names the agent (FI5).
    const agent = { ...finding, arguments: [...finding.arguments, { name: 'client', value: { type: 'text' as const, value: 'claude-code' } }] };
    expect(wordProblem(agent, 'en')).toBe('Finding F1 on Goal G3, by the agent claude-code: Vague.');
    expect(wordProblem(agent, 'ja')).toBe('ゴール G3 への指摘 F1（エージェント claude-code）：Vague.');
    expect(wordProblem({ ...agent, code: 'AF-REVIEW-102' }, 'en')).toBe('Finding F1 on Goal G3, by the agent claude-code, which has changed since it was filed: Vague.');
    // One with no name, which the core stamps blank (#965), says so.
    const unnamed = { ...finding, arguments: [...finding.arguments, { name: 'client', value: { type: 'text' as const, value: ' ' } }] };
    expect(wordProblem(unnamed, 'en')).toBe('Finding F1 on Goal G3, by the agent with no name: Vague.');
    expect(wordProblem(unnamed, 'ja')).toBe('ゴール G3 への指摘 F1（エージェント （名前なし））：Vague.');
    expect(wordProblem({ ...unnamed, code: 'AF-REVIEW-102' }, 'en')).toBe('Finding F1 on Goal G3, by the agent with no name, which has changed since it was filed: Vague.');
  });

  it('words a review finding by its summary, as the Review tab’s row shows it (#1031)', () => {
    const finding = problem({
      source: 'review',
      severity: 'warning',
      code: 'AF-REVIEW-101',
      requirement: 'CL.1',
      arguments: [
        { name: 'finding', value: { type: 'text', value: 'F2' } },
        { name: 'problem', value: { type: 'text', value: 'The claim is vague, e.g. it names no hazard. Nor does its context.' } },
      ],
      elements: [element('g', 'G3', 'goal')],
    });
    expect(wordProblem(finding, 'en')).toBe('Finding F2 on Goal G3: The claim is vague, e.g. it names no hazard.');
    const japanese = { ...finding, arguments: [finding.arguments[0]!, { name: 'problem', value: { type: 'text' as const, value: '主張が曖昧です。危険源がありません。' } }] };
    expect(wordProblem(japanese, 'ja')).toBe('ゴール G3 への指摘 F2：主張が曖昧です。');
  });

  it('words a cycle of one and of several', () => {
    const one = problem({ code: 'AF-GSN-001', elements: [element('g', 'G1', 'goal')] });
    expect(wordProblem(one, 'en')).toBe('Circular support: Goal G1 supports itself, so it establishes nothing.');
    const three = problem({
      code: 'AF-GSN-001',
      elements: [element('a', 'G1', 'goal'), element('s', 'S1', 'strategy'), element('b', 'G2', 'goal')],
    });
    expect(wordProblem(three, 'en')).toBe('Circular support: Goal G1, Strategy S1, Goal G2 support each other, so none of them is established.');
  });

  it('words a cycle across modules of one and of several, and a supported goal a contract cites (K4)', () => {
    const one = problem({ code: 'AF-GSN-025', requirement: 'GSN3-MOD-014', elements: [element('g', 'G1', 'goal')] });
    expect(wordProblem(one, 'en')).toBe('Circular support across modules: Goal G1 supports itself through away elements, references or contracts.');
    expect(wordProblem(one, 'ja')).toBe('モジュールをまたぐ循環した支持：ゴール G1 が外部要素・参照・契約を通じて自分自身を支持しています。');
    const two = problem({
      code: 'AF-GSN-025',
      requirement: 'GSN3-MOD-014',
      elements: [element('a', '[Vehicle]G1', 'goal'), element('b', '[Braking]G1', 'goal')],
    });
    expect(wordProblem(two, 'en')).toBe(
      'Circular support across modules: Goal [Vehicle]G1, Goal [Braking]G1 support each other through away elements, references or contracts.',
    );
    expect(wordProblem(two, 'ja')).toBe('モジュールをまたぐ循環した支持：ゴール [Vehicle]G1、ゴール [Braking]G1 が外部要素・参照・契約を通じて互いを支持しています。');
    const supported = problem({
      code: 'AF-GSN-026',
      requirement: 'GSN3-MOD-014',
      arguments: [{ name: 'contract', value: { type: 'text', value: 'BrakingContract' } }],
      elements: [element('G2', 'G2', 'goal'), element('top', 'G2', 'goal')],
    });
    expect(wordProblem(supported, 'en')).toBe(
      'Goal G2 is supported in its own module, yet the contract module BrakingContract cites it as a goal requiring support.',
    );
    expect(wordProblem(supported, 'ja')).toBe(
      'ゴール G2 は自身のモジュールで支持されていますが、契約モジュール BrakingContract が支持を要するゴールとして引用しています。',
    );
  });

  it('names an element the diagram does not draw by its SACM id', () => {
    const unplaced = problem({ code: 'AF-VIEW-003', source: 'diagram', severity: 'info', elements: [element('ref_9', null, null)] });
    expect(wordProblem(unplaced, 'en')).toBe('ref_9 is neither plainly evidence nor plainly context: it is drawn neutral.');
  });

  it('words a libSACM code with the arguments that name what is wrong, and an unknown one by a general sentence', () => {
    const known = problem({
      code: 'SACM-MULT-001',
      source: 'sacm',
      severity: 'warning',
      template: 'SACM-MULT-001/too-many',
      arguments: [
        { name: 'id', value: { type: 'text', value: 'cl_1' } },
        { name: 'count', value: { type: 'count', value: 2 } },
      ],
    });
    expect(wordProblem(known, 'en')).toBe('An element has more or fewer of something than SACM 2.3 allows. (id: cl_1, count: 2)');
    const unknown = problem({ code: 'SACM-XYZ-999', source: 'read', severity: 'warning' });
    expect(wordProblem(unknown, 'ja')).toBe('libSACM がファイルについて指摘しました。');
  });

  it('says that libSACM’s check stopped at its limit, with the limit, not that it found something', () => {
    // sacm 0.6.0 (LIB-SEC-012): validation stops at 64 MiB of findings and ends with one SACM-SEC-004 Error.
    const cut = problem({
      code: 'SACM-SEC-004',
      source: 'sacm',
      severity: 'error',
      template: 'SACM-SEC-004/findings-left-out',
      arguments: [{ name: 'max', value: { type: 'count', value: 67108864 } }],
    });
    expect(wordProblem(cut, 'en')).toBe(
      'The file has more findings than are listed: libSACM’s check stopped at its limit of 64 MiB on what it lists.',
    );
    expect(wordProblem(cut, 'ja')).toBe('ファイルには一覧にない指摘もあります。libSACM の確認が一覧の上限（64 MiB）で止まりました。');
  });

  it('names the end that cannot be placed, and words several Strategies in the plural', () => {
    const end = problem({
      code: 'AF-VIEW-009',
      source: 'diagram',
      severity: 'info',
      elements: [element('r1', null, null)],
      arguments: [{ name: 'end', value: { type: 'text', value: 'missing_1' } }],
    });
    expect(wordProblem(end, 'en')).toBe('The end missing_1 of the relationship r1 cannot be placed in the diagram.');
    const both = problem({ code: 'AF-GSN-007', elements: [element('s1', 'S1', 'strategy'), element('s2', 'S2', 'strategy')] });
    expect(wordProblem(both, 'en')).toMatch(/^Strategy S1, Strategy S2 are premises or conclusions/);
    const one = problem({ code: 'AF-GSN-007', elements: [element('s1', 'S1', 'strategy')] });
    expect(wordProblem(one, 'en')).toMatch(/^Strategy S1 is a premise or conclusion/);
  });

  it('words the Pattern Extension’s by the line and the node below its ball', () => {
    const line = [element('S1', 'S1', 'strategy'), element('G2', 'G2', 'goal')];
    expect(wordProblem(problem({ code: 'AF-GSN-011', elements: [line[1]!] }), 'en')).toMatch(/^Goal G2 is pattern notation/);
    expect(wordProblem(problem({ code: 'AF-GSN-012', elements: line }), 'en')).toBe(
      'The line from Strategy S1 to Goal G2 has a multiplicity ball, but Goal G2 is not uninstantiated: what is below a ball stands for many instances.',
    );
    expect(wordProblem(problem({ code: 'AF-GSN-013', elements: line }), 'ja')).toMatch(/白丸（任意）にラベルがあります/);
  });

  it('words the Modular Extension’s: a line from an away element, and which of its own texts differ', () => {
    const line = [element('away', 'BG1', 'goal'), element('G2', 'G2', 'goal')];
    expect(wordProblem(problem({ code: 'AF-GSN-014', elements: line }), 'en')).toBe(
      'Goal BG1 is an away element with a line from it to Goal G2, but an away element is not developed where it is repeated.',
    );
    expect(wordProblem(problem({ code: 'AF-GSN-014', elements: line }), 'ja')).toMatch(/^ゴール BG1 は外部要素ですが、ゴール G2 への線/);
    const stale = problem({
      code: 'AF-GSN-015',
      severity: 'warning',
      requirement: 'GSN3-MOD-004',
      elements: [element('away', 'BSn1', 'solution')],
      arguments: [{ name: 'differs', value: { type: 'text', value: 'identifier statement' } }],
    });
    expect(wordProblem(stale, 'en')).toBe(
      'Solution BSn1 is an away element whose own text in the file does not match the element it cites (ID, description). The diagram draws what it cites.',
    );
    expect(wordProblem(stale, 'ja')).toContain('（ID、説明）');
    expect(problemMeta(stale, 'en')).toBe('AF-GSN-015 · GSN3-MOD-004');
    // M7: an away element citing what its module's interface does not publish.
    const unpublished = problem({
      code: 'AF-GSN-016',
      severity: 'warning',
      requirement: 'GSN3-MOD-003',
      elements: [element('away', 'BG2', 'goal')],
      arguments: [{ name: 'module', value: { type: 'text', value: 'Braking' } }],
    });
    expect(wordProblem(unpublished, 'en')).toBe(
      'Goal BG2 is an away element citing an element that the interface of Braking does not publish.',
    );
    expect(wordProblem(unpublished, 'ja')).toMatch(/^ゴール BG2 は、Braking のインターフェースが公開していない要素/);
    // Of a linked file, with the file: a module of this case may have the same name (SF4).
    const linked = problem({
      ...unpublished,
      arguments: [
        { name: 'module', value: { type: 'text', value: 'Steering' } },
        { name: 'file', value: { type: 'text', value: 'linked-steering.sacm.xmi' } },
      ],
    });
    expect(wordProblem(linked, 'en')).toBe(
      'Goal BG2 is an away element citing an element that the interface of Steering, in linked-steering.sacm.xmi, does not publish.',
    );
    expect(wordProblem(linked, 'ja')).toMatch(/^ゴール BG2 は、linked-steering\.sacm\.xmi の Steering のインターフェースが/);
    // The standard's clause, and the rule the words leave out, are the row's toggletip (U8).
    expect(problemTip(unpublished, 'en')).toBe('GSN 2:9.6.7: where a module has an interface, only what the interface publishes is cited.');
    expect(problemTip(unpublished, 'ja')).toMatch(/^GSN 2:9\.6\.7：/);
    expect(problemTip(problem({ code: 'AF-GSN-023' }), 'en')).toBe('GSN 1:4.7.3');
    expect(problemTip(problem({ code: 'AF-GSN-004' }), 'en')).toBeNull();
  });

  it('shows the code, the requirement and the line as meta', () => {
    expect(problemMeta(problem({}), 'en')).toBe('AF-GSN-004 · GSN3-CORE-015');
    expect(problemMeta(problem({ code: 'SACM-XMI-004', requirement: null, line: 5 }), 'ja')).toBe('SACM-XMI-004 · 5 行');
  });

  it('has words for every GSN rule in both languages', () => {
    // AF-GSN-011 to 013: the Pattern Extension's (PT12); 014 to 016 the
    // Modular Extension's (modular plan M5, M7), 017 to 020 too (M8, M9).
    for (let n = 1; n <= 20; n += 1) {
      const code = `AF-GSN-${String(n).padStart(3, '0')}`;
      const twoElements = problem({ code, elements: [element('x', 'X1', 'goal'), element('y', 'Y1', 'goal')] });
      for (const language of ['en', 'ja'] as const) {
        const words = wordProblem(twoElements, language);
        expect(words, `${code} ${language}`).not.toMatch(/\{\w+\}/);
        expect(words, `${code} ${language}`).not.toBe(wordProblem(problem({ code: 'NONE' }), language));
      }
    }
  });
});

describe('the problems of the registers and the glossary (step 4)', () => {
  const text = (value: string) => ({ name: 'text', value: { type: 'text' as const, value } });

  it('words the evidence register’s, a Resource by its name or else its id', () => {
    const sn9 = [element('Sn9', 'Sn9', 'solution')];
    expect(wordProblem(problem({ source: 'evidence', code: 'AF-REG-001', elements: sn9 }), 'en')).toBe(
      'Solution Sn9 is evidence for nothing: it supports and challenges nothing.',
    );
    expect(wordProblem(problem({ source: 'evidence', code: 'AF-REG-002', elements: sn9 }), 'ja')).toContain('場所がありません');
    const named = problem({
      source: 'evidence',
      code: 'AF-REG-003',
      elements: [element('RES_old', null, null)],
      arguments: [{ name: 'name', value: { type: 'text', value: 'Old report' } }],
    });
    expect(wordProblem(named, 'en')).toBe('Nothing in this file cites the resource “Old report”.');
    const unnamed = problem({ source: 'evidence', code: 'AF-REG-003', elements: [element('RES_x', null, null)] });
    expect(wordProblem(unnamed, 'en')).toBe('Nothing in this file cites an unnamed resource (RES_x).');
  });

  it('words an Artifact nothing cites by its name, or else its id, as the dialog names one (#1380)', () => {
    const named = problem({
      source: 'evidence',
      code: 'AF-REG-005',
      elements: [element('ART_old', null, null)],
      arguments: [{ name: 'name', value: { type: 'text', value: 'Old report' } }],
    });
    // This file only: another file may cite it by reference, which nothing here reads (#1407).
    expect(wordProblem(named, 'en')).toBe('Nothing in this file cites the artifact “Old report”.');
    expect(wordProblem(named, 'ja')).toBe('このファイルには成果物「Old report」を引用しているものがありません。');
    const unnamed = problem({ source: 'evidence', code: 'AF-REG-005', elements: [element('ART_x', null, null)] });
    expect(wordProblem(unnamed, 'en')).toBe('Nothing in this file cites an unnamed artifact (ART_x).');
    expect(wordProblem(unnamed, 'ja')).toBe('このファイルには名前のない成果物（ART_x）を引用しているものがありません。');
  });

  it('holds the place of a case’s text the core gives a language, with that language (#1190)', () => {
    const acronym = problem({
      source: 'glossary',
      code: 'AF-GLOS-003',
      elements: [element('G2', 'G2', 'goal')],
      arguments: [{ name: 'text', value: { type: 'text', value: 'SOTIF' }, language: 'ja' }],
    });
    expect(wordProblemQuoting(acronym, 'en')).toEqual({
      text: `Goal G2 uses “${slot(0)}”, which the glossary does not define.`,
      quoted: [{ text: 'SOTIF', language: 'ja' }],
    });
    // In plain words, as before.
    expect(wordProblem(acronym, 'en')).toBe('Goal G2 uses “SOTIF”, which the glossary does not define.');
    // A name in no language is quoted as in none.
    const resource = problem({
      source: 'evidence',
      code: 'AF-REG-003',
      elements: [element('RES_old', null, null)],
      arguments: [{ name: 'name', value: { type: 'text', value: 'Old report' }, language: null }],
    });
    expect(wordProblemQuoting(resource, 'ja').quoted).toEqual([{ text: 'Old report', language: null }]);
    // An argument with no language is the interface's words, or an identifier: not quoted.
    const branch = problem({
      source: 'guidelines',
      code: 'check-evidence-state-fixed',
      elements: [element('Sn1', 'Sn1', 'solution')],
      arguments: [{ name: 'branch', value: { type: 'text', value: 'main' } }],
    });
    expect(wordProblemQuoting(branch, 'en').quoted).toEqual([]);
  });

  it('words an EV.8 candidate on a branch by the branch, with a tip on how it is read (#998)', () => {
    const sn1 = [element('Sn1', 'Sn1', 'solution')];
    const onBranch = problem({
      source: 'guidelines',
      severity: 'info',
      code: 'check-evidence-state-fixed',
      requirement: 'EV.8',
      elements: sn1,
      arguments: [
        { name: 'branch', value: { type: 'text', value: 'main' } },
        { name: 'location', value: { type: 'text', value: 'https://github.com/o/r/blob/main/x.rs' } },
      ],
    });
    expect(wordProblem(onBranch, 'en')).toBe('Solution Sn1 cites a location on the branch “main”, which moves: a candidate for EV.8. Pin it to a tag or a commit.');
    expect(wordProblem(onBranch, 'ja')).toContain('ブランチ「main」');
    expect(problemTip(onBranch, 'en')).toContain('v0.7.0');
    const byWords = problem({ source: 'guidelines', severity: 'info', code: 'check-evidence-state-fixed', requirement: 'EV.8', elements: sn1 });
    expect(wordProblem(byWords, 'en')).toBe('Solution Sn1 cites content that may change, with no fixed version or date: a candidate for EV.8.');
    expect(problemTip(byWords, 'en')).toBeNull();
  });

  it('words the glossary’s with the text it names, and how many terms share one', () => {
    const odd = problem({ source: 'glossary', code: 'AF-GLOS-001', elements: [element('a', null, null), element('b', null, null)], arguments: [text('ODD')] });
    expect(wordProblem(odd, 'en')).toBe('2 terms have the text “ODD”, so where it is used it could mean any of them.');
    const undefinedTerm = problem({ source: 'glossary', code: 'AF-GLOS-002', elements: [element('t', null, null)], arguments: [text('Hazard analysis')] });
    expect(wordProblem(undefinedTerm, 'ja')).toBe('用語「Hazard analysis」に定義がありません。');
    const acronym = problem({ source: 'glossary', code: 'AF-GLOS-003', elements: [element('G2', 'G2', 'goal')], arguments: [text('ECU')] });
    expect(wordProblem(acronym, 'en')).toBe('Goal G2 uses “ECU”, which the glossary does not define.');
  });

  it('words a pattern’s own checks (T3, TP8), with its tokens and what it lacks', () => {
    const token = (value: string) => ({ name: 'token', value: { type: 'text' as const, value } });
    const g1 = element('G1', 'G1', 'goal');
    const s1 = element('S1', 'S1', 'strategy');
    const undeclared = problem({ code: 'AF-GSN-027', arguments: [token('{item}')], elements: [g1] });
    expect(wordProblem(undeclared, 'en')).toBe('Goal G1 uses {item}, which no parameter declares.');
    expect(wordProblem({ ...undeclared, elements: [g1, s1] }, 'en')).toBe('Goal G1, Strategy S1 use {item}, which no parameter declares.');
    expect(wordProblem(undeclared, 'ja')).toBe('ゴール G1 が使う {item} を宣言するパラメータがありません。');
    const unused = problem({ code: 'AF-GSN-028', arguments: [token('{unused}')], elements: [element('term_unused', null, null)] });
    expect(wordProblem(unused, 'en')).toBe('No name, statement or label uses the parameter {unused}.');
    // Tokens with a space in them stay whole.
    const concrete = problem({ code: 'AF-GSN-029', arguments: [{ name: 'tokens', value: { type: 'text', value: '{item} {software Y}' } }], elements: [g1] });
    expect(wordProblem(concrete, 'en')).toBe('Goal G1 uses {item}, {software Y}, but is not marked uninstantiated.');
    expect(wordProblem(concrete, 'ja')).toBe('ゴール G1 は {item}、{software Y} を使っていますが、未具体化の印がありません。');
    expect(wordProblem(problem({ code: 'AF-GSN-030' }), 'en')).toBe('The pattern has no Goal at its top.');
    expect(wordProblem(problem({ code: 'AF-GSN-030', elements: [s1] }), 'en')).toBe('Strategy S1 is at the pattern’s top, where one Goal belongs.');
    expect(wordProblem(problem({ code: 'AF-GSN-030', elements: [g1, s1] }), 'en')).toBe('Several nodes are at the pattern’s top, where one Goal belongs: Goal G1, Strategy S1.');
    const topic = (code: string, value: string) => problem({ code, arguments: [{ name: 'topic', value: { type: 'text', value } }] });
    expect(wordProblem(topic('AF-GSN-031', 'version'), 'en')).toBe('The pattern has no version.');
    expect(wordProblem(topic('AF-GSN-031', 'identifier'), 'ja')).toBe('パターンに識別子がありません。');
    expect(wordProblem(topic('AF-GSN-032', 'consequences'), 'en')).toBe('The pattern’s description has no consequences.');
    expect(wordProblem(topic('AF-GSN-032', 'intent'), 'ja')).toBe('パターンの説明に意図がありません。');
    expect(problemTip(problem({ code: 'AF-GSN-029' }), 'en')).toMatch(/^GSN Table 1:3-2/);
  });

  it('words a token left in an instance (T5), with its tokens', () => {
    const g5 = element('g5', 'G5', 'goal');
    const left = problem({ code: 'AF-GSN-033', arguments: [{ name: 'tokens', value: { type: 'text', value: '{command} {list}' } }], elements: [g5] });
    expect(wordProblem(left, 'en')).toBe('Goal G5 still holds {command}, {list}, parameters of its pattern left unfilled.');
    const one = { ...left, arguments: [{ name: 'tokens', value: { type: 'text' as const, value: '{software Y}' } }] };
    expect(wordProblem(one, 'en')).toBe('Goal G5 still holds {software Y}, a parameter of its pattern left unfilled.');
    expect(wordProblem(left, 'ja')).toBe('ゴール G5 にパターンのパラメータ {command}、{list} が値を入れないまま残っています。');
    expect(problemTip(left, 'en')).toMatch(/^GSN 1:3\.1\.3/);
    expect(problemTip(left, 'ja')).toMatch(/^GSN 1:3\.1\.3/);
  });

  it('words a defeat no challenge targets (G7): a node, a line, a challenge of a line', () => {
    const line = [{ name: 'line', value: { type: 'text' as const, value: 'true' } }];
    const node = problem({ severity: 'warning', code: 'AF-GSN-034', requirement: 'GSN3-DIA-007', elements: [element('A1', 'A1', 'assumption')] });
    expect(wordProblem(node, 'en')).toBe('Assumption A1 is marked defeated, but no challenge targets it.');
    expect(wordProblem(node, 'ja')).toBe('前提 A1 は反駁済みですが、これを対象とする異議がありません。');
    const between = { ...node, arguments: line, elements: [element('G1', 'G1', 'goal'), element('C1', 'C1', 'context')] };
    expect(wordProblem(between, 'en')).toBe('The line from Goal G1 to Context C1 is marked defeated, but no challenge targets it.');
    const challenge = { ...node, arguments: line, elements: [element('CG3', 'CG3', 'goal')] };
    expect(wordProblem(challenge, 'en')).toBe('The challenge from Goal CG3 is marked defeated, but no challenge targets it.');
    expect(problemTip(node, 'en')).toMatch(/^GSN 1:6\.3\.7/);
    expect(problemTip(node, 'ja')).toMatch(/^GSN 1:6\.3\.7/);
  });

  it('words a line part of its own confidence argument (#954): the Claim, then the line', () => {
    const circular = problem({
      severity: 'warning',
      code: 'AF-GSN-035',
      requirement: 'GSN3-ACP-005',
      elements: [element('ACP5', 'ACP5', 'goal'), element('G3', 'G3', 'goal'), element('Sn2', 'Sn2', 'solution')],
    });
    expect(wordProblem(circular, 'en')).toBe('Goal ACP5 is the confidence argument of the line from Goal G3 to Solution Sn2, but holds that line in its own argument: the confidence is circular.');
    expect(wordProblem(circular, 'ja')).toBe('ゴール ACP5 は ゴール G3 から ソリューション Sn2 への線の確信論証ですが、自身の論証にその線を含んでいるため、確信が循環しています。');
    expect(problemTip(circular, 'en')).toMatch(/^GSN 1:5\.1\.1/);
    expect(problemTip(circular, 'ja')).toMatch(/^GSN 1:5\.1\.1/);
  });

  it('words a counter goal with nothing under it (AF-GSN-037, #1329)', () => {
    const cg1 = problem({ severity: 'info', code: 'AF-GSN-037', requirement: 'GSN3-DIA-001', elements: [element('CG1', 'CG1', 'goal')] });
    expect(wordProblem(cg1, 'en')).toBe('Goal CG1 is a counter goal with no argument or evidence under it, and is not marked undeveloped.');
    expect(wordProblem(cg1, 'ja')).toBe('ゴール CG1 は反論ゴールですが、その下に論証も証拠もなく、未展開の印もありません。');
    expect(problemTip(cg1, 'en')).toMatch(/^GSN 1:6\.3\.8/);
    expect(problemTip(cg1, 'ja')).toMatch(/^GSN 1:6\.3\.8/);
  });
});

describe('the texts with no language (AF-LANG-001, #1307)', () => {
  const untagged = problem({ source: 'read', severity: 'info', code: 'AF-LANG-001', requirement: null, repairs: [{ kind: 'tagUntagged' }] });
  it('says the case has texts with no language, read as English, in either language', () => {
    expect(wordProblem(untagged, 'en')).toBe('The case has texts with no language, so they are treated as English.');
    expect(wordProblem(untagged, 'ja')).toBe('ケースに言語のないテキストがあるため、英語として扱っています。');
    expect(problemMeta(untagged, 'en')).toBe('AF-LANG-001');
    expect(problemTip(untagged, 'en')).toContain('not changed');
  });
});
