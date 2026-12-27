import { describe, expect, it } from 'vitest';
import type { PatternForm } from '../core/Core';
import { answerKey, chosenCount, askOf, askedBalls, askedChoices, askedQuestions, carriedOver, emptyAnswers, filled, allMissing, firstMissing, listEdited, missingPerLine, pathTo, readList, scopeValues, selectionCarriedOver, tokensOf, type ListDeletion, type PatternAnswers } from './patternUse';

// The form of testdata/sacm/pattern-use.sacm.xmi, as the core gives it.
const form: PatternForm = {
  name: 'Argument over each command',
  identifier: 'argument-over-each-command',
  version: '1.1',
  intent: null,
  applicability: null,
  consequences: null,
  top: 'G1',
  topStatement: 'Every command checks its arguments.',
  nameLanguage: null,
  intentLanguage: null,
  applicabilityLanguage: null,
  consequencesLanguage: null,
  topStatementLanguage: null,
  parameters: [{ token: '{list}', definition: "Where the shell's commands are listed.", definitionLanguage: null }],
  balls: [
    {
      element: 'A1',
      identifier: 'A1',
      kind: 'optional',
      statement: 'No other way.',
      statementLanguage: null,
      label: null,
      labelLanguage: null,
      parameters: [],
      within: null,
      alternative: null,
      choice: null,
    },
    {
      element: 'G2',
      identifier: 'G2',
      kind: 'many',
      statement: '{command} checks its arguments.',
      statementLanguage: null,
      label: 'one per command (99)',
      labelLanguage: null,
      parameters: [{ token: '{command}', definition: null, definitionLanguage: null }],
      within: null,
      alternative: null,
      choice: null,
    },
  ],
  choices: [],
};

describe('a solid ball’s list (TP11)', () => {
  it('is one instance a line, blank lines left out, values trimmed', () => {
    expect(readList('open_case\n\n  save_case \r\n', ['{command}'])).toEqual({
      kind: 'rows',
      rows: [[{ token: '{command}', value: 'open_case' }], [{ token: '{command}', value: 'save_case' }]],
      keys: ['1:open_case', '1:save_case'],
      labels: ['open_case', 'save_case'],
    });
  });

  it('keeps a tab inside a value when there is one column', () => {
    expect(readList('a\tb', ['{c}'])).toEqual({
      kind: 'rows',
      rows: [[{ token: '{c}', value: 'a\tb' }]],
      keys: ['1:a\tb'],
      labels: ['a\tb'],
    });
  });

  it('splits columns at tabs, as a spreadsheet pastes, and names the first line that does not fit', () => {
    expect(readList('open\tread\nsave\twrite', ['{c}', '{f}'])).toEqual({
      kind: 'rows',
      rows: [
        [
          { token: '{c}', value: 'open' },
          { token: '{f}', value: 'read' },
        ],
        [
          { token: '{c}', value: 'save' },
          { token: '{f}', value: 'write' },
        ],
      ],
      keys: ['1:open\tread', '1:save\twrite'],
      labels: ['open, read', 'save, write'],
    });
    expect(readList('open\tread\n\nsave', ['{c}', '{f}'])).toEqual({
      kind: 'bad',
      line: 3,
    });
    expect(readList('open\t \n', ['{c}', '{f}'])).toEqual({
      kind: 'bad',
      line: 1,
    });
    expect(readList('a\tb\tc', ['{c}', '{f}'])).toEqual({
      kind: 'bad',
      line: 1,
    });
  });

  it('reads 99 pasted lines as 99 instances', () => {
    const lines = Array.from({ length: 99 }, (_, n) => `command_${n + 1}`).join('\n');
    const read = readList(lines, ['{command}']);
    expect(read.kind === 'rows' && read.rows.length).toBe(99);
  });
});

describe('what is still to be answered', () => {
  it('goes in the dialog’s order, and a hollow ball has no answer by default', () => {
    const answers = emptyAnswers(form);
    expect(answers.hollow).toEqual({ A1: '' });
    expect(answers.takeStatement).toBe(false);
    expect(firstMissing(form, answers)).toEqual({
      kind: 'value',
      token: '{list}',
    });
    answers.values['{list}'] = '  ';
    expect(firstMissing(form, answers)).toEqual({
      kind: 'value',
      token: '{list}',
    });
    answers.values['{list}'] = 'the table';
    expect(firstMissing(form, answers)).toEqual({
      kind: 'hollow',
      identifier: 'A1',
      choice: null,
      instance: [],
      outers: [],
      scope: [],
    });
    answers.hollow.A1 = 'leave';
    expect(firstMissing(form, answers)).toEqual({
      kind: 'list',
      identifier: 'G2',
      choice: null,
      instance: [],
      outers: [],
      scope: [],
    });
    answers.lists.G2 = 'open_case';
    expect(firstMissing(form, answers)).toBeNull();
  });
});

