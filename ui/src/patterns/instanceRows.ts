// A solid ball's list with several columns, as the rows its fields show
// (#1967). The answer stays the text that `readList` reads (TP11): a line an
// instance, its cells split at tabs. Pure.

/** A row: a cell for each column. */
export type Row = readonly string[];

const LINES = /\r\n|\r|\n/;

const blank = (row: Row) => row.every((cell) => cell.trim() === '');

/**
 * The rows of `text`, each of `width` cells, and after them one with nothing
 * in it, to type the next in. A line with more cells has them all in its last
 * one, tabs and all, so that none is out of sight; `readList` finds it bad.
 */
export function rowsOf(text: string, width: number): Row[] {
  const rows = text === '' ? [] : text.split(LINES).map((line) => cellsOf(line, width));
  const last = rows[rows.length - 1];
  return last && blank(last) ? rows : [...rows, cellsOf('', width)];
}

function cellsOf(line: string, width: number): Row {
  const cells = line.split('\t');
  const kept = cells.slice(0, width - 1);
  return [...kept, ...Array<string>(width - 1 - kept.length).fill(''), cells.slice(width - 1).join('\t')];
}

/** Whether each cell of `row` has its one value. */
export const complete = (row: Row) => row.every((cell) => cell.trim() !== '' && !cell.includes('\t'));

/**
 * Which cells of `row` to show as wrong: one with more than its value, and an
 * empty one beside one that is not, unless the row is `held`, being typed.
 */
export function wrongCells(row: Row, held: boolean): boolean[] {
  return row.map((cell) => cell.includes('\t') || (!held && cell.trim() === '' && !blank(row)));
}

/** The text of `rows`: an empty row in the midst is an empty line, those at the end are none. */
export function textOf(rows: readonly Row[]): string {
  let end = rows.length;
  while (end > 0 && blank(rows[end - 1]!)) end--;
  return rows
    .slice(0, end)
    .map((row) => (blank(row) ? '' : row.join('\t')))
    .join('\n');
}

/** Where `caret`, in the cell at `row` and `column`, is in `textOf(rows)`. */
export function caretIn(rows: readonly Row[], row: number, column: number, caret: number): number {
  const text = textOf(rows);
  const before = rows.slice(0, row).reduce((sum, each) => sum + (blank(each) ? 0 : each.join('\t').length) + 1, 0);
  const cells = blank(rows[row]!) ? 0 : rows[row]!.slice(0, column).reduce((sum, cell) => sum + cell.length + 1, 0);
  return Math.min(before + cells + caret, text.length);
}

/** `rows` with `value` in the cell at `row` and `column`. A line break in it, which a drop can bring, is a space. */
export function typed(rows: readonly Row[], row: number, column: number, value: string): Row[] {
  const one = value.replace(/\r\n|[\r\n]/g, ' ');
  return rows.map((each, at) => (at === row ? each.map((cell, index) => (index === column ? one : cell)) : each));
}

/** `rows` without the one at `row`, and where in their text the change ended. */
export function removed(rows: readonly Row[], row: number): { rows: Row[]; caret: number } {
  const next = rows.filter((_, at) => at !== row);
  return { rows: next, caret: caretIn(next, Math.min(row, next.length - 1), 0, 0) };
}

/**
 * The cells a spreadsheet copies: a line a row, split at tabs. A cell with a
 * line break, a tab or a quote in it is in quotes, its own quotes doubled;
 * the break and the tab are a space here, as a value has one line.
 */
export function blockCells(block: string): string[][] {
  const rows: string[][] = [[]];
  const cell = /"((?:[^"]|"")*)"(?=\t|\r|\n|$)|[^\t\r\n]*/y;
  for (let at = 0; ; ) {
    cell.lastIndex = at;
    const [all, quoted] = cell.exec(block)!;
    rows[rows.length - 1]!.push(quoted === undefined ? all : quoted.replace(/""/g, '"').replace(/\r\n|[\r\n\t]/g, ' '));
    at += all.length;
    if (at >= block.length) return rows;
    if (block[at] === '\t') at++;
    else {
      at += block.startsWith('\r\n', at) ? 2 : 1;
      // The break after the last row starts none.
      if (at >= block.length) return rows;
      rows.push([]);
    }
  }
}

/**
 * `rows` with the `cells` of a spreadsheet pasted at `row` and `column`, and
 * the last row they are in. They go in the cells from there on where all of
 * those are empty; else in rows of their own after this one, so that nothing
 * typed is written over, or made a pair with what is pasted beside it.
 */
export function pasted(rows: readonly Row[], row: number, column: number, cells: readonly Row[]): { rows: Row[]; last: number } {
  const width = rows[0]!.length;
  const wide = Math.max(...cells.map((each) => each.length));
  const free = cells.every((_, at) => (rows[row + at] ?? []).slice(column, column + wide).every((cell) => cell.trim() === ''));
  const placed = cells.map((each, at) => {
    const under = free ? rows[row + at] : undefined;
    const before = Array.from({ length: column }, (_, index) => under?.[index] ?? '');
    const after = under?.slice(column + each.length) ?? [];
    return cellsOf([...before, ...each, ...after].join('\t'), width);
  });
  const from = free ? row : row + 1;
  return { rows: [...rows.slice(0, from), ...placed, ...rows.slice(free ? row + placed.length : from)], last: from + placed.length - 1 };
}
