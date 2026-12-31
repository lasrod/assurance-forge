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

function Page({ drawn, revision, proposal, accepts }: { drawn: number; revision: number; proposal: string | null; accepts?: { core: CaseDocument['core']; review: Review; doc: CaseDocument } }) {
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
    guardSettled: (then) => then(),
    followEdit: nothing as never,
    t: (key) => key,
    proposing: null,
    sayAt: nothing,
    onReopened,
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
  const found = (id: string, status: string) => ({ id, status: { status }, state: { state: 'current' } });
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
    ['P1', 'proposalResolvedNote', ['F2']],
    // Answering none that waits, it has no note to give.
    ['P3', null, []],
    ['P1', 'proposalResolvedNote', []],
    [['P1', 'P2'], ['proposalResolvedNote', 'proposalResolvedNote'], ['F1']],
  ]);
});

it('Undo of an accept opens again what it accepted, and of another change nothing (#1949)', async () => {
  const told: string[] = [];
  let undoes: string[] | undefined = ['P1', 'P2'];
  let refuses = false;
  let asks = 0;
  const said: unknown[] = [];
  const accepts = {
    core,
    review: { open: null, findings: [], proposals: [{ id: 'P1', status: { status: 'accepted' } }] } as unknown as Review,
    doc: {
      sameReview: () => async () => true,
      settledHistory: async () => ((asks += 1), { revision: 2, undoesAccept: undoes }),
      undo: async () => (told.push('undo'), 'applied'),
      changeReview: async (run: (on: Core) => Promise<unknown>) => run({ reopenProposal: async (id: string) => (told.push(`reopen ${id}`), { result: refuses ? 'refused' : 'done', code: 'AF-REVIEW-075', arguments: [] }) } as unknown as Core),
      say: (state: unknown) => said.push(state),
    } as unknown as CaseDocument,
  };
  await show({ drawn: 1, revision: 1, proposal: null, accepts });
  await act(async () => hook.undoCase());
  expect(told).toEqual(['undo', 'reopen P1']);
  expect(said).toEqual([{ kind: 'proposalReopened', ids: ['P1', 'P2'] }]);
  expect(onReopened).toHaveBeenCalledExactlyOnceWith('P1');
  // Refused, the change is undone all the same, and nothing is said to be open.
  refuses = true;
  await act(async () => hook.undoCase());
  undoes = undefined;
  await act(async () => hook.undoCase());
  expect(told).toEqual(['undo', 'reopen P1', 'undo', 'reopen P1', 'undo']);
  expect(said).toHaveLength(1);
  // Nothing accepted: the core is not asked, as the question would wait behind what is being read, and Undo with it.
  asks = 0;
  await show({ drawn: 1, revision: 1, proposal: null, accepts: { ...accepts, review: { open: null, findings: [], proposals: [] } as unknown as Review } });
  await act(async () => hook.undoCase());
  expect([asks, told.length]).toEqual([0, 6]);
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
