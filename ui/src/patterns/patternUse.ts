// What Use pattern… (W80, W81; pattern templates plan, T4, TP10 to TP12)
// asks, read from the user's answers: the value of each parameter asked
// once, the list of each solid ball (one instance a line, a column per
// parameter that varies per instance, tab-separated: TP11), and each hollow
// ball answered, never by default (GSN v3 §2:8.2.6). A ball inside a solid
// ball's branch is asked once per instance of it (T7, §2:8.2.7), after the
// outer ball's list, in a section headed by that instance's values; one
// inside a hollow ball only where it is included. A choice (T9) is answered
// by the alternatives the instance keeps: exactly m for a label "m of n",
// one at least for any other; what is inside an alternative is asked only
// where it is chosen. Nothing here reaches the core: the dialog asks it for
// the preview and the use.

import type { FormBall, FormChoice, PatternBall, PatternChoice, PatternForm, PatternUseAsk, PatternValue } from '../core/Core';

/**
 * A pattern file that could not be read at all, as the desktop's open dialog
 * refuses it and the browser's file input fails to: the refused file's code,
 * worded as an open that could not read its file is.
 */
export const PATTERN_UNREADABLE = 'file-unreadable';

/** The refusal the dialog shows of a pattern file that was read, when the core could not say what it asks. */
export const PATTERN_UNREAD = 'pattern-unread';

/** A hollow ball's answer: none until the user gives one. */
export type HollowAnswer = 'include' | 'leave' | '';

export interface PatternAnswers {
  /** The value of each parameter asked once, by token. */
  values: Record<string, string>;
  /** Each solid ball's list as typed or pasted, by its {@link answerKey}. */
  lists: Record<string, string>;
  /** Each hollow ball's answer, by its {@link answerKey}. */
  hollow: Record<string, HollowAnswer>;
  /** Each choice's alternatives chosen, by its {@link answerKey}, in the pattern's order (T9). */
  chosen: Record<string, string[]>;
  /** Whether the Goal takes the pattern's top statement (TP10). */
  takeStatement: boolean;
}

/**
 * What `record` holds at `key`, and nothing it only inherits: an element's id
 * may be a word every object has, such as `constructor` (#1770).
 */
export function heldAt<T>(record: Readonly<Record<string, T>>, key: string): T | undefined {
  return Object.hasOwn(record, key) ? record[key] : undefined;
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
    chosen: Object.fromEntries(form.choices.filter((choice) => !choice.within).map((choice) => [choice.element, [] as string[]])),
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
    // eslint-disable-next-line no-restricted-syntax -- the values as the user typed them, beside each other in both languages
    const label = trimmed.join(', ');
    labels.push(times === 1 ? label : `${label} (${times})`);
  }
  return { kind: 'rows', rows, keys, labels };
}

/**
 * A ball asked for one instance of the solid balls around it (T7): its
 * answer's key, that instance as the core names it (`within`: its row in
 * each outer ball's list, outermost first), and the labels of those rows,
 * outermost first, empty for a ball no solid ball holds. As the dialog names
 * that instance (#894): `outers`, the elements of those solid balls, and
 * `scope`, the keys of their rows, both outermost first.
 */
export interface Asked {
  ball: FormBall;
  key: string;
  within: number[];
  instance: string[];
  outers: string[];
  scope: string[];
}

/**
 * The balls the form holds directly inside `outer`'s branch, or at the top
 * for null; for a choice, inside its alternative `alternative`'s branch.
 */
export function ballsInside(form: PatternForm, outer: string | null, alternative: string | null = null): FormBall[] {
  return form.balls.filter((ball) => (ball.within ?? null) === outer && (ball.alternative ?? null) === alternative);
}

/** The choices the form holds directly inside `outer`'s branch, as {@link ballsInside} (T9). */
export function choicesInside(form: PatternForm, outer: string | null, alternative: string | null = null): FormChoice[] {
  return form.choices.filter((choice) => (choice.within ?? null) === outer && (choice.alternative ?? null) === alternative);
}

