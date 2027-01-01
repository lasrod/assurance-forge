// A kind of problem hidden, or shown again, as a step of Undo (#2023). The
// Problems panel's filters are the user's view, not the case: the core knows
// nothing of them, so Ctrl+Z straight after Hide problems like this took
// back an edit of the case instead. Each change of the kinds is kept here
// with the edit, or the decision on a finding, that Undo would have taken
// back then: while that is still next, or nothing was done since, the
// change of the filters was done after it, and goes first.

import { useCallback, useEffect, useRef, useState } from 'react';
import type { History } from '../core/Core';
import type { ProblemFilters } from './layout';

/** One change of the kinds hidden. */
interface Step {
  before: ProblemFilters;
  after: ProblemFilters;
  /** Tells it from every other, the later the higher. */
  at: number;
  /** What Undo would have taken back as it was made (`nextOf`): null until the edits on their way then are answered. */
  on: string | null;
  /** How many things Undo takes back had been done by then (`done` of the document). */
  done: number;
}

/** What Undo takes back next, the case's or the review's: the same again once what came after is undone. */
const nextOf = (history: History | null): string => (history ? [history.proposal, history.undoes, history.takesBack, history.takesBackAt].join(' ') : '');

const sameSet = (a: readonly string[], b: readonly string[]) => a.length === b.length && a.every((each) => b.includes(each));
const sameKinds = (a: ProblemFilters, b: ProblemFilters) => sameSet(a.kinds, b.kinds);

/** The kinds a step hid and those it showed again. */
export interface KindsStep {
  hid: string[];
  shown: string[];
}

const madeBy = ({ before, after }: Step): KindsStep => ({
  hid: after.kinds.filter((kind) => !before.kinds.includes(kind)),
  shown: before.kinds.filter((kind) => !after.kinds.includes(kind)),
});

/** `now` with what the step from `from` to `to` changed: the severities only where it changed them. */
const stepped = (now: ProblemFilters, from: ProblemFilters, to: ProblemFilters): ProblemFilters => ({
  ...now,
  kinds: to.kinds,
  ...(sameSet(from.severities, to.severities) ? {} : { severities: to.severities }),
});

export interface FilterSteps {
  /** The filters as the user sets them. */
  change: (next: ProblemFilters) => void;
  /** Takes back the last change of the kinds if it was done after all that `history` has to undo: what that had hidden and shown again; null for none. */
  undo: (history: History | null, asked?: number) => KindsStep | 'later' | null;
  /** Tells one moment from another, for an Undo that waits its turn: a change made after `asked` is not what it was pressed for (`later`). */
  made: () => number;
  /** Whether there is any change Undo could take back: with none, Undo waits for nothing to know. */
  any: () => boolean;
  redo: (history: History | null) => KindsStep | null;
  canUndo: boolean;
  canRedo: boolean;
}

export function useFilterSteps({ filters, apply, history, settled, done, opened }: {
  filters: ProblemFilters;
  apply: (filters: ProblemFilters) => void;
  /** As drawn: what the menus offer is of it. */
  history: History | null;
  /** As it is once the edits on their way are answered; null where that is not known. */
  settled: () => Promise<History | null>;
  done: () => number;
  /** Goes up with each file opened: its steps are its own. */
  opened: number;
}): FilterSteps {
  const [past, setPast] = useState<readonly Step[]>([]);
  const [future, setFuture] = useState<readonly Step[]>([]);
  // The latest, for an Undo that waited its turn: a second one is of what the first left.
  const now = useRef({ filters, past, future, history });
  now.current = { filters, past, future, history };
  const count = useRef(0);
  const made = useCallback(() => count.current, []);
  const any = useCallback(() => now.current.past.length > 0, []);
  const applied = useRef(apply);
  applied.current = apply;
  const keep = useCallback((next: { filters?: ProblemFilters; past: readonly Step[]; future: readonly Step[] }) => {
    now.current = { ...now.current, ...next };
    setPast(next.past);
    setFuture(next.future);
    if (next.filters) applied.current(next.filters);
  }, []);
  useEffect(() => keep({ past: [], future: [] }), [opened, keep]);
  const isNext = (step: Step | undefined, history: History | null): step is Step => step !== undefined && (step.on === null ? step.done === done() : step.on === nextOf(history));
  const change = (next: ProblemFilters) => {
    const before = now.current.filters;
    if (sameKinds(before, next)) return keep({ ...now.current, filters: next });
    const at = (count.current += 1);
    keep({ filters: next, past: [...now.current.past, { at, before, after: next, on: null, done: done() }], future: [] });
    // After the edits sent before it, which may not be drawn yet.
    void settled().catch(() => null).then((history) => {
      const on = nextOf(history ?? now.current.history);
      const placed = (steps: readonly Step[]) => steps.map((step) => (step.at === at && step.on === null ? { ...step, on } : step));
      keep({ past: placed(now.current.past), future: placed(now.current.future) });
    });
  };
  /** Nothing was done since it was taken back: an edit made then ends its Redo, though that edit is undone too. */
  const isNextAgain = (step: Step | undefined, history: History | null): step is Step => step !== undefined && step.done === done() && step.on === nextOf(history);
  const undo = useCallback(
    (history: History | null, asked = Infinity) => {
      const { filters, past, future } = now.current;
      const step = past.at(-1);
      if (!isNext(step, history)) return null;
      if (step.at > asked) return 'later' as const;
      keep({ filters: stepped(filters, step.after, step.before), past: past.slice(0, -1), future: [...future, { ...step, on: nextOf(history), done: done() }] });
      return madeBy(step);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [keep, done],
  );
  const redo = useCallback(
    (history: History | null) => {
      const { filters, past, future } = now.current;
      const step = future.at(-1);
      if (!isNextAgain(step, history)) return null;
      keep({ filters: stepped(filters, step.before, step.after), past: [...past, { ...step, on: nextOf(history), done: done() }], future: future.slice(0, -1) });
      return madeBy(step);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [keep, done],
  );
  return { change, undo, made, any, redo, canUndo: isNext(past.at(-1), history), canRedo: isNextAgain(future.at(-1), history) };
}
