// @vitest-environment happy-dom
//
// The node of a proposal chosen in the Review tab (RT9), selected on the
// diagram of that proposal, which may add it.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { CaseDocument } from '../document/useDocument';
import { useProposals } from './useProposals';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const showNode = vi.fn();
const nothing = () => undefined;
const core = { history: async () => ({ revision: 1, proposal: null }) } as unknown as CaseDocument['core'];
const doc = { proposal: async () => 'applied', sameReview: () => async () => true } as unknown as CaseDocument;
let root: Root;
let hook: ReturnType<typeof useProposals>;

function Page({ drawn, revision, proposal }: { drawn: number; revision: number; proposal: string | null }) {
  hook = useProposals({
    core,
    opened: 1,
    diagram: { revision: drawn } as unknown as CaseDocument['diagram'],
    history: { revision, proposal } as unknown as CaseDocument['history'],
    review: null,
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
    doc,
  });
  return null;
}
const show = (page: Parameters<typeof Page>[0]) => act(async () => root.render(<Page {...page} />));

beforeEach(() => {
  vi.clearAllMocks();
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
