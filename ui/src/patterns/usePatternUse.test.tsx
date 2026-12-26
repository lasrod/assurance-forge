// @vitest-environment happy-dom
//
// A shipped pattern opened from the Patterns panel in place of the case (TP9).

import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import type { LibraryEntry } from './patternLibrary';
import { usePatternUse } from './usePatternUse';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

it('is read before the case is asked about, so nothing is changed between the answer and the open (#1744)', async () => {
  let read: (text: string) => void = () => undefined;
  const guard = vi.fn<(then: () => void) => void>();
  const openShipped = vi.fn();
  let hook!: ReturnType<typeof usePatternUse>;
  function Page() {
    hook = usePatternUse({
      core: null,
      opened: 1,
      diagram: null,
      outline: [],
      caseOpen: true,
      isPattern: false,
      selected: null,
      proposalOpen: null,
      shownPackage: null,
      shownContract: false,
      readOnlyView: false,
      editReadOnly: undefined,
      library: { text: () => new Promise((resolve) => (read = resolve)), refresh: async () => undefined } as never,
      guard,
      t: (key) => key,
      doc: { openShipped } as never,
    });
    return null;
  }
  const root = createRoot(document.createElement('div'));
  await act(async () => root.render(<Page />));
  act(() => hook.openFromLibrary({ kind: 'shipped', file: { id: 'p', name: 'p.sacm' } } as unknown as LibraryEntry));
  expect(guard).not.toHaveBeenCalled();
  await act(async () => read('<pattern/>'));
  expect(guard).toHaveBeenCalledOnce();
  expect(openShipped).not.toHaveBeenCalled();
  // At once when it is answered.
  guard.mock.calls[0]![0]();
  expect(openShipped).toHaveBeenCalledExactlyOnceWith('p.sacm', '<pattern/>');
  await act(async () => root.unmount());
});
