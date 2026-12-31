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

/** `rows` with `value` in the cell at `row` and `column`. A line break or a tab in it, which only a drop brings, is a space. */
export function typed(rows: readonly Row[], row: number, column: number, value: string): Row[] {
  const one = value.replace(/\r\n|[\r\n\t]/g, ' ');
  return rows.map((each, at) => (at === row ? each.map((cell, index) => (index === column ? one : cell)) : each));
}

/**
 * `rows` with a spreadsheet's `block` pasted at `row` and `column`, or null
 * where it is one value, which the field takes itself. It goes in the cells
 * from there on where all of them are empty; else its rows go in after this
 * one, so that nothing typed is written over.
 */
export function pasted(rows: readonly Row[], row: number, column: number, block: string): Row[] | null {
  const lines = block.replace(/(\r\n|\r|\n)$/, '').split(LINES);
  if (lines.length === 1 && !lines[0]!.includes('\t')) return null;
  const width = rows[0]!.length;
  const placed = lines.map((line) => cellsOf('\t'.repeat(column) + line, width));
  const free = placed.every((cells, at) => cells.every((cell, index) => cell === '' || (rows[row + at]?.[index] ?? '').trim() === ''));
  if (!free) return [...rows.slice(0, row + 1), ...placed, ...rows.slice(row + 1)];
  const below = placed.map((cells, at) => cells.map((cell, index) => (cell === '' ? (rows[row + at]?.[index] ?? '') : cell)));
  return [...rows.slice(0, row), ...below, ...rows.slice(row + placed.length)];
}
