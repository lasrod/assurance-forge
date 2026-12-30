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
  takeBackFinding: async (id: string) => (sent.push(`back ${id}`), result), editFinding: async (_: string, shown: FindingShown) => (sent.push(shown.problem), result) } as unknown as Core;
let decidedOn: CaseDocument['decidedOn'] = null;
const doc = {
  settledHistory: async () => history,
  say: said,
  changeReview: async (run: (on: Core) => Promise<ReviewResult>) => (review ? run(core) : result),
  sameReview: (of: number) => async () => of === inCore,
} as unknown as CaseDocument;
const takenBack = vi.fn();
let history: History | null = null;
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
    doc: { ...doc, decidedOn } as CaseDocument,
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

it('takes back the last decision on a finding only while it is the last thing done (#1929)', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  reviews = 1;
  inCore = 1;
  review = { ...reviewOf('Vague.'), open: null, takesBack: 'F1' };
  history = { revision: 4 } as History;
  decidedOn = { finding: 'F1', revision: 4 };
  const page = () => act(() => root.render(<Page />));
  page();
  expect(hook.takesBack).toBe('F1');
  // The case edited since, another decision last, a proposal shown: Undo is of those.
  history = { revision: 5 } as History;
  page();
  expect(hook.takesBack).toBeNull();
  expect(await hook.takeBack()).toBe(false);
  history = { revision: 4 } as History;
  review = { ...review, takesBack: 'F2' };
  page();
  expect(hook.takesBack).toBeNull();
  review = { ...review, takesBack: 'F1', open: 'P1' };
  page();
  expect(hook.takesBack).toBeNull();
  expect(sent).toEqual([]);

  review = { ...review, open: null };
  page();
  result = { result: 'done', revision: 6, finding: 'F1', unmarked: [] };
  await act(async () => expect(await hook.takeBack()).toBe(true));
  expect(sent).toEqual(['back F1']);
  expect(said).toHaveBeenLastCalledWith({ kind: 'findingTakenBack', id: 'F1' });
  expect(takenBack).toHaveBeenCalledWith('F1');
  act(() => root.unmount());
});