describe('the use asked', () => {
  it('is null while an answer is missing', () => {
    expect(askOf(form, emptyAnswers(form), 'g1')).toBeNull();
  });

  it('carries every answer, and a new Goal takes the pattern’s statement', () => {
    const answers = emptyAnswers(form);
    answers.values['{list}'] = ' the table ';
    answers.hollow.A1 = 'include';
    answers.lists.G2 = 'open_case\nsave_case';
    expect(askOf(form, answers, 'g1')).toEqual({
      goal: 'g1',
      values: [{ token: '{list}', value: 'the table' }],
      balls: [
        { ball: 'optional', element: 'A1', within: [], included: true },
        {
          ball: 'many',
          element: 'G2',
          within: [],
          instances: [[{ token: '{command}', value: 'open_case' }], [{ token: '{command}', value: 'save_case' }]],
        },
      ],
      choices: [],
      takeStatement: false,
      instantiate: false,
    });
    expect(askOf(form, answers, null)?.takeStatement).toBe(true);
  });
});

// The form of testdata/sacm/pattern-file.sacm.xmi, the 99-command pattern
// with balls under its solid ball (T7), as the core gives it.
const nested: PatternForm = {
  ...form,
  version: '1.0',
  parameters: [],
  balls: [
    { element: 'G2', identifier: 'G2', kind: 'many', statement: '{command} checks.', statementLanguage: null, label: 'one per command (99)', labelLanguage: null, parameters: [{ token: '{command}', definition: null, definitionLanguage: null }], within: null, alternative: null, choice: null },
    { element: 'C2', identifier: 'C2', kind: 'many', statement: 'Threats to {command}.', statementLanguage: null, label: 'one per threat', labelLanguage: null, parameters: [], within: 'G2', alternative: null, choice: null },
    { element: 'Sn1', identifier: 'Sn1', kind: 'many', statement: 'Tests of {command}.', statementLanguage: null, label: null, labelLanguage: null, parameters: [], within: 'G2', alternative: null, choice: null },
    { element: 'G4', identifier: 'G4', kind: 'optional', statement: '{command} keeps to its folder.', statementLanguage: null, label: null, labelLanguage: null, parameters: [], within: 'G2', alternative: null, choice: null },
  ],
};

