import { describe, expect, it } from 'vitest';
import { caretIn, pasted, rowsOf, textOf, typed } from './instanceRows';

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

  it('leaves one value to the field', () => {
    expect(pasted(rowsOf('', 2), 0, 0, 'one')).toBeNull();
    expect(pasted(rowsOf('', 2), 0, 0, 'one\r\n')).toBeNull();
  });

  it('puts a spreadsheet’s rows in the empty cells from where they are pasted', () => {
    expect(textOf(pasted(rowsOf('', 2), 0, 0, 'a\tb\r\nc\td\r\n')!)).toBe('a\tb\nc\td');
    // A second column beside the first.
    expect(textOf(pasted(rowsOf('a\t\nc\t', 2), 0, 1, 'b\nd')!)).toBe('a\tb\nc\td');
  });

  it('writes nothing over: rows that do not fit go in after', () => {
    expect(textOf(pasted(rowsOf('a\tb\nc\td', 2), 0, 0, 'x\ty\nz\tw')!)).toBe('a\tb\nx\ty\nz\tw\nc\td');
  });
});
