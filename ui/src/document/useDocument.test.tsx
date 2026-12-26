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
/** The next diagram's answer: made now, and given only once this settles. */
let late: Promise<void> | null;
/** An open on its way in the core, which every call after it waits for. */
let opening: Promise<void> | null;
/** The history cannot be read. */
let unread: boolean;
/** What a save answers, once it has done to the core what it does. */
let saving: () => SaveResult;
const keep = vi.fn(async () => ({ result: 'kept' }));

const history = (): History =>
  ({ revision, canUndo: revision > 1, canRedo: false, modified: revision !== savedAt, reviewModified: false, reviewRevision: 0, rebasing: 0, readOnly: null, pattern: null, proposal: null }) as unknown as History;
const answer = async (_name: string, asked: number): Promise<SaveResult> => (asked === revision ? saving() : { result: 'refused', code: 'AF-SAVE-006' });
const save = vi.fn(answer);
const saveAs = vi.fn(answer);
const undeveloped = vi.fn(async (_id: string, _undeveloped: boolean, asked: number) => {
  if (asked !== revision) return { result: 'refused', code: 'AF-EDIT-009' };
  revision += 1;
  return { result: 'applied', revision, element: null, created: [], changed: [], deleted: [] };
});
const core = {
  open: async () => {
    if (opening) await opening;
    return { result: 'opened', revision };
  },
  close: async () => undefined,
  dispose: () => undefined,
  initialFile: async () => null,
  onOpenPhase: () => () => undefined,
  setLanguage: async () => undefined,
  setSharedLeaves: async () => false,
  diagram: async () => {
    if (late) {
      const made = { revision, layout: revision, package: null, architecture: false };
      const given = late;
      late = null;
      await given;
      return made;
    }
    if (faces) await faces;
    return { revision, layout: revision, package: null, architecture: false };
  },
  outline: async () => ({ revision, rows: [{ id: `row at ${revision}` }], descriptions: [] }),
  packages: async () => [{ id: 'P', name: `at ${revision}` }],
  problems: async () => ({ revision, reviewRevision: 0 }),
  // Behind the open on its way, as the core answers its calls in order.
  history: async () => {
    if (opening) await opening;
    if (unread) throw new Error('core-serialize');
    return history();
  },
  setUndeveloped: undeveloped,
  moveTargets: async () => ({ revision, refusal: null }),
  undo: async () => {
    revision += 1;
    return { result: 'applied', revision, element: null, created: [], changed: [], deleted: [] };
  },
  save,
  saveAs,
  handedOver: null,
  // One listed, and no longer there.
  recent: { list: async () => [{ id: 'r', name: 'gone.sacm' }], remember: async () => undefined, open: async () => null },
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
  late = null;
  opening = null;
  unread = false;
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

  it('is followed by the next command, and both are saved, before either is drawn', async () => {
    await edit();
    await edit();
    expect(undeveloped).toHaveBeenLastCalledWith('G1', true, 2);
    expect(doc.history).toMatchObject({ revision: 3, modified: true });
    act(() => void doc.save(false));
    await settle();
    expect(save).toHaveBeenCalledExactlyOnceWith('case.sacm', 3, 0);
    await act(async () => arrive());
    await settle();
    expect(doc.diagram?.revision).toBe(3);
  });

  for (const code of ['AF-SAVE-005', null]) {
    it(`leaves what a save after it said once it is drawn: ${code ?? 'saved'}`, async () => {
      await edit();
      if (code) saving = () => ({ result: 'refused', code });
      act(() => void doc.save(false));
      await settle();
      const said = code ? { kind: 'saveRefused', code } : { kind: 'saved', name: 'case.sacm' };
      expect(doc.state).toMatchObject(said);
      await act(async () => arrive());
      await settle();
      expect(doc.diagram?.revision).toBe(2);
      expect(doc.state).toMatchObject(said);
    });
  }

  it('is drawn when a recent file chosen meanwhile is no longer there', async () => {
    await edit();
    await act(async () => doc.openRecent('r'));
    await settle();
    expect(doc.state).toEqual({ kind: 'recentGone' });
    await act(async () => arrive());
    await settle();
    expect(doc.diagram?.revision).toBe(2);
    expect(doc.state).toEqual({ kind: 'recentGone' });
    expect((await edit()).now).toBe('applied');
  });

  it('holds nothing up in the file opened after it', async () => {
    await edit();
    act(() => doc.undo(() => undefined));
    await settle();
    expect(doc.editsPending()).toBe(true);
    // That file needs no such fonts, and the case before never gets its own.
    faces = null;
    savedAt = revision;
    await act(async () => doc.openFile(new File(['<other/>'], 'other.sacm')));
    await settle();
    expect(doc.fileName).toBe('other.sacm');
    expect(doc.editsPending()).toBe(false);
    expect((await edit()).now).toBe('applied');
    expect(await doc.moveTargets('G1')).toMatchObject({ revision });
  });
});

