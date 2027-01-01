// @vitest-environment happy-dom
//
// The node of a proposal chosen in the Review tab (RT9), selected on the
// diagram of that proposal, which may add it.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Core, Review } from '../core/Core';
import type { CaseDocument } from '../document/useDocument';
import { useProposals } from './useProposals';
import type { Recording } from './useReviewer';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const showNode = vi.fn();
const onReopened = vi.fn();
const nothing = () => undefined;
let held: string | null = null;
let recording: Recording = { now: () => 'Ana', ask: async () => 'Ana' };
const core = { history: async () => ({ revision: 1, proposal: held }) } as unknown as CaseDocument['core'];
const doc = { proposal: async () => 'applied', sameReview: () => async () => true } as unknown as CaseDocument;
let root: Root;
let hook: ReturnType<typeof useProposals>;
/** A test's own, in place of {@link guardSettled}. */
let guarding: ((...asked: Parameters<Parameters<typeof useProposals>[0]['guardSettled']>) => void) | null = null;
/** Nothing to ask: what is accepted is recorded, and it goes on. */
const guardSettled: Parameters<typeof useProposals>[0]['guardSettled'] = (then, accepts) => (guarding ? guarding(then, accepts) : accepts ? void accepts.make(() => true).then((made) => made && then()) : then());

function Page({ drawn, revision, proposal, accepts, chosen = null }: { chosen?: string | null; drawn: number; revision: number; proposal: string | null; accepts?: { core: CaseDocument['core']; review: Review; doc: CaseDocument } }) {
  hook = useProposals({
    core: accepts?.core ?? core,
    opened: 1,
    diagram: { revision: drawn } as unknown as CaseDocument['diagram'],
    history: { revision, proposal } as unknown as CaseDocument['history'],
    review: accepts?.review ?? null,
    reviews: 0,
    recording,
    termName: nothing as never,
    setSelected: nothing,
    showNode,
    guardSettled,
    followEdit: nothing as never,
    t: (key) => key,
    proposing: null,
    sayAt: nothing,
    onReopened,
    chosen,
    doc: accepts?.doc ?? doc,
  });
  return null;
}
const show = (page: Parameters<typeof Page>[0]) => act(async () => root.render(<Page {...page} />));

beforeEach(() => {
  vi.clearAllMocks();
  held = null;
  root = createRoot(document.createElement('div'));
});
afterEach(() => act(async () => root.unmount()));

it('waits for the proposal to be drawn, not only told by the history', async () => {
  await show({ drawn: 1, revision: 1, proposal: null });
  await act(async () => hook.proposalActions.preview('P1', 'G9'));
  await show({ drawn: 1, revision: 2, proposal: 'P1' });
  expect(showNode).not.toHaveBeenCalled();
  await show({ drawn: 2, revision: 2, proposal: 'P1' });
  expect(showNode).toHaveBeenCalledExactlyOnceWith('G9');
});

it('waits for a proposal open already, whose node is not drawn yet (#1775)', async () => {
  held = 'P1';
  await show({ drawn: 1, revision: 2, proposal: 'P1' });
  await act(async () => hook.proposalActions.preview('P1', 'G9'));
  expect(showNode).not.toHaveBeenCalled();
  await show({ drawn: 2, revision: 2, proposal: 'P1' });
  expect(showNode).toHaveBeenCalledExactlyOnceWith('G9');
  // Drawn, it is shown at once.
  await act(async () => hook.proposalActions.preview('P1', 'G8'));
  expect(showNode).toHaveBeenLastCalledWith('G8');
});

