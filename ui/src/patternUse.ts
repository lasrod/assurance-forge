// What Use pattern… (W80, W81; pattern templates plan, T4, TP10 to TP12)
// asks, read from the user's answers: the value of each parameter asked
// once, the list of each solid ball (one instance a line, a column per
// parameter that varies per instance, tab-separated: TP11), and each hollow
// ball answered, never by default (GSN v3 §2:8.2.6). A ball inside a solid
// ball's branch is asked once per instance of it (T7, §2:8.2.7), after the
// outer ball's list, in a section headed by that instance's values; one
// inside a hollow ball only where it is included. Nothing here reaches the
// core: the dialog asks it for the preview and the use.

import type { FormBall, PatternBall, PatternForm, PatternUseAsk, PatternValue } from './core/Core';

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
  /** Each solid ball's list as typed or pasted, by its {@link answerKey}. */
  lists: Record<string, string>;
  /** Each hollow ball's answer, by its {@link answerKey}. */
  hollow: Record<string, HollowAnswer>;
  /** Whether the Goal takes the pattern's top statement (TP10). */
  takeStatement: boolean;
}

/**
 * Nothing answered: every value empty, every list empty, every hollow ball
 * unanswered. A ball inside another is asked once its outer instances are
 * known, and is unanswered until then.
 */
export function emptyAnswers(form: PatternForm): PatternAnswers {
  const top = form.balls.filter((ball) => !ball.within);
  return {
    values: Object.fromEntries(form.parameters.map((parameter) => [parameter.token, ''])),
    lists: Object.fromEntries(top.filter((ball) => ball.kind === 'many').map((ball) => [ball.element, ''])),
    hollow: Object.fromEntries(top.filter((ball) => ball.kind === 'optional').map((ball) => [ball.element, '' as HollowAnswer])),
    takeStatement: false,
  };
}

/**
 * A solid ball's list, read: its instances, or the first line that is not
 * one. With each instance, what names it: its `keys`, which keep the
 * answers inside it with it when lines are added, removed or moved, and its
 * `labels`, the line's values as a section of those answers is headed.
 */
export type ListRead = { kind: 'rows'; rows: PatternValue[][]; keys: string[]; labels: string[] } | { kind: 'bad'; line: number };

/**
 * The key of a ball's answer: the element it is on, and, for a ball inside
 * a solid ball's branch, the key of each outer instance it is asked for,
 * outermost first, written as a JSON array so that no two scopes share one.
 * A ball no solid ball holds is keyed by its element alone.
 */
export function answerKey(element: string, scope: readonly string[]): string {
  return scope.length === 0 ? element : JSON.stringify([element, ...scope]);
}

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
  const keys: string[] = [];
  const labels: string[] = [];
  const seen = new Map<string, number>();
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
    // The same line twice is two instances, told apart by their order, in
    // the key and in the label.
    const trimmed = cells.map((cell) => cell.trim());
    const written = trimmed.join('\t');
    const times = (seen.get(written) ?? 0) + 1;
    seen.set(written, times);
    keys.push(`${times}:${written}`);
    labels.push(times === 1 ? trimmed.join(', ') : `${trimmed.join(', ')} (${times})`);
  }
  return { kind: 'rows', rows, keys, labels };
}

/**
 * A ball asked for one instance of the solid balls around it (T7): its
 * answer's key, that instance as the core names it (`within`: its row in
 * each outer ball's list, outermost first), and the labels of those rows,
 * outermost first, empty for a ball no solid ball holds.
 */
export interface Asked {
  ball: FormBall;
  key: string;
  within: number[];
  instance: string[];
}

/** The balls the form holds directly inside `outer`'s branch, or at the top for null. */
export function ballsInside(form: PatternForm, outer: string | null): FormBall[] {
  return form.balls.filter((ball) => (ball.within ?? null) === outer);
}

/** The tokens of a solid ball's columns. */
export function columnsOf(ball: FormBall): string[] {
  return ball.parameters.map((parameter) => parameter.token);
}

/**
 * Every ball the answers so far ask about, in the dialog's order: a ball,
 * then, for a solid ball, each of its instances' inner balls, and for a
 * hollow ball that is included, its inner balls. A list with a bad line
 * asks nothing inside it until it is mended.
 */
export function askedBalls(form: PatternForm, answers: PatternAnswers): Asked[] {
  const asked: Asked[] = [];
  const visit = (outer: string | null, scope: string[], within: number[], instance: string[]) => {
    for (const ball of ballsInside(form, outer)) {
      const key = answerKey(ball.element, scope);
      asked.push({ ball, key, within, instance });
      if (ball.kind === 'optional') {
        if (answers.hollow[key] === 'include') visit(ball.element, scope, within, instance);
        continue;
      }
      const read = readList(answers.lists[key] ?? '', columnsOf(ball));
      if (read.kind !== 'rows') continue;
      read.rows.forEach((_, row) => {
        visit(ball.element, [...scope, read.keys[row] ?? ''], [...within, row], [...instance, read.labels[row] ?? '']);
      });
    }
  };
  visit(null, [], [], []);
  return asked;
}