describe('a ball under a ball (T7)', () => {
  it('is asked once per line of the outer list, after it, in the dialog’s order', () => {
    const answers = emptyAnswers(nested);
    expect(answers.lists).toEqual({ G2: '' });
    expect(answers.hollow).toEqual({});
    expect(firstMissing(nested, answers)).toEqual({ kind: 'list', identifier: 'G2', choice: null, instance: [], outers: [], scope: [] });
    answers.lists.G2 = 'open_case\nsave_case';
    expect(askedBalls(nested, answers).map((asked) => [asked.ball.element, asked.within, asked.instance])).toEqual([
      ['G2', [], []],
      ['C2', [0], ['open_case']],
      ['Sn1', [0], ['open_case']],
      ['G4', [0], ['open_case']],
      ['C2', [1], ['save_case']],
      ['Sn1', [1], ['save_case']],
      ['G4', [1], ['save_case']],
    ]);
    expect(firstMissing(nested, answers)).toEqual({ kind: 'list', identifier: 'C2', choice: null, instance: ['open_case'], outers: ['G2'], scope: ['1:open_case'] });
    answers.lists[answerKey('C2', ['1:open_case'])] = 'path traversal\nforged id';
    answers.lists[answerKey('Sn1', ['1:open_case'])] = 'refusal tests';
    answers.hollow[answerKey('G4', ['1:open_case'])] = 'include';
    expect(firstMissing(nested, answers)).toEqual({ kind: 'list', identifier: 'C2', choice: null, instance: ['save_case'], outers: ['G2'], scope: ['1:save_case'] });
    answers.lists[answerKey('C2', ['1:save_case'])] = 'overwrite';
    answers.lists[answerKey('Sn1', ['1:save_case'])] = 'a\nb\nc';
    expect(firstMissing(nested, answers)).toEqual({ kind: 'hollow', identifier: 'G4', choice: null, instance: ['save_case'], outers: ['G2'], scope: ['1:save_case'] });
    answers.hollow[answerKey('G4', ['1:save_case'])] = 'leave';
    expect(firstMissing(nested, answers)).toBeNull();
    expect(askOf(nested, answers, 'g1')?.balls).toEqual([
      { ball: 'many', element: 'G2', within: [], instances: [[{ token: '{command}', value: 'open_case' }], [{ token: '{command}', value: 'save_case' }]] },
      { ball: 'many', element: 'C2', within: [0], instances: [[], []] },
      { ball: 'many', element: 'Sn1', within: [0], instances: [[]] },
      { ball: 'optional', element: 'G4', within: [0], included: true },
      { ball: 'many', element: 'C2', within: [1], instances: [[]] },
      { ball: 'many', element: 'Sn1', within: [1], instances: [[], [], []] },
      { ball: 'optional', element: 'G4', within: [1], included: false },
    ]);
  });

  it('keeps each instance’s answers with its line when lines move, and asks a new line afresh', () => {
    const answers = emptyAnswers(nested);
    answers.lists.G2 = 'open_case\nsave_case';
    answers.lists[answerKey('C2', ['1:save_case'])] = 'overwrite';
    // A line added above: save_case is now the third, and keeps its threat.
    answers.lists.G2 = 'new_case\nopen_case\nsave_case';
    const asked = askedBalls(nested, answers).filter((each) => each.ball.element === 'C2');
    expect(asked.map((each) => [each.within, answers.lists[each.key] ?? ''])).toEqual([
      [[0], ''],
      [[1], ''],
      [[2], 'overwrite'],
    ]);
  });

  it('tells the same line twice apart, and asks nothing inside a list with a bad line', () => {
    const answers = emptyAnswers(nested);
    answers.lists.G2 = 'open_case\nopen_case';
    const keys = askedBalls(nested, answers)
      .filter((each) => each.ball.element === 'C2')
      .map((each) => each.key);
    expect(new Set(keys).size).toBe(2);
    // Each section and Apply's reason say which of the two.
    expect(askedBalls(nested, answers).filter((each) => each.ball.element === 'C2').map((each) => each.instance)).toEqual([['open_case'], ['open_case (2)']]);
    expect(firstMissing(nested, { ...answers, lists: { ...answers.lists, [keys[0]!]: 'x', [answerKey('Sn1', ['1:open_case'])]: 'y' }, hollow: { [answerKey('G4', ['1:open_case'])]: 'leave' } })).toEqual({
      kind: 'list',
      identifier: 'C2',
      choice: null,
      instance: ['open_case (2)'],
      outers: ['G2'],
      scope: ['2:open_case'],
    });
    const twoColumns: PatternForm = { ...nested, balls: [{ ...nested.balls[0]!, parameters: [{ token: '{a}', definition: null, definitionLanguage: null }, { token: '{b}', definition: null, definitionLanguage: null }] }, ...nested.balls.slice(1)] };
    const bad = emptyAnswers(twoColumns);
    bad.lists.G2 = 'one';
    expect(askedBalls(twoColumns, bad).map((each) => each.ball.element)).toEqual(['G2']);
    expect(firstMissing(twoColumns, bad)).toEqual({ kind: 'line', identifier: 'G2', choice: null, line: 1, instance: [], outers: [], scope: [] });
  });

  it('gives no two scopes one key, a line holding what a key joins with included', () => {
    // Three levels: a ball under C2 under G2.
    const deep = (scope: string[]) => answerKey('X', scope);
    expect(deep(['2:a', '1:2'])).not.toBe(deep(['1:a', '2:2']));
    expect(deep(['1:a,b'])).not.toBe(deep(['1:a', 'b']));
  });

  it('carries an instance’s answers over when its line’s text alone changes', () => {
    const answers = emptyAnswers(nested);
    answers.lists.G2 = 'opn_case\nsave_case';
    answers.lists[answerKey('C2', ['1:opn_case'])] = 'path traversal';
    answers.hollow[answerKey('G4', ['1:opn_case'])] = 'include';
    answers.lists[answerKey('C2', ['1:save_case'])] = 'overwrite';
    const g2 = nested.balls[0]!;
    // The typo mended: open_case keeps what opn_case had.
    const mended = carriedOver(nested, { ...answers, lists: { ...answers.lists, G2: 'open_case\nsave_case' } }, g2, [], 'opn_case\nsave_case', 'open_case\nsave_case');
    expect(mended.lists[answerKey('C2', ['1:open_case'])]).toBe('path traversal');
    expect(mended.hollow[answerKey('G4', ['1:open_case'])]).toBe('include');
    expect(mended.lists[answerKey('C2', ['1:opn_case'])]).toBeUndefined();
    expect(mended.lists[answerKey('C2', ['1:save_case'])]).toBe('overwrite');
    // Two lines swapped: each keeps its own, by its text.
    const swapped = carriedOver(nested, answers, g2, [], 'opn_case\nsave_case', 'save_case\nopn_case');
    expect(swapped).toBe(answers);
    // A line added: nothing moves.
    expect(carriedOver(nested, answers, g2, [], 'opn_case\nsave_case', 'new\nopn_case\nsave_case')).toBe(answers);
  });
});