it('names the module references whose goals the marks accepted together changed, and none they left as they were (V16, #1771)', async () => {
  // BSn1 alone public, a reference to Braking stands for no goal; BG1, its
  // one top goal, public with it, for the same goal as before.
  const reference = { id: 'ref_braking', kind: 'moduleReference', identifier: 'Braking', module: 'Vehicle' };
  const publicNarrowing = { module: 'Braking', affected: [], references: [reference] };
  let made: string[] = [];
  const accepted = async (ids: string[]) => {
    made = ids.map((id) => (id === 'P1' ? 'BSn1' : 'BG1'));
    return { result: 'applied', revision: 2, element: null, created: [], changed: [], deleted: [] };
  };
  const marks = {
    history: async () => ({ revision: 1, proposal: null }),
    element: async (id: string) => {
      if (id !== 'ref_braking') return { id, public: made.includes(id), publicIn: [], publicNarrowing: made.length > 0 ? null : publicNarrowing, publicWidening: null };
      return { id, publicIn: [], reference: { goals: made.length === 0 || made.includes('BG1') ? ['BG1'] : [] } };
    },
    acceptProposal: (id: string) => accepted([id]),
    acceptChain: accepted,
  } as unknown as Core;
  let said: { modules?: object[] } | undefined;
  const proposal = async (run: (on: Core) => Promise<{ result: string }>, state: typeof said) => {
    said = state;
    return (await run(marks)).result;
  };
  const each = (id: string, node: string) => ({ id, answers: [], pattern: null, status: { status: 'open' }, state: 'current', changes: [{ command: 'setPublic', elements: [{ id: node }], created: [], texts: [] }] });
  const accepts = {
    core: marks as unknown as CaseDocument['core'],
    review: { open: null, findings: [], proposals: [each('P1', 'BSn1'), each('P2', 'BG1')] } as unknown as Review,
    doc: { proposal, sameReview: () => async () => true } as unknown as CaseDocument,
  };
  await show({ drawn: 1, revision: 1, proposal: null, accepts });
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  expect(said?.modules).toEqual([{ module: 'Braking', narrowed: true, cited: undefined, references: 'citedByAwayCiter' }]);
  made = [];
  await act(async () => void hook.acceptChain(['P1', 'P2'], []));
  expect(said?.modules).toEqual([{ module: 'Braking', narrowed: true, cited: undefined, references: undefined }]);
});

it('accepts with the findings left open beside the proposal, and those it answers that wait (#1929)', async () => {
  const told: unknown[][] = [];
  const answers = { result: 'applied', revision: 2, element: null, created: [], changed: [], deleted: [] };
  const on = {
    history: async () => ({ revision: 1, proposal: null }),
    acceptProposal: async (...given: unknown[]) => (told.push(given.slice(0, 3)), answers),
    acceptChain: async (...given: unknown[]) => (told.push(given.slice(0, 3)), answers),
  } as unknown as Core;
  const found = (id: string, status: string) => ({ id, node: { id: 'G1' }, guidelines: [], problem: `${id} is vague.`, repair: null, status: { status }, state: { state: 'current' } });
  const read = (...ids: string[]) => ids.map((id) => expect.objectContaining({ id, shown: expect.objectContaining({ problem: `${id} is vague.` }) as unknown }) as unknown);
  const each = (id: string, ids: string[]) => ({ id, answers: ids, pattern: null, status: { status: 'open' }, state: 'current', changes: [] });
  const accepts = {
    core: on as unknown as CaseDocument['core'],
    review: { open: null, findings: [found('F1', 'open'), found('F2', 'open'), found('F3', 'resolved')], proposals: [each('P1', ['F1', 'F2', 'F3']), each('P2', ['F2']), each('P3', ['F3'])] } as unknown as Review,
    doc: { proposal: async (run: (on: Core) => Promise<{ result: string }>) => (await run(on)).result, sameReview: () => async () => true } as unknown as CaseDocument,
  };
  await show({ drawn: 1, revision: 1, proposal: null, accepts });
  expect(hook.answeredOpen(['P1', 'P2']).map((finding) => finding.id)).toEqual(['F1', 'F2']);
  await act(async () => hook.proposalActions.leaveOpen('P1', 'F2', true));
  expect(hook.leftOpen(['P1', 'P2'])).toEqual(['F2']);
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  await act(async () => void hook.proposalActions.acceptNow('P3'));
  await act(async () => hook.proposalActions.leaveOpen('P1', 'F2', false));
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  await act(async () => void hook.acceptChain(['P1', 'P2'], ['F1']));
  expect(told).toEqual([
    ['P1', 'proposalResolvedNote', read('F1')],
    // Answering none that waits, it has no note to give.
    ['P3', null, []],
    ['P1', 'proposalResolvedNote', read('F1', 'F2')],
    [['P1', 'P2'], ['proposalResolvedNote', 'proposalResolvedNote'], read('F2')],
  ]);
});