/**
 * What is still to be answered, the first in the dialog's order. `instance`
 * names the outer instances a ball inside a solid ball's branch is asked
 * for, outermost first; empty otherwise.
 */
export type Missing =
  | { kind: 'value'; token: string }
  | { kind: 'list'; identifier: string; instance: string[] }
  | { kind: 'line'; identifier: string; line: number; instance: string[] }
  | { kind: 'hollow'; identifier: string; instance: string[] };

/**
 * The first answer missing, in the dialog's order (parameters, then balls),
 * or null when every one is given. A solid ball's list needs one instance at
 * least: an empty field is not yet answered.
 */
export function firstMissing(form: PatternForm, answers: PatternAnswers): Missing | null {
  for (const parameter of form.parameters) {
    if ((answers.values[parameter.token] ?? '').trim() === '') return { kind: 'value', token: parameter.token };
  }
  for (const { ball, key, instance } of askedBalls(form, answers)) {
    if (ball.kind === 'many') {
      const read = readList(answers.lists[key] ?? '', columnsOf(ball));
      if (read.kind === 'bad') return { kind: 'line', identifier: ball.identifier, line: read.line, instance };
      if (read.rows.length === 0) return { kind: 'list', identifier: ball.identifier, instance };
    } else if ((answers.hollow[key] ?? '') === '') {
      return { kind: 'hollow', identifier: ball.identifier, instance };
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
    balls: askedBalls(form, answers).map(({ ball, key, within }): PatternBall => {
      if (ball.kind === 'many') {
        const read = readList(answers.lists[key] ?? '', columnsOf(ball));
        return {
          ball: 'many',
          element: ball.element,
          within,
          instances: read.kind === 'rows' ? read.rows : [],
        };
      }
      return {
        ball: 'optional',
        element: ball.element,
        within,
        included: answers.hollow[key] === 'include',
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

/** The balls inside `ball`'s branch, at any depth. */
function ballsBelow(form: PatternForm, ball: FormBall): Set<string> {
  const below = new Set<string>();
  const visit = (outer: string) => {
    for (const inner of ballsInside(form, outer)) {
      below.add(inner.element);
      visit(inner.element);
    }
  };
  visit(ball.element);
  return below;
}

/** The parts of a scoped answer key: its element, then its scope; null for a key no solid ball scopes. */
function keyParts(key: string): string[] | null {
  if (!key.startsWith('[')) return null;
  try {
    const parts: unknown = JSON.parse(key);
    return Array.isArray(parts) && parts.every((part) => typeof part === 'string') ? (parts as string[]) : null;
  } catch {
    return null;
  }
}

/**
 * The answers once solid ball `ball`'s list, asked for the outer instances
 * `scope`, has changed from `before` to `after`, with the answers inside a
 * line whose text alone changed carried over to it: a typo mended keeps
 * them. A line added, removed or moved changes nothing here, its answers
 * following its text. Nothing already answered for the new text is
 * replaced.
 */
export function carriedOver(
  form: PatternForm,
  answers: PatternAnswers,
  ball: FormBall,
  scope: readonly string[],
  before: string,
  after: string,
): PatternAnswers {
  const columns = columnsOf(ball);
  const old = readList(before, columns);
  const now = readList(after, columns);
  if (old.kind !== 'rows' || now.kind !== 'rows' || old.keys.length !== now.keys.length) return answers;
  const renamed = new Map<string, string>();
  old.keys.forEach((key, row) => {
    const next = now.keys[row] ?? key;
    if (next !== key && !now.keys.includes(key) && !old.keys.includes(next)) renamed.set(key, next);
  });
  if (renamed.size === 0) return answers;
  const below = ballsBelow(form, ball);
  const moved = <T>(entries: Record<string, T>): Record<string, T> => {
    const out: Record<string, T> = { ...entries };
    for (const [key, value] of Object.entries(entries)) {
      const parts = keyParts(key);
      if (!parts) continue;
      const [element, ...rest] = parts;
      const line = rest[scope.length];
      if (element === undefined || !below.has(element) || line === undefined || !scope.every((part, depth) => rest[depth] === part)) continue;
      const next = renamed.get(line);
      if (next === undefined) continue;
      const target = answerKey(element, [...scope, next, ...rest.slice(scope.length + 1)]);
      if (out[target] !== undefined && out[target] !== '') continue;
      out[target] = value;
      delete out[key];
    }
    return out;
  };
  return { ...answers, lists: moved(answers.lists), hollow: moved(answers.hollow) };
}
