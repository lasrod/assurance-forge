import { describe, expect, it } from 'vitest';
import type { PatternForm } from './core/Core';
import { askOf, emptyAnswers, filled, firstMissing, readList, tokensOf } from './patternUse';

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
    },
    {
      element: 'G2',
      identifier: 'G2',
      kind: 'many',
      statement: '{command} checks its arguments.',
      label: 'one per command (99)',
      parameters: [{ token: '{command}', definition: null }],
    },
  ],
};

describe('a solid ball’s list (TP11)', () => {
  it('is one instance a line, blank lines left out, values trimmed', () => {
    expect(readList('open_case\n\n  save_case \r\n', ['{command}'])).toEqual({
      kind: 'rows',
      rows: [[{ token: '{command}', value: 'open_case' }], [{ token: '{command}', value: 'save_case' }]],
    });
  });

  it('keeps a tab inside a value when there is one column', () => {
    expect(readList('a\tb', ['{c}'])).toEqual({
      kind: 'rows',
      rows: [[{ token: '{c}', value: 'a\tb' }]],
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
    });
    answers.hollow.A1 = 'leave';
    expect(firstMissing(form, answers)).toEqual({
      kind: 'list',
      identifier: 'G2',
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
        { ball: 'optional', element: 'A1', included: true },
        {
          ball: 'many',
          element: 'G2',
          instances: [[{ token: '{command}', value: 'open_case' }], [{ token: '{command}', value: 'save_case' }]],
        },
      ],
      takeStatement: false,
    });
    expect(askOf(form, answers, null)?.takeStatement).toBe(true);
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