it('Undo of an accept shows what the core opened again with it, and of another change nothing (#1949)', async () => {
  const asked: unknown[] = [];
  const said: unknown[] = [];
  let opens: string[] = ['P1', 'P2'];
  let outcome = 'applied';
  const accepts = {
    core,
    review: { open: null, findings: [], proposals: [{ id: 'P1', status: { status: 'accepted' } }] } as unknown as Review,
    doc: {
      sameReview: () => async () => true,
      say: (state: unknown) => said.push(state),
      editsDrawn: async () => undefined,
      // Nothing is asked before it: an edit made then would be what is undone.
      undo: async (_shown: unknown, at: number | null, reopened: (ids: string[]) => void) => (asked.push(at), opens.length > 0 && reopened(opens), outcome),
    } as unknown as CaseDocument,
  };
  await show({ drawn: 1, revision: 1, proposal: null, accepts });
  await act(async () => hook.undoCase(4));
  expect(onReopened).toHaveBeenCalledExactlyOnceWith('P1');
  opens = [];
  await act(async () => hook.undoCase(5));
  expect(said).toEqual([]);
  // The case has moved since: nothing is undone, and that is said.
  outcome = 'unchanged';
  await act(async () => hook.undoCase(4));
  expect(said).toEqual([{ kind: 'notUndone' }]);
  expect(onReopened).toHaveBeenCalledOnce();
  expect(asked).toEqual([4, 5, 4]);
});

/** Three proposals that answer F1, and F2 for P2, the last a pattern; `said` what the status says, `sent` what each accept was of. */
function answering(refusal: () => object) {
  const said: unknown[] = [];
  const sent: { id: string; shown: { problem: string } }[][] = [];
  const found = (id: string, problem: string, status = 'open') => ({ id, node: { id: 'G1' }, guidelines: [], problem, repair: null, status: { status }, state: { state: 'current' }, noLongerApplies: null });
  const accepts = async (_ids: unknown, _note: unknown, findings: (typeof sent)[number]) => (sent.push(findings), refusal());
  // The review is not asked for again to say which it was: it may have changed once more.
  const on = { history: async () => ({ revision: 1, proposal: null }), review: async () => Promise.reject(new Error('asked')), acceptProposal: accepts, acceptChain: accepts, acceptPatternProposal: accepts } as unknown as Core;
  const each = (id: string, answers: string[], pattern: object | null) => ({ id, answers, pattern, status: { status: 'open' }, state: 'current', changes: [] });
  const of = (...findings: ReturnType<typeof found>[]) => ({
    core: on as unknown as CaseDocument['core'],
    review: { open: null, findings, proposals: [each('P1', ['F1'], null), each('P2', ['F1', 'F2'], null), each('P3', ['F1'], {})] } as unknown as Review,
    doc: {
      proposal: async (run: (on: Core) => Promise<{ result: string }>) => (await run(on)).result,
      changeReview: async (run: (on: Core) => Promise<object>) => run(on),
      say: (state: unknown) => said.push(state),
      sameReview: () => async () => true,
    } as unknown as CaseDocument,
  });
  return { said, sent, found, of };
}

it('says which finding changed since it was read, as the core names it, where nothing is then accepted (#1929)', async () => {
  let named = 'F1';
  let pattern = false;
  const { said, found, of } = answering(() => ({ result: 'refused', code: 'AF-REVIEW-076', ...(pattern ? { arguments: [named] } : { finding: named }) }));
  await show({ drawn: 1, revision: 1, proposal: null, accepts: of(found('F1', 'Vague.'), found('F2', 'Names no road.')) });
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  named = 'F2';
  await act(async () => void hook.acceptChain(['P1', 'P2'], []));
  [named, pattern] = ['F1', true];
  await act(async () => void hook.proposalActions.acceptNow('P3'));
  expect(said).toEqual([
    { kind: 'notAccepted', ids: ['P1'], changed: 'F1' },
    { kind: 'notAccepted', ids: ['P1', 'P2'], changed: 'F2' },
    { kind: 'notAccepted', ids: ['P3'], changed: 'F1' },
  ]);
});