/** A choice asked for one instance of the solid balls around it (T9), as {@link Asked} a ball. */
export interface AskedChoice {
  choice: FormChoice;
  key: string;
  within: number[];
  instance: string[];
  outers: string[];
  scope: string[];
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
  return askedQuestions(form, answers).flatMap((question) => (question.kind === 'ball' ? [question.asked] : []));
}

/** Every choice the answers so far ask about, in the dialog's order (T9). */
export function askedChoices(form: PatternForm, answers: PatternAnswers): AskedChoice[] {
  return askedQuestions(form, answers).flatMap((question) => (question.kind === 'choice' ? [question.asked] : []));
}

/**
 * Every ball and choice the answers so far ask about, in the dialog's order:
 * in each place, its balls, then its choices; inside a choice, what each
 * alternative chosen holds, in the alternatives' order.
 */
export function askedQuestions(
  form: PatternForm,
  answers: PatternAnswers,
): ({ kind: 'ball'; asked: Asked } | { kind: 'choice'; asked: AskedChoice })[] {
  const asked: ({ kind: 'ball'; asked: Asked } | { kind: 'choice'; asked: AskedChoice })[] = [];
  const visit = (outer: string | null, alternative: string | null, outers: string[], scope: string[], within: number[], instance: string[]) => {
    for (const ball of ballsInside(form, outer, alternative)) {
      const key = answerKey(ball.element, scope);
      asked.push({ kind: 'ball', asked: { ball, key, within, instance, outers, scope } });
      if (ball.kind === 'optional') {
        if (heldAt(answers.hollow, key) === 'include') visit(ball.element, null, outers, scope, within, instance);
        continue;
      }
      const read = readList(heldAt(answers.lists, key) ?? '', columnsOf(ball));
      if (read.kind !== 'rows') continue;
      read.rows.forEach((_, row) => {
        visit(ball.element, null, [...outers, ball.element], [...scope, read.keys[row] ?? ''], [...within, row], [...instance, read.labels[row] ?? '']);
      });
    }
    for (const choice of choicesInside(form, outer, alternative)) {
      const key = answerKey(choice.element, scope);
      asked.push({ kind: 'choice', asked: { choice, key, within, instance, outers, scope } });
      const chosen = heldAt(answers.chosen, key) ?? [];
      for (const each of choice.alternatives) {
        if (chosen.includes(each.element)) visit(choice.element, each.element, outers, scope, within, instance);
      }
    }
  };
  visit(null, null, [], [], [], []);
  return asked;
}

/**
 * How many alternatives of `choice` chosen for the outer instances `scope`
 * count towards its label (#1770): one left out by the hollow ball on its own
 * line is not built, so it does not, as the core counts them.
 */
export function chosenCount(form: PatternForm, choice: FormChoice, answers: PatternAnswers, scope: readonly string[]): number {
  const chosen = heldAt(answers.chosen, answerKey(choice.element, scope)) ?? [];
  const own = (element: string) => ballsInside(form, choice.element, element).find((ball) => ball.element === element);
  return chosen.filter((element) => own(element)?.kind !== 'optional' || heldAt(answers.hollow, answerKey(element, scope)) !== 'leave').length;
}

/** Whether `count` alternatives answer `choice`: exactly its bound, or one at least with none (T9). */
function choiceAnswered(choice: FormChoice, count: number): boolean {
  return choice.bound === null ? count > 0 : count === choice.bound;
}

/**
 * Where an answer is asked: for a ball or choice inside a solid ball's
 * branch, the outer instances it is asked for, outermost first, as
 * `instance` names them to the user, and as the dialog keys them (`outers`,
 * the solid balls' elements, and `scope`, their rows' keys); all empty
 * otherwise.
 */
export interface MissingWhere {
  instance: string[];
  outers: string[];
  scope: string[];
}

/**
 * What is still to be answered, and where (#894). A ball on the line into a
 * choice (G5-Q1) has no identifier: `choice` is the Goal above the choice,
 * which names it.
 */
