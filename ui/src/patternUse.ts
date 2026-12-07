// What Use pattern… (W80, W81; pattern templates plan, T4, TP10 to TP12)
// asks, read from the user's answers: the value of each parameter asked
// once, the list of each solid ball (one instance a line, a column per
// parameter that varies per instance, tab-separated: TP11), and each hollow
// ball answered, never by default (GSN v3 §2:8.2.6). Nothing here reaches
// the core: the dialog asks it for the preview and the use.

import type { PatternForm, PatternUseAsk, PatternValue } from './core/Core';

/**
 * A pattern file that could not be read at all, as the desktop's open dialog
 * refuses it and the browser's file input fails to: the refused file's code,
 * worded as an open that could not read its file is.
 */
export const PATTERN_UNREADABLE = 'file-unreadable';

/** A hollow ball's answer: none until the user gives one. */
export type HollowAnswer = 'include' | 'leave' | '';

export interface PatternAnswers {
  /** The value of each parameter asked once, by token. */
  values: Record<string, string>;
  /** Each solid ball's list as typed or pasted, by the element it is on. */
  lists: Record<string, string>;
  /** Each hollow ball's answer, by the element it is on. */
  hollow: Record<string, HollowAnswer>;
  /** Whether the Goal takes the pattern's top statement (TP10). */
  takeStatement: boolean;
}

/** Nothing answered: every value empty, every list empty, every hollow ball unanswered. */
export function emptyAnswers(form: PatternForm): PatternAnswers {
  return {
    values: Object.fromEntries(form.parameters.map((parameter) => [parameter.token, ''])),
    lists: Object.fromEntries(form.balls.filter((ball) => ball.kind === 'many').map((ball) => [ball.element, ''])),
    hollow: Object.fromEntries(form.balls.filter((ball) => ball.kind === 'optional').map((ball) => [ball.element, '' as HollowAnswer])),
    takeStatement: false,
  };
}

/** A solid ball's list, read: its instances, or the first line that is not one. */
export type ListRead = { kind: 'rows'; rows: PatternValue[][] } | { kind: 'bad'; line: number };

/**
 * The instances a solid ball's list gives, its `columns` the tokens that
 * vary per instance: one instance a line that is not blank. With one column
 * the line is the value; with more, its cells are split at tabs, as a
 * spreadsheet's rows paste, and each must have a value. A line with another
 * number of cells, or an empty one, is `bad`, numbered from 1 as the field
 * shows it. The values are trimmed.
 */
export function readList(text: string, columns: readonly string[]): ListRead {
  const rows: PatternValue[][] = [];
  const lines = text.split(/\r\n|\r|\n/);
  for (let index = 0; index < lines.length; index++) {
    const line = lines[index] ?? '';
    if (line.trim() === '') continue;
    const cells = columns.length <= 1 ? [line] : line.split('\t');
    if (cells.length !== Math.max(columns.length, 1) || cells.some((cell) => cell.trim() === '')) {
      return { kind: 'bad', line: index + 1 };
    }
    rows.push(
      columns.map((token, column) => ({
        token,
        value: (cells[column] ?? '').trim(),
      })),
    );
  }
  return { kind: 'rows', rows };
}

/** What is still to be answered, the first in the dialog's order. */
export type Missing =
  | { kind: 'value'; token: string }
  | { kind: 'list'; identifier: string }
  | { kind: 'line'; identifier: string; line: number }
  | { kind: 'hollow'; identifier: string };

/**
 * The first answer missing, in the dialog's order (parameters, then balls),
 * or null when every one is given. A solid ball's list needs one instance at
 * least: an empty field is not yet answered.
 */
export function firstMissing(form: PatternForm, answers: PatternAnswers): Missing | null {
  for (const parameter of form.parameters) {
    if ((answers.values[parameter.token] ?? '').trim() === '') return { kind: 'value', token: parameter.token };
  }
  for (const ball of form.balls) {
    if (ball.kind === 'many') {
      const read = readList(
        answers.lists[ball.element] ?? '',
        ball.parameters.map((parameter) => parameter.token),
      );
      if (read.kind === 'bad') return { kind: 'line', identifier: ball.identifier, line: read.line };
      if (read.rows.length === 0) return { kind: 'list', identifier: ball.identifier };
    } else if ((answers.hollow[ball.element] ?? '') === '') {
      return { kind: 'hollow', identifier: ball.identifier };
    }
  }
  return null;
}

/**
 * The use the answers ask, on the Goal `goal` (null for a new top-level
 * Goal, which takes the pattern's statement), or null while an answer is
 * missing.
 */
export function askOf(form: PatternForm, answers: PatternAnswers, goal: string | null): PatternUseAsk | null {
  if (firstMissing(form, answers) !== null) return null;
  return {
    goal,
    values: form.parameters.map((parameter) => ({
      token: parameter.token,
      value: (answers.values[parameter.token] ?? '').trim(),
    })),
    balls: form.balls.map((ball) => {
      if (ball.kind === 'many') {
        const read = readList(
          answers.lists[ball.element] ?? '',
          ball.parameters.map((parameter) => parameter.token),
        );
        return {
          ball: 'many' as const,
          element: ball.element,
          instances: read.kind === 'rows' ? read.rows : [],
        };
      }
      return {
        ball: 'optional' as const,
        element: ball.element,
        included: answers.hollow[ball.element] === 'include',
      };
    }),
    takeStatement: goal === null ? true : answers.takeStatement,
  };
}

/**
 * The tokens of `text`, as the core reads them (af-terms `tokens`): a text
 * in curly brackets with no bracket or line break inside, not blank.
 */
export function tokensOf(text: string): { token: string; at: number }[] {
  const found: { token: string; at: number }[] = [];
  let at = 0;
  for (;;) {
    const open = text.indexOf('{', at);
    if (open < 0) break;
    const inner = text.slice(open + 1);
    const end = inner.search(/[{}\n\r]/);
    if (end >= 0 && inner[end] === '}' && inner.slice(0, end).trim() !== '') {
      const token = text.slice(open, open + end + 2);
      found.push({ token, at: open });
      at = open + token.length;
    } else {
      at = open + 1;
    }
  }
  return found;
}

/** `text` with each token `values` gives a non-empty value replaced by it, in one pass. */
export function filled(text: string, values: Readonly<Record<string, string>>): string {
  let out = '';
  let at = 0;
  for (const { token, at: start } of tokensOf(text)) {
    const value = values[token]?.trim();
    if (!value) continue;
    out += text.slice(at, start) + value;
    at = start + token.length;
  }
  return out + text.slice(at);
}