it('accepts what a finding said as its proposal was chosen, until that is refused and what it says now is shown (#1929)', async () => {
  let refuses = true;
  const { sent, found, of } = answering(() => (refuses ? { result: 'refused', code: 'AF-REVIEW-076', finding: 'F1' } : { result: 'unchanged' }));
  const accept = async (id = 'P1') => {
    await act(async () => void hook.proposalActions.acceptNow(id));
    return sent.at(-1)?.map((each) => each.shown.problem);
  };
  const [first, amended, again] = ['Vague.', 'Amended.', 'Amended again.'].map((problem) => of(found('F1', problem)));
  const at = { drawn: 1, revision: 1, proposal: null, chosen: 'P1' };
  await show({ ...at, accepts: first });
  // Its agent amends it, and it is drawn so before Accept is pressed.
  await show({ ...at, accepts: amended });
  expect(await accept()).toEqual(['Vague.']);
  // Refused, what is shown now counts, and that only.
  refuses = false;
  expect(await accept()).toEqual(['Amended.']);
  await show({ ...at, accepts: again });
  refuses = true;
  expect(await accept()).toEqual(['Amended.']);
  // Withdrawn, it is refused as well, and then no longer asked about.
  await show({ ...at, accepts: of(found('F1', 'Amended again.', 'withdrawn')) });
  expect(await accept()).toEqual(['Amended again.']);
  expect(await accept()).toEqual([]);
  // Refused before the page has read what it says now: still refused until that is shown.
  await show({ ...at, chosen: null, accepts: first });
  await show({ ...at, accepts: first });
  expect(await accept()).toEqual(['Vague.']);
  expect(await accept()).toEqual(['Vague.']);
  await show({ ...at, accepts: amended });
  refuses = false;
  expect(await accept()).toEqual(['Amended.']);
  // The dialog that accepts several is of what was shown as it opened.
  const two = (problem: string) => of(found('F1', 'Vague.'), found('F2', problem));
  await show({ ...at, chosen: null, accepts: two('Names no road.') });
  await act(async () => hook.setDeciding({ id: 'P2', how: 'acceptChain' }));
  await show({ ...at, chosen: null, accepts: two('Amended.') });
  await act(async () => void hook.acceptChain(['P1', 'P2'], []));
  expect(sent.at(-1)?.map((each) => each.shown.problem)).toEqual(['Vague.', 'Names no road.']);
  // Of that only, whatever was shown as one of them was chosen.
  await show({ ...at, accepts: first });
  await show({ ...at, accepts: amended });
  await act(async () => hook.setDeciding({ id: 'P1', how: 'acceptChain' }));
  await show({ ...at, accepts: again });
  await act(async () => void hook.acceptChain(['P1'], []));
  expect(sent.at(-1)?.map((each) => each.shown.problem)).toEqual(['Amended.']);
});

it('resolves no finding that waits only since the proposal was chosen, or the dialog opened, before it was read (#1929)', async () => {
  const { said, sent, found, of } = answering(() => ({ result: 'unchanged' }));
  const [resolved, waits] = ['resolved', 'open'].map((status) => of(found('F1', 'Vague.', status)));
  const at = { drawn: 1, revision: 1, proposal: null, chosen: 'P1' };
  await show({ ...at, accepts: resolved });
  await show({ ...at, accepts: waits });
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  expect(sent).toEqual([]);
  expect(said).toEqual([{ kind: 'notAccepted', ids: ['P1'], changed: 'F1' }]);
  // Once: it has been said, and is shown.
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  expect(sent.at(-1)?.map((each) => each.id)).toEqual(['F1']);

  sent.length = said.length = 0;
  await show({ ...at, accepts: resolved });
  await act(async () => hook.setDeciding({ id: 'P1', how: 'acceptChain' }));
  await show({ ...at, accepts: waits });
  await act(async () => void hook.acceptChain(['P1', 'P2'], []));
  expect(sent).toEqual([]);
  expect(said).toEqual([{ kind: 'notAccepted', ids: ['P1', 'P2'], changed: 'F1' }]);
  // Left open there, it needs no reading.
  await act(async () => hook.setDeciding({ id: 'P1', how: 'acceptChain' }));
  await act(async () => void hook.acceptChain(['P1', 'P2'], ['F1']));
  expect(sent).toEqual([[]]);

  // A proposal opened again, by Undo or Reopen, is read anew with its findings.
  sent.length = said.length = 0;
  const accepted = of(found('F1', 'Vague.', 'resolved'));
  Object.assign(accepted.review.proposals[0]!, { status: { status: 'accepted' } });
  await show({ ...at, chosen: null, accepts: accepted });
  await show({ ...at, accepts: accepted });
  await show({ ...at, accepts: waits });
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  expect([said, sent.length]).toEqual([[], 1]);
});

