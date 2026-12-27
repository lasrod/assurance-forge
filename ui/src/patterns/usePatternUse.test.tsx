// @vitest-environment happy-dom
//
// A shipped pattern opened from the Patterns panel in place of the case (TP9).

import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { LibraryEntry } from './patternLibrary';
import { usePatternUse } from './usePatternUse';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

it('is read before the case is asked about, so nothing is changed between the answer and the open (#1744)', async () => {
  let read: (text: string) => void = () => undefined;
  const asked = vi.fn<(then: () => void) => void>();
  // As the closing question's: asked once the file is read, if it is there.
  const guard = (then: () => void, read?: Promise<boolean>) => void read?.then((there) => there && asked(then));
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
  expect(asked).not.toHaveBeenCalled();
  await act(async () => read('<pattern/>'));
  expect(asked).toHaveBeenCalledOnce();
  expect(openShipped).not.toHaveBeenCalled();
  // At once when it is answered.
  asked.mock.calls[0]![0]();
  expect(openShipped).toHaveBeenCalledExactlyOnceWith('p.sacm', '<pattern/>');
  await act(async () => root.unmount());
});

describe('Use pattern…', () => {
  /** The files being read, in the order asked for, each to be answered. */
  let reads: ((text: string | null) => void)[];
  /** The forms asked of the core, likewise. */
  let forms: ((failed?: Error) => void)[];
  let hook: ReturnType<typeof usePatternUse>;
  let root: ReturnType<typeof createRoot>;
  let refresh: ReturnType<typeof vi.fn>;
  // The same each time it is drawn, as the page's are.
  const t = (key: string) => key;
  const doc = { addChoices: async () => ({ choices: [{ kind: 'goal', refusal: null }] }) } as never;
  function Page({ opened = 1, selected = null }: { opened?: number; selected?: string | null }) {
    hook = usePatternUse({
      core: { patternForm: (text: string) => new Promise((resolve, reject) => forms.push((failed) => (failed ? reject(failed) : resolve({ kind: 'form', form: text })))) } as never,
      opened,
      diagram: { revision: 1, diagram: { nodes: ['G1', 'G2'].map((id) => ({ id, kind: 'goal' })), edges: [] } } as never,
      outline: ['G1', 'G2'].map((id) => ({ id, reference: false, identifier: id, statement: null })) as never,
      caseOpen: true,
      isPattern: false,
      selected,
      proposalOpen: null,
      shownPackage: null,
      shownContract: false,
      readOnlyView: false,
      editReadOnly: undefined,
      library: { text: () => new Promise((resolve) => reads.push(resolve)), refresh } as never,
      guard: () => undefined,
      t,
      doc,
    });
    return null;
  }
  const render = (page: { opened?: number; selected?: string | null }) => act(async () => root.render(<Page {...page} />));
  const entry = (name: string) => ({ kind: 'folder', file: { id: name, name }, summary: {} }) as unknown as LibraryEntry;
  beforeEach(async () => {
    reads = [];
    forms = [];
    refresh = vi.fn(async () => undefined);
    root = createRoot(document.createElement('div'));
    await render({ selected: 'G1' });
  });
  afterEach(() => act(async () => root.unmount()));

  it('keeps the goal it was asked on, and the last asked for wins (#1775)', async () => {
    await act(async () => hook.useFromLibrary(entry('one')));
    await render({ selected: 'G2' });
    await act(async () => hook.useFromLibrary(entry('two')));
    await act(async () => reads[1]!('two'));
    await act(async () => reads[0]!('one'));
    for (const form of forms) await act(async () => form());
    expect(hook.useAsk).toMatchObject({ file: 'two', goal: { id: 'G2' } });
  });

  it('is of the goal it was asked on, whatever is selected since', async () => {
    await act(async () => hook.useFromLibrary(entry('one')));
    await render({ selected: 'G2' });
    await act(async () => reads[0]!('one'));
    await act(async () => forms[0]!());
    expect(hook.useAsk).toMatchObject({ file: 'one', goal: { id: 'G1' } });
  });

  it('a file picked in the browser is for what it was picked for, not for what was asked since', async () => {
    await act(async () => hook.startUsePattern('G1'));
    await render({ selected: 'G2' });
    await act(async () => hook.useFromLibrary(entry('two')));
    await act(async () => void hook.readPattern('picked', 'picked', hook.patternRequest()));
    await act(async () => reads[0]!('two'));
    for (const form of forms) await act(async () => form());
    expect(forms).toHaveLength(1);
    expect(hook.useAsk).toMatchObject({ file: 'two', goal: { id: 'G2' } });
  });

  it('says a file that could not be read from what its pattern could not say (#1770)', async () => {
    await act(async () => hook.useFromLibrary(entry('one')));
    await act(async () => reads[0]!(null));
    expect(hook.useAsk).toMatchObject({ file: 'one', goal: { id: 'G1' }, result: { kind: 'refused', code: 'file-unreadable' } });
    expect(refresh).toHaveBeenCalledOnce();
    await act(async () => hook.useFromLibrary(entry('two')));
    await act(async () => reads[1]!('two'));
    await act(async () => forms[0]!(new Error('no answer')));
    expect(hook.useAsk).toMatchObject({ file: 'two', goal: { id: 'G1' }, result: { kind: 'refused', code: 'pattern-unread' } });
  });

  it('keeps the dialog of the last asked for, however an earlier one ends (#1770)', async () => {
    // Both files are read, and both forms are asked for, before either is answered.
    for (const [at, name] of ['one', 'two', 'three'].entries()) {
      await act(async () => hook.useFromLibrary(entry(name)));
      if (at !== 1) await act(async () => reads[at]!(name));
    }
    expect(forms).toHaveLength(2);
    await act(async () => forms[1]!());
    expect(hook.useAsk).toMatchObject({ file: 'three', result: { kind: 'form' } });
    await act(async () => forms[0]!(new Error('no answer')));
    await act(async () => reads[1]!(null));
    expect(hook.useAsk).toMatchObject({ file: 'three', result: { kind: 'form' } });
  });

  it('opens on no case but the one it was asked in', async () => {
    await act(async () => hook.useFromLibrary(entry('one')));
    await act(async () => reads[0]!('one'));
    await render({ opened: 2, selected: 'G1' });
    await act(async () => forms[0]!());
    expect(hook.useAsk).toBeNull();
  });
});