// The form of testdata/sacm/pattern-choice-nested.sacm.xmi (T9): Ch1, "1 of
// 2", under G2's solid ball; Ch2, labelled with a parameter, inside Ch1's
// alternative G4.
const choices: PatternForm = {
  ...form,
  version: '1.0',
  parameters: [{ token: '{system}', definition: null, definitionLanguage: null }],
  balls: [{ element: 'G2', identifier: 'G2', kind: 'many', statement: '{hazard} is managed.', statementLanguage: null, label: 'one per hazard', labelLanguage: null, parameters: [{ token: '{hazard}', definition: null, definitionLanguage: null }], within: null, alternative: null, choice: null }],
  choices: [
    {
      element: 'Ch1',
      goal: 'G2',
      label: '1 of 2',
      labelLanguage: null,
      bound: 1,
      alternatives: [
        { element: 'G3', identifier: 'G3', statement: '{hazard} is eliminated.', statementLanguage: null },
        { element: 'G4', identifier: 'G4', statement: '{hazard} is mitigated.', statementLanguage: null },
      ],
      within: 'G2',
      alternative: null,
    },
    {
      element: 'Ch2',
      goal: 'G4',
      label: '{k} of 3',
      labelLanguage: null,
      bound: null,
      alternatives: [
        { element: 'G5', identifier: 'G5', statement: 'Testing.', statementLanguage: null },
        { element: 'G6', identifier: 'G6', statement: 'Analysis.', statementLanguage: null },
        { element: 'G7', identifier: 'G7', statement: 'Field experience.', statementLanguage: null },
      ],
      within: 'Ch1',
      alternative: 'G4',
    },
  ],
};

describe('a choice (T9)', () => {
  it('asks exactly m of a label “m of n”, per outer instance, and what an alternative holds only where it is chosen', () => {
    const answers = emptyAnswers(choices);
    expect(answers.chosen).toEqual({});
    answers.values['{system}'] = 'the brake';
    answers.lists.G2 = ['overheating', 'lock-up'].join('\n');
    expect(askedChoices(choices, answers).map((asked) => [asked.choice.element, asked.within, asked.instance])).toEqual([
      ['Ch1', [0], ['overheating']],
      ['Ch1', [1], ['lock-up']],
    ]);
    expect(firstMissing(choices, answers)).toEqual({ kind: 'choice', identifier: 'G2', bound: 1, total: 2, instance: ['overheating'], outers: ['G2'], scope: ['1:overheating'] });
    answers.chosen[answerKey('Ch1', ['1:overheating'])] = ['G3', 'G4'];
    expect(firstMissing(choices, answers)).toEqual({ kind: 'choice', identifier: 'G2', bound: 1, total: 2, instance: ['overheating'], outers: ['G2'], scope: ['1:overheating'] });
    answers.chosen[answerKey('Ch1', ['1:overheating'])] = ['G3'];
    answers.chosen[answerKey('Ch1', ['1:lock-up'])] = ['G4'];
    // G4 chosen for lock-up: Ch2 is asked there, one at least.
    expect(firstMissing(choices, answers)).toEqual({ kind: 'choice', identifier: 'G4', bound: null, total: 3, instance: ['lock-up'], outers: ['G2'], scope: ['1:lock-up'] });
    // Ticked in another order, sent in the pattern's.
    answers.chosen[answerKey('Ch2', ['1:lock-up'])] = ['G7', 'G5'];
    expect(firstMissing(choices, answers)).toBeNull();
    expect(askOf(choices, answers, 'g1')?.choices).toEqual([
      { element: 'Ch1', within: [0], chosen: ['G3'] },
      { element: 'Ch1', within: [1], chosen: ['G4'] },
      { element: 'Ch2', within: [1], chosen: ['G5', 'G7'] },
    ]);
    // G3 chosen for lock-up instead: Ch2 is no longer asked or sent.
    answers.chosen[answerKey('Ch1', ['1:lock-up'])] = ['G3'];
    expect(askOf(choices, answers, 'g1')?.choices.map((each) => each.element)).toEqual(['Ch1', 'Ch1']);
  });

  it('does not count an alternative chosen and then left out (#1770)', () => {
    const [first] = choices.choices;
    const [ball] = choices.balls;
    if (!first || !ball) throw new Error('setup');
    const form: PatternForm = {
      ...choices,
      balls: [...choices.balls, { ...ball, element: 'G3', kind: 'optional', parameters: [], within: 'Ch1', alternative: 'G3' }],
    };
    const answers = emptyAnswers(form);
    answers.values['{system}'] = 'the brake';
    answers.lists.G2 = 'overheating';
    const scope = ['1:overheating'];
    answers.chosen[answerKey('Ch1', scope)] = ['G3'];
    // Not answered yet: it still counts, and its own answer is what is missing.
    expect(firstMissing(form, answers)?.kind).toBe('hollow');
    answers.hollow[answerKey('G3', scope)] = 'include';
    expect(firstMissing(form, answers)).toBeNull();
    answers.hollow[answerKey('G3', scope)] = 'leave';
    expect(chosenCount(form, first, answers, scope)).toBe(0);
    expect(firstMissing(form, answers)?.kind).toBe('choice');
    expect(askOf(form, answers, 'g1')).toBeNull();
  });

  it('carries a choice’s answer over when its line’s text alone changes', () => {
    const answers = emptyAnswers(choices);
    answers.lists.G2 = 'overheting';
    answers.chosen[answerKey('Ch1', ['1:overheting'])] = ['G4'];
    answers.chosen[answerKey('Ch2', ['1:overheting'])] = ['G6'];
    const mended = carriedOver(choices, { ...answers, lists: { G2: 'overheating' } }, choices.balls[0]!, [], 'overheting', 'overheating');
    expect(mended.chosen[answerKey('Ch1', ['1:overheating'])]).toEqual(['G4']);
    expect(mended.chosen[answerKey('Ch2', ['1:overheating'])]).toEqual(['G6']);
  });

  it('carries it over onto a line where everything chosen was cleared', () => {
    const answers = emptyAnswers(choices);
    answers.lists.G2 = 'overheting';
    answers.chosen[answerKey('Ch1', ['1:overheating'])] = [];
    answers.chosen[answerKey('Ch1', ['1:overheting'])] = ['G4'];
    const mended = carriedOver(choices, { ...answers, lists: { G2: 'overheating' } }, choices.balls[0]!, [], 'overheting', 'overheating');
    expect(mended.chosen[answerKey('Ch1', ['1:overheating'])]).toEqual(['G4']);
  });
});