export type Missing =
  | { kind: 'value'; token: string }
  | ({ kind: 'list'; identifier: string; choice: string | null } & MissingWhere)
  | ({ kind: 'line'; identifier: string; choice: string | null; line: number } & MissingWhere)
  | ({ kind: 'hollow'; identifier: string; choice: string | null } & MissingWhere)
  | ({ kind: 'choice'; identifier: string; bound: number | null; total: number } & MissingWhere);

/**
 * Every answer missing, in the dialog's order (parameters, then balls and
 * choices), or the first `most` of them. A solid ball's list needs one
 * instance at least: an empty field is not yet answered.
 */
export function allMissing(form: PatternForm, answers: PatternAnswers, most = Infinity): Missing[] {
  const missing: Missing[] = [];
  for (const parameter of form.parameters) {
    if (missing.length >= most) return missing;
    if ((answers.values[parameter.token] ?? '').trim() === '') missing.push({ kind: 'value', token: parameter.token });
  }
  for (const question of askedQuestions(form, answers)) {
    if (missing.length >= most) return missing;
    const { key, instance, outers, scope } = question.asked;
    const where = { instance, outers, scope };
    if (question.kind === 'choice') {
      const { choice } = question.asked;
      if (!choiceAnswered(choice, chosenCount(form, choice, answers, scope))) {
        missing.push({ kind: 'choice', identifier: choice.goal, bound: choice.bound, total: choice.alternatives.length, ...where });
      }
      continue;
    }
    const { ball } = question.asked;
    const named = { identifier: ball.identifier, choice: ball.choice };
    if (ball.kind === 'many') {
      const read = readList(heldAt(answers.lists, key) ?? '', columnsOf(ball));
      if (read.kind === 'bad') missing.push({ kind: 'line', ...named, line: read.line, ...where });
      else if (read.rows.length === 0) missing.push({ kind: 'list', ...named, ...where });
    } else if ((heldAt(answers.hollow, key) ?? '') === '') {
      missing.push({ kind: 'hollow', ...named, ...where });
    }
  }
  return missing;
}

/** The first answer missing, in the dialog's order, or null when every one is given. */
export function firstMissing(form: PatternForm, answers: PatternAnswers): Missing | null {
  return allMissing(form, answers, 1)[0] ?? null;
}

/**
 * How many of `missing` are asked inside each line of solid ball `ball`'s
 * list, that list asked for the outer instances `scope` names (#894), by
 * the line's key, at any depth below it: the answers its master–detail row
 * counts as still to give. A line with none is not in it.
 */
export function missingPerLine(missing: readonly Missing[], ball: string, scope: readonly string[]): Map<string, number> {
  const depth = scope.length;
  const counts = new Map<string, number>();
  for (const each of missing) {
    if (each.kind === 'value' || each.outers[depth] !== ball || !scope.every((part, at) => each.scope[at] === part)) continue;
    const line = each.scope[depth];
    if (line !== undefined) counts.set(line, (counts.get(line) ?? 0) + 1);
  }
  return counts;
}

/**
 * The rows that lead to `missing` (#894): for each solid ball around it,
 * outermost first, that ball's answer key and the key of the row it is in.
 * Selecting them shows the answer in every master–detail on its way.
 */
export function pathTo(missing: Missing): { list: string; line: string }[] {
  if (missing.kind === 'value') return [];
  return missing.scope.map((line, depth) => ({ list: answerKey(missing.outers[depth] ?? '', missing.scope.slice(0, depth)), line }));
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
        const read = readList(heldAt(answers.lists, key) ?? '', columnsOf(ball));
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
        included: heldAt(answers.hollow, key) === 'include',
      };
    }),
    choices: askedChoices(form, answers).map(
      ({ choice, key, within }): PatternChoice => ({
        element: choice.element,
        within,
        // In the pattern's order, whatever the order they were ticked in.
        chosen: choice.alternatives.map((each) => each.element).filter((element) => (heldAt(answers.chosen, key) ?? []).includes(element)),
      }),
    ),
    takeStatement: goal === null ? true : answers.takeStatement,
    instantiate: false,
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

