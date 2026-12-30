// @vitest-environment happy-dom
//
// What the status says of a mark that a finding or a challenge took away
// (PK7, CR6): each by its own words; and what an edit is held to when its
// finding changes under it (#1800).

import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import type { Core, FindingShown, Guidelines, History, Review, ReviewFinding, ReviewResult } from '../core/Core';
import type { CaseDocument } from '../document/useDocument';
import { useFindings } from './useFindings';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const said = vi.fn();
let result: ReviewResult;
let review: Review | null = null;
let reviews = 1;
/** The review the core has open: another than the page's while it is not shown yet. */
let inCore = 1;
const sent: string[] = [];
const core = {
  resolveFinding: async () => result,
  confirmFinding: async (id: string, shown: FindingShown) => {
    sent.push(`still ${id} ${shown.noLongerApplies?.reason ?? ''}`);
    settled = { revision: 4, takesBack: id } as History;
    return result;
  },
  confirmNoLonger: async (id: string, shown: FindingShown) => (sent.push(`gone ${id} ${shown.noLongerApplies?.reason ?? ''}`), result),
  takeBackFinding: async (id: string) => (sent.push(`back ${id}`), result), editFinding: async (_: string, shown: FindingShown) => (sent.push(shown.problem), result) } as unknown as Core;
const doc = {
  settledHistory: async () => settled,
  say: said,
  changeReview: async (run: (on: Core) => Promise<ReviewResult>) => (review ? run(core) : result),
  sameReview: (of: number) => async () => of === inCore,
} as unknown as CaseDocument;
const takenBack = vi.fn();
let history: History | null = null;
/** What the core answers of the history once all is settled: later than the page's while it is not read again. */
let settled: History | null = null;
let hook: ReturnType<typeof useFindings>;

function Page() {
  hook = useFindings({
    core: null as never,
    opened: 1,
    diagram: null,
    review,
    reviews,
    history,
    onTakenBack: takenBack,
    selectedElement: null,
    detailsBehind: false,
    named: null,
    passName: (_, pass) => pass ?? 'Review',
    nodeName: (id) => `Goal ${id}`,
    guidelines: {} as Guidelines,
    openGuideline: () => undefined,
    followEdit: (() => undefined) as never,
    language: 'en',
    t: (key) => key,
    doc,
  });
  return null;
}

it('says a challenge took the mark of a node challenged, not a check’s', async () => {
  const root = createRoot(document.createElement('div'));
  act(() => root.render(<Page />));
  result = { result: 'done', revision: 2, finding: 'F1', unmarked: [{ node: 'G4', pass: null, challenge: true }] };
  await act(async () => void (await hook.findingActions.reopen('F1')));
  expect(said).toHaveBeenLastCalledWith({ kind: 'challengeMarkTaken', node: 'Goal G4' });
  result = { result: 'done', revision: 3, finding: 'F1', unmarked: [{ node: 'G4', pass: 'wording' }] };
  await act(async () => void (await hook.findingActions.reopen('F1')));
  expect(said).toHaveBeenLastCalledWith({ kind: 'markTaken', node: 'G4', pass: 'wording' });
  act(() => root.unmount());
});

const finding = (problem: string) =>
  ({ id: 'F1', node: { id: 'G3', identifier: 'G3', kind: 'goal' }, profile: 'claim', guidelines: ['CL.1'], problem, repair: null, doubt: null, status: { status: 'open' } }) as unknown as ReviewFinding;
const reviewOf = (problem: string) => ({ findings: [finding(problem)], marks: [] }) as unknown as Review;

it('holds an edit to what its finding said as it began, and once refused to what it says now', async () => {
  const root = createRoot(document.createElement('div'));
  review = reviewOf('Vague.');
  act(() => root.render(<Page />));
  act(() => void hook.findingActions.edit(finding('Vague.')));
  const began = hook.filing;
  review = reviewOf('As amended.');
  act(() => root.render(<Page />));
  const save = async () => {
    let why: unknown;
    await act(async () => void (why = await hook.fileFinding(['CL.1'], 'Mine.', '', null)));
    return why;
  };
  // No answer says nothing of the finding: still what it said as the edit began.
  result = { result: 'refused', code: 'AF-REVIEW-011', arguments: [] };
  await save();
  result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F1'] };
  expect(await save()).toMatchObject({ code: 'AF-REVIEW-076' });
  // The same form: the dialog's key is of these, so what was typed is kept.
  expect(hook.filing).toMatchObject({ node: began?.node, guidelines: began?.guidelines, problem: 'Vague.' });
  result = { result: 'done', revision: 3, finding: 'F1', unmarked: [] };
  expect(await save()).toBeNull();
  expect(sent).toEqual(['Vague.', 'Vague.', 'As amended.']);
  expect(hook.filing).toBeNull();

  // Another review opened: nothing goes to it, and the edit closes once it is shown.
  sent.length = 0;
  act(() => void hook.findingActions.edit(finding('As amended.')));
  inCore = 2;
  expect(await save()).toMatchObject({ code: 'AF-REVIEW-011' });
  expect(await hook.findingActions.resolve(finding('As amended.'), '')).toMatchObject({ code: 'AF-REVIEW-011' });
  expect(sent).toEqual([]);
  reviews = 2;
  act(() => root.render(<Page />));
  expect(hook.filing).toBeNull();
  act(() => root.unmount());
});