it('says so where a pattern that is not opened cannot be put back as it was (#1949)', async () => {
  const { said, found, of } = answering(() => ({ result: 'done', revision: 2 }));
  const accepts = of(found('F1', 'Vague.'));
  let reopens: object = { result: 'done', revision: 3 };
  Object.assign(accepts.core as object, { reopenProposal: async () => reopens });
  await show({ drawn: 1, revision: 1, proposal: null, accepts });
  const backs: ((saved: boolean) => Promise<void>)[] = [];
  guarding = (_then, given) => given && backs.push(given.back);
  await act(async () => void hook.proposalActions.acceptNow('P3'));
  guarding = null;
  await act(async () => backs[0]!(false));
  expect(said).toEqual([]);
  // The file just saved has it accepted: said, after what the edits say of themselves (#1997).
  let draw: () => void = () => undefined;
  Object.assign(accepts.doc, { editsDrawn: () => new Promise<void>((resolve) => (draw = resolve)) });
  await act(async () => backs[0]!(true));
  expect(said).toEqual([]);
  await act(async () => draw());
  expect(said.splice(0)).toEqual([{ kind: 'savedAsAccepted', id: 'P3' }]);
  // Saved again before that was drawn, the file is as the review is.
  const { history } = accepts.core as unknown as { history: () => Promise<object> };
  Object.assign(accepts.core as object, { history: async () => ({ ...(await history()), reviewModified: false }) });
  await act(async () => backs[0]!(true));
  await act(async () => draw());
  expect(said).toEqual([]);
  // Left accepted, as the file has it.
  reopens = { result: 'refused', code: 'AF-REVIEW-011', arguments: [] };
  for (const saved of [false, true]) {
    await act(async () => backs[0]!(saved));
    expect(said.splice(0)).toEqual([{ kind: 'patternNotOpened', id: 'P3' }]);
  }
});

it('asks for a name before a proposal is begun or decided with none, and does neither without one (#1925)', async () => {
  const by: string[] = [];
  const recorded = (what: string, at: number, answer: object) => async (...args: unknown[]) => (by.push(`${what} ${args[at]}`), answer);
  const applied = { result: 'applied', revision: 2, element: null, created: [], changed: [], deleted: [] };
  const done = { result: 'done', revision: 2 };
  const on = {
    history: async () => ({ revision: 1, proposal: null }),
    startProposal: recorded('start', 1, applied),
    acceptProposal: recorded('accept', 3, applied),
    acceptChain: recorded('chain', 3, applied),
    acceptPatternProposal: recorded('pattern', 3, { result: 'refused', code: 'x', arguments: [] }),
    rejectProposal: recorded('reject', 1, done),
  } as unknown as Core;
  const each = (id: string, pattern: object | null) => ({ id, answers: [], pattern, status: { status: 'open' }, state: 'current', changes: [] });
  const accepts = {
    core: on as unknown as CaseDocument['core'],
    review: { open: null, findings: [], proposals: [each('P1', null), each('P2', null), each('P3', {})] } as unknown as Review,
    doc: {
      proposal: async (run: (on: Core) => Promise<{ result: string }>) => (await run(on)).result,
      changeReview: async (run: (on: Core) => Promise<object>) => run(on),
      say: nothing,
      sameReview: () => async () => true,
    } as unknown as CaseDocument,
  };
  let given: string | null = null;
  recording = { now: () => null, ask: async () => given };
  await show({ drawn: 1, revision: 1, proposal: null, accepts });
  const all = async () => {
    await act(async () => hook.startProposal(null, null));
    await act(async () => void (await hook.proposalActions.acceptNow('P1')));
    await act(async () => void (await hook.proposalActions.acceptNow('P3')));
    await act(async () => hook.setDeciding({ id: 'P1', how: 'acceptChain' }));
    await act(async () => void (await hook.acceptChain(['P1', 'P2'], [])));
  };
  await all();
  expect(by).toEqual([]);
  // The question stays, for another try.
  expect(hook.deciding).not.toBeNull();
  await act(async () => void (await hook.rejectProposal('P2', '')));
  expect(by).toEqual([]);
  given = 'Bo';
  await all();
  await act(async () => void (await hook.rejectProposal('P2', '')));
  expect(by).toEqual(['start Bo', 'accept Bo', 'pattern Bo', 'chain Bo', 'reject Bo']);
  expect(hook.deciding).toBeNull();
  recording = { now: () => 'Ana', ask: async () => 'Ana' };
});
