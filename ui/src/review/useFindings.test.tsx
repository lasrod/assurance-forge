// @vitest-environment happy-dom
//
// What the status says of a mark that a finding or a challenge took away
// (PK7, CR6): each by its own words (#1800).

import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import type { ReviewResult } from '../core/Core';
import type { CaseDocument } from '../document/useDocument';
import { useFindings } from './useFindings';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const said = vi.fn();
let result: ReviewResult;
const doc = { say: said, changeReview: async () => result } as unknown as CaseDocument;
let hook: ReturnType<typeof useFindings>;

function Page() {
  hook = useFindings({
    core: null as never,
    opened: 1,
    diagram: null,
    review: null,
    selectedElement: null,
    detailsBehind: false,
    named: null,
    passName: (_, pass) => pass ?? 'Review',
    nodeName: (id) => `Goal ${id}`,
    guidelines: null,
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
