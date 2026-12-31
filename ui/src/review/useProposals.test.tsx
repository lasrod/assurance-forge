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

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const showNode = vi.fn();
const onReopened = vi.fn();
const nothing = () => undefined;
let held: string | null = null;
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
    named: null,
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
  const each = (id: string, node: string) => ({ id, answers: null, pattern: null, status: { status: 'open' }, state: 'current', changes: [{ command: 'setPublic', elements: [{ id: node }], created: [], texts: [] }] });
  const accepts = {
    core: marks as unknown as CaseDocument['core'],
    review: { open: null, findings: [], proposals: [each('P1', 'BSn1'), each('P2', 'BG1')] } as unknown as Review,
    doc: { proposal, sameReview: () => async () => true } as unknown as CaseDocument,
  };
  await show({ drawn: 1, revision: 1, proposal: null, accepts });
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  expect(said?.modules).toEqual([{ module: 'Braking', narrowed: true, cited: undefined, references: 'citedByAwayCiter' }]);
  made = [];
  await act(async () => void hook.acceptChain(['P1', 'P2'], false));
  expect(said?.modules).toEqual([{ module: 'Braking', narrowed: true, cited: undefined, references: undefined }]);
});

it('Undo of an accept opens again what it accepted, and of another change nothing (#1949)', async () => {
  const told: string[] = [];
  let undoes: string[] | undefined = ['P1', 'P2'];
  let refuses = false;
  const said: unknown[] = [];
  const accepts = {
    core,
    review: { open: null, findings: [], proposals: [] } as unknown as Review,
    doc: {
      sameReview: () => async () => true,
      settledHistory: async () => ({ revision: 2, undoesAccept: undoes }),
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
});
