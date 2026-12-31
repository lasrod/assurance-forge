// @vitest-environment happy-dom
//
// The name is asked for while there is none, and only one that says
// something is kept (#1925); and whose names a review holds.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import type { Review } from '../core/Core';
import { afterReturn } from '../design';
import { loadReviewer, reviewersOf } from './reviewer';
import { useReviewer } from './useReviewer';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root;
let hook: ReturnType<typeof useReviewer>;
function Page() {
  hook = useReviewer();
  return null;
}
const open = async () => {
  root = createRoot(document.createElement('div'));
  await act(async () => root.render(<Page />));
};
/** Once the dialog has given the focus back. */
const settled = () => act(async () => void (await new Promise<void>(afterReturn)));
beforeEach(() => localStorage.clear());
afterEach(() => act(async () => root.unmount()));

it('asks while there is none, answers null when none is given, and keeps the one that is', async () => {
  await open();
  const { recording } = hook;
  expect(recording.now()).toBeNull();
  let answer: string | null | undefined;
  const ask = () => act(async () => void recording.ask().then((name) => (answer = name)));
  await ask();
  expect(hook.naming).toBe(true);
  // Nothing but spaces is not saved: it is still asked for.
  await act(async () => hook.save('   '));
  expect([hook.naming, answer]).toEqual([true, undefined]);
  await act(async () => hook.cancel());
  await settled();
  expect([hook.naming, answer]).toEqual([false, null]);
  await ask();
  await act(async () => hook.save(' Bo '));
  await settled();
  // To what asked before it was given too, whatever it was drawn with.
  expect([answer, recording.now(), hook.name, loadReviewer()]).toEqual(['Bo', 'Bo', 'Bo', 'Bo']);
  // Set, it is not asked for; and a change given up keeps it.
  await ask();
  expect([hook.naming, answer]).toEqual([false, 'Bo']);
  await act(async () => hook.startNaming());
  await act(async () => hook.cancel());
  expect(recording.now()).toBe('Bo');
});

it('takes a name of nothing but spaces, kept by an earlier release, for none', async () => {
  localStorage.setItem('assurance-forge.reviewer.v1', '  ');
  await open();
  expect(hook.name).toBeNull();
});

it('finds everyone who filed, marked, asked or decided, each once, and no agent', async () => {
  await open();
  const finding = (more: object) => ({ reviewer: null, client: null, status: { status: 'open' }, stillApplies: null, noLongerApplies: null, ...more });
  const review = {
    findings: [
      finding({ reviewer: 'Cy' }),
      finding({ client: 'Claude Code' }),
      finding({ status: { status: 'resolved', by: 'Bo' } }),
      finding({ stillApplies: { by: 'Di' } }),
      finding({ noLongerApplies: { by: 'Ed', client: 'Claude Code' } }),
    ],
    marks: [{ by: 'Fay' }, { by: null, client: 'Codex' }],
    assessments: [{ by: 'Cy' }],
    requests: [{ by: 'Gus' }],
    decisions: [{ decision: { by: 'Hal', suggestedBy: 'Codex' } }],
    proposals: [
      { by: null, status: { status: 'accepted', by: 'Ana' } },
      { by: 'Ivy', status: { status: 'open' } },
    ],
  } as unknown as Review;
  expect(reviewersOf(review)).toEqual(['Ana', 'Bo', 'Cy', 'Di', 'Ed', 'Fay', 'Gus', 'Hal', 'Ivy']);
});
