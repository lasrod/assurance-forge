// @vitest-environment happy-dom
//
// What is asked before changes not saved are lost (S8, FI11): the review
// first, then the case, and what waited goes on only once both are answered.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { LinkedFile } from '../core/Core';
import type { CaseDocument } from '../document/useDocument';
import type { ViewWork } from '../shared/centreView';
import { sentNow, textsOnWay } from '../properties/keptDraft';
import { useSaveGuard } from './useSaveGuard';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const saveCase = vi.fn();
const say = vi.fn();
const settledHistory = vi.fn();
/** Counts the edits sent and the files opened. */
let moment = 0;
/** An edit or a change of the review is on its way. */
let underWay = false;
/** Whether every edit on its way is taken, and whether the case is still the one open. */
const editsTaken = vi.fn(async () => true);
let same = true;
const doc = { save: saveCase, settledHistory, moment: () => moment, underWay: () => underWay, editsTaken, say, sameFile: () => async () => same } as unknown as Parameters<typeof useSaveGuard>[0]['doc'];
/** The browser's: it has no Save As, and knows no folders. */
const web = { saveAs: null } as unknown as CaseDocument['core'];
const then = vi.fn();
let root: Root;
let hook: ReturnType<typeof useSaveGuard>;

/** How many refused texts are kept in their fields. */
let unappliedKept = 0;

interface Held { unread?: boolean; modified?: boolean; reviewModified?: boolean; linked?: string[]; readOnly?: boolean; works?: ViewWork[] }
function Page({ unread = false, modified = false, reviewModified = false, linked = [], readOnly = false, works = [] }: Held) {
  hook = useSaveGuard({
    core: web,
    opened: 1,
    diagram: { revision: 1 } as unknown as CaseDocument['diagram'],
    history: unread ? null : ({ modified, reviewModified, readOnly: null } as unknown as CaseDocument['history']),
    review: null,
    modified,
    linked: linked.map((document) => ({ document, state: 'unread', code: null })) as unknown as LinkedFile[],
    fileReadOnly: readOnly ? 'patternsReadOnly' : null,
    works,
    unappliedTexts: () => unappliedKept,
    textsOnWay,
    doc,
  });
  return null;
}
/** The page drawn with what it last heard; the core says the same unless a test says otherwise. */
const show = (held: Held) => {
  settledHistory.mockResolvedValue({ modified: held.modified ?? false, reviewModified: held.reviewModified ?? false, readOnly: null });
  return act(async () => root.render(<Page {...held} />));
};

beforeEach(() => {
  vi.clearAllMocks();
  same = true;
  unappliedKept = 0;
  root = createRoot(document.createElement('div'));
});
afterEach(() => act(async () => root.unmount()));