// The form of testdata/sacm/pattern-choice-ball.sacm.xmi (G5-Q1, decided 13
// December 2026): a solid ball on the line into G1's choice, "1 of 2", the
// ball's element the choice's, named by G1; the choice inside it.
const ballBeforeChoice: PatternForm = {
  ...form,
  version: '1.0',
  parameters: [{ token: '{system}', definition: null, definitionLanguage: null }],
  balls: [{ element: 'Ch1', identifier: '', kind: 'many', statement: '1 of 2', statementLanguage: null, label: 'one per hazard', labelLanguage: null, parameters: [{ token: '{hazard}', definition: null, definitionLanguage: null }], within: null, alternative: null, choice: 'G1' }],
  choices: [
    {
      element: 'Ch1',
      goal: 'G1',
      label: '1 of 2',
      labelLanguage: null,
      bound: 1,
      alternatives: [
        { element: 'G2', identifier: 'G2', statement: '{hazard} is eliminated by design.', statementLanguage: null },
        { element: 'G3', identifier: 'G3', statement: '{hazard} is mitigated by a safety function.', statementLanguage: null },
      ],
      within: 'Ch1',
      alternative: null,
    },
  ],
};

describe('a ball before a choice (G5-Q1)', () => {
  it('asks the ball first, then the choice once per instance, and sends both', () => {
    const answers = emptyAnswers(ballBeforeChoice);
    expect(answers.lists).toEqual({ Ch1: '' });
    // The choice is inside the ball: not asked until its instances are listed.
    expect(answers.chosen).toEqual({});
    answers.values['{system}'] = 'the brake';
    expect(firstMissing(ballBeforeChoice, answers)).toEqual({ kind: 'list', identifier: '', choice: 'G1', instance: [], outers: [], scope: [] });
    answers.lists.Ch1 = ['overheating', 'lock-up'].join('\n');
    expect(askedQuestions(ballBeforeChoice, answers).map((question) => [question.kind, question.asked.within])).toEqual([
      ['ball', []],
      ['choice', [0]],
      ['choice', [1]],
    ]);
    expect(firstMissing(ballBeforeChoice, answers)).toEqual({ kind: 'choice', identifier: 'G1', bound: 1, total: 2, instance: ['overheating'], outers: ['Ch1'], scope: ['1:overheating'] });
    answers.chosen[answerKey('Ch1', ['1:overheating'])] = ['G2'];
    answers.chosen[answerKey('Ch1', ['1:lock-up'])] = ['G3'];
    expect(firstMissing(ballBeforeChoice, answers)).toBeNull();
    const ask = askOf(ballBeforeChoice, answers, 'g1');
    expect(ask?.balls).toEqual([
      {
        ball: 'many',
        element: 'Ch1',
        within: [],
        instances: [[{ token: '{hazard}', value: 'overheating' }], [{ token: '{hazard}', value: 'lock-up' }]],
      },
    ]);
    expect(ask?.choices).toEqual([
      { element: 'Ch1', within: [0], chosen: ['G2'] },
      { element: 'Ch1', within: [1], chosen: ['G3'] },
    ]);
  });

  it('keeps each instance’s alternatives when its line’s text alone changes', () => {
    const answers = emptyAnswers(ballBeforeChoice);
    answers.lists.Ch1 = 'overheting';
    answers.chosen[answerKey('Ch1', ['1:overheting'])] = ['G3'];
    const mended = carriedOver(ballBeforeChoice, { ...answers, lists: { Ch1: 'overheating' } }, ballBeforeChoice.balls[0]!, [], 'overheting', 'overheating');
    expect(mended.chosen[answerKey('Ch1', ['1:overheating'])]).toEqual(['G3']);
  });
});

