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
import type { Recording } from './useReviewer';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const said = vi.fn();
let result: ReviewResult;
let review: Review | null = null;
let reviews = 1;
/** The review the core has open: another than the page's while it is not shown yet. */
let inCore = 1;
const sent: string[] = [];
/** The core answers a decision once this has settled. */
let decided: Promise<unknown> | null = null;
/** What was done that Undo takes back, counted. */
let doings = 0;
/** How often the settled history was asked for. */
let asks = 0;
const core = {
  resolveFinding: async () => result,
  confirmFinding: async (id: string, shown: FindingShown) => {
    sent.push(`still ${id} ${shown.noLongerApplies?.reason ?? ''}`);
    await decided;
    settled = { revision: 4, takesBack: id } as History;
    return result;
  },
  confirmNoLonger: async (id: string, shown: FindingShown) => (sent.push(`gone ${id} ${shown.noLongerApplies?.reason ?? ''}`), result),
  confirmTogether: async (each: { id: string; shown: FindingShown }[]) => (sent.push(`all ${each.map((one) => `${one.id} ${one.shown.noLongerApplies?.reason ?? ''}`).join(', ')}`), await decided, result),
  reopenFinding: async (id: string) => (sent.push(`reopen ${id}`), result),
  takeBackFinding: async (id: string) => (sent.push(`back ${id}`), result), editFinding: async (_: string, shown: FindingShown) => (sent.push(shown.problem), result) } as unknown as Core;
const doc = {
  settledHistory: async (answered: boolean) => ((asks += 1), expect(answered).toBe(true), settled),
  say: said,
  editsDrawn: async () => undefined,
  done: () => doings,
  changeReview: async (run: (on: Core) => Promise<ReviewResult>, more: unknown) => ((forgets = more), review ? run(core) : result),
  sameReview: (of: number) => async () => of === inCore,
} as unknown as CaseDocument;
const takenBack = vi.fn();
const confirmedAll = vi.fn();
/** What the last change of the review says it may leave otherwise. */
let forgets: unknown;
let history: History | null = null;
/** What the core answers of the history once all is settled: later than the page's while it is not read again. */
let settled: History | null = null;
let recording: Recording = { now: () => 'Ana', ask: async () => 'Ana' };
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
    onConfirmedAll: confirmedAll,
    selectedElement: { id: 'G3', identifier: 'G3', kind: 'goal', sccg: { profile: 'claim' } } as never,
    detailsBehind: false,
    recording,
    passName: (_, pass) => pass ?? 'Review',
    nodeName: (id) => `Goal ${id}`,
    guidelines: {} as Guidelines,
    openGuideline: () => undefined,
    followEdit: (() => undefined) as never,
    language: 'en',
    t: (key, values) => (key.startsWith('reviewRefused') && values && !('time' in values) ? [key, ...Object.values(values)].join(' ') : key),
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
    let answer: boolean | 'notMade' | undefined;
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
  expect(await back()).toBe('notMade');
  expect(said).toHaveBeenLastCalledWith({ kind: 'notTakenBack', id: 'F1' });
  // And what is next is read again: that decision is forgotten.
  expect(forgets).toEqual({ forgetsUndo: true });
  // Not answered: whether or not the page had read of a decision made.
  const known = history;
  sent.length = 0;
  settled = null;
  for (const drawn of [known, { revision: 4 } as History]) {
    history = drawn;
    page();
    said.mockClear();
    expect(await back()).toBe('notMade');
    expect(said.mock.calls).toEqual([[{ kind: 'editRefused', code: 'AF-REVIEW-011', about: null }]]);
  }
  expect(sent).toEqual([]);
  history = known;
  page();
  settled = history;
  inCore = 2;
  sent.length = 0;
  expect(await back()).toBe('notMade');
  expect(said).toHaveBeenLastCalledWith({ kind: 'editRefused', code: 'AF-REVIEW-011', about: null });
  expect(sent).toEqual([]);
  inCore = 1;

  // The status line's Undo is of its own finding only, and says so.
  said.mockClear();
  expect(await back('F2')).toBe('notMade');
  expect(sent).toEqual([]);
  expect(said.mock.calls).toEqual([[{ kind: 'notUndone' }]]);

  // Something done since the press, while the history is asked or the reversal waits its turn: nothing is taken back.
  for (const checks of [0, 1]) {
    said.mockClear();
    let asked = 0;
    let undone: boolean | 'notMade' | undefined;
    await act(async () => void (undone = await hook.takeBack(undefined, () => (asked += 1) <= checks)));
    expect([undone, asked, sent]).toEqual(['notMade', checks + 1, []]);
    expect(said.mock.calls).toEqual([[{ kind: 'notUndone' }]]);
  }

  // Every mark it took away is said, not the first alone.
  const unmarked = [{ node: 'G3', pass: 'wording' }, { node: 'G4', pass: 'scope' }];
  result = { result: 'done', revision: 7, finding: 'F1', unmarked, takenBack: 1 };
  expect(await back()).toBe(true);
  expect(said).toHaveBeenLastCalledWith({ kind: 'findingTakenBack', id: 'F1', marksTaken: unmarked });

  // How many is the core's to say, and which one has changed since: the page may not have read either.
  result = { result: 'done', revision: 8, finding: 'F1', unmarked: [], takenBack: 3 };
  expect(await back()).toBe(true);
  expect(said).toHaveBeenLastCalledWith({ kind: 'findingTakenBack', id: 'F1', together: 3 });
  result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F2'] };
  expect(await back()).toBe('notMade');
  expect(said).toHaveBeenLastCalledWith({ kind: 'notTakenBack', id: 'F2' });
  act(() => root.unmount());
});

