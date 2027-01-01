// @vitest-environment happy-dom
//
// A kind of problem hidden, or shown again, as a step of Undo (#2023): it
// goes before an edit of the case only where it was done after it.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import type { History } from '../core/Core';
import { DEFAULT_FILTERS, type ProblemFilters } from './layout';
import { useFilterSteps, type FilterSteps, type KindsStep } from './useFilterSteps';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root;
let steps: FilterSteps;
let filters: ProblemFilters;
let history: History;
let done: number;
let opened: number;

function Uses() {
  steps = useFilterSteps({ filters, apply: (next) => (filters = next), history, done: () => done, opened });
  return null;
}
const hid = (...kinds: string[]): KindsStep => ({ hid: kinds, shown: [] });
const shownAgain = (...kinds: string[]): KindsStep => ({ hid: [], shown: kinds });
const draw = () => act(() => root.render(<Uses />));
/** An edit of the case, by the revision it made; an Undo leaves the one before it. */
const edited = (undoes: number) => {
  history = { proposal: null, undoes } as unknown as History;
  draw();
};
const edit = (undoes: number) => {
  done += 1;
  edited(undoes);
};
const kinds = (...kinds: string[]) => {
  act(() => steps.change({ ...filters, kinds }));
  draw();
};
const undo = () => {
  let was: KindsStep | null = null;
  act(() => void (was = steps.undo(history)));
  draw();
  return was;
};
const redo = () => {
  let was: KindsStep | null = null;
  act(() => void (was = steps.redo(history)));
  draw();
  return was;
};

beforeEach(() => {
  root = createRoot(document.createElement('div'));
  filters = DEFAULT_FILTERS;
  done = 0;
  opened = 1;
  edited(2);
});
afterEach(() => act(() => root.unmount()));

it('each hide and show is taken back in turn, then the case’s edits', () => {
  kinds('A');
  kinds();
  kinds('A');
  expect(steps.canUndo).toBe(true);
  expect([undo(), filters.kinds]).toEqual([hid('A'), []]);
  expect([undo(), filters.kinds]).toEqual([shownAgain('A'), ['A']]);
  expect([undo(), filters.kinds]).toEqual([hid('A'), []]);
  expect(steps.canUndo).toBe(false);
  expect(undo()).toBeNull();
  expect([redo(), filters.kinds]).toEqual([hid('A'), ['A']]);
});

it('an edit made after a hide goes first, and the hide once that is undone', () => {
  kinds('A');
  edit(3);
  expect(steps.canUndo).toBe(false);
  expect(undo()).toBeNull();
  expect(filters.kinds).toEqual(['A']);
  edited(2);
  expect(undo()).toEqual(hid('A'));
  // The edit before the hide undone too, its Redo goes before the hide's.
  edited(1);
  expect(redo()).toBeNull();
  edited(2);
  expect(redo()).toEqual(hid('A'));
});

it('a hide made while an edit was on its way is after it', () => {
  done += 1;
  kinds('A');
  edited(3);
  expect(undo()).toEqual(hid('A'));
});

it('a severity turned off is no step, and stays as a hide is taken back', () => {
  kinds('A');
  act(() => steps.change({ ...filters, severities: ['info'] as never }));
  draw();
  expect(undo()).toEqual(hid('A'));
  expect(filters).toEqual({ ...DEFAULT_FILTERS, kinds: [], severities: ['info'] });
});

it('an edit made after a hide was undone ends its Redo, though the edit is undone too', () => {
  kinds('A');
  expect(undo()).toEqual(hid('A'));
  edit(3);
  edited(2);
  expect(steps.canRedo).toBe(false);
  expect(redo()).toBeNull();
});

it('a later decision on the same finding goes before the hide', () => {
  const decided = (takesBackAt: number) => {
    history = { proposal: null, undoes: 2, takesBack: 'F1', takesBackAt } as unknown as History;
    draw();
  };
  decided(0);
  kinds('A');
  done += 1;
  decided(1);
  expect(undo()).toBeNull();
  decided(0);
  expect(undo()).toEqual(hid('A'));
});

it('another file opened has no steps of the one before', () => {
  kinds('A');
  opened = 2;
  draw();
  expect(steps.canUndo).toBe(false);
  expect(undo()).toBeNull();
});