// #1192: an alternative is shown as its instance would build it, the
// columns of the lines around it read back from the keys of their lines.
describe('the values of an instance', () => {
  it('reads each solid ball’s columns around a choice from its scope, through an alternative too', () => {
    const answers = emptyAnswers(choices);
    answers.lists.G2 = ['overheating', 'lock-up', 'overheating'].join('\n');
    const [, , again] = askedChoices(choices, answers);
    expect(again?.scope).toEqual(['2:overheating']);
    expect(scopeValues(choices, 'G2', null, ['2:overheating'])).toEqual({ '{hazard}': 'overheating' });
    // Ch2, inside G4's branch of Ch1, inside G2.
    const ch2 = choices.choices[1]!;
    expect(scopeValues(choices, ch2.within, ch2.alternative, ['1:lock-up'])).toEqual({ '{hazard}': 'lock-up' });
    // Nothing around a choice at the top.
    expect(scopeValues(choices, null, null, [])).toEqual({});
  });

  it('reads the ball on the line into a choice, whose element is the choice’s', () => {
    const choice = ballBeforeChoice.choices[0]!;
    const values = scopeValues(ballBeforeChoice, choice.within, choice.alternative, ['1:overheating']);
    expect(values).toEqual({ '{hazard}': 'overheating' });
    expect(filled(choice.alternatives[0]!.statement!, values)).toBe('overheating is eliminated by design.');
  });

  it('splits a line of several columns at its tabs, an inner ball’s value first', () => {
    const twoDeep: PatternForm = {
      ...form,
      balls: [
        { ...form.balls[1]!, parameters: [{ token: '{command}', definition: null, definitionLanguage: null }, { token: '{shell}', definition: null, definitionLanguage: null }] },
        { element: 'C2', identifier: 'C2', kind: 'many', statement: null, statementLanguage: null, label: null, labelLanguage: null, parameters: [{ token: '{shell}', definition: null, definitionLanguage: null }], within: 'G2', alternative: null, choice: null },
        { element: 'A2', identifier: 'A2', kind: 'optional', statement: null, statementLanguage: null, label: null, labelLanguage: null, parameters: [], within: 'C2', alternative: null, choice: null },
      ],
    };
    // Inside hollow A2, inside C2's line "zsh", inside G2's line "open_case<tab>bash".
    expect(scopeValues(twoDeep, 'A2', null, ['1:open_case\tbash', '1:zsh'])).toEqual({ '{command}': 'open_case', '{shell}': 'zsh' });
  });
});

describe('a statement filled in as the user types', () => {
  it('replaces the tokens given a value, once, as the core reads tokens', () => {
    expect(tokensOf('{a} and {b c} {} { } {{x}} {y').map((found) => found.token)).toEqual(['{a}', '{b c}', '{x}']);
    // No token holds a line break.
    expect(tokensOf('{a\nb} {c\r} {d}').map((found) => found.token)).toEqual(['{d}']);
    expect(filled('{a} lists {b}, and {a} again', { '{a}': 'T', '{b}': '' })).toBe('T lists {b}, and T again');
    expect(filled('{a}', { '{a}': '{b}', '{b}': 'x' })).toBe('{b}');
  });
});