/**
 * The values of the instance `scope` names (#1192): each column of each
 * solid ball around a place, by token, read back from the keys of their
 * lines, outermost first as `scope` holds them. The place is the one
 * `within` and `alternative` name, as a ball's or a choice's do: a solid
 * ball's branch, a hollow ball's, or a choice's alternative's. A token an
 * inner ball and an outer one both vary takes the inner one's value.
 */
export function scopeValues(form: PatternForm, within: string | null, alternative: string | null, scope: readonly string[]): Record<string, string> {
  const values: Record<string, string> = {};
  let depth = scope.length - 1;
  let at: { within: string | null; alternative: string | null } | undefined = { within, alternative };
  // Each step goes one place outward; a form is a tree, so no more steps than it has balls and choices.
  for (let steps = form.balls.length + form.choices.length; at && at.within !== null && steps > 0; steps--) {
    const element: string = at.within;
    if (at.alternative !== null) {
      at = form.choices.find((choice) => choice.element === element);
      continue;
    }
    const ball = form.balls.find((each) => each.element === element);
    if (ball?.kind === 'many') {
      const key = scope[depth--] ?? '';
      const written = key.slice(key.indexOf(':') + 1);
      const columns = columnsOf(ball);
      const cells = columns.length <= 1 ? [written] : written.split('\t');
      columns.forEach((token, column) => {
        if (!(token in values)) values[token] = cells[column] ?? '';
      });
    }
    at = ball;
  }
  return values;
}

