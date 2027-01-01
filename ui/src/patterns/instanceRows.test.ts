import { describe, expect, it } from 'vitest';
import type { FormBall, PatternForm } from '../core/Core';
import { blockCells, caretIn, complete, pasted, removed, rowsOf, textOf, typed, wrongCells } from './instanceRows';
import { answerKey, emptyAnswers, listEdited, readList, type PatternAnswers } from './patternUse';

describe('a list with several columns as rows', () => {
  it('has a cell for each column, and an empty row after the last', () => {
    expect(rowsOf('', 2)).toEqual([['', '']]);
    expect(rowsOf('a\tb\nc', 2)).toEqual([['a', 'b'], ['c', ''], ['', '']]);
    expect(rowsOf('a\tb\n\nc\td', 2)).toEqual([['a', 'b'], ['', ''], ['c', 'd'], ['', '']]);
  });

  it('keeps in sight what is more than the columns', () => {
    const rows = rowsOf('a\tb\tc', 2);
    expect(rows[0]).toEqual(['a', 'b\tc']);
    expect(textOf(rows)).toBe('a\tb\tc');
  });

  it('is the same text again, but for empty lines at the end', () => {
    for (const text of ['', 'a\tb', 'a\t', '\tb', 'a\tb\n\nc\td']) expect(textOf(rowsOf(text, 2))).toBe(text);
    expect(textOf(rowsOf('a\tb\n\n', 2))).toBe('a\tb');
  });

  it('takes what is typed, in one line, and says where it ended', () => {
    const rows = typed(rowsOf('a\tb', 2), 1, 1, 'x\ny');
    expect(textOf(rows)).toBe('a\tb\n\tx y');
    expect(caretIn(rows, 1, 1, 3)).toBe('a\tb\n\tx y'.length);
    expect(caretIn(rows, 0, 1, 0)).toBe(2);
    // The row emptied has no place of its own in the text.
    expect(caretIn(typed(rowsOf('a\t', 2), 0, 0, ''), 0, 0, 0)).toBe(0);
  });

  const paste = (text: string, row: number, column: number, block: string) => {
    const { rows, last } = pasted(rowsOf(text, 2), row, column, blockCells(block));
    return { text: textOf(rows), last };
  };

  it('reads what a spreadsheet copies, a cell in quotes with its break and quotes', () => {
    expect(blockCells('one')).toEqual([['one']]);
    expect(blockCells('one\r\n')).toEqual([['one']]);
    expect(blockCells('a\tb\r\nc\t\r\n')).toEqual([['a', 'b'], ['c', '']]);
    expect(blockCells('"x\ny"\tz\n"say ""no"""\tw')).toEqual([['x y', 'z'], ['say "no"', 'w']]);
    // Quotes that are no cell's are text, and an empty line in the midst stays.
    expect(blockCells('"a" b\tc\n\nd\te')).toEqual([['"a" b', 'c'], [''], ['d', 'e']]);
  });

  it('puts a spreadsheet’s rows in the empty cells from where they are pasted', () => {
    expect(paste('', 0, 0, 'a\tb\r\nc\td\r\n')).toEqual({ text: 'a\tb\nc\td', last: 1 });
    // A second column beside the first.
    expect(paste('a\t\nc\t', 0, 1, 'b\nd').text).toBe('a\tb\nc\td');
    // More than there are columns stays in sight, in the last one.
    expect(paste('', 0, 1, 'b\tc').text).toBe('\tb\tc');
  });

  it('writes nothing over, and makes no pair of what is pasted and what is there', () => {
    expect(paste('a\tb\nc\td', 0, 0, 'x\ty\nz\tw')).toEqual({ text: 'a\tb\nx\ty\nz\tw\nc\td', last: 2 });
    expect(paste('\tAnn', 0, 0, 'Lights\t\nHorn\tDee').text).toBe('\tAnn\nLights\t\nHorn\tDee');
  });
});

describe('what is wrong in a row', () => {
  it('is an empty cell beside a filled one, not while the row is typed in', () => {
    expect(wrongCells(['a', ' '], false)).toEqual([false, true]);
    expect(wrongCells(['a', ' '], true)).toEqual([false, false]);
    expect(wrongCells(['', ''], false)).toEqual([false, false]);
  });

  it('is a cell with more than its value at any time', () => {
    expect(wrongCells(['a', 'b\tc'], true)).toEqual([false, true]);
    expect(complete(['a', 'b\tc'])).toBe(false);
    expect(complete(['a', 'b'])).toBe(true);
  });
});

// The caret tells two lines with the same text apart: what is answered inside
// each stays with it (listEdited, #1770).
describe('the answers inside a line of the table', () => {
  const ball = (element: string, within: string | null, tokens: string[]) => ({ element, within, kind: 'many', parameters: tokens.map((token) => ({ token })) }) as unknown as FormBall;
  const outer = ball('A', null, ['{a}', '{b}']);
  const form = { parameters: [], choices: [], balls: [outer, ball('B', 'A', ['{c}'])] } as unknown as PatternForm;
  const insideOf = (answers: PatternAnswers) => {
    const read = readList(answers.lists.A ?? '', ['{a}', '{b}']);
    return read.kind === 'rows' ? read.keys.map((key) => answers.lists[answerKey('B', [key])] ?? '') : read;
  };
  const start = (text: string): PatternAnswers => {
    const read = readList(text, ['{a}', '{b}']);
    if (read.kind !== 'rows') throw new Error('rows');
    return { ...emptyAnswers(form), lists: { A: text, ...Object.fromEntries(read.keys.map((key, at) => [answerKey('B', [key]), `A${at}`])) } };
  };
  const after = (text: string, rows: ReturnType<typeof rowsOf>, caret: number) =>
    insideOf(listEdited(form, { answers: start(text), selected: {} }, outer, [], textOf(rows), caret, null).answers);

  it('stay with the line when an identical one is pasted before it', () => {
    const text = 'd\te\nd\te';
    const { rows, last } = pasted(rowsOf(text, 2), 0, 0, blockCells('d\te'));
    expect(after(text, rows, caretIn(rows, last, 1, 1))).toEqual(['A0', '', 'A1']);
  });

  it('go with the line that is removed, of two with the same text', () => {
    const text = 'd\te\nd\te\nx\ty';
    const first = removed(rowsOf(text, 2), 0);
    expect(after(text, first.rows, first.caret)).toEqual(['A1', 'A2']);
    const second = removed(rowsOf(text, 2), 1);
    expect(after(text, second.rows, second.caret)).toEqual(['A0', 'A2']);
  });
});