// #894: a long outer list is answered master–detail, each line with how much
// is still to answer inside it, and the first answer missing leads to its line.
describe('what is missing per outer instance (#894)', () => {
  // G5, a second solid ball beside G2 with a ball of its own inside: the
  // same line in both lists is two instances, counted apart. A3, a hollow
  // ball under C2's lines, under G2's: three levels.
  const siblings: PatternForm = {
    ...nested,
    balls: [
      ...nested.balls,
      { element: 'G5', identifier: 'G5', kind: 'many', statement: '{other} holds.', statementLanguage: null, label: null, labelLanguage: null, parameters: [{ token: '{other}', definition: null, definitionLanguage: null }], within: null, alternative: null, choice: null },
      { element: 'Sn5', identifier: 'Sn5', kind: 'many', statement: 'Tests of {other}.', statementLanguage: null, label: null, labelLanguage: null, parameters: [], within: 'G5', alternative: null, choice: null },
      { element: 'A3', identifier: 'A3', kind: 'optional', statement: 'Mitigated.', statementLanguage: null, label: null, labelLanguage: null, parameters: [], within: 'C2', alternative: null, choice: null },
    ],
  };

  it('names each missing answer’s outer balls and rows, outermost first', () => {
    const answers = emptyAnswers(siblings);
    answers.lists.G2 = 'open_case\nsave_case';
    answers.lists[answerKey('C2', ['1:open_case'])] = 'path traversal';
    const missing = allMissing(siblings, answers);
    expect(missing.map((each) => (each.kind === 'value' ? [] : [each.kind, each.identifier, each.outers, each.scope]))).toEqual([
      ['hollow', 'A3', ['G2', 'C2'], ['1:open_case', '1:path traversal']],
      ['list', 'Sn1', ['G2'], ['1:open_case']],
      ['hollow', 'G4', ['G2'], ['1:open_case']],
      ['list', 'C2', ['G2'], ['1:save_case']],
      ['list', 'Sn1', ['G2'], ['1:save_case']],
      ['hollow', 'G4', ['G2'], ['1:save_case']],
      ['list', 'G5', [], []],
    ]);
    expect(firstMissing(siblings, answers)).toEqual(missing[0]);
  });

  it('counts what is missing inside each line of one list, at any depth below it', () => {
    const answers = emptyAnswers(siblings);
    answers.lists.G2 = 'open_case\nsave_case';
    answers.lists.G5 = 'open_case';
    answers.lists[answerKey('C2', ['1:open_case'])] = 'path traversal\nforged id';
    const missing = allMissing(siblings, answers);
    // open_case under G2: two A3, Sn1 and G4; save_case: C2, Sn1 and G4.
    expect(missingPerLine(missing, 'G2', [])).toEqual(new Map([['1:open_case', 4], ['1:save_case', 3]]));
    // The same line under G5 is another instance: its Sn5 alone.
    expect(missingPerLine(missing, 'G5', [])).toEqual(new Map([['1:open_case', 1]]));
    // One level down: each threat of open_case, its A3; save_case has no threats yet.
    expect(missingPerLine(missing, 'C2', ['1:open_case'])).toEqual(new Map([['1:path traversal', 1], ['1:forged id', 1]]));
    expect(missingPerLine(missing, 'C2', ['1:save_case'])).toEqual(new Map());
    answers.hollow[answerKey('A3', ['1:open_case', '1:path traversal'])] = 'leave';
    expect(missingPerLine(allMissing(siblings, answers), 'C2', ['1:open_case'])).toEqual(new Map([['1:forged id', 1]]));
    expect(missingPerLine(allMissing(siblings, answers), 'G2', []).get('1:open_case')).toBe(3);
    // The first `most` alone, as firstMissing asks.
    expect(allMissing(siblings, answers, 2)).toEqual(allMissing(siblings, answers).slice(0, 2));
  });

  it('keeps a line selected when its text alone changes, in its list and in the lists inside it', () => {
    const g2 = siblings.balls[0]!;
    const selected = {
      G2: { line: '1:open_case', row: 0 },
      [answerKey('C2', ['1:open_case'])]: { line: '1:forged id', row: 1 },
      [answerKey('C2', ['1:save_case'])]: { line: '1:overwrite', row: 0 },
    };
    expect(selectionCarriedOver(siblings, selected, g2, [], 'open_case\nsave_case', 'open_cases\nsave_case')).toEqual({
      G2: { line: '1:open_cases', row: 0 },
      [answerKey('C2', ['1:open_cases'])]: { line: '1:forged id', row: 1 },
      [answerKey('C2', ['1:save_case'])]: { line: '1:overwrite', row: 0 },
    });
    // A line added: nothing renamed, the selection follows its key.
    expect(selectionCarriedOver(siblings, selected, g2, [], 'open_case\nsave_case', 'new_case\nopen_case\nsave_case')).toBe(selected);
  });

  it('leads to the first missing answer through each list’s row on the way', () => {
    const answers = emptyAnswers(siblings);
    answers.lists.G2 = 'open_case\nsave_case';
    answers.lists[answerKey('C2', ['1:open_case'])] = 'path traversal';
    const first = firstMissing(siblings, answers)!;
    expect(pathTo(first)).toEqual([
      { list: 'G2', line: '1:open_case' },
      { list: answerKey('C2', ['1:open_case']), line: '1:path traversal' },
    ]);
    expect(pathTo({ kind: 'value', token: '{list}' })).toEqual([]);
    expect(pathTo(allMissing(siblings, answers).at(-1)!)).toEqual([]);
  });
});

