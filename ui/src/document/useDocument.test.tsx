// @vitest-environment happy-dom
//
// What the page holds after a change it has not drawn yet (#1744), and after
// a save that changed the case (#1745).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Core, History, SaveResult } from '../core/Core';
import { StartError } from '../core/start';
import { RECOVERY_DELAY, useDocument, type CaseDocument } from './useDocument';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

/** What the core holds: its revision, and the one its file has. */
let revision: number;
let savedAt: number;
/** The diagram's answer is waited for: the Japanese faces are on their way. */
let faces: Promise<void> | null;
/** What a save answers, once it has done to the core what it does. */
let saving: () => SaveResult;
const keep = vi.fn(async () => ({ result: 'kept' }));

const history = (): History =>
  ({ revision, canUndo: revision > 1, canRedo: false, modified: revision !== savedAt, reviewModified: false, reviewRevision: 0, rebasing: 0, readOnly: null, pattern: null, proposal: null }) as unknown as History;
const save = vi.fn(async (_name: string, asked: number): Promise<SaveResult> => (asked === revision ? saving() : { result: 'refused', code: 'AF-SAVE-006' }));
const undeveloped = vi.fn(async (_id: string, _undeveloped: boolean, asked: number) => {
  if (asked !== revision) return { result: 'refused', code: 'AF-EDIT-009' };
  revision += 1;
  return { result: 'applied', revision, element: null, created: [], changed: [], deleted: [] };
});
const core = {
  open: async () => ({ result: 'opened', revision }),
  close: async () => undefined,
  dispose: () => undefined,
  initialFile: async () => null,
  onOpenPhase: () => () => undefined,
  setLanguage: async () => undefined,
  setSharedLeaves: async () => false,
  diagram: async () => {
    if (faces) await faces;
    return { revision, layout: revision, package: null, architecture: false };
  },
  outline: async () => ({ revision, rows: [], descriptions: [] }),
  packages: async () => [{ id: 'P', name: `at ${revision}` }],
  problems: async () => ({ revision, reviewRevision: 0 }),
  history: async () => history(),
  setUndeveloped: undeveloped,
  undo: async () => {
    revision += 1;
    return { result: 'applied', revision, element: null, created: [], changed: [], deleted: [] };
  },
  save,
  saveAs: save,
  handedOver: null,
  recent: { list: async () => [], remember: async () => undefined },
  recovery: { found: async () => null, keep },
} as unknown as Core;
const start = async () => core;

let root: Root;
let doc: CaseDocument;
function Page() {
  doc = useDocument(start, 'en', 'en');
  return null;
}

/** Lets the answers on their way come, and what follows them. */
const settle = () => act(async () => new Promise((resolve) => setTimeout(resolve, 20)));
/** An edit asked of what is on screen; its answer may wait. */
const edit = async () => {
  const from = doc.diagram!.revision;
  const outcome = { now: null as string | null };
  act(() => void doc.setUndeveloped('G1', true, from, 'G1', () => undefined).then((made) => (outcome.now = made)));
  await settle();
  return outcome;
};

beforeEach(async () => {
  vi.clearAllMocks();
  // The site's build, asked for once the fonts do not come (#1568): not there.
  vi.stubGlobal('fetch', async () => Promise.reject(new TypeError('no network')));
  revision = 1;
  savedAt = 1;
  faces = null;
  saving = () => {
    savedAt = revision;
    return { result: 'saved', revision, name: 'case.sacm' };
  };
  root = createRoot(document.createElement('div'));
  await act(async () => root.render(<Page />));
  await act(async () => doc.openFile(new File(['<case/>'], 'case.sacm')));
  await settle();
  expect(doc.diagram?.revision).toBe(1);
  expect(doc.history?.modified).toBe(false);
});
afterEach(async () => {
  await act(async () => root.unmount());
  vi.unstubAllGlobals();
});

