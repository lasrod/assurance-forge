// @vitest-environment happy-dom
//
// What the page holds after a change it has not drawn yet (#1744), and after
// a save that changed the case (#1745).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Core, History, ReviewResult, SaveResult } from '../core/Core';
import { StartError } from '../core/start';
import { TextProperty } from '../properties/TextProperty';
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
/** An edit on its way in the core, not yet answered. */
let working: Promise<void> | null;
/** The proposal shown. */
let proposal: string | null;
/** What a save answers, once it has done to the core what it does. */
let saving: () => SaveResult;
const discard = vi.fn(async () => undefined);
/** The copy found when a file opens. */
let copy: object | null;
const keep = vi.fn(async (): Promise<{ result: string }> => ({ result: 'kept' }));
/** What the review was changed to, and whether that is saved. */
let reviewAt: number;
let reviewSaved: boolean;
/** The text sizes the core lays out with. */
let size: number;
/** The proposals waiting to be made again, in turn, and those the page had made first. */
let toRemake: string[];
/** The next slice's answer waits for this. */
let slice: Promise<void> | null;

const history = (): History =>
  ({ revision, canUndo: revision > 1, canRedo: false, modified: revision !== savedAt, reviewModified: !reviewSaved, reviewRevision: reviewAt, rebasing: toRemake.length, readOnly: null, pattern: null, proposal }) as unknown as History;
const answer = async (_name: string, asked: number): Promise<SaveResult> => (asked === revision ? saving() : { result: 'refused', code: 'AF-SAVE-006' });
/** The list of packages waits for this. */
let listing: Promise<void> | null = null;
const find = vi.fn(async () => copy);
/** When the review the browser keeps for the file opened was saved. */
const waiting = vi.fn(async (): Promise<{ id: string; savedAt: number }[]> => []);
const discardKept = vi.fn<(id: string) => Promise<void>>(async () => undefined);
const openKept = vi.fn(async (): Promise<object | null> => null);
/** The next copy beside the one found. */
const next = vi.fn(async (): Promise<object | null> => null);
const save = vi.fn(answer);
const saveAs = vi.fn(answer);
/** What the page writes of the case, for others to read. */
const exported = vi.fn(answer);
const undeveloped = vi.fn(async (_id: string, _undeveloped: boolean, asked: number) => {
  if (working) await working;
  if (asked !== revision) return { result: 'refused', code: 'AF-EDIT-009' };
  return made();
});
const made = () => {
  revision += 1;
  return { result: 'applied', revision, element: null, created: [], changed: [], deleted: [] };
};
const setText = vi.fn(async () => made());
const setStyle = vi.fn(async (style: { size: number }) => void (size = style.size));
/** The changes of the review given to the core. */
const marked = vi.fn(async () => {
  reviewAt += 1;
  reviewSaved = false;
  return { result: 'done', revision: reviewAt };
});
const undo = vi.fn(async () => made());
const close = vi.fn(async () => undefined);
const showing = (id: string | null) => async () => {
  if (working) await working;
  revision += 1;
  proposal = id;
  return { result: 'shown', revision, proposal };
};
const core = {
  open: async () => {
    if (opening) await opening;
    return { result: 'opened', revision };
  },
  close,
  cancelOpen: async () => undefined,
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
  packages: async () => {
    if (listing) await listing;
    return [{ id: 'P', name: `at ${revision}` }];
  },
  problems: async () => ({ revision, reviewRevision: reviewAt }),
  // Behind the open on its way, as the core answers its calls in order.
  history: async () => {
    if (opening) await opening;
    if (unread) throw new Error('core-serialize');
    return history();
  },
  rebaseNext: async () => {
    if (slice) await slice;
    toRemake.shift();
    return { waiting: toRemake.length, reviewRevision: reviewAt };
  },
  settleProposal: async (id: string) => {
    toRemake = toRemake.filter((each) => each !== id);
    return { waiting: toRemake.length, reviewRevision: reviewAt };
  },
  setUndeveloped: undeveloped,
  moveTargets: async () => ({ revision, refusal: null }),
  setText,
  setDescriptionText: async () => made(),
  setCovers: async () => made(),
  setEvidenceLocation: async () => made(),
  setPackageDescription: async () => made(),
  undo,
  openProposal: showing('P1'),
  closeProposal: showing(null),
  markNothingFound: marked,
  setStyle,
  readIn: async () => true,
  save,
  saveAs,
  saveReviewMarkdown: exported,
  saveFindings: exported,
  saveClaimsEvidence: exported,
  handedOver: { waiting, discard: discardKept, open: openKept },
  // One listed, and no longer there.
  recent: { list: async () => [{ id: 'r', name: 'gone.sacm' }], remember: async () => undefined, open: async () => null },
  recovery: { found: find, keep, discard, next },
} as unknown as Core;
const start = async () => core;