it('takes back a decision on its way once it is made, and nothing where it was not (#1929)', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  review = { ...reviewOf('Vague.'), open: null };
  history = { revision: 4 } as History;
  settled = { revision: 4, takesBack: 'F1' } as History;
  act(() => root.render(<Page />));
  result = { result: 'done', revision: 8, finding: 'F1', unmarked: [] };
  /** Confirms, and undoes before the core has answered with `outcome`. */
  const undoneBefore = async (outcome: () => void) => {
    let release!: () => void;
    decided = new Promise<void>((resolve) => (release = resolve)).then(outcome);
    asks = 0;
    let undone: boolean | 'notMade' | undefined;
    await act(async () => {
      hook.findingActions.confirm(finding('Vague.')).catch(() => undefined);
      void hook.takeBack().then((done) => (undone = done));
      await new Promise((resolve) => setTimeout(resolve));
    });
    expect([asks, undone, sent.filter((each) => each.startsWith('back'))]).toEqual([0, undefined, []]);
    await act(async () => {
      release();
      await vi.waitFor(() => expect(undone).toBeDefined());
    });
    decided = null;
    return undone;
  };
  expect(await undoneBefore(() => undefined)).toBe(true);
  expect(sent).toEqual(['still F1 ', 'back F1']);
  expect(said).toHaveBeenLastCalledWith({ kind: 'findingTakenBack', id: 'F1' });

  for (const outcome of [
    () => void (result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F1'] }),
    () => {
      throw new Error('gone');
    },
  ]) {
    sent.length = 0;
    said.mockClear();
    expect(await undoneBefore(outcome)).toBe('notMade');
    expect(sent.filter((each) => each.startsWith('back'))).toEqual([]);
    expect(said).toHaveBeenLastCalledWith({ kind: 'notTakenBack', id: null });
  }
  act(() => root.unmount());
});