describe('before changes are lost', () => {
  it('nothing is asked where nothing is', async () => {
    await show({});
    await act(async () => hook.guardSettled(then));
    expect(then).toHaveBeenCalledOnce();
  });

  it('what is to be accepted is recorded only once every question is answered (#1949)', async () => {
    const accepts = { make: vi.fn(async () => true), back: vi.fn(async () => undefined) };
    // The case first, as that question may still be cancelled; then the review, whether or not it held anything before.
    await show({ modified: true });
    await act(async () => hook.guardSettled(then, undefined, false, accepts));
    expect(hook.losing).toBeNull();
    expect(hook.unsaved).not.toBeNull();
    await act(async () => hook.unsaved?.());
    expect(hook.losing?.accepts).toBe(accepts);
    expect([accepts.make.mock.calls.length, then.mock.calls.length]).toEqual([0, 0]);
    // It is the dialog's answer that records it, and then goes on.
    await act(async () => hook.losing?.then());
    expect(then).toHaveBeenCalledExactlyOnceWith({ modified: true, reviewModified: true, viewsHeld: false }, expect.any(Function));
    // With nothing not saved, the review is asked about all the same, and once.
    await show({});
    await act(async () => hook.guardSettled(then, undefined, false, accepts));
    expect([hook.unsaved, hook.losing?.accepts]).toEqual([null, accepts]);
  });

  describe('a new pattern accepted, its question answered (#1949)', () => {
    /** What was done, in order. */
    let did: string[] = [];
    let made = true;
    let sentText: () => void = () => undefined;
    const accepts = { make: async () => (did.push('make'), made), back: async () => void did.push('back') };
    const goesOn = () => void did.push('opens');
    const saving = (outcome: () => Promise<boolean>) => async () => (did.push('save'), outcome());
    const asked = async () => {
      did = [];
      made = true;
      settledHistory.mockResolvedValue({ revision: 1, modified: false, reviewModified: false });
      await act(async () => hook.guardSettled(goesOn, undefined, false, accepts));
      expect(hook.losing).not.toBeNull();
    };
    const answer = (save: ((written: () => void) => Promise<boolean>) | null) => act(async () => hook.answerLosing(save));

    it('is recorded, saved where that was chosen, and opened', async () => {
      await show({});
      await asked();
      await answer(saving(async () => true));
      expect(did).toEqual(['make', 'save', 'opens']);
      await asked();
      settledHistory.mockResolvedValue({ revision: 1, modified: false, reviewModified: true });
      await answer(null);
      expect(did).toEqual(['make', 'opens']);
      // Not recorded, it is neither saved nor opened, and there is nothing to take back.
      await asked();
      made = false;
      await answer(saving(async () => true));
      expect(did).toEqual(['make']);
      expect(hook.losing).toBeNull();
      expect(say).not.toHaveBeenCalled();
    });

    it('is taken back where the save was cancelled, refused or not answered', async () => {
      await show({});
      // Cancelled and refused answer alike; the save has said which.
      await asked();
      await answer(saving(async () => false));
      expect(did).toEqual(['make', 'save', 'back']);
      expect(say).not.toHaveBeenCalled();
      await asked();
      await answer(saving(async () => Promise.reject(new Error('gone'))));
      expect(did).toEqual(['make', 'save', 'back']);
      expect(say).toHaveBeenCalledExactlyOnceWith({ kind: 'reviewSaveRefused', code: 'AF-SAVE-007' });
      expect(hook.losing).toBeNull();
    });

    it('is taken back and asked about again where something was changed meanwhile', async () => {
      await show({});
      for (const now of [{ revision: 2, modified: true, reviewModified: false }, { revision: 1, modified: true, reviewModified: true }, null]) {
        await asked();
        await answer(
          saving(async () => {
            settledHistory.mockResolvedValue(now);
            return true;
          }),
        );
        expect(did).toEqual(['make', 'save', 'back']);
        if (now) expect(hook.unsaved).not.toBeNull();
        else expect(hook.losing).not.toBeNull();
      }
      // Without a save too: edited while it was being recorded.
      await asked();
      settledHistory.mockResolvedValue({ revision: 2, modified: true, reviewModified: true });
      await answer(null);
      expect(did).toEqual(['make', 'back']);
      expect(hook.unsaved).not.toBeNull();
    });

    it('is taken back where something is done while that is asked last, or a text stays in its field alone', async () => {
      await show({});
      for (const [meanwhile, over] of [
        [() => (moment += 1), () => undefined],
        [() => (unappliedKept = 1), () => (unappliedKept = 0)],
        [() => (sentText = sentNow()), () => sentText()],
      ] as const) {
        await asked();
        let past: (now: object) => void = () => undefined;
        settledHistory.mockReturnValueOnce(new Promise((resolve) => (past = resolve)));
        await act(async () => void hook.answerLosing(null));
        expect(did).toEqual(['make']);
        meanwhile();
        await act(async () => past({ revision: 1, modified: false, reviewModified: true }));
        expect(did).toEqual(['make', 'back']);
        // Asked about again, the text before the review.
        expect(unappliedKept > 0 ? hook.unapplied?.count : hook.losing).toBeTruthy();
        over();
      }
      // One asked about, and to be left behind, is not asked about again.
      unappliedKept = 1;
      settledHistory.mockResolvedValue({ revision: 1, modified: false, reviewModified: false });
      did = [];
      await act(async () => hook.guardSettled(goesOn, undefined, false, accepts));
      await act(async () => hook.unapplied?.then());
      await answer(null);
      expect(did).toEqual(['make', 'opens']);
    });

    it('is told as it is taken back whether the review was saved with it (#1997)', async () => {
      await show({});
      const back = vi.fn<(saved: boolean) => Promise<void>>(async () => undefined);
      const changed = async () => {
        settledHistory.mockResolvedValue({ revision: 2, modified: true, reviewModified: false });
        return true;
      };
      for (const [save, saved] of [
        [changed, true],
        [async () => false, false],
        // Refused once the browser had downloaded it.
        [async (written: () => void) => (written(), false), true],
        [async () => Promise.reject(new Error('gone')), false],
        [null, false],
      ] as const) {
        back.mockClear();
        settledHistory.mockResolvedValue({ revision: 1, modified: false, reviewModified: false });
        // Edited while it is recorded, where nothing is saved.
        const make = async () => (save === null && (await changed()), true);
        await act(async () => hook.guardSettled(goesOn, undefined, false, { make, back }));
        await answer(save);
        expect(back).toHaveBeenCalledExactlyOnceWith(saved);
      }
    });

    it('is neither recorded nor saved once something else was asked for', async () => {
      await show({});
      await asked();
      const { answerLosing } = hook;
      await act(async () => {
        hook.guardSettled(vi.fn());
        await answerLosing(saving(async () => true));
      });
      expect(did).toEqual([]);
      // Asked for while it is recorded: taken back, and never saved.
      await asked();
      const { make } = accepts;
      accepts.make = async () => (hook.guardSettled(vi.fn()), make());
      await answer(saving(async () => true));
      accepts.make = make;
      expect(did).toEqual(['make', 'back']);
    });

    it('is taken back where something else was asked for meanwhile, and only that is asked', async () => {
      await show({});
      await asked();
      const other = vi.fn();
      await answer(
        saving(async () => {
          hook.guardSettled(other);
          return true;
        }),
      );
      expect(did).toEqual(['make', 'save', 'back']);
      expect(other).toHaveBeenCalledOnce();
      expect(hook.losing).toBeNull();
    });
  });

  it('the review is asked about, then the case, then it goes on', async () => {
    await show({ modified: true, reviewModified: true });
    await act(async () => hook.guardSettled(then));
    expect(hook.losing).not.toBeNull();
    expect(hook.unsaved).toBeNull();
    await act(async () => hook.losing?.then());
    expect(hook.unsaved).not.toBeNull();
    expect(then).not.toHaveBeenCalled();
    await act(async () => hook.unsaved?.());
    expect(then).toHaveBeenCalledOnce();
  });

  it('what each view holds is asked about in turn, before the review and the case', async () => {
    const work = (name: string): ViewWork => ({ name, save: async () => true });
    await show({ reviewModified: true, works: [work('one'), work('two')] });
    await act(async () => hook.guardSettled(then));
    for (const name of ['one', 'two']) {
      expect(hook.unsavedView?.work.name).toBe(name);
      expect(hook.losing).toBeNull();
      const on = hook.unsavedView!.then;
      await act(async () => {
        hook.setUnsavedView(null);
        // The case is changed by what the last view saves.
        if (name === 'two') settledHistory.mockResolvedValue({ modified: true, reviewModified: true });
        on();
      });
    }
    expect(hook.unsavedView).toBeNull();
    await act(async () => hook.losing?.then());
    await act(async () => hook.unsaved?.());
    expect(then).toHaveBeenCalledExactlyOnceWith({ modified: true, reviewModified: true, viewsHeld: true }, expect.any(Function));
  });

  it('an edit still on its way is asked about', async () => {
    await show({});
    settledHistory.mockResolvedValue({ modified: true, reviewModified: false });
    await act(async () => hook.guardSettled(then));
    expect(then).not.toHaveBeenCalled();
    expect(hook.unsaved).not.toBeNull();
  });

  it('what the page last heard is asked about where the core does not answer', async () => {
    await show({ modified: true });
    settledHistory.mockResolvedValue(null);
    await act(async () => hook.guardSettled(then));
    expect(then).not.toHaveBeenCalled();
    expect(hook.unsaved).not.toBeNull();
  });

  it('an edit sent while the core was asked is asked about', async () => {
    await show({});
    let answer: (past: unknown) => void = () => undefined;
    settledHistory.mockReturnValueOnce(new Promise((resolve) => (answer = resolve))).mockResolvedValue({ modified: true, reviewModified: false });
    await act(async () => hook.guardSettled(then));
    moment += 1;
    await act(async () => answer({ modified: false, reviewModified: false }));
    expect(then).not.toHaveBeenCalled();
    expect(hook.unsaved).not.toBeNull();
  });

  it('an edit sent after the case was saved to go on is asked about, and what was asked is still told', async () => {
    await show({ modified: true });
    await act(async () => hook.guardSettled(then));
    // Save: another edit is sent before it is done.
    const saved = hook.unsaved!;
    await act(async () => hook.setUnsaved(null));
    moment += 1;
    await act(async () => saved());
    expect(then).not.toHaveBeenCalled();
    expect(hook.unsaved).not.toBeNull();
    settledHistory.mockResolvedValue({ modified: false, reviewModified: false });
    await act(async () => hook.unsaved?.());
    expect(then).toHaveBeenCalledExactlyOnceWith({ modified: true, reviewModified: false, viewsHeld: false }, expect.any(Function));
  });

  it('a refused text is asked about, and it goes on once left behind (S11)', async () => {
    await show({});
    unappliedKept = 1;
    await act(async () => hook.guardSettled(then));
    expect(then).not.toHaveBeenCalled();
    expect(hook.unapplied).toMatchObject({ count: 1, modified: false, closes: false });
    await act(async () => hook.unapplied?.then());
    expect(then).toHaveBeenCalledOnce();
  });

  it('with changes not saved too there is one question, also where the text is refused as it is left', async () => {
    await show({ modified: true });
    settledHistory.mockImplementation(async () => {
      unappliedKept = 2;
      return { modified: true, reviewModified: false };
    });
    await act(async () => hook.guardSettled(then, undefined, true));
    expect(hook.unsaved).toBeNull();
    expect(hook.unapplied).toMatchObject({ count: 2, modified: true, closes: true });
    await act(async () => hook.unapplied?.then());
    expect(hook.unsaved).toBeNull();
    expect(then).toHaveBeenCalledExactlyOnceWith({ modified: true, reviewModified: false, viewsHeld: false }, expect.any(Function));
  });

  it('what is asked for later takes down the question of what was asked for before (S11)', async () => {
    await show({});
    unappliedKept = 1;
    await act(async () => hook.guardSettled(then));
    expect(hook.unapplied).not.toBeNull();
    await show({ reviewModified: true });
    await act(async () => hook.guardClosing(vi.fn()));
    expect(hook.losing).not.toBeNull();
    expect(hook.unapplied).toBeNull();
    // One whose file is still being read too.
    await act(async () => hook.guardSettled(vi.fn(), new Promise(() => {})));
    expect(hook.losing).toBeNull();
  });

  it('the window’s close and Reload say that the file is closed (S11)', async () => {
    await show({});
    unappliedKept = 1;
    await act(async () => hook.guardClosing(then));
    expect(hook.unapplied).toMatchObject({ closes: true });
    await act(async () => hook.guardSettled(then));
    expect(hook.unapplied).toMatchObject({ closes: false });
  });

  it('a change still on its way is asked about where the core does not answer', async () => {
    await show({});
    settledHistory.mockRejectedValue(new Error('no answer'));
    underWay = true;
    await act(async () => hook.guardSettled(then));
    underWay = false;
    expect(then).not.toHaveBeenCalled();
    expect(hook.unsaved).not.toBeNull();
  });

  it('the review is asked about before a refused text', async () => {
    await show({ reviewModified: true });
    unappliedKept = 1;
    await act(async () => hook.guardSettled(then));
    expect(hook.unapplied).toBeNull();
    await act(async () => hook.losing?.then());
    expect(hook.unapplied).not.toBeNull();
  });

  it('what is still being typed in a field is sent first, and asked about once', async () => {
    await show({ modified: true });
    const field = document.body.appendChild(document.createElement('textarea'));
    field.focus();
    field.addEventListener('blur', () => {
      moment += 1;
      settledHistory.mockResolvedValue({ modified: true, reviewModified: false });
    });
    await act(async () => hook.guardSettled(then));
    expect(then).not.toHaveBeenCalled();
    await act(async () => hook.unsaved?.());
    field.remove();
    expect(then).toHaveBeenCalledOnce();
  });

  it('what is typed in a field while the case is saved to go on is sent, and asked about', async () => {
    await show({ modified: true });
    await act(async () => hook.guardSettled(then));
    const saved = hook.unsaved!;
    await act(async () => hook.setUnsaved(null));
    const field = document.body.appendChild(document.createElement('textarea'));
    field.focus();
    field.addEventListener('blur', () => {
      moment += 1;
      settledHistory.mockResolvedValue({ modified: true, reviewModified: false });
    });
    await act(async () => saved());
    field.remove();
    expect(then).not.toHaveBeenCalled();
    expect(hook.unsaved).not.toBeNull();
  });

  it('work a view began while the case was saved to go on is asked about', async () => {
    await show({ modified: true });
    await act(async () => hook.guardSettled(then));
    const saved = hook.unsaved!;
    await act(async () => hook.setUnsaved(null));
    await show({ works: [{ name: 'a draft', save: async () => true }] });
    await act(async () => saved());
    expect(then).not.toHaveBeenCalled();
    expect(hook.unsavedView?.work.name).toBe('a draft');
    // Given up: it is there still, and not asked about again.
    await act(async () => hook.unsavedView?.then());
    expect(then).toHaveBeenCalledExactlyOnceWith({ modified: true, reviewModified: false, viewsHeld: true }, expect.any(Function));
  });

  it('what was asked for first and answered late does not replace what was asked for after it', async () => {
    await show({});
    let answer: (past: unknown) => void = () => undefined;
    settledHistory.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    const second = vi.fn();
    await act(async () => hook.guardSettled(then));
    await act(async () => hook.guardSettled(second));
    expect(second).toHaveBeenCalledOnce();
    await act(async () => answer({ modified: true, reviewModified: false }));
    expect(hook.unsaved).toBeNull();
    expect(then).not.toHaveBeenCalled();
  });

  it('nor does one whose file is read last', async () => {
    await show({});
    let read: (there: boolean) => void = () => undefined;
    const second = vi.fn();
    await act(async () => hook.guardSettled(then, new Promise((resolve) => (read = resolve))));
    await act(async () => hook.guardSettled(second));
    await act(async () => read(true));
    expect(second).toHaveBeenCalledOnce();
    expect(then).not.toHaveBeenCalled();
  });

  it('what goes on is told whether something was asked for since', async () => {
    await show({});
    let still: (() => boolean) | undefined;
    await act(async () => hook.guardSettled((_asked, wanted) => (still = wanted)));
    expect(still?.()).toBe(true);
    await act(async () => hook.guardSettled(then));
    expect(still?.()).toBe(false);
  });

  for (const [first, ask] of [
    ['the review', () => show({ reviewModified: true, modified: true })],
    ['a view', () => show({ works: [{}, {}] as unknown as ViewWork[] })],
  ] as const) {
    it(`an answer about ${first} for what was asked before leaves the question asked since`, async () => {
      await ask();
      await act(async () => hook.guardSettled(then));
      const older = hook.losing?.then ?? hook.unsavedView?.then;
      expect(older).toBeTruthy();
      const second = vi.fn();
      await show({ modified: true });
      await act(async () => hook.guardSettled(second));
      expect(hook.unsaved).not.toBeNull();
      const asked = hook.unsaved;
      await act(async () => older?.());
      expect(hook.unsaved).toBe(asked);
      expect(hook.unsavedView?.then ?? older).toBe(older);
      await act(async () => hook.unsaved?.());
      expect(second).toHaveBeenCalledOnce();
      expect(then).not.toHaveBeenCalled();
    });
  }
});

