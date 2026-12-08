import { describe, expect, it } from 'vitest';
import type { PatternForm } from './core/Core';
import { answerKey, askOf, askedBalls, carriedOver, emptyAnswers, filled, firstMissing, readList, tokensOf } from './patternUse';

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
  parameters: [{ token: '{list}', definition: "Where the shell's commands are listed." }],
  balls: [
    {
      element: 'A1',
      identifier: 'A1',
      kind: 'optional',
      statement: 'No other way.',
      label: null,
      parameters: [],
      within: null,
    },
    {
      element: 'G2',
      identifier: 'G2',
      kind: 'many',
      statement: '{command} checks its arguments.',
      label: 'one per command (99)',
      parameters: [{ token: '{command}', definition: null }],
      within: null,
    },
  ],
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
      instance: [],
    });
    answers.hollow.A1 = 'leave';
    expect(firstMissing(form, answers)).toEqual({
      kind: 'list',
      identifier: 'G2',
      instance: [],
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
      takeStatement: false,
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
    { element: 'G2', identifier: 'G2', kind: 'many', statement: '{command} checks.', label: 'one per command (99)', parameters: [{ token: '{command}', definition: null }], within: null },
    { element: 'C2', identifier: 'C2', kind: 'many', statement: 'Threats to {command}.', label: 'one per threat', parameters: [], within: 'G2' },
    { element: 'Sn1', identifier: 'Sn1', kind: 'many', statement: 'Tests of {command}.', label: null, parameters: [], within: 'G2' },
    { element: 'G4', identifier: 'G4', kind: 'optional', statement: '{command} keeps to its folder.', label: null, parameters: [], within: 'G2' },
  ],
};

describe('a ball under a ball (T7)', () => {
  it('is asked once per line of the outer list, after it, in the dialog’s order', () => {
    const answers = emptyAnswers(nested);
    expect(answers.lists).toEqual({ G2: '' });
    expect(answers.hollow).toEqual({});
    expect(firstMissing(nested, answers)).toEqual({ kind: 'list', identifier: 'G2', instance: [] });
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
    expect(firstMissing(nested, answers)).toEqual({ kind: 'list', identifier: 'C2', instance: ['open_case'] });
    answers.lists[answerKey('C2', ['1:open_case'])] = 'path traversal\nforged id';
    answers.lists[answerKey('Sn1', ['1:open_case'])] = 'refusal tests';
    answers.hollow[answerKey('G4', ['1:open_case'])] = 'include';
    expect(firstMissing(nested, answers)).toEqual({ kind: 'list', identifier: 'C2', instance: ['save_case'] });
    answers.lists[answerKey('C2', ['1:save_case'])] = 'overwrite';
    answers.lists[answerKey('Sn1', ['1:save_case'])] = 'a\nb\nc';
    expect(firstMissing(nested, answers)).toEqual({ kind: 'hollow', identifier: 'G4', instance: ['save_case'] });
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
      instance: ['open_case (2)'],
    });
    const twoColumns: PatternForm = { ...nested, balls: [{ ...nested.balls[0]!, parameters: [{ token: '{a}', definition: null }, { token: '{b}', definition: null }] }, ...nested.balls.slice(1)] };
    const bad = emptyAnswers(twoColumns);
    bad.lists.G2 = 'one';
    expect(askedBalls(twoColumns, bad).map((each) => each.ball.element)).toEqual(['G2']);
    expect(firstMissing(twoColumns, bad)).toEqual({ kind: 'line', identifier: 'G2', line: 1, instance: [] });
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

describe('a statement filled in as the user types', () => {
  it('replaces the tokens given a value, once, as the core reads tokens', () => {
    expect(tokensOf('{a} and {b c} {} { } {{x}} {y').map((found) => found.token)).toEqual(['{a}', '{b c}', '{x}']);
    // No token holds a line break.
    expect(tokensOf('{a\nb} {c\r} {d}').map((found) => found.token)).toEqual(['{d}']);
    expect(filled('{a} lists {b}, and {a} again', { '{a}': 'T', '{b}': '' })).toBe('T lists {b}, and T again');
    expect(filled('{a}', { '{a}': '{b}', '{b}': 'x' })).toBe('{b}');
  });
});