it('reopens only in the review shown, and edits none confirmed on what it said (#1929)', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  review = { ...reviewOf('Vague.'), open: null };
  act(() => root.render(<Page />));
  result = { result: 'done', revision: 8, finding: 'F1', unmarked: [] };
  inCore = 2;
  let why: unknown;
  await act(async () => void (why = await hook.findingActions.reopen('F1')));
  expect(why).toBe('reviewNotAnswered');
  expect(sent).toEqual([]);
  inCore = 1;
  await act(async () => void (why = await hook.findingActions.reopen('F1')));
  expect(why).toBeNull();
  expect(sent).toEqual(['reopen F1']);

  const confirmed = { ...finding('Vague.'), status: { status: 'resolved', at: 1, by: null, note: null, outcome: 'noLongerApplies', confirmed: true } } as unknown as ReviewFinding;
  act(() => void (why = hook.findingActions.edit(confirmed)));
  expect(why).toBe('reviewRefusedConfirmed F1');
  expect(hook.filing).toBeNull();
  act(() => root.unmount());
});

it('says the reason an agent gave since an edit began, before saving takes it away (#1929)', async () => {
  const root = createRoot(document.createElement('div'));
  review = reviewOf('Vague.');
  act(() => root.render(<Page />));
  act(() => void hook.findingActions.edit(finding('Vague.')));
  const word = { at: 1, by: null, client: 'codex', reason: 'G3 is gone.', against: null, standing: 'current' };
  review = { findings: [{ ...finding('Vague.'), noLongerApplies: word }], marks: [] } as unknown as Review;
  act(() => root.render(<Page />));
  result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F1'] };
  let why: unknown;
  const save = () => act(async () => void (why = await hook.fileFinding(['CL.1'], 'Mine.', '', null)));
  await save();
  expect(why).toEqual({ code: 'AF-REVIEW-076', text: 'reviewRefusedWordSince F1 G3 is gone.' });
  expect(hook.filing).toMatchObject({ problem: 'Vague.', shown: { noLongerApplies: { reason: 'G3 is gone.' } } });
  // Changed otherwise since: the reason has been read.
  await save();
  expect(why).toEqual({ code: 'AF-REVIEW-076', text: 'reviewRefusedChanged F1' });
  act(() => root.unmount());
});

it('confirms, or says still applies, of the word shown, and says how many are left to confirm', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  const worded = (id: string) => ({ ...finding('Vague.'), id, state: { state: 'current' }, noLongerApplies: { at: 1, by: null, client: 'codex', reason: `Fixed ${id}.`, against: null, standing: 'unknown' } }) as unknown as ReviewFinding;
  review = { ...reviewOf('Vague.'), open: null, findings: [worded('F1'), worded('F2'), worded('F3')] };
  act(() => root.render(<Page />));
  result = { result: 'done', revision: 9, finding: 'F1', unmarked: [] };
  await act(async () => void (await hook.findingActions.confirmNoLonger(worded('F1'))));
  expect(said).toHaveBeenLastCalledWith({ kind: 'findingResolved', id: 'F1', left: 2 });
  await act(async () => void (await hook.findingActions.confirm(worded('F2'))));
  expect(sent).toEqual(['gone F1 Fixed F1.', 'still F2 Fixed F2.']);
  act(() => root.unmount());
});