describe('before the browser leaves the page', () => {
  const leaving = () => {
    const event = new Event('beforeunload', { cancelable: true });
    window.dispatchEvent(event);
    return event.defaultPrevented;
  };

  it('asks only where something may be lost', async () => {
    await show({});
    expect(leaving()).toBe(false);
    await show({ modified: true });
    expect(leaving()).toBe(true);
  });

  it('asks while a refused text is in its field (S11)', async () => {
    await show({});
    unappliedKept = 1;
    expect(leaving()).toBe(true);
    unappliedKept = 0;
    expect(leaving()).toBe(false);
  });

  it('asks while a text just sent is not answered: one the page itself refuses is no edit on its way (S11)', async () => {
    await show({});
    const answered = sentNow();
    expect(leaving()).toBe(true);
    answered();
    expect(leaving()).toBe(false);
  });

  it('asks while a change is on its way, which the page does not know of yet (#1799)', async () => {
    await show({});
    underWay = true;
    const asked = leaving();
    underWay = false;
    expect(asked).toBe(true);
    expect(leaving()).toBe(false);
  });

  it('asks of what is still being typed in a case otherwise saved', async () => {
    await show({});
    const field = document.body.appendChild(document.createElement('textarea'));
    field.focus();
    field.addEventListener('blur', () => (moment += 1));
    const asked = leaving();
    field.remove();
    expect(asked).toBe(true);
  });
});

