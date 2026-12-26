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

/** The hook in a page, on a case with no node selected, over a core whose `patternForm` and `instantiateForm` the test answers. */
async function page(core: object, text: (entry: LibraryEntry) => Promise<string | null> = async () => null) {
  const shown: { hook: ReturnType<typeof usePatternUse> } = { hook: undefined as never };
  function Page() {
    shown.hook = usePatternUse({
      core: core as never,
      opened: 1,
      diagram: { revision: 3, diagram: { nodes: [], edges: [] } } as never,
      outline: [],
      caseOpen: true,
      isPattern: false,
      selected: null,
      proposalOpen: null,
      shownPackage: null,
      shownContract: false,
      readOnlyView: false,
      editReadOnly: undefined,
      library: { text, refresh: async () => undefined } as never,
      guard: () => undefined,
      t: said,
      doc: { addChoices } as never,
    });
    return null;
  }
  const root = createRoot(document.createElement('div'));
  await act(async () => root.render(<Page />));
  return { shown, leave: () => act(async () => root.unmount()) };
}
const said = (key: string) => key;
const addChoices = async () => ({ choices: [{ kind: 'goal', refusal: null }] });

it('shows the pattern asked for last, whichever answer comes last (#1770)', async () => {
  const answer: Record<string, (form: object) => void> = {};
  const patternForm = (text: string) => new Promise((resolve) => (answer[text] = resolve));
  const { shown, leave } = await page({ patternForm });
  await act(async () => {
    void shown.hook.readPattern('old.sacm', 'old');
    void shown.hook.readPattern('new.sacm', 'new');
  });
  await act(async () => answer.new!({ kind: 'form', form: {} }));
  expect(shown.hook.useAsk?.file).toBe('new.sacm');
  await act(async () => answer.old!({ kind: 'form', form: {} }));
  expect(shown.hook.useAsk?.file).toBe('new.sacm');
  await leave();
});

it('uses the library’s pattern chosen last, whichever file is read last (#1770)', async () => {
  const read: Record<string, (text: string) => void> = {};
  const text = (entry: LibraryEntry) => new Promise<string>((resolve) => (read[entry.file.name] = resolve));
  const { shown, leave } = await page({ patternForm: async () => ({ kind: 'form', form: {} }) }, text);
  const entry = (name: string) => ({ kind: 'shipped', file: { id: name, name }, summary: { unusable: null } }) as unknown as LibraryEntry;
  await act(async () => {
    shown.hook.useFromLibrary(entry('old.sacm'));
    shown.hook.useFromLibrary(entry('new.sacm'));
  });
  await act(async () => read['new.sacm']!('new'));
  await act(async () => read['old.sacm']!('old'));
  expect(shown.hook.useAsk?.file).toBe('new.sacm');
  await leave();
});

it('says a pattern whose form could not be asked for was not read (#1770)', async () => {
  const { shown, leave } = await page({ patternForm: () => Promise.reject(new Error('gone')) });
  await act(async () => shown.hook.readPattern('p.sacm', '<pattern/>'));
  expect(shown.hook.useAsk).toMatchObject({ file: 'p.sacm', result: { kind: 'refused', code: 'file-unreadable' } });
  await leave();
});