describe('lines with the same text (#1770)', () => {
  const g2 = nested.balls[0]!;
  const at = (key: string) => answerKey('C2', [key]);
  /** The list changed as the field reports it: the answers of its C2, line by line. */
  const after = (before: string, given: Record<string, string>, text: string, caret?: number) => {
    const answers = emptyAnswers(nested);
    Object.assign(answers.lists, given);
    const changed = carriedOver(nested, { ...answers, lists: { ...answers.lists, G2: text } }, g2, [], before, text, caret);
    return { changed, lines: askedBalls(nested, changed).filter((each) => each.ball.element === 'C2').map((each) => changed.lists[each.key] ?? '') };
  };
  const twice = { [at('1:open')]: 'first', [at('2:open')]: 'second' };

  it('keep their own answers when the first of them is removed', () => {
    expect(after('open\nopen', twice, 'open', 0).lines).toEqual(['second']);
    // And when the second is.
    expect(after('open\nopen', twice, 'open', 4).lines).toEqual(['first']);
    // Without the caret, what stands around them tells.
    expect(after('open\nsave\nopen', twice, 'save\nopen').lines).toEqual(['', 'second']);
  });

  it('keep them while the first is deleted a letter at a time', () => {
    let { changed } = after('open\nopen', twice, 'ope\nopen', 3);
    const types = (before: string, text: string, caret: number) => {
      changed = carriedOver(nested, { ...changed, lists: { ...changed.lists, G2: text } }, g2, [], before, text, caret);
    };
    types('ope\nopen', 'op\nopen', 2);
    types('op\nopen', 'o\nopen', 1);
    types('o\nopen', '\nopen', 0);
    types('\nopen', 'open', 0);
    expect(changed.lists[at('1:open')]).toBe('second');
  });

  /** The list edited as the field reports it, one key at a time: each edit the text and the caret after it. */
  const typed = (before: string, given: Record<string, string>, edits: [string, number][]) => {
    const empty = emptyAnswers(nested);
    let now: { answers: PatternAnswers; selected: Record<string, { line: string }> } = { answers: { ...empty, lists: { ...empty.lists, ...given, G2: before } }, selected: {} };
    let last: ListDeletion<{ line: string }> | null = null;
    for (const [text, caret] of edits) {
      const edited: ReturnType<typeof listEdited<{ line: string }>> = listEdited(nested, now, g2, [], text, caret, last);
      now = { answers: edited.answers, selected: edited.selected };
      last = edited.deletion;
    }
    return askedBalls(nested, now.answers).filter((each) => each.ball.element === 'C2').map((each) => now.answers.lists[each.key] ?? '');
  };
  const back: [string, number][] = [['openopen', 4], ['opeopen', 3], ['opopen', 2], ['oopen', 1], ['open', 0]];

  it('keep them when the first is taken off from the start of the second', () => {
    expect(typed('open\nopen', twice, back)).toEqual(['second']);
    // From the end of the first, its break and then the second.
    expect(typed('open\nopen', twice, [['openopen', 4], ['openpen', 4], ['openen', 4], ['openn', 4], ['open', 4]])).toEqual(['first']);
    // The break put back.
    expect(typed('open\nopen', twice, [['openopen', 4], ['open\nopen', 5]])).toEqual(['first', 'second']);
    // With a third after them.
    const third = { ...twice, [at('3:open')]: 'third' };
    expect(typed('open\nopen\nopen', third, back.map(([text, caret]) => [`${text}\nopen`, caret]))).toEqual(['second', 'third']);
  });

  it('keep an answer given between two deletions', () => {
    const empty = emptyAnswers(nested);
    const start = { answers: { ...empty, lists: { ...empty.lists, ...twice, G2: 'open\nopen' } }, selected: {} };
    const { deletion, ...made } = listEdited(nested, start, g2, [], 'open\nope', 8, null);
    const answered = { ...made, answers: { ...made.answers, lists: { ...made.answers.lists, [at('1:open')]: 'changed' } } };
    const { answers } = listEdited(nested, answered, g2, [], 'open\nop', 7, deletion);
    expect(answers.lists[at('1:open')]).toBe('changed');
  });

  it('keep them when another is put before them, which is asked afresh', () => {
    expect(after('open', { [at('1:open')]: 'first' }, 'open\nopen', 5).lines).toEqual(['', 'first']);
    expect(after('open', { [at('1:open')]: 'first' }, 'open\nopen', 9).lines).toEqual(['first', '']);
  });

  it('keep the line selected', () => {
    const selected = { G2: { line: '2:open', row: 1 } };
    expect(selectionCarriedOver(nested, selected, g2, [], 'open\nopen', 'open', 0)).toEqual({ G2: { line: '1:open', row: 1 } });
  });
});

it('reads an element whose id is a word every object has as not answered (#1770)', () => {
  const [ball, choice] = [{ ...nested.balls[3]!, element: 'constructor' }, { ...choices.choices[0]!, element: 'toString', alternatives: [] }];
  const odd: PatternForm = { ...nested, balls: [nested.balls[0]!, { ...ball, within: 'valueOf' }, { ...ball, element: 'valueOf', within: null }], choices: [] };
  const answers = emptyAnswers(odd);
  answers.lists.G2 = 'open_case';
  Object.assign(answers.hollow, { valueOf: 'include' });
  expect(firstMissing(odd, answers)).toMatchObject({ kind: 'hollow' });
  const inside: PatternForm = { ...odd, choices: [{ ...choice, bound: null, within: 'valueOf', alternative: null }] };
  Object.assign(answers.hollow, { constructor: 'leave' });
  expect(firstMissing(inside, answers)).toMatchObject({ kind: 'choice' });
});
