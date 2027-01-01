// @vitest-environment happy-dom
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import { useTurns, type Turns } from './useTurns';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

it('does each in turn, and says one that fails without holding up the next (#1929)', async () => {
  const failed = vi.fn();
  let turns!: Turns;
  function Page() {
    turns = useTurns(failed);
    return null;
  }
  const root = createRoot(document.createElement('div'));
  act(() => root.render(<Page />));
  const done: string[] = [];
  let fail!: () => void;
  turns.inTurn(() => new Promise<void>((_, reject) => (fail = () => reject(new Error('gone')))));
  turns.inTurn(() => void done.push('next'));
  await Promise.resolve();
  expect(turns.busy()).toBe(true);
  expect(done).toEqual([]);
  expect(failed).not.toHaveBeenCalled();
  fail();
  await vi.waitFor(() => expect(turns.busy()).toBe(false));
  expect(failed).toHaveBeenCalledTimes(1);
  expect(done).toEqual(['next']);
  act(() => root.unmount());
});