describe('an edit whose diagram waits for its fonts (#1744)', () => {
  let arrive: () => void;
  let fail: (error: Error) => void;
  beforeEach(() => {
    faces = new Promise((resolve, reject) => {
      arrive = resolve;
      fail = reject;
    });
  });

  it('is known as not saved, and kept to recover, before it is drawn', async () => {
    await edit();
    expect(doc.diagram?.revision).toBe(1);
    expect(doc.history).toMatchObject({ revision: 2, modified: true });
    await act(async () => new Promise((resolve) => setTimeout(resolve, RECOVERY_DELAY)));
    expect(keep).toHaveBeenLastCalledWith('case.sacm', 2);
    await act(async () => arrive());
    await settle();
    expect(doc.diagram?.revision).toBe(2);
  });

  it('is told to a question asked before it is drawn', async () => {
    await edit();
    const asked = vi.fn();
    void doc.settledHistory().then(asked);
    await settle();
    expect(asked).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ modified: true }));
  });

  it('is saved before it is drawn, and stays saved once it is', async () => {
    await edit();
    act(() => void doc.save(false));
    await settle();
    expect(save).toHaveBeenCalledExactlyOnceWith('case.sacm', 2, 0);
    expect(doc.history?.modified).toBe(false);
    await act(async () => arrive());
    await settle();
    expect(doc.diagram?.revision).toBe(2);
    expect(doc.history?.modified).toBe(false);
  });

  it('is known as not saved when the fonts do not come, which is said', async () => {
    const outcome = await edit();
    await act(async () => fail(new StartError('font-missing', 'japanese')));
    await settle();
    expect(outcome.now).toBe('applied');
    expect(doc.state).toMatchObject({ kind: 'fontsFailed', open: true });
    expect(doc.history).toMatchObject({ revision: 2, modified: true });
  });

  it('taken back before it was drawn, its late failure is not of what is shown', async () => {
    await edit();
    faces = null;
    act(() => doc.undo(() => undefined));
    await settle();
    expect(doc.diagram?.revision).toBe(3);
    await act(async () => fail(new StartError('font-missing', 'japanese')));
    await settle();
    expect(doc.state).toEqual({ kind: 'undone' });
    // The next edit is made of what is on screen, and is not refused.
    expect((await edit()).now).toBe('applied');
  });
});

describe('a save that rewrote the references of the case (#1745)', () => {
  const relinked = [{ from: 'brakes.sacm', to: '../brakes.sacm' }];
  beforeEach(() => {
    saving = () => {
      revision += 1;
      savedAt = revision;
      return { result: 'saved', revision, name: 'case.sacm', relinked };
    };
  });
  const plain = () => {
    savedAt = revision;
    return { result: 'saved', revision, name: 'case.sacm' } as const;
  };

  // Save opens the dialog too, for a recovery copy restored over a file changed since (R6).
  for (const as of [true, false]) {
    it(`${as ? 'Save As' : 'a Save that asks where'} shows the case it made, which can be saved again`, async () => {
      await edit();
      let saved = false;
      await act(async () => {
        saved = await doc.save(as);
      });
      await settle();
      expect(saved).toBe(true);
      expect(doc.diagram?.revision).toBe(3);
      expect(doc.packages).toEqual([{ id: 'P', name: 'at 3' }]);
      expect(doc.problems?.revision).toBe(3);
      expect(doc.history).toMatchObject({ revision: 3, modified: false, canUndo: true });
      // Still what the status line says, with no Undo of its own.
      expect(doc.state).toMatchObject({ kind: 'saved', relinked });
      expect(doc.state.made).toBeUndefined();

      saving = plain;
      expect((await edit()).now).toBe('applied');
      await act(async () => {
        saved = await doc.save(false);
      });
      expect(save).toHaveBeenLastCalledWith('case.sacm', 4, 0);
      expect(saved).toBe(true);
    });
  }
});