it('confirms those chosen in one call, each as it was read, says how many, and lists them again when refused (#1929)', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  reviews = 1;
  inCore = 1;
  history = null;
  const word = (id: string, reason: string) =>
    ({ ...finding('Vague.'), id, state: { state: 'current' }, noLongerApplies: { at: 7, by: null, client: 'Claude Code', reason, against: null, standing: 'current' } }) as unknown as ReviewFinding;
  const three = [word('F1', 'Fixed.'), word('F2', 'Split.'), word('F3', 'Named.')];
  const page = () => act(() => root.render(<Page />));
  review = { findings: three, marks: [] } as unknown as Review;
  page();
  expect(hook.confirmingAll).toBeNull();
  act(() => hook.findingActions.confirmAll(three));
  expect(hook.confirmingAll?.findings).toEqual(three);

  // The agent's word changed meanwhile: refused whole, and shown as it is now.
  review = { findings: [three[0], word('F2', 'Split in two.'), three[2]], marks: [] } as unknown as Review;
  page();
  result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F2'] };
  await act(async () => hook.confirmAll(three.slice(0, 2)));
  expect(hook.confirmingAll?.refusal).toBe('reviewRefusedChanged F2');
  expect(hook.confirmingAll?.findings[1]?.noLongerApplies?.reason).toBe('Split in two.');
  // The user has not read that one: it is not ticked for them, and the others are as they were.
  expect([...hook.confirmingAll!.left]).toEqual(['F2']);
  act(() => hook.leaveOut('F2', false));
  expect(hook.confirmingAll?.left.size).toBe(0);

  result = { result: 'done', revision: 5, finding: 'F1', unmarked: [] };
  await act(async () => hook.confirmAll(hook.confirmingAll!.findings.slice(0, 2)));
  expect(sent).toEqual(['all F1 Fixed., F2 Split.', 'all F1 Fixed., F2 Split in two.']);
  expect(said).toHaveBeenLastCalledWith({ kind: 'findingResolved', id: 'F1', left: 1, together: 2 });
  expect(hook.confirmingAll).toBeNull();
  await vi.waitFor(() => expect(confirmedAll).toHaveBeenCalledExactlyOnceWith('F1'));

  // Refused before the page has read what changed: it is unticked at once, and shown as it is once that is read.
  act(() => hook.findingActions.confirmAll(three));
  review = { findings: three, marks: [] } as unknown as Review;
  page();
  result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F2'] };
  await act(async () => hook.confirmAll(three));
  expect([...hook.confirmingAll!.left]).toEqual(['F2']);
  expect(hook.confirmingAll?.findings).toEqual(three);
  act(() => hook.leaveOut('F2', false));
  review = { findings: [three[0], word('F2', 'Split at last.'), three[2]], marks: [] } as unknown as Review;
  page();
  expect([...hook.confirmingAll!.left]).toEqual(['F2']);
  expect(hook.confirmingAll?.findings.map((each) => each.noLongerApplies?.reason)).toEqual(['Fixed.', 'Split at last.', 'Named.']);
  act(() => hook.closeConfirmAll());
  result = { result: 'done', revision: 5, finding: 'F1', unmarked: [] };

  // Closed and opened anew before the answer: that is not the new one's, which goes on as it was asked.
  for (const late of [result, { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F1'] } as ReviewResult]) {
    result = late;
    act(() => hook.findingActions.confirmAll(three));
    let release!: () => void;
    decided = new Promise<void>((resolve) => (release = resolve));
    let done!: Promise<void>;
    act(() => void (done = hook.confirmAll(three.slice(0, 2))));
    await act(async () => undefined);
    expect(hook.confirmingAll?.busy).toBe(true);
    // What was sent is of those ticked then: none is changed while it is answered.
    act(() => hook.leaveOut('F1', true));
    expect(hook.confirmingAll?.left.size).toBe(0);
    act(() => hook.closeConfirmAll());
    act(() => hook.findingActions.confirmAll(three.slice(1)));
    await act(async () => (release(), done));
    decided = null;
    expect(hook.confirmingAll).toMatchObject({ findings: three.slice(1), refusal: null, busy: false });
    act(() => hook.closeConfirmAll());
  }
  await new Promise((resolve) => setTimeout(resolve, 100));
  expect(confirmedAll).toHaveBeenCalledOnce();
  act(() => root.unmount());
});

it('asks for a name before anything is recorded with none, and records nothing without one, or once another review is open (#1925)', async () => {
  const root = createRoot(document.createElement('div'));
  const by: string[] = [];
  const recorded = (what: string, at: number) => async (...args: unknown[]) => (by.push(`${what} ${args[at]}`), result);
  Object.assign(core, {
    fileFinding: recorded('file', 4), markNothingFound: recorded('mark', 2), removeMark: async () => (by.push('unmark'), result), decideChange: recorded('decide', 4),
    acceptSuggestion: recorded('suggested', 3), resolveFinding: recorded('resolve', 2), resolveChallenge: recorded('end', 3), confirmNoLonger: recorded('gone', 2), confirmTogether: recorded('all', 1),
  });
  let given: string | null = null;
  let asked = 0;
  recording = { now: () => null, ask: async () => ((asked += 1), given) };
  result = { result: 'refused', code: 'AF-REVIEW-011', arguments: [] };
  review = { findings: [], marks: [] } as unknown as Review;
  reviews = inCore = 1;
  act(() => root.render(<Page />));
  const report = { artifact: 'a', question: 'q', name: 'A' } as never;
  const all = async () => {
    act(() => hook.startFiling(['CL.1'], 'Mine.'));
    act(() => hook.findingActions.confirmAll([finding('Vague.')]));
    await act(async () => {
      await hook.fileFinding(['CL.1'], 'Mine.', '', null);
      await hook.marking('G3', 'G3', 'wording', true);
      await hook.decideOn(report, 'stands' as never, '');
      await hook.acceptOn(report, { at: 1, verdict: 'stands' } as never);
      await hook.findingActions.resolve(finding('Vague.'), 'Done.');
      await hook.findingActions.resolveChallenge(finding('Vague.'), 'refuted', 'Done.');
      await hook.findingActions.confirmNoLonger(finding('Vague.'));
      await hook.confirmAll([finding('Vague.')]);
    });
  };
  await all();
  expect([asked, by]).toEqual([8, []]);
  // The filing and the list to confirm stay for another try.
  expect([hook.filing === null, hook.confirmingAll === null]).toEqual([false, false]);
  given = 'Bo';
  inCore = 2;
  await all();
  expect(by).toEqual([]);
  inCore = 1;
  await all();
  expect(by).toEqual(['file Bo', 'mark Bo', 'decide Bo', 'suggested Bo', 'resolve Bo', 'end Bo', 'gone Bo', 'all Bo']);
  // What is recorded as nobody's asks for none.
  asked = 0;
  await act(async () => void (await hook.marking('G3', 'G3', 'wording', false)));
  await act(async () => void (await hook.findingActions.reopen('F1')));
  expect(asked).toBe(0);
  recording = { now: () => 'Ana', ask: async () => 'Ana' };
  act(() => root.unmount());
});

it('an Undo pressed for a decision is used up where that is refused before its turn, and the next goes on (#1997)', async () => {
  const root = createRoot(document.createElement('div'));
  sent.length = 0;
  said.mockClear();
  review = { ...reviewOf('Vague.'), open: null };
  // The case was edited before the decision: that is what Undo would go on to.
  history = { revision: 4 } as History;
  act(() => root.render(<Page />));
  let release!: () => void;
  decided = new Promise<void>((resolve) => (release = resolve));
  result = { result: 'refused', code: 'AF-REVIEW-076', arguments: ['F1'] };
  let going: ReturnType<typeof hook.onItsWay> = null;
  await act(async () => {
    hook.findingActions.confirm(finding('Vague.')).catch(() => undefined);
    going = hook.onItsWay();
    // An edit sent after it is what Undo is of.
    doings += 1;
    expect(hook.onItsWay()).toBeNull();
    doings -= 1;
    release();
    await new Promise((resolve) => setTimeout(resolve));
  });
  decided = null;
  expect(going).not.toBeNull();
  expect(hook.onItsWay()).toBeNull();
  settled = { revision: 4 } as History;
  const undone = async () => {
    let answer: boolean | 'notMade' | undefined;
    await act(async () => void (answer = await hook.takeBack(undefined, () => true, going)));
    return answer;
  };
  expect(await undone()).toBe('notMade');
  expect(said.mock.calls).toEqual([[{ kind: 'notTakenBack', id: null }]]);
  // Pressed twice: the second is of the edit before it.
  expect(await undone()).toBe(false);
  expect(said).toHaveBeenCalledOnce();
  expect(sent.filter((each) => each.startsWith('back'))).toEqual([]);
  act(() => root.unmount());
});