it('takes back the decision Undo takes back next, and never goes on to another change by mistake (#1929)', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  reviews = 1;
  inCore = 1;
  review = { ...reviewOf('Vague.'), open: null };
  const page = () => act(() => root.render(<Page />));
  const back = async (only?: string) => {
    let answer: boolean | undefined;
    await act(async () => void (answer = await hook.takeBack(only)));
    return answer;
  };
  history = { revision: 4 } as History;
  settled = history;
  page();
  expect(hook.takesBack).toBeNull();
  expect(await back()).toBe(false);
  result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F1'] };
  await act(async () => void (await hook.findingActions.resolve(finding('Vague.'), 'So.')));

  // The core's answer decides, not the page's: read before the decision was drawn.
  settled = { revision: 4, takesBack: 'F1' } as History;
  result = { result: 'done', revision: 6, finding: 'F1', unmarked: [] };
  expect(await back()).toBe(true);
  expect(sent).toEqual(['back F1']);
  expect(said).toHaveBeenLastCalledWith({ kind: 'findingTakenBack', id: 'F1' });
  expect(takenBack).toHaveBeenLastCalledWith('F1');

  // The case edited since: nothing of this, so Undo goes on to it.
  history = settled;
  page();
  expect(hook.takesBack).toBe('F1');
  settled = { revision: 5 } as History;
  expect(await back()).toBe(false);
  expect(sent).toEqual(['back F1']);

  // Refused, not answered, or of a review not shown yet: said, and no other change undone.
  settled = history;
  result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F1'] };
  expect(await back()).toBe(true);
  expect(said).toHaveBeenLastCalledWith({ kind: 'editRefused', code: 'AF-REVIEW-076', about: null });
  settled = null;
  expect(await back()).toBe(true);
  settled = history;
  inCore = 2;
  sent.length = 0;
  expect(await back()).toBe(true);
  expect(said).toHaveBeenLastCalledWith({ kind: 'editRefused', code: 'AF-REVIEW-011', about: null });
  expect(sent).toEqual([]);
  inCore = 1;

  // The status line's Undo is of its own finding only.
  expect(await back('F2')).toBe(true);
  expect(sent).toEqual([]);

  // A mark it took away is said, as when a finding is opened again.
  result = { result: 'done', revision: 7, finding: 'F1', unmarked: [{ node: 'G3', pass: 'wording' }] };
  expect(await back()).toBe(true);
  expect(said).toHaveBeenLastCalledWith({ kind: 'markTaken', node: 'G3', pass: 'wording' });
  act(() => root.unmount());
});

it('waits for a decision on its way before it asks what to take back', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  review = { ...reviewOf('Vague.'), open: null };
  history = { revision: 4 } as History;
  settled = history;
  act(() => root.render(<Page />));
  result = { result: 'done', revision: 8, finding: 'F1', unmarked: [] };
  await act(async () => {
    const confirming = hook.findingActions.confirm(finding('Vague.'));
    expect(await hook.takeBack()).toBe(true);
    await confirming;
  });
  act(() => root.unmount());
});

it('confirms, or says still applies, of the word shown, and says how many are left to confirm', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  const worded = (id: string) => ({ ...finding('Vague.'), id, state: { state: 'current' }, noLongerApplies: { at: 1, by: null, client: 'codex', reason: `Fixed ${id}.`, standing: 'unknown' } }) as unknown as ReviewFinding;
  review = { ...reviewOf('Vague.'), open: null, findings: [worded('F1'), worded('F2'), worded('F3')] };
  act(() => root.render(<Page />));
  result = { result: 'done', revision: 9, finding: 'F1', unmarked: [] };
  await act(async () => void (await hook.findingActions.confirmNoLonger(worded('F1'))));
  expect(said).toHaveBeenLastCalledWith({ kind: 'findingResolved', id: 'F1', left: 2 });
  await act(async () => void (await hook.findingActions.confirm(worded('F2'))));
  expect(sent).toEqual(['gone F1 Fixed F1.', 'still F2 Fixed F2.']);
  act(() => root.unmount());
});