let root: Root;
let doc: CaseDocument;
function Page({ language = 'en' }: { language?: 'en' | 'ja' }) {
  doc = useDocument(start, 'en', language);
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
  working = null;
  proposal = null;
  copy = null;
  reviewAt = 0;
  reviewSaved = true;
  size = 0;
  toRemake = [];
  slice = null;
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

  it('is in the revision that what is exported is of (#1823)', async () => {
    await edit();
    await act(async () => {
      await doc.saveReviewMarkdown('review');
      await doc.saveFindings('findings', 'csv');
      await doc.saveClaimsEvidence('claims');
    });
    expect(exported.mock.calls).toEqual([
      ['case.sacm', 2, 'review'],
      ['case.sacm', 2, 'findings', 'csv'],
      ['case.sacm', 2, 'claims'],
    ]);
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
    act(() => void doc.undo(() => undefined));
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

  for (const [when, cannot] of [['', false], [', and its history cannot be read', true]] as const) it(`is drawn when a recent file chosen meanwhile is no longer there${when}`, async () => {
    await edit();
    unread = cannot;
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
    act(() => void doc.undo(() => undefined));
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

describe('what a command is asked of', () => {
  const nothing = () => undefined;
  const shows = (id: string | null) => act(async () => void doc.proposal((on) => (id ? on.openProposal(id) : on.closeProposal(0)), undefined, nothing));

  for (const [from, to] of [['P1', null], [null, 'P1']] as const) {
    it(`asked of ${from ? 'a proposal' : 'the case'}, it does not reach ${to ? 'a proposal' : 'the case'} shown next and not yet drawn`, async () => {
      if (from) await shows(from);
      await settle();
      const drawn = doc.diagram!.revision;
      let arrive: () => void = nothing;
      faces = new Promise((resolve) => (arrive = resolve));
      await shows(to);
      await settle();
      expect(doc.diagram?.revision).toBe(drawn);
      expect((await edit()).now).toBe('refused');
      const typed = vi.fn();
      await act(async () => void doc.setText('G1', 'statement', 'new', 'goal', nothing).then(typed));
      await act(async () => void doc.undo(nothing));
      await settle();
      expect(typed).toHaveBeenCalledExactlyOnceWith('refused');
      expect(setText).not.toHaveBeenCalled();
      expect(undo).not.toHaveBeenCalled();
      expect(revision).toBe(drawn + 1);
      // Once it is drawn, it is asked of what is shown.
      await act(async () => arrive());
      await settle();
      expect(doc.diagram?.revision).toBe(drawn + 1);
      expect((await edit()).now).toBe('applied');
    });
  }

  it('an Undo of a proposal is not of the one with its id in a review opened since (#1997)', async () => {
    await shows('P1');
    await settle();
    const pressed = doc.crossedSince();
    await shows(null);
    await shows('P1');
    await settle();
    expect(pressed()).toBeNull();
    const opened = { result: 'opened', revision: revision + 1, findings: 0, marks: 0, proposals: 1, stale: 0, orphaned: 0 } as const;
    revision += 1;
    await act(async () => void doc.openReview(async () => opened as never, nothing));
    await settle();
    await shows('P1');
    await settle();
    expect(pressed()).toBe('user');
    expect(doc.crossedSince()()).toBeNull();
  });

  it('an Undo can tell that another is shown than was on screen at its press, but by an accept or by Undo itself (#1997)', async () => {
    const closes = (said: Parameters<typeof doc.proposal>[1], undoes = false) =>
      act(async () =>
        void doc.proposal(
          async (on) => {
            const result = await on.closeProposal(0);
            if (undoes && result.result === 'shown') doc.crossedByUndo(result.revision);
            return result;
          },
          said,
          nothing,
        ),
      );
    const onCase = doc.crossedSince();
    expect(onCase()).toBeNull();
    // Answered and not drawn: what is on screen is still the case.
    let arrive: () => void = nothing;
    faces = new Promise((resolve) => (arrive = resolve));
    await shows('P1');
    await settle();
    const stillOnCase = doc.crossedSince();
    expect([onCase(), stillOnCase()]).toEqual(['user', 'user']);
    await act(async () => arrive());
    await settle();
    const onProposal = doc.crossedSince();
    expect(onProposal()).toBeNull();
    // Gone back to, the case is what it was pressed on; a review opened on it shows no other.
    await shows(null);
    await settle();
    await shows(null);
    await settle();
    expect([onCase(), stillOnCase(), onProposal()]).toEqual([null, null, 'user']);
    // Closed by an accept or by Undo, it is followed.
    for (const [said, undoes] of [[{ kind: 'proposalAccepted', ids: ['P1'] }, false], [{ kind: 'proposalClosed', id: 'P1' }, true]] as const) {
      await shows('P1');
      await settle();
      const pressed = doc.crossedSince();
      await closes(said as never, undoes);
      await settle();
      expect(pressed()).toBeNull();
    }
    // Another that Undo then opens is none it was pressed on, and is Undo's.
    const again = doc.crossedSince();
    await act(async () =>
      void doc.proposal(
        async (on) => {
          const result = await on.openProposal('P1');
          if (result.result === 'shown') doc.crossedByUndo(result.revision);
          return result;
        },
        undefined,
        nothing,
      ),
    );
    await settle();
    expect(again()).toBe('undo');
    // Closed by an Undo that then did not do what it closed it for, it is not followed.
    const pressed = doc.crossedSince();
    await closes({ kind: 'proposalClosed', id: 'P1' } as never, true);
    await settle();
    expect(pressed()).toBeNull();
    act(() => doc.crossedByUndo(doc.diagram!.revision, false));
    expect(pressed()).toBe('user');
  });

  it('an Undo is of what is drawn, not of a proposal opened and not drawn (#1997)', async () => {
    const drawn = doc.diagram!.revision;
    faces = Promise.reject(new Error('not read'));
    await shows('P1');
    await settle();
    expect(doc.diagram!.revision).toBe(drawn);
    expect(doc.crossedSince()()).toBe('user');
  });

  it('one asked while the proposal is being closed does not reach the case', async () => {
    await shows('P1');
    await settle();
    let arrive: () => void = nothing;
    faces = new Promise((resolve) => (arrive = resolve));
    await act(async () => {
      void doc.proposal((on) => on.closeProposal(0), undefined, nothing);
      void doc.setText('G1', 'statement', 'new', 'goal', nothing);
    });
    await settle();
    expect(setText).not.toHaveBeenCalled();
    await act(async () => arrive());
  });

  it('one decided before an undo still to be drawn is out of date', async () => {
    await edit();
    faces = new Promise(nothing);
    await act(async () => void doc.undo(nothing));
    await settle();
    expect(doc.diagram?.revision).toBe(2);
    expect((await edit()).now).toBe('refused');
    expect(undeveloped).toHaveBeenLastCalledWith('G1', true, 2);
  });

  it('one sent with no revision goes right behind the one before it, not waiting for its answer', async () => {
    working = new Promise(nothing);
    act(() => {
      void doc.setUndeveloped('G1', true, 1, 'G1', nothing);
      void doc.setText('G2', 'statement', 'new', 'goal', nothing);
      doc.undo(nothing);
    });
    await settle();
    const order = [undeveloped, setText, undo].map((call) => call.mock.invocationCallOrder);
    expect(order.flat()).toEqual([...order.flat()].sort((a, b) => a - b));
    expect(order.map((calls) => calls.length)).toEqual([1, 1, 1]);
  });

  it('commands and a save reach the core in the order asked, none before one that waits', async () => {
    let answerFirst: () => void = nothing;
    working = new Promise((resolve) => (answerFirst = resolve));
    faces = new Promise(nothing);
    act(() => {
      void doc.setUndeveloped('G1', true, 1, 'G1', nothing);
      void doc.setUndeveloped('G2', true, 1, 'G2', nothing);
      void doc.setText('G3', 'statement', 'new', 'goal', nothing);
      doc.undo(nothing);
      void doc.save(false);
    });
    await settle();
    expect(undeveloped).toHaveBeenCalledExactlyOnceWith('G1', true, 1);
    for (const later of [setText, undo, save]) expect(later).not.toHaveBeenCalled();
    working = null;
    await act(async () => answerFirst());
    await settle();
    expect(undeveloped.mock.calls).toEqual([['G1', true, 1], ['G2', true, 2]]);
    const order = [undeveloped, setText, undo, save].map((call) => call.mock.invocationCallOrder.at(-1)!);
    expect(order).toEqual([...order].sort((a, b) => a - b));
    // The four changes, none of them drawn.
    expect(save).toHaveBeenCalledExactlyOnceWith('case.sacm', 5, 0);
    expect(doc.diagram?.revision).toBe(1);
  });

  it('one still waiting its turn is not made of the file opened next', async () => {
    let answerFirst: () => void = nothing;
    working = new Promise((resolve) => (answerFirst = resolve));
    act(() => {
      void doc.setUndeveloped('G1', true, 1, 'G1', nothing);
      void doc.setUndeveloped('G2', true, 1, 'G2', nothing);
      void doc.setText('G3', 'statement', 'new', 'goal', nothing);
    });
    await act(async () => doc.openFile(new File(['<other/>'], 'other.sacm')));
    await settle();
    expect(doc.fileName).toBe('other.sacm');
    await act(async () => answerFirst());
    await settle();
    expect(setText).not.toHaveBeenCalled();
  });
});

describe('what is changed while the next file is read', () => {
  let give: (response: Response) => void;
  let fail: (error: Error) => void;
  const ask = vi.fn<(then: () => void) => void>();
  beforeEach(() => {
    vi.stubGlobal('fetch', async (url: string) => {
      // The site's build is asked for besides, once the example is not read.
      if (!url.includes('example')) throw new TypeError('no network');
      return new Promise((resolve, reject) => ([give, fail] = [resolve, reject]));
    });
  });
  const reads = () => act(async () => doc.openExample(ask));
  const mark = () => act(async () => void doc.changeReview((on) => on.markNothingFound('G1', 'clarity', null, 0)));
  const agent = () => act(async () => doc.reviewChanged());

  for (const [what, change] of [['an edit', edit], ['a change of the review', mark], ['an agent’s finding', agent]] as const) {
    it(`${what} is asked about before the file replaces the case`, async () => {
      await reads();
      await change();
      await act(async () => give(new Response('<next/>')));
      await settle();
      expect(ask).toHaveBeenCalledOnce();
      // Not answered, or cancelled: the case stays, and can be edited.
      expect(doc.fileName).toBe('case.sacm');
      expect(doc.reading).toBe(false);
      expect(doc.opening).toBeNull();
      expect((await edit()).now).toBe('applied');
      await act(async () => ask.mock.calls[0]![0]());
      await settle();
      expect(doc.fileName).toBe('assurance-forge-braking-example.sacm.xmi');
    });
  }

  it('with nothing changed, nothing is asked again', async () => {
    await reads();
    await act(async () => give(new Response('<next/>')));
    await settle();
    expect(ask).not.toHaveBeenCalled();
    expect(doc.fileName).toBe('assurance-forge-braking-example.sacm.xmi');
  });

  it('stays when the file cannot be read', async () => {
    await reads();
    await edit();
    await act(async () => fail(new TypeError('no network')));
    await settle();
    expect(doc.state).toEqual({ kind: 'exampleMissing' });
    expect(close).not.toHaveBeenCalled();
    expect(doc.fileName).toBe('case.sacm');
    expect(doc.history).toMatchObject({ revision: 2, modified: true });
    expect((await edit()).now).toBe('applied');
  });

  it('stays when the open is cancelled', async () => {
    await reads();
    await edit();
    await act(async () => doc.cancelOpen());
    await settle();
    expect(doc.state).toMatchObject({ kind: 'openCancelled' });
    expect(close).not.toHaveBeenCalled();
    expect(doc.fileName).toBe('case.sacm');
    expect(doc.reading).toBe(false);
    await act(async () => give(new Response('<next/>')));
    await settle();
    expect(doc.fileName).toBe('case.sacm');
    expect((await edit()).now).toBe('applied');
  });

  it('text still being typed as the file comes is applied, and asked about', async () => {
    await reads();
    const field = document.body.appendChild(document.createElement('textarea'));
    field.addEventListener('blur', () => void doc.setText('G1', 'statement', 'typed', 'goal', () => undefined));
    field.focus();
    await act(async () => give(new Response('<next/>')));
    await settle();
    field.remove();
    expect(setText).toHaveBeenCalledOnce();
    expect(ask).toHaveBeenCalledOnce();
    expect(doc.fileName).toBe('case.sacm');
  });
});

describe('what the core answers late, or not at all', () => {
  it('an answer of an older revision changes nothing once a newer one is shown', async () => {
    let give: () => void = () => undefined;
    late = new Promise((resolve) => (give = resolve));
    await edit();
    act(() => void doc.undo(() => undefined));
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
    expect(doc.history).toMatchObject({ revision: 2, modified: true, reviewModified: false });
    // Drawn all the same.
    expect(doc.diagram?.revision).toBe(2);
    expect(doc.outline).toEqual([{ id: 'row at 2' }]);
    expect(doc.packages).toEqual([{ id: 'P', name: 'at 2' }]);
    expect(doc.state.kind).not.toBe('relayoutFailed');
    unread = false;
    await act(async () => void doc.undo(() => undefined));
    await settle();
    expect(doc.history).toMatchObject({ revision: 3, canUndo: true });
  });

  it('the history is not taken as known where only the core’s answer will do (#1929)', async () => {
    unread = true;
    const from = doc.diagram!.revision;
    let asked: unknown[] = [];
    await act(async () => {
      void doc.setUndeveloped('G1', true, from, 'G1', () => undefined);
      asked = [await doc.settledHistory(true), await doc.settledHistory()];
    });
    await settle();
    expect(asked).toMatchObject([null, { modified: true }]);
  });

  it('a change of the review refused that may leave another to undo reads the history again, and nothing else (#1929)', async () => {
    const refused = async (): Promise<ReviewResult> => ({ result: 'refused', code: 'AF-REVIEW-076', arguments: ['F1'] });
    const before = doc.history;
    await act(async () => void (await doc.changeReview(refused)));
    await settle();
    expect(doc.history).toBe(before);
    await act(async () => void (await doc.changeReview(refused, { forgetsUndo: true })));
    await settle();
    expect(doc.history).not.toBe(before);
    expect(doc.history).toEqual(before);
    expect(doc.reviewStale).toBe(false);
  });

  it('an edit of a proposal whose history cannot be read is taken as of the review, not saved', async () => {
    await act(async () => void doc.proposal((on) => on.openProposal('P1'), undefined, () => undefined));
    await settle();
    expect(doc.history).toMatchObject({ proposal: 'P1', reviewModified: false });
    unread = true;
    const from = doc.diagram!.revision;
    let asked: unknown;
    await act(async () => {
      void doc.setUndeveloped('G1', true, from, 'G1', () => undefined);
      asked = await doc.settledHistory();
    });
    await settle();
    expect(asked).toMatchObject({ reviewModified: true });
    expect(doc.history).toMatchObject({ reviewModified: true });
  });

  it('a save sent before an edit does not keep what the edit did from the status line', async () => {
    let written: () => void = () => undefined;
    const before = saving;
    save.mockImplementationOnce(async () => {
      await new Promise<void>((resolve) => (written = resolve));
      return before();
    });
    act(() => void doc.save(false));
    await settle();
    expect(save).toHaveBeenCalledOnce();
    let arrive: () => void = () => undefined;
    faces = new Promise((resolve) => (arrive = resolve));
    await act(async () => void doc.setText('G1', 'statement', 'new', 'goal', () => undefined));
    await act(async () => written());
    await settle();
    expect(doc.state).toMatchObject({ kind: 'saved' });
    await act(async () => arrive());
    await settle();
    expect(doc.state).toEqual({ kind: 'textChanged', field: 'statement', made: 2 });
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

describe('a recovery copy discarded', () => {
  for (const failed of [false, true]) {
    it(failed ? 'and not gone is said to be there still (#1783)' : 'is said to be', async () => {
      copy = { result: 'found', name: 'case.sacm', writtenAt: 1, baseMatches: true };
      await act(async () => doc.openFile(new File(['<case/>'], 'case.sacm')));
      await settle();
      expect(doc.recovery).not.toBeNull();
      if (failed) discard.mockRejectedValueOnce(new Error('blocked'));
      await act(async () => doc.discardRecovery());
      await settle();
      expect(doc.recovery).toBeNull();
      expect(doc.state).toEqual({ kind: failed ? 'recoveryNotDiscarded' : 'recoveryDiscarded' });
    });
  }
});

describe('a recovery copy this version cannot read (#1783)', () => {
  const opens = async (code: string) => {
    copy = { result: 'unreadable', code };
    discard.mockClear();
    await act(async () => doc.openFile(new File(['<case/>'], 'case.sacm')));
    await settle();
  };

  it('is asked about, and discarded only when that is chosen', async () => {
    await opens('AF-RECOVER-002');
    expect(doc.unreadCopy).toEqual({ code: 'AF-RECOVER-002', another: false });
    expect(doc.state.kind).toBe('result');
    await act(async () => doc.discardRecovery());
    await settle();
    expect(discard).toHaveBeenCalledOnce();
    expect(doc.unreadCopy).toBeNull();
    expect(doc.state).toEqual({ kind: 'recoveryDiscarded' });
  });

  it('is kept, and said to be, when it is not', async () => {
    await opens('AF-RECOVER-003');
    await act(async () => doc.keepUnreadCopy());
    await settle();
    expect(discard).not.toHaveBeenCalled();
    expect(doc.unreadCopy).toBeNull();
    expect(doc.state).toEqual({ kind: 'unreadCopyKept' });
  });

  it('is told from one asked about before it, and what could not be read is said after each answer', async () => {
    waiting.mockRejectedValueOnce(new Error('unknown'));
    next.mockResolvedValueOnce({ result: 'unreadable', code: 'AF-RECOVER-007' }).mockResolvedValueOnce({ result: 'unreadable', code: 'AF-RECOVER-003' });
    await opens('AF-RECOVER-002');
    expect(doc.state).toEqual({ kind: 'recoverySetAside', codes: ['AF-REPORT-019'] });
    await act(async () => doc.keepUnreadCopy());
    await settle();
    expect(doc.state).toEqual({ kind: 'unreadCopyKept', unread: ['AF-REPORT-019', 'AF-RECOVER-007'] });
    expect(doc.unreadCopy).toEqual({ code: 'AF-RECOVER-003', another: true });
    await act(async () => doc.discardRecovery());
    await settle();
    expect(doc.state).toEqual({ kind: 'recoveryDiscarded', unread: ['AF-REPORT-019', 'AF-RECOVER-007'] });
    // Another opening starts anew.
    await opens('AF-RECOVER-003');
    expect(doc.unreadCopy).toEqual({ code: 'AF-RECOVER-003', another: false });
    await act(async () => doc.keepUnreadCopy());
    await settle();
    expect(doc.state).toEqual({ kind: 'unreadCopyKept' });
  });

  it('a Discard that comes when it is answered deletes nothing more', async () => {
    await opens('AF-RECOVER-002');
    await act(async () => doc.discardRecovery());
    await act(async () => doc.discardRecovery());
    await settle();
    expect(discard).toHaveBeenCalledOnce();
  });

  it('the reviews kept wait until no copy is looked for, at the opening and between two answers (RR11)', async () => {
    waiting.mockResolvedValueOnce([{ id: 'r1', savedAt: 1 }]);
    let say: (said: object | null) => void = () => undefined;
    const asked = () => next.mockImplementationOnce(() => new Promise((resolve) => (say = resolve)));
    asked();
    copy = null;
    await act(async () => doc.openFile(new File(['<case/>'], 'case.sacm')));
    await settle();
    expect(doc.reportsWaiting).toHaveLength(1);
    expect(doc.copiesSought).toBe(true);
    await act(async () => say({ result: 'unreadable', code: 'AF-RECOVER-003' }));
    await settle();
    expect(doc.unreadCopy).not.toBeNull();
    expect(doc.copiesSought).toBe(false);
    let gone: () => void = () => undefined;
    discard.mockImplementationOnce(() => new Promise((resolve) => (gone = () => resolve(undefined))));
    asked();
    await act(async () => doc.discardRecovery());
    expect(doc.copiesSought).toBe(true);
    await act(async () => gone());
    await settle();
    expect(doc.copiesSought).toBe(true);
    await act(async () => say(null));
    await settle();
    expect(doc.copiesSought).toBe(false);
  });

  it('is not asked about where it may be read later, nor once the file is closed', async () => {
    await opens('AF-RECOVER-007');
    expect(doc.unreadCopy).toBeNull();
    expect(doc.state).toEqual({ kind: 'recoverySetAside', codes: ['AF-RECOVER-007'] });
    await opens('AF-RECOVER-005');
    expect(doc.unreadCopy).toEqual({ code: 'AF-RECOVER-005', another: false });
    await act(async () => doc.closeFile());
    await settle();
    expect(doc.unreadCopy).toBeNull();
  });
});

it('the reviews kept that the browser does not answer of are said, and none is asked about (#1821)', async () => {
  waiting.mockRejectedValueOnce(new Error('unknown'));
  copy = null;
  await act(async () => doc.openFile(new File(['<case/>'], 'case.sacm')));
  await settle();
  expect(doc.state).toEqual({ kind: 'recoverySetAside', codes: ['AF-REPORT-019'] });
  expect(doc.reportsWaiting).toEqual([]);
});

it('of several reviews kept, a Discard answers one, and says so or that it failed, and the others are asked about still (#1821)', async () => {
  waiting.mockResolvedValueOnce([3, 2, 1].map((n) => ({ id: `r${n}`, savedAt: n })));
  copy = null;
  await act(async () => doc.openFile(new File(['<case/>'], 'case.sacm')));
  await settle();
  expect(doc.reportsWaiting.map((each) => each.id)).toEqual(['r3', 'r2', 'r1']);
  await act(async () => doc.discardWaitingReport('r2'));
  await settle();
  expect(discardKept).toHaveBeenLastCalledWith('r2');
  expect(doc.reportsWaiting.map((each) => each.id)).toEqual(['r3', 'r1']);
  expect(doc.state).toEqual({ kind: 'reportDiscarded' });
  // It stays in the question, which says so, and the status line does not.
  let fail: () => void = () => undefined;
  const blocked = () => discardKept.mockImplementationOnce(() => new Promise((_resolve, reject) => (fail = () => reject(new Error('blocked')))));
  blocked();
  await act(async () => doc.discardWaitingReport('r3'));
  // One at a time.
  await act(async () => doc.discardWaitingReport('r1'));
  expect(discardKept).toHaveBeenCalledTimes(2);
  expect(doc.reportsWaiting.map((each) => each.id)).toEqual(['r3', 'r1']);
  await act(async () => fail());
  await settle();
  expect(doc.reportsWaiting.map((each) => each.id)).toEqual(['r3', 'r1']);
  expect(doc.reportDiscardsFailed).toBe(1);
  expect(doc.state).toEqual({ kind: 'reportDiscarded' });
  // Another opened meanwhile: the status line says it, the question being answered.
  blocked();
  await act(async () => doc.discardWaitingReport('r3'));
  expect(doc.reportDiscardsFailed).toBe(0);
  await act(async () => void doc.openWaitingReport('r1', () => undefined));
  await settle();
  await act(async () => fail());
  await settle();
  expect(doc.state).toEqual({ kind: 'reportNotDiscarded' });
});

it('Not now closes the question of the reviews kept and touches none, and all are asked about at the next opening (#1821)', async () => {
  const kept = [3, 2, 1].map((n) => ({ id: `r${n}`, savedAt: n }));
  copy = null;
  discardKept.mockClear();
  openKept.mockClear();
  for (let opening = 0; opening < 2; opening += 1) {
    waiting.mockResolvedValueOnce(kept);
    await act(async () => doc.openFile(new File(['<case/>'], 'case.sacm')));
    await settle();
    expect(doc.reportsWaiting).toEqual(kept);
    const said = doc.state;
    await act(async () => doc.leaveWaitingReports());
    await settle();
    expect(doc.reportsWaiting).toEqual([]);
    expect(doc.state).toEqual(said);
  }
  expect(discardKept).not.toHaveBeenCalled();
  expect(openKept).not.toHaveBeenCalled();
});

it('a recovery copy that cannot be written with a save is said once the page asks for the next (#1795)', async () => {
  const wait = () => act(async () => new Promise((resolve) => setTimeout(resolve, RECOVERY_DELAY + 100)));
  reviewAt = 1;
  reviewSaved = false;
  copy = null;
  await act(async () => doc.openFile(new File(['<case/>'], 'case.sacm')));
  await settle();
  await edit();
  await wait();
  expect(keep).toHaveBeenLastCalledWith('case.sacm', 2);
  keep.mockClear();
  const refused = { result: 'refused', code: 'AF-RECOVER-004' } as { result: string };
  keep.mockResolvedValueOnce(refused).mockResolvedValueOnce(refused);
  await act(async () => void doc.save(false));
  await settle();
  expect(doc.history).toMatchObject({ modified: false, reviewModified: true });
  await wait();
  await wait();
  expect(keep).toHaveBeenCalled();
  expect(doc.state).toEqual({ kind: 'recoveryNotKept', code: 'AF-RECOVER-004' });
});

it('no recovery copy or kept review is looked for once the file is closed as it opens (#1783)', async () => {
  find.mockClear();
  waiting.mockClear();
  let list: () => void = () => undefined;
  listing = new Promise<void>((resolve) => (list = resolve));
  await act(async () => doc.openFile(new File(['<other/>'], 'other.sacm')));
  await settle();
  await act(async () => void doc.closeFile());
  await act(async () => list());
  await settle();
  expect(find).not.toHaveBeenCalled();
  expect(waiting).not.toHaveBeenCalled();
  listing = null;
});

describe('what follows an edit, a save or a change of the review (#1767, #1775)', () => {
  const nothing = () => undefined;
  const mark = () => act(async () => void doc.changeReview((on) => on.markNothingFound('G1', 'clarity', null, 0)));
  const kept = () => act(async () => new Promise((resolve) => setTimeout(resolve, RECOVERY_DELAY + 50)));

  it('a recovery copy that got no answer is tried again, and said when that fails too', async () => {
    keep.mockClear();
    keep.mockRejectedValueOnce(new Error('ipc')).mockRejectedValueOnce(new Error('ipc'));
    await edit();
    await kept();
    expect(keep).toHaveBeenCalledOnce();
    expect(doc.state.kind).toBe('undevelopedSet');
    await kept();
    expect(keep).toHaveBeenCalledTimes(2);
    expect(doc.state).toEqual({ kind: 'recoveryNotKept', code: 'AF-RECOVER-004' });
    await act(async () => new Promise((resolve) => setTimeout(resolve, 2 * RECOVERY_DELAY)));
    expect(keep).toHaveBeenCalledTimes(3);
    expect(keep).toHaveBeenLastCalledWith('case.sacm', 2);
  });

  it('a recovery copy that could not be written once, and then was, is not said (#1828)', async () => {
    keep.mockClear();
    keep.mockResolvedValueOnce({ result: 'refused', code: 'AF-RECOVER-004' } as { result: string });
    await edit();
    await kept();
    expect(keep).toHaveBeenCalledOnce();
    await kept();
    expect(keep).toHaveBeenCalledTimes(2);
    expect(doc.state.kind).toBe('undevelopedSet');
  });

  it('a recovery copy that could not be written twice is asked for again by itself, and said once', async () => {
    keep.mockClear();
    const refused = { result: 'refused', code: 'AF-RECOVER-004' } as { result: string };
    keep.mockResolvedValueOnce(refused).mockResolvedValueOnce(refused);
    await edit();
    await kept();
    expect(keep).toHaveBeenCalledOnce();
    expect(doc.state.kind).toBe('undevelopedSet');
    await kept();
    expect(keep).toHaveBeenCalledTimes(2);
    const said = doc.state;
    expect(said).toEqual({ kind: 'recoveryNotKept', code: 'AF-RECOVER-004' });
    await act(async () => new Promise((resolve) => setTimeout(resolve, 2 * RECOVERY_DELAY)));
    expect(keep).toHaveBeenCalledTimes(3);
    expect(doc.state).toBe(said);
    // Written: no more is asked for until something changes.
    await act(async () => new Promise((resolve) => setTimeout(resolve, 1.5 * RECOVERY_DELAY)));
    expect(keep).toHaveBeenCalledTimes(3);
  }, 10_000);

  for (const [how, change] of [
    ['the interface’s language', () => root.render(<Page language="ja" />)],
    ['the case’s language', () => void doc.readIn('ja', nothing)],
  ] as const) {
    it(`a save stays known while ${how} waits for its fonts`, async () => {
      await edit();
      let arrive: () => void = nothing;
      faces = new Promise((resolve) => (arrive = resolve));
      await act(async () => change());
      await settle();
      await act(async () => void doc.save(false));
      await settle();
      expect(doc.history?.modified).toBe(false);
      await act(async () => arrive());
      await settle();
      expect(doc.history?.modified).toBe(false);
    });
  }

  it('a finding made while the diagram is not drawn is kept to recover', async () => {
    faces = new Promise(nothing);
    await edit();
    await kept();
    keep.mockClear();
    await mark();
    await kept();
    expect(keep).toHaveBeenCalled();
    expect(doc.history?.reviewModified).toBe(true);
  });

  it('an agent’s finding filed while the diagram is not drawn is kept to recover', async () => {
    faces = new Promise(nothing);
    await edit();
    await kept();
    keep.mockClear();
    await marked();
    await act(async () => doc.reviewChanged());
    await kept();
    expect(keep).toHaveBeenCalled();
    expect(doc.history?.reviewModified).toBe(true);
  });

  it('a finding made while the history cannot be read is taken as not saved', async () => {
    unread = true;
    await mark();
    await settle();
    expect(doc.history?.reviewModified).toBe(true);
    expect(doc.history?.modified).toBe(false);
  });

  it('a command given while an undo waits is of the case before it', async () => {
    await edit();
    let answered: () => void = nothing;
    undo.mockImplementationOnce(async () => {
      await new Promise<void>((resolve) => (answered = resolve));
      return made();
    });
    act(() => void doc.undo(nothing));
    const later = await edit();
    expect(undeveloped).toHaveBeenCalledOnce();
    await act(async () => answered());
    await settle();
    expect(undeveloped).toHaveBeenLastCalledWith('G1', true, 2);
    expect(later.now).toBe('refused');
  });

  it('a change of the review follows the edits asked before it', async () => {
    let answerFirst: () => void = nothing;
    working = new Promise((resolve) => (answerFirst = resolve));
    act(() => {
      void doc.setUndeveloped('G1', true, 1, 'G1', nothing);
      void doc.setUndeveloped('G2', true, 1, 'G2', nothing);
    });
    await mark();
    await settle();
    expect(marked).not.toHaveBeenCalled();
    working = null;
    await act(async () => answerFirst());
    await settle();
    expect(undeveloped).toHaveBeenCalledTimes(2);
    expect(marked).toHaveBeenCalledOnce();
    expect(marked.mock.invocationCallOrder[0]).toBeGreaterThan(undeveloped.mock.invocationCallOrder[1]!);
  });

  it('a change of the review that waited is known where an open was asked for and cancelled meanwhile', async () => {
    vi.stubGlobal('fetch', () => new Promise(nothing));
    await act(async () => doc.openExample());
    let answerFirst: () => void = nothing;
    working = new Promise((resolve) => (answerFirst = resolve));
    act(() => {
      void doc.setUndeveloped('G1', true, 1, 'G1', nothing);
      void doc.setUndeveloped('G2', true, 1, 'G2', nothing);
    });
    await mark();
    await act(async () => doc.cancelOpen());
    await settle();
    working = null;
    await act(async () => answerFirst());
    await settle();
    expect(marked).toHaveBeenCalledOnce();
    expect(doc.history?.reviewModified).toBe(true);
  });

  for (const [how, bytes] of [
    ['read', async () => new TextEncoder().encode('<other/>').buffer],
    ['not read', async () => Promise.reject(new Error('gone'))],
  ] as const) {
    it(`a file asked for and ${how} after something else was asked for leaves the case open`, async () => {
      const file = new File(['<other/>'], 'other.sacm');
      Object.defineProperty(file, 'arrayBuffer', { value: bytes });
      const asks = vi.fn();
      close.mockClear();
      await act(async () => doc.openFile(file, asks, () => false));
      await settle();
      expect(doc.fileName).toBe('case.sacm');
      expect(asks).not.toHaveBeenCalled();
      expect(close).not.toHaveBeenCalled();
      expect(doc.reading).toBe(false);
    });
  }

  it('recovery copies that get no answer are said, however steadily the case is changed', async () => {
    keep.mockClear();
    keep.mockRejectedValueOnce(new Error('ipc')).mockRejectedValueOnce(new Error('ipc'));
    await edit();
    await kept();
    expect(keep).toHaveBeenCalledOnce();
    await edit();
    await kept();
    expect(keep).toHaveBeenCalledTimes(2);
    expect(doc.state).toEqual({ kind: 'recoveryNotKept', code: 'AF-RECOVER-004' });
  });

  it('a recovery copy is asked for at least twice a minute, however long it gets no answer', async () => {
    keep.mockClear();
    keep.mockRejectedValue(new Error('ipc'));
    vi.useFakeTimers();
    try {
      act(() => void doc.setUndeveloped('G1', true, 1, 'G1', nothing));
      await act(async () => void (await vi.advanceTimersByTimeAsync(10)));
      await act(async () => void (await vi.advanceTimersByTimeAsync(300_000)));
      const before = keep.mock.calls.length;
      await act(async () => void (await vi.advanceTimersByTimeAsync(60_000)));
      expect(keep.mock.calls.length - before).toBe(2);
    } finally {
      vi.useRealTimers();
      keep.mockReset();
      keep.mockResolvedValue({ result: 'kept' });
    }
  });

  it('a change of the review still waiting its turn is not made of the file opened next', async () => {
    let answerFirst: () => void = nothing;
    working = new Promise((resolve) => (answerFirst = resolve));
    act(() => {
      void doc.setUndeveloped('G1', true, 1, 'G1', nothing);
      void doc.setUndeveloped('G2', true, 1, 'G2', nothing);
    });
    let made: unknown;
    await act(async () => void doc.changeReview((on) => on.markNothingFound('G1', 'clarity', null, 0)).then((result) => (made = result)));
    await act(async () => doc.openFile(new File(['<other/>'], 'other.sacm')));
    await settle();
    expect(doc.fileName).toBe('other.sacm');
    await act(async () => answerFirst());
    await settle();
    expect(marked).not.toHaveBeenCalled();
    expect(made).toMatchObject({ result: 'refused' });
  });

  it('the last text size asked for is the one laid out, however fast it is asked', async () => {
    const sized = (to: number) => doc.setTextStyle({ size: to } as never);
    await act(async () => void (await sized(10)));
    await act(async () => void (await Promise.all([sized(12), sized(10)])));
    expect(size).toBe(10);
    // One that failed is tried again.
    setStyle.mockRejectedValueOnce(new Error('ipc'));
    await act(async () => void (await sized(14)));
    expect(size).toBe(10);
    await act(async () => void (await sized(14)));
    expect(size).toBe(14);
  });

  it('text sent as an open is cancelled does not reach the case from the proposal being closed', async () => {
    await act(async () => void doc.proposal((on) => on.openProposal('P1'), undefined, nothing));
    await settle();
    vi.stubGlobal('fetch', () => new Promise(nothing));
    await act(async () => doc.openExample());
    let closed: () => void = nothing;
    working = new Promise((resolve) => (closed = resolve));
    faces = new Promise(nothing);
    await act(async () => void doc.proposal((on) => on.closeProposal(0), undefined, nothing));
    await act(async () => doc.cancelOpen());
    await act(async () => closed());
    expect(proposal).toBeNull();
    const typed = vi.fn();
    await act(async () => void doc.setText('G1', 'statement', 'new', 'goal', nothing).then(typed));
    await settle();
    expect(setText).not.toHaveBeenCalled();
    expect(typed).toHaveBeenCalledExactlyOnceWith('refused');
  });

  it.each([false, true])('any field keeps a text the core did not answer for, and sends it again on Enter, not as it is left (#1784, S11), prose %s', async (multiline) => {
    const host = document.body.appendChild(document.createElement('div'));
    const page = createRoot(host);
    const field = () => host.querySelector<HTMLInputElement | HTMLTextAreaElement>('input, textarea')!;
    await act(async () => page.render(<TextProperty what="text" label="Statement" value="Old" multiline={multiline} hint="" onCommit={(text, _takes, onMade) => doc.setText('G1', 'statement', text, 'goal', nothing, undefined, 'en', onMade)} />));
    setText.mockImplementationOnce(() => Promise.reject(new Error('core-poisoned')));
    await act(async () => {
      field().focus();
      Object.getOwnPropertyDescriptor(multiline ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype, 'value')!.set!.call(field(), 'New');
      field().dispatchEvent(new Event('input', { bubbles: true }));
    });
    await act(async () => void field().dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: multiline, bubbles: true })));
    await settle();
    expect(setText).toHaveBeenCalledTimes(1);
    expect(field().value).toBe('New');
    expect(field().getAttribute('aria-invalid')).toBe('true');
    expect(doc.state.kind).toBe('relayoutFailed');
    await act(async () => field().blur());
    await settle();
    expect(setText).toHaveBeenCalledTimes(1);
    await act(async () => void field().dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: multiline, bubbles: true })));
    await settle();
    expect(setText.mock.calls).toEqual([['G1', 'statement', 'New', 'en'], ['G1', 'statement', 'New', 'en']]);
    await act(async () => page.unmount());
    host.remove();
  });

  it('a text decided before a proposal was shown is refused in the status line, its field told of nothing (#1812)', async () => {
    let shows: () => void = nothing;
    working = new Promise((resolve) => (shows = resolve));
    act(() => void doc.proposal((on) => on.openProposal('P1'), undefined, nothing));
    const heard = vi.fn(() => true);
    act(() => void doc.setText('G1', 'name', 'new', 'goal', nothing, undefined, 'en', undefined, heard));
    // The proposal, once drawn, says itself over it.
    faces = new Promise(nothing);
    await act(async () => shows());
    await settle();
    expect(setText).not.toHaveBeenCalled();
    expect(heard).not.toHaveBeenCalled();
    expect(doc.state).toMatchObject({ kind: 'editRefused', code: 'AF-EDIT-009' });
  });

  it.each([true, false])('the field of a text the core did not answer for is told so (#1812), thrown at once %s', async (atOnce) => {
    setText.mockImplementationOnce(() => {
      if (atOnce) throw new Error('core-poisoned');
      return Promise.reject(new Error('core-poisoned'));
    });
    const heard = vi.fn(() => true);
    const typed = vi.fn();
    await act(async () => void doc.setText('G1', 'name', 'new', 'goal', nothing, undefined, 'en', undefined, heard).then(typed));
    await settle();
    expect(heard).toHaveBeenCalledExactlyOnceWith(null);
    expect(typed).toHaveBeenCalledExactlyOnceWith('refused');
  });

  it('a further description, a covered version and a location hear the revision they made, before their answer (#1812)', async () => {
    const heard: string[] = [];
    await act(async () => {
      await doc.furtherDescription('G1', { kind: 'set', key: 'D2', place: 2, text: 'Scope', language: 'en' }, 'goal', nothing, (at) => heard.push(`made ${at}`));
      heard.push('answered');
      await doc.setCovers('Sn1', 'A1', { key: 'K', name: null, language: null, version: '2' }, nothing, {} as never, (at) => heard.push(`made ${at}`));
      heard.push('answered');
    });
    expect(heard).toEqual(['made 2', 'answered', 'made 3', 'answered']);
    await act(async () => {
      await doc.setLocation('Sn1', 'R1', 'Evidence', 'a.pdf', nothing, undefined, 'en', (at) => heard.push(`made ${at}`));
      heard.push('answered');
    });
    expect(heard.slice(4)).toEqual(['made 4', 'answered']);
  });
});

describe('one proposal made again before the others that wait (#1926)', () => {
  it('has the review read again at once, and the others are still made again', async () => {
    let give: () => void = () => undefined;
    slice = new Promise((resolve) => (give = resolve));
    toRemake = ['P1', 'P2', 'P3'];
    await edit();
    expect(doc.rebasing).toBe(true);
    const read = doc.rebased;
    await act(async () => doc.settleProposal('P3'));
    expect(doc.rebased).toBe(read + 1);
    expect(doc.rebasing).toBe(true);
    expect(toRemake).toEqual(['P1', 'P2']);
    // A proposal opened now moves the revision: the rest are asked for on that one.
    await act(async () => void doc.proposal((on) => on.openProposal('P3'), undefined, () => undefined));
    await settle();
    expect(doc.rebasing).toBe(true);
    await act(async () => give());
    await settle();
    expect(toRemake).toEqual([]);
    expect(doc.rebasing).toBe(false);
    expect(doc.rebased).toBeGreaterThan(read + 1);
  });

  it('that is the last leaves none being made again, and the review read', async () => {
    let give: () => void = () => undefined;
    slice = new Promise((resolve) => (give = resolve));
    toRemake = ['P1'];
    await edit();
    await act(async () => doc.settleProposal('P1'));
    const read = doc.rebased;
    await act(async () => give());
    await settle();
    expect(doc.rebasing).toBe(false);
    expect(doc.rebased).toBeGreaterThan(read);
  });
});

describe('a change on its way (#1799)', () => {
  it('an edit is, until the history that says it is not saved is read', async () => {
    let give: () => void = () => undefined;
    working = new Promise((resolve) => (give = resolve));
    expect(doc.underWay()).toBe(false);
    await edit();
    expect(doc.history?.modified).toBe(false);
    expect(doc.underWay()).toBe(true);
    await act(async () => give());
    await settle();
    expect(doc.history?.modified).toBe(true);
    expect(doc.underWay()).toBe(false);
  });

  it('drawn late, a case saved meanwhile is not', async () => {
    faces = new Promise(() => undefined);
    await edit();
    act(() => void doc.save(false));
    await settle();
    expect(doc.history?.modified).toBe(false);
    expect(doc.underWay()).toBe(false);
  });

  it('a change of the review is, and one refused no longer', async () => {
    for (const refused of [false, true]) {
      let give: () => void = () => undefined;
      const until = new Promise<void>((resolve) => (give = resolve));
      await act(async () => {
        void doc.changeReview(async () => {
          await until;
          if (!refused) reviewSaved = false;
          return { result: refused ? 'refused' : 'done', revision: 1, code: 'AF-REVIEW-001', arguments: [] } as never;
        });
      });
      expect(doc.underWay()).toBe(true);
      await act(async () => give());
      await settle();
      expect(doc.history?.reviewModified).toBe(true);
      expect(doc.underWay()).toBe(false);
    }
  });
});