describe('what the core answers late, or not at all', () => {
  it('an answer of an older revision changes nothing once a newer one is shown', async () => {
    let give: () => void = () => undefined;
    late = new Promise((resolve) => (give = resolve));
    await edit();
    act(() => doc.undo(() => undefined));
    await settle();
    const shown = { diagram: doc.diagram, outline: doc.outline, packages: doc.packages, state: doc.state };
    expect(doc.diagram?.revision).toBe(3);
    await act(async () => give());
    await settle();
    expect({ diagram: doc.diagram, outline: doc.outline, packages: doc.packages, state: doc.state }).toEqual(shown);
    expect((await edit()).now).toBe('applied');
    expect(undeveloped).toHaveBeenLastCalledWith('G1', true, 3);
  });

  it('an edit whose history cannot be read is taken as not saved', async () => {
    unread = true;
    // Asked before the page has drawn that it is.
    const from = doc.diagram!.revision;
    let asked: unknown;
    await act(async () => {
      void doc.setUndeveloped('G1', true, from, 'G1', () => undefined);
      asked = await doc.settledHistory();
    });
    await settle();
    expect(asked).toMatchObject({ modified: true });
    expect(doc.history).toMatchObject({ revision: 2, modified: true });
    unread = false;
    await act(async () => doc.undo(() => undefined));
    await settle();
    expect(doc.history).toMatchObject({ revision: 3, canUndo: true });
  });

  it('a question asked while another file opens does not wait for it, nor is answered of it', async () => {
    let opened: () => void = () => undefined;
    opening = new Promise((resolve) => (opened = resolve));
    await act(async () => doc.openFile(new File(['<other/>'], 'other.sacm')));
    await settle();
    const asked = vi.fn();
    void doc.settledHistory().then(asked);
    await settle();
    expect(asked).toHaveBeenCalledExactlyOnceWith(null);
    await act(async () => opened());
    await settle();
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

  it('is saved at once, whenever the case it made is drawn', async () => {
    faces = new Promise(() => undefined);
    const saved = vi.fn();
    act(() => void doc.save(true).then(saved));
    await settle();
    expect(saved).toHaveBeenCalledExactlyOnceWith(true);
  });

  it('is not followed by a command asked of the case before it', async () => {
    faces = new Promise(() => undefined);
    act(() => void doc.save(true));
    await settle();
    expect((await edit()).now).toBe('refused');
    expect(undeveloped).toHaveBeenLastCalledWith('G1', true, 1);
  });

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
      expect(as ? saveAs : save).toHaveBeenCalledExactlyOnceWith('case.sacm', 2, 0);
      expect(as ? save : saveAs).not.toHaveBeenCalled();
      expect(doc.diagram?.revision).toBe(3);
      expect(doc.outline).toEqual([{ id: 'row at 3' }]);
      expect(doc.packages).toEqual([{ id: 'P', name: 'at 3' }]);
      expect(doc.problems?.revision).toBe(3);
      expect(doc.history).toMatchObject({ revision: 3, modified: false, canUndo: true });
      // Still what the status line says, with no Undo of its own.
      expect(doc.state).toMatchObject({ kind: 'saved', relinked });
      expect(doc.state.made).toBeUndefined();

      saving = plain;
      await act(async () => {
        saved = await doc.save(false);
      });
      expect(save).toHaveBeenLastCalledWith('case.sacm', 3, 0);
      expect(saved).toBe(true);
      expect((await edit()).now).toBe('applied');
      await act(async () => {
        saved = await doc.save(false);
      });
      expect(save).toHaveBeenLastCalledWith('case.sacm', 4, 0);
      expect(saved).toBe(true);
    });
  }
});