/** The balls and choices inside `ball`'s branch, at any depth, through the alternatives of a choice too. */
function ballsBelow(form: PatternForm, ball: FormBall): Set<string> {
  const below = new Set<string>();
  const visit = (outer: string) => {
    for (const inner of [...form.balls, ...form.choices]) {
      if (inner.within !== outer || below.has(inner.element)) continue;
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
 * following its text, but among lines with the same text: each of those
 * keeps its own (#1770), `caret`, where the field's caret is after the
 * change, telling which of them went. Nothing already answered for the new
 * text is replaced.
 */
export function carriedOver(
  form: PatternForm,
  answers: PatternAnswers,
  ball: FormBall,
  scope: readonly string[],
  before: string,
  after: string,
  caret?: number,
): PatternAnswers {
  const lines = movedLines(ball, before, after, caret);
  if (lines.same.size === 0 && lines.changed.size === 0) return answers;
  const below = ballsBelow(form, ball);
  const moved = <T>(entries: Record<string, T>) => movedBelow(entries, below, scope, lines);
  return { ...answers, lists: moved(answers.lists), hollow: moved(answers.hollow), chosen: moved(answers.chosen) };
}

/**
 * A list as it was before the last deletion made in it, and what that made:
 * the text from `start` to `end` of `text` has gone, letter by letter or at
 * once.
 */
export interface ListDeletion<T> {
  text: string;
  answers: PatternAnswers;
  selected: Record<string, T>;
  start: number;
  end: number;
  made: { answers: PatternAnswers; selected: Record<string, T> };
}

/**
 * The answers, and the lines selected, once solid ball `ball`'s list, asked
 * for `scope`, is edited to `after`, as {@link carriedOver} and
 * {@link selectionCarriedOver} have them. A deletion that goes on from
 * `last`, nothing else changed since, is one with it: letter by letter, two
 * lines with the same text are one line while the break between them is
 * gone, and only the whole deletion tells which of them is left (#1770).
 * `deletion` is what the next edit may go on from.
 */
export function listEdited<T extends { line: string }>(
  form: PatternForm,
  now: { answers: PatternAnswers; selected: Record<string, T> },
  ball: FormBall,
  scope: readonly string[],
  after: string,
  caret: number,
  last: ListDeletion<T> | null,
): { answers: PatternAnswers; selected: Record<string, T>; deletion: ListDeletion<T> | null } {
  const key = answerKey(ball.element, scope);
  const deleted = (text: string) => {
    const end = text.length - (after.length - caret);
    return end > caret && text.startsWith(after.slice(0, caret)) && text.endsWith(after.slice(caret)) ? end : null;
  };
  const text = heldAt(now.answers.lists, key) ?? '';
  const whole = last && last.made.answers === now.answers && last.made.selected === now.selected && deleted(text) !== null ? deleted(last.text) : null;
  const from = last && whole !== null && caret <= last.start && whole >= last.end ? last : { text, ...now };
  const answers = carriedOver(form, { ...from.answers, lists: { ...from.answers.lists, [key]: after } }, ball, scope, from.text, after, caret);
  const selected = selectionCarriedOver(form, from.selected, ball, scope, from.text, after, caret);
  const end = deleted(from.text);
  return {
    answers,
    selected,
    deletion: end === null ? null : { text: from.text, answers: from.answers, selected: from.selected, start: caret, end, made: { answers, selected } },
  };
}

/**
 * How a list's lines have new keys: `same`, among lines with the same text,
 * each key that is another's now, every one of them given and taken once;
 * `changed`, after those, a line whose text alone changed, old key to new.
 */
interface MovedLines {
  same: Map<string, string>;
  changed: Map<string, string>;
}

/** The lines of a list that are not blank, as a line's key writes them, whether they fit the columns or not. */
function writtenLines(text: string, columns: readonly string[]): string[] {
  return text
    .split(/\r\n|\r|\n/)
    .filter((line) => line.trim() !== '')
    .map((line) => (columns.length <= 1 ? [line] : line.split('\t')).map((cell) => cell.trim()).join('\t'));
}

/** How often each line is in `lines`. */
function counted(lines: readonly string[]): Map<string, number> {
  const times = new Map<string, number>();
  for (const line of lines) times.set(line, (times.get(line) ?? 0) + 1);
  return times;
}

/** The key of each line of `lines`, as {@link readList} gives it. */
function lineKeys(lines: readonly string[]): string[] {
  const seen = new Map<string, number>();
  return lines.map((line) => {
    const times = (seen.get(line) ?? 0) + 1;
    seen.set(line, times);
    return `${times}:${line}`;
  });
}

/**
 * How many lines of `after` that are not blank stand whole below `caret`,
 * where a change of `before` ended: what follows the caret was there before.
 */
function linesBelow(before: string, after: string, caret: number): number {
  const rest = after.slice(caret);
  if (!before.endsWith(rest)) return 0;
  const starts = (text: string) => rest.length === text.length || /[\r\n]/.test(text[text.length - rest.length - 1] ?? '');
  const lines = rest.split(/\r\n|\r|\n/);
  return (starts(before) && starts(after) ? lines : lines.slice(1)).filter((line) => line.trim() !== '').length;
}

/** How the lines of solid ball `ball`'s list have moved from `before` to `after`. */
function movedLines(ball: FormBall, before: string, after: string, caret: number | undefined): MovedLines {
  const columns = columnsOf(ball);
  const old = writtenLines(before, columns);
  const now = writtenLines(after, columns);
  const most = Math.min(old.length, now.length);
  const alike = (end: number) => old[old.length - 1 - end] === now[now.length - 1 - end];
  // What stands after the change, then what stands before it.
  const below = Math.min(caret === undefined ? 0 : linesBelow(before, after, caret), most);
  let end = 0;
  while (end < below && alike(end)) end++;
  let start = 0;
  while (start < most - end && old[start] === now[start]) start++;
  while (end < most - start && alike(end)) end++;
  // Between them, a line is the one in its place, where none was added or removed.
  const rows: [number, number][] = [];
  for (let row = 0; row < start; row++) rows.push([row, row]);
  if (old.length === now.length) for (let row = start; row < old.length - end; row++) rows.push([row, row]);
  for (let row = end; row > 0; row--) rows.push([old.length - row, now.length - row]);

  const [oldKeys, nowKeys] = [lineKeys(old), lineKeys(now)];
  const [oldTimes, nowTimes] = [counted(old), counted(now)];
  const times = (line: string) => [oldTimes.get(line) ?? 0, nowTimes.get(line) ?? 0] as const;
  const same = new Map<string, string>();
  const changes: [string, string][] = [];
  for (const [from, to] of rows) {
    const [was, is] = [old[from] ?? '', now[to] ?? ''];
    const [oldKey, nowKey] = [oldKeys[from] ?? '', nowKeys[to] ?? ''];
    if (was === is) same.set(oldKey, nowKey);
    else if (times(was)[0] > times(was)[1] && times(is)[1] > times(is)[0]) changes.push([oldKey, nowKey]);
  }
  // A line that went leaves its answers at a key no line has, where one put back finds them.
  for (const line of oldTimes.keys()) {
    const keys = Array.from({ length: Math.max(...times(line)) }, (_, at) => `${at + 1}:${line}`);
    const taken = new Set(keys.map((key) => same.get(key)));
    const free = keys.filter((key) => !taken.has(key));
    for (const key of keys) {
      const next = same.get(key) ?? free.shift() ?? key;
      if (next === key) same.delete(key);
      else same.set(key, next);
    }
  }
  return { same, changed: new Map(changes.map(([from, to]) => [same.get(from) ?? from, to])) };
}

/** `key` with the line it is inside of, of the list asked for `scope`, named by its key in `lines`; null when it is in none of them. */
function keyInLine(key: string, below: ReadonlySet<string>, scope: readonly string[], lines: ReadonlyMap<string, string>): string | null {
  const parts = keyParts(key);
  if (!parts) return null;
  const [element, ...rest] = parts;
  const line = rest[scope.length];
  if (element === undefined || !below.has(element) || line === undefined || !scope.every((part, depth) => rest[depth] === part)) return null;
  const next = lines.get(line);
  return next === undefined ? null : answerKey(element, [...scope, next, ...rest.slice(scope.length + 1)]);
}

/**
 * `entries` with each scoped key of an element in `below`, inside a line of
 * `lines` of the list asked for `scope`, moved to that line's new key; where
 * its text changed, what is already at the new key is kept, an empty list or
 * nothing chosen being nothing.
 */
function movedBelow<T>(entries: Record<string, T>, below: ReadonlySet<string>, scope: readonly string[], lines: MovedLines): Record<string, T> {
  const out: Record<string, T> = Object.fromEntries(Object.entries(entries).map(([key, value]) => [keyInLine(key, below, scope, lines.same) ?? key, value]));
  for (const [key, value] of Object.entries(out)) {
    const target = keyInLine(key, below, scope, lines.changed);
    if (target === null) continue;
    const there: unknown = heldAt(out, target);
    if (there !== undefined && there !== '' && !(Array.isArray(there) && there.length === 0)) continue;
    out[target] = value;
    delete out[key];
  }
  return out;
}

/**
 * The line selected in each master–detail (#894), by its list's answer key,
 * once solid ball `ball`'s list, asked for `scope`, has changed from
 * `before` to `after`, as {@link carriedOver} the answers: a line whose text
 * alone changed stays selected under its new key, in this list and in the
 * lists inside it.
 */
export function selectionCarriedOver<T extends { line: string }>(
  form: PatternForm,
  selected: Record<string, T>,
  ball: FormBall,
  scope: readonly string[],
  before: string,
  after: string,
  caret?: number,
): Record<string, T> {
  const lines = movedLines(ball, before, after, caret);
  if (lines.same.size === 0 && lines.changed.size === 0) return selected;
  const out = movedBelow(selected, ballsBelow(form, ball), scope, lines);
  const own = answerKey(ball.element, scope);
  const mine = heldAt(out, own);
  if (mine) {
    const line = lines.same.get(mine.line) ?? mine.line;
    out[own] = { ...mine, line: lines.changed.get(line) ?? line };
  }
  return out;
}