describe('a save in the browser', () => {
  it('names the files the case cites before the first', async () => {
    await show({ linked: ['brakes.sacm'] });
    await act(async () => hook.save());
    expect(saveCase).not.toHaveBeenCalled();
    expect(hook.linkedSave?.files).toEqual(['brakes.sacm']);
    await act(async () => hook.linkedSave?.then());
    expect(saveCase).toHaveBeenCalledWith(false);
  });

  it('asks and saves nothing where the text just left is refused (#1767)', async () => {
    await show({ linked: ['brakes.sacm'] });
    editsTaken.mockResolvedValueOnce(false);
    await act(async () => hook.save());
    expect(hook.linkedSave).toBeNull();
    expect(saveCase).not.toHaveBeenCalled();
  });

  it('nor in a case opened meanwhile', async () => {
    await show({ linked: ['brakes.sacm'] });
    same = false;
    await act(async () => hook.save());
    expect(hook.linkedSave).toBeNull();
    expect(saveCase).not.toHaveBeenCalled();
  });

  for (const linked of [[], ['brakes.sacm']]) {
    it(`saves nothing where the text just left is refused before the history has loaded, with ${linked.length} linked`, async () => {
      await show({ unread: true, linked });
      let sent = true;
      editsTaken.mockImplementation(async () => !sent);
      settledHistory.mockImplementation(async () => {
        // The refusal is answered, and forgotten, by then.
        sent = false;
        return { modified: true, reviewModified: false, readOnly: null };
      });
      await act(async () => hook.save());
      editsTaken.mockImplementation(async () => true);
      expect(hook.linkedSave).toBeNull();
      expect(saveCase).not.toHaveBeenCalled();
    });
  }

  it('saves no case opened while the files were named', async () => {
    await show({ linked: ['brakes.sacm'] });
    await act(async () => hook.save());
    expect(hook.linkedSave).not.toBeNull();
    same = false;
    await act(async () => hook.linkedSave?.then());
    expect(saveCase).not.toHaveBeenCalled();
  });

  it('names none for a file read only, which the core refuses (#1027)', async () => {
    await show({ linked: ['brakes.sacm'], readOnly: true });
    await act(async () => hook.save());
    expect(hook.linkedSave).toBeNull();
    expect(saveCase).toHaveBeenCalledWith(false);
  });
});
