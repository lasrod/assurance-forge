import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createWebRecovery as made, indexedDbRecovery, type HandedReport, type Held, type Keeper, type RecoveryCore, type RecoveryStore, type There } from './webRecovery';
import { nextOffer } from '../shell/recoveryOffers';
import { holdTab, tabsOf, type Tabs } from './tabLock';

/**
 * The recovery, its answers about the reports kept being of the newest
 * offered, as the question has it chosen: `waiting` answers that one.
 */
function createWebRecovery(core: RecoveryCore, store: RecoveryStore, now?: () => number, tabs: Tabs = crashing()) {
  const recovery = made(core, store, tabs, now);
  let newest = '';
  return {
    ...recovery,
    waiting: async (...of: Parameters<typeof recovery.waiting>) => {
      const all = await recovery.waiting(...of);
      if (!all[0]) return null;
      newest = all[0].id;
      return recovery.report(newest);
    },
    all: recovery.waiting,
    report: (id = newest) => recovery.report(id),
    discarded: (id = newest) => recovery.discarded(id),
    broughtBack: (id = newest) => recovery.broughtBack(id),
  };
}

let tabsMade = 0;
/** A tab of its own, known to no other: to them it is one that crashed. */
const crashing = (): Tabs => {
  const id = `tab ${(tabsMade += 1)}`;
  return { id, held: async () => true, open: async () => new Set() };
};

/** The tabs of one browser, and those whose locks are held. */
function browser() {
  const open = new Set<string>();
  const tab = (id: string): Tabs => {
    open.add(id);
    return { id, held: async () => true, open: async () => open };
  };
  return { open, tab };
}

/** Where the map keeps a report: by its case's name and file digest, as the browser's store does. */
const at = (name: string, caseDigest: string | null) => `${name}|${caseDigest ?? ''}`;

/** A store in a map, with what was set aside, and the reports kept. */
function memory() {
  const copies = new Map<string, string>();
  const reports = new Map<string, HandedReport>();
  const aside: { name: string; copy: string; at: number; earlier?: boolean }[] = [];
  // The tab that keeps each, by its name or its time.
  const keepers = new Map<string | number, string | null>();
  const by = (key: string | number) => keepers.get(key) ?? null;
  // Those whose tab could not tell whether it held its lock.
  const unsures = new Set<string | number>();
  const wrote = (key: string | number, tab: Keeper) => {
    keepers.set(key, tab.id);
    unsures[tab.held ? 'delete' : 'add'](key);
  };
  const as = (key: string | number, copy: string): Held => ({ copy, by: by(key), unsure: unsures.has(key) });
  const still = (key: string | number, copy: string | undefined, only: Held) => copy === only.copy && by(key) === only.by && (only.unsure ?? unsures.has(key)) === unsures.has(key);
  const there = (key: string | number, copy: string | undefined, only: Held): There => (copy === undefined ? 'gone' : still(key, copy, only) ? 'still' : 'another');
  const store: RecoveryStore = {
    reports: async (name, caseDigest) => {
      const those = [...reports].filter(([key, each]) => (each.caseDigest === null ? key.startsWith(`${name}|`) : each.caseDigest === caseDigest));
      return those.map(([id, each]) => ({ id, ...each })).sort((a, b) => Number(b.caseDigest !== null) - Number(a.caseDigest !== null) || b.savedAt - a.savedAt);
    },
    reportKept: async ({ id, report }) => reports.get(id)?.report === report,
    putReport: async (name, report) => {
      let key = at(name, report.caseDigest);
      while (reports.has(key)) key += '+';
      reports.set(key, report);
      return key;
    },
    deleteReport: async ({ id, report }) => void (reports.get(id)?.report === report && reports.delete(id)),
    deleteReportsOf: async (report) => {
      for (const [key, each] of reports) if (each.report === report) reports.delete(key);
    },
    moveReport: async ({ id, report }, to) => {
      const kept = reports.get(id);
      if (kept?.report !== report) return null;
      reports.delete(id);
      return store.putReport(to.name, { ...kept, caseDigest: to.caseDigest });
    },
    alsoFor: async () => undefined,
    get: async (name) => (copies.has(name) ? as(name, copies.get(name)!) : undefined),
    put: async (name, copy, own, at, tab) => {
      const before = own && { copy: own.copy, by: tab.id };
      const mine = before && aside.find((each) => each.at === own?.key && still(each.at, each.copy, before));
      if (mine) return Object.assign(mine, { copy }).at;
      const there = copies.get(name);
      if (there === undefined || (own?.key === null && before && still(name, there, before))) {
        copies.set(name, copy);
        wrote(name, tab);
        return null;
      }
      aside.push({ name, copy, at, earlier: true });
      wrote(at, tab);
      return at;
    },
    take: async (name, key, only, tab) => {
      const at = (key as number | null) ?? name;
      const copy = key === null ? copies.get(name) : aside.find((each) => each.at === key)?.copy;
      if (copy === undefined) return 'gone';
      if (!still(at, copy, only)) return 'another';
      keepers.set(at, tab.by);
      unsures[tab.unsure ? 'add' : 'delete'](at);
      return 'taken';
    },
    still: async (name, key, only) => there((key as number | null) ?? name, key === null ? copies.get(name) : aside.find((each) => each.at === key)?.copy, only),
    delete: async (name, only) => {
      const is = there(name, copies.get(name), only);
      if (is !== 'still') return is;
      copies.delete(name);
      return 'deleted';
    },
    setAside: async (name, only, at, earlier) => {
      const { copy } = only;
      if (!still(name, copies.get(name), only)) return null;
      aside.push({ name, copy, at, earlier });
      copies.delete(name);
      return at;
    },
    // Its time names each here.
    earlier: async (name) =>
      aside
        .filter((each) => each.name === name && each.earlier !== false)
        .sort((a, b) => b.at - a.at)
        .map(({ at, copy, earlier }) => ({ key: at, ...as(at, copy), unmarked: earlier === undefined })),
    passOver: async (key, only) => {
      const kept = aside.find((each) => each.at === key && each.copy === only);
      if (kept) kept.earlier = false;
    },
    deleteAside: async (key, only) => {
      const at = aside.findIndex((each) => each.at === key);
      const is = there(key as number, aside[at]?.copy, only);
      if (is !== 'still') return is;
      aside.splice(at, 1);
      return 'deleted';
    },
    probe: async () => undefined,
  };
  return { copies, reports, aside, keepers, unsures, store };
}

/** A core whose document is at `revision`, modified or not, that reads copies starting `ok`; `refuses` a copy with a code, or `throws`. */
function fakeCore(state: { revision: number; modified: boolean; refuses?: boolean; throws?: boolean }) {
  const restored: string[] = [];
  const decode = (bytes: Uint8Array) => new TextDecoder().decode(bytes);
  const core: RecoveryCore = {
    recoveryCopy: (name) => {
      if (state.throws) throw new Error('unreachable');
      return JSON.stringify(
        state.refuses
          ? { result: 'refused', code: 'AF-RECOVER-005' }
          : state.modified
            ? { result: 'keep', revision: state.revision, copy: `ok copy of ${name} at ${state.revision}` }
            : { result: 'remove', revision: state.revision },
      );
    },
    readRecovery: (bytes) =>
      JSON.stringify(
        decode(bytes).startsWith('ok')
          ? { result: 'found', name: 'a.sacm', writtenAt: 1, baseMatches: true }
          : { result: 'unreadable', code: decode(bytes).startsWith('broken') ? 'AF-RECOVER-003' : 'AF-RECOVER-002' },
      ),
    restore: (bytes) => {
      restored.push(decode(bytes));
      return JSON.stringify({ result: 'applied', revision: state.revision + 1, element: null, created: [], changed: [], deleted: [] });
    },
  };
  return { core, restored };
}

describe('the browser recovery copies', () => {
  it('keeps a copy while changes are not saved and removes it when there are none', async () => {
    const { copies, store } = memory();
    const state = { revision: 3, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store, () => 7);
    expect(await recovery.keep('a.sacm', 3)).toEqual({ result: 'kept' });
    expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 3');
    // Asked for a revision that is no longer current: nothing is done.
    expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'skipped' });
    state.modified = false;
    expect(await recovery.keep('a.sacm', 3)).toEqual({ result: 'removed' });
    expect(copies.has('a.sacm')).toBe(false);
  });

  it('offers a copy found, writes nothing over it, and restores it once', async () => {
    const { copies, store } = memory();
    copies.set('a.sacm', 'ok crashed');
    const state = { revision: 1, modified: false };
    const { core, restored } = fakeCore(state);
    const recovery = createWebRecovery(core, store);
    expect(await recovery.found('a.sacm')).toMatchObject({ result: 'found', baseMatches: true });
    expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'skipped' });
    expect(copies.get('a.sacm')).toBe('ok crashed');
    expect(await recovery.restore()).toMatchObject({ result: 'applied' });
    expect(restored).toEqual(['ok crashed']);
    expect(await recovery.restore()).toEqual({ result: 'refused', code: 'AF-RECOVER-001' });
    // The copy is the session's now.
    state.revision = 2;
    state.modified = true;
    expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'kept' });
  });

  it('leaves a copy found when the file is given up before deciding, and discards it when asked', async () => {
    const { copies, store } = memory();
    copies.set('a.sacm', 'ok crashed');
    const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
    await recovery.found('a.sacm');
    await recovery.giveUp();
    expect(copies.get('a.sacm')).toBe('ok crashed');
    await recovery.found('a.sacm');
    await recovery.discard();
    expect(copies.has('a.sacm')).toBe(false);
  });

  it('removes the copy of changes given up or saved', async () => {
    const { copies, store } = memory();
    const state = { revision: 4, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store);
    await recovery.keep('a.sacm', 4);
    await recovery.giveUp();
    expect(copies.has('a.sacm')).toBe(false);
    await recovery.keep('a.sacm', 4);
    // Saved: the core keeps nothing.
    state.modified = false;
    await recovery.saved('a.sacm');
    expect(copies.has('a.sacm')).toBe(false);
  });

  it('keeps no copy of a review answered in the closing question, saved or given up', async () => {
    const { copies, store } = memory();
    const state = { revision: 4, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store);
    await recovery.keep('a.sacm', 4);
    // The case alone downloaded: the core still keeps the review given up.
    await recovery.saved('a.sacm', true);
    expect(copies.has('a.sacm')).toBe(false);
  });

  it('leaves the copy from before a save while the copy after it cannot be written: it alone holds the review (I3, #1795)', async () => {
    const { copies, store } = memory();
    const state = { revision: 4, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store);
    await recovery.keep('a.sacm', 4);
    expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 4');
    // Saved at 5 with the review not saved: the new copy is refused.
    state.revision = 5;
    const { put } = store;
    store.put = async () => Promise.reject(new Error('quota'));
    await expect(recovery.saved('a.sacm')).resolves.toBeUndefined();
    expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 4');
    // Written over by the next that can be, and gone once nothing is unsaved.
    store.put = put;
    await recovery.saved('a.sacm');
    expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 5');
    state.modified = false;
    await recovery.saved('a.sacm');
    expect(copies.has('a.sacm')).toBe(false);
  });

  it('keeps the copy on a save while the core still keeps one: the review not saved (RR8)', async () => {
    const { copies, store } = memory();
    const state = { revision: 4, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store);
    // The case downloaded, its review not saved: the core still answers keep.
    await recovery.saved('a.sacm');
    expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 4');
  });

  it('leaves the old copy when the core refuses a copy on a save: the save stands (#1795)', async () => {
    const { copies, store } = memory();
    const state: Parameters<typeof fakeCore>[0] = { revision: 4, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store);
    await recovery.keep('a.sacm', 4);
    state.refuses = true;
    await expect(recovery.saved('a.sacm')).resolves.toBeUndefined();
    expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 4');
  });

  it('takes no file as the session’s on a save whose copy the core fails making (#1154)', async () => {
    const { copies, store } = memory();
    const state: Parameters<typeof fakeCore>[0] = { revision: 4, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store);
    await recovery.keep('a.sacm', 4);
    copies.set('b.sacm', 'ok another file’s copy');
    state.throws = true;
    await expect(recovery.saved('b.sacm')).rejects.toThrow('unreachable');
    // Still a.sacm's session: giving it up removes its copy, not b.sacm's.
    await recovery.giveUp();
    expect([...copies.keys()]).toEqual(['b.sacm']);
  });

  it('leaves the old copy when the core fails making one on a save, as a crash leaves it (#1154)', async () => {
    // A trap: the core may be half changed, and the copy kept before is
    // what the next open offers.
    const { copies, store } = memory();
    const state: Parameters<typeof fakeCore>[0] = { revision: 4, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store);
    await recovery.keep('a.sacm', 4);
    state.throws = true;
    await expect(recovery.saved('a.sacm')).rejects.toThrow('unreachable');
    expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 4');
    // Offered when the file opens again, in the next page.
    const again = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
    expect(await again.found('a.sacm')).toMatchObject({ result: 'found' });
  });

  describe('a report handed over with the case’s Save (SG5), which the browser may block unseen', () => {
    const KEPT = { report: '{"savedAt":900}', savedAt: 900, caseDigest: 'case-a' };
    /** The case and the review saved by one Save, its report handed over at 900 with the case of digest `case-a`. */
    async function handedOver() {
      const memo = memory();
      const state = { revision: 4, modified: false };
      const recovery = createWebRecovery(fakeCore(state).core, memo.store);
      expect(await recovery.found('a.sacm')).toBeNull();
      await recovery.handOver('a.sacm', KEPT.report, 900, 'case-a');
      await recovery.saved('a.sacm');
      return { ...memo, state, recovery };
    }
    /** The file `a.sacm` opened again, of digest `digest`. */
    async function reopened(recovery: Awaited<ReturnType<typeof handedOver>>['recovery'], digest: string) {
      await recovery.giveUp();
      expect(await recovery.found('a.sacm')).toBeNull();
      return recovery.waiting('a.sacm', digest);
    }

    it('keeps the report alone, which no save of the case, keep or close removes', async () => {
      const { copies, reports, state, recovery } = await handedOver();
      expect(reports.get(at('a.sacm', 'case-a'))).toEqual(KEPT);
      // The crash copy is as R3 has it: nothing unsaved, none kept.
      expect(copies.has('a.sacm')).toBe(false);
      state.modified = true;
      state.revision = 5;
      await recovery.keep('a.sacm', 5);
      state.modified = false;
      await recovery.saved('a.sacm');
      expect(copies.has('a.sacm')).toBe(false);
      expect(await reopened(recovery, 'case-a')).toEqual(KEPT);
    });

    it('is offered only for the file of its case: another of that name is neither offered it nor removes it', async () => {
      const { reports, recovery } = await handedOver();
      expect(await reopened(recovery, 'another-project')).toBeNull();
      expect(await recovery.report()).toBeNull();
      // Neither Save Review nor a save of that other case touches it.
      await recovery.confirmed();
      await recovery.caseSaved('a.sacm', 'another-project-saved');
      expect(reports.get(at('a.sacm', 'case-a'))).toEqual(KEPT);
      expect(await reopened(recovery, 'case-a')).toEqual(KEPT);
    });

    it('is offered for the same bytes under another name (a download renamed), and goes as it would under its own', async () => {
      const { reports, copies, state, recovery } = await handedOver();
      await recovery.giveUp();
      expect(await recovery.found('a (1).sacm')).toBeNull();
      expect(await recovery.waiting('a (1).sacm', 'case-a')).toEqual(KEPT);
      expect((await recovery.report())?.savedAt).toBe(900);
      // Brought back: the copy is the case open's, under its own name, and the report goes.
      state.modified = true;
      await recovery.broughtBack();
      expect(copies.get('a (1).sacm')).toBe('ok copy of a (1).sacm at 4');
      expect(reports.size).toBe(0);
      // Not offered for other bytes under another name.
      const second = await handedOver();
      await second.recovery.giveUp();
      expect(await second.recovery.found('b.sacm')).toBeNull();
      expect(await second.recovery.waiting('b.sacm', 'case-b')).toBeNull();
      // Discarded under the other name: the report kept under its own goes.
      await second.recovery.giveUp();
      expect(await second.recovery.found('a (2).sacm')).toBeNull();
      expect(await second.recovery.waiting('a (2).sacm', 'case-a')).toEqual(KEPT);
      await second.recovery.discarded();
      expect(second.reports.size).toBe(0);
    });

    it('goes when its save is refused after it was kept: it is not the review’s', async () => {
      const { reports, recovery } = await handedOver();
      expect(reports.size).toBe(1);
      await recovery.withdrawn();
      expect(reports.size).toBe(0);
      expect(await recovery.report()).toBeNull();
    });

    it('is kept for each case of one name: a Save of another case of that name replaces nothing', async () => {
      const { reports, store, recovery } = await handedOver();
      // Case B, another file named a.sacm, opened and saved with its review.
      expect(await reopened(recovery, 'case-b')).toBeNull();
      expect(await recovery.handOver('a.sacm', '{"savedAt":950}', 950, 'case-b')).toBe(true);
      expect(reports.size).toBe(2);
      // A's report is still kept, and offered when A opens again; B's for B.
      expect(await reopened(recovery, 'case-a')).toEqual(KEPT);
      await recovery.discarded();
      expect(await reopened(recovery, 'case-b')).toMatchObject({ savedAt: 950 });
      expect(await store.reports('a.sacm', 'case-a')).toEqual([]);
    });

    it('follows its case to a later save of it, in the session that kept it or the one that brought it back', async () => {
      const { reports, state, recovery } = await handedOver();
      await recovery.caseSaved('a.sacm', 'case-a-later');
      expect(reports.get(at('a.sacm', 'case-a-later'))?.caseDigest).toBe('case-a-later');
      expect(reports.has(at('a.sacm', 'case-a'))).toBe(false);
      expect(await reopened(recovery, 'case-a')).toBeNull();
      expect(await reopened(recovery, 'case-a-later')).toMatchObject({ savedAt: 900 });
      // Brought back, and no copy of it could be written: the session's.
      Object.assign(state, { refuses: true });
      await recovery.broughtBack();
      await recovery.caseSaved('a.sacm', 'case-a-latest');
      expect(reports.get(at('a.sacm', 'case-a-latest'))?.caseDigest).toBe('case-a-latest');
      expect([...reports.keys()]).toEqual([at('a.sacm', 'case-a-latest')]);
    });

    it('goes once Save Review saves the review, or it is discarded', async () => {
      const { reports, recovery } = await handedOver();
      expect(await reopened(recovery, 'case-a')).toEqual(KEPT);
      expect((await recovery.report())?.savedAt).toBe(900);
      await recovery.discarded();
      expect(reports.has(at('a.sacm', 'case-a'))).toBe(false);
      const second = await handedOver();
      await second.recovery.confirmed();
      expect(second.reports.size).toBe(0);
      // No longer the case's: one another tab keeps under that key since is not offered as its.
      reports.set(at('a.sacm', 'case-a'), { ...KEPT, savedAt: 950 });
      expect(await recovery.report()).toBeNull();
      reports.delete(at('a.sacm', 'case-a'));
      expect(await reopened(recovery, 'case-a')).toBeNull();
    });

    it('goes once brought back, after a copy of the review is written, and stays while none can be', async () => {
      const { copies, reports, store, state, recovery } = await handedOver();
      expect(await reopened(recovery, 'case-a')).toEqual(KEPT);
      // Brought back unsaved: the core keeps a copy of it.
      state.modified = true;
      const put = store.put;
      store.put = async () => {
        throw new Error('quota');
      };
      await recovery.broughtBack();
      expect(reports.get(at('a.sacm', 'case-a'))).toEqual(KEPT);
      store.put = put;
      await recovery.broughtBack();
      expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 4');
      expect(reports.has(at('a.sacm', 'case-a'))).toBe(false);
    });

    it('goes once brought back when nothing is left unsaved: an emptied review over one saved empty', async () => {
      const { copies, reports, state, recovery } = await handedOver();
      expect(await reopened(recovery, 'case-a')).toEqual(KEPT);
      // The core keeps nothing: the review brought back is as saved.
      state.modified = false;
      await recovery.broughtBack();
      expect(reports.has(at('a.sacm', 'case-a'))).toBe(false);
      expect(copies.has('a.sacm')).toBe(false);
      expect(await reopened(recovery, 'case-a')).toBeNull();
    });

    it('stays when brought back and the core refuses a copy', async () => {
      const { reports, state, recovery } = await handedOver();
      expect(await reopened(recovery, 'case-a')).toEqual(KEPT);
      Object.assign(state, { modified: true, refuses: true });
      await recovery.broughtBack();
      expect(reports.get(at('a.sacm', 'case-a'))).toEqual(KEPT);
    });

    it('stays when brought back and the core fails making a copy, and nothing is written (#1154)', async () => {
      const { copies, reports, state, recovery } = await handedOver();
      expect(await reopened(recovery, 'case-a')).toEqual(KEPT);
      Object.assign(state, { modified: true, throws: true });
      await expect(recovery.broughtBack()).rejects.toThrow('unreachable');
      expect(reports.get(at('a.sacm', 'case-a'))).toEqual(KEPT);
      expect(copies.size).toBe(0);
    });

    it('says the case’s Save keeps nothing until the store has opened, nor where it cannot', async () => {
      const opening = memory();
      let open: () => void = () => undefined;
      opening.store.probe = () => new Promise<void>((resolve) => (open = resolve));
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, opening.store);
      // Not yet known: a private window may keep nothing.
      expect(recovery.keepsReports()).toBe(false);
      open();
      await expect.poll(() => recovery.keepsReports()).toBe(true);
      const blocked = memory();
      blocked.store.probe = async () => {
        throw new Error('indexeddb');
      };
      const none = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, blocked.store);
      await Promise.resolve();
      await new Promise((resolve) => setTimeout(resolve, 0));
      expect(none.keepsReports()).toBe(false);
    });

    it('says the case’s Save keeps nothing once a report cannot follow its case to a later save', async () => {
      const { store, recovery } = await handedOver();
      expect(recovery.keepsReports()).toBe(true);
      store.moveReport = async () => {
        throw new Error('indexeddb');
      };
      await recovery.caseSaved('a.sacm', 'case-a-later');
      expect(recovery.keepsReports()).toBe(false);
    });

    it('says the case’s Save keeps nothing for a new case, or while the store fails, and keeps again once it writes', async () => {
      const { store, recovery } = await handedOver();
      expect(recovery.keepsReports()).toBe(true);
      const putReport = store.putReport;
      store.putReport = async () => {
        throw new Error('indexeddb');
      };
      expect(await recovery.handOver('a.sacm', '{}', 950, 'case-a')).toBe(false);
      expect(recovery.keepsReports()).toBe(false);
      store.putReport = putReport;
      expect(await recovery.handOver('a.sacm', '{}', 960, 'case-a')).toBe(true);
      expect(recovery.keepsReports()).toBe(true);
      await recovery.giveUp();
      recovery.unplaced();
      expect(recovery.keepsReports()).toBe(false);
    });

    it('is offered by the case’s name alone when the browser gave no digest', async () => {
      const { reports, store } = memory();
      const recovery = createWebRecovery(fakeCore({ revision: 4, modified: false }).core, store);
      expect(await recovery.found('a.sacm')).toBeNull();
      await recovery.handOver('a.sacm', KEPT.report, 900, null);
      expect(reports.get(at('a.sacm', null))?.caseDigest).toBeNull();
      await recovery.giveUp();
      expect(await recovery.found('a.sacm')).toBeNull();
      expect(await recovery.waiting('a.sacm', 'any-file')).toMatchObject({ savedAt: 900 });
      expect(await recovery.waiting('a.sacm', null)).toMatchObject({ savedAt: 900 });
    });

    it('goes when the report opened holds its savedAt, and stays for another', async () => {
      const { reports, recovery } = await handedOver();
      await recovery.reportOpened('{"savedAt":899}');
      expect(reports.has(at('a.sacm', 'case-a'))).toBe(true);
      await recovery.reportOpened(KEPT.report);
      expect(reports.has(at('a.sacm', 'case-a'))).toBe(false);
    });

    it('is not kept for a new case, which keeps nothing (NC3), nor where the store fails, and says so', async () => {
      const { reports, store } = memory();
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      recovery.unplaced();
      expect(await recovery.handOver('new.sacm', '{}', 1, 'case-new')).toBe(false);
      expect(reports.size).toBe(0);
      const failing = memory();
      failing.store.putReport = async () => {
        throw new Error('indexeddb');
      };
      const kept = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, failing.store);
      expect(await kept.found('a.sacm')).toBeNull();
      expect(await kept.handOver('a.sacm', '{}', 1, 'case-a')).toBe(false);
      expect(await recovery.handOver('x', '{}', 1, null)).toBe(false);
      const working = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, memory().store);
      expect(await working.handOver('a.sacm', '{}', 1, 'case-a')).toBe(true);
    });

    describe('where another tab keeps its own for the same case since (#1803)', () => {
      const THEIRS = { report: '{"savedAt":950}', savedAt: 950, caseDigest: 'case-a' };
      const theirs = async () => {
        const kept = await handedOver();
        expect(await reopened(kept.recovery, 'case-a')).toEqual(KEPT);
        kept.reports.set(at('a.sacm', 'case-a'), THEIRS);
        return kept;
      };
      for (const [what, does] of [
        ['Save Review', (recovery) => recovery.confirmed()],
        ['Discard', (recovery) => recovery.discarded()],
        ['the review brought back', (recovery) => recovery.broughtBack()],
        ['the opening of the report', (recovery) => recovery.reportOpened(KEPT.report)],
        ['a save of the case', (recovery) => recovery.caseSaved('a.sacm', 'case-a-later')],
      ] as [string, (recovery: Awaited<ReturnType<typeof handedOver>>['recovery']) => Promise<void>][]) {
        it(`${what} leaves it`, async () => {
          const { reports, recovery } = await theirs();
          await does(recovery);
          expect([...reports]).toEqual([[at('a.sacm', 'case-a'), THEIRS]]);
        });
      }

      it('it is not opened as the one offered, which is gone', async () => {
        const { recovery } = await theirs();
        expect(await recovery.report()).toBeNull();
      });

      it('a report opened removes the one of its text, not another of the same time', async () => {
        const { reports, recovery } = await handedOver();
        const another = { ...KEPT, report: '{"savedAt":900,"by":"another"}' };
        reports.set(at('a.sacm', 'case-a'), another);
        await recovery.reportOpened(KEPT.report);
        expect(reports.get(at('a.sacm', 'case-a'))).toEqual(another);
        await recovery.reportOpened(another.report);
        expect(reports.size).toBe(0);
      });

      for (const savedAt of [950, 850]) {
        it(`a report that follows its case is kept beside one of ${savedAt} for the file saved`, async () => {
          const { reports, recovery } = await handedOver();
          reports.set(at('a.sacm', 'case-b'), { report: `{"savedAt":${savedAt}}`, savedAt, caseDigest: 'case-b' });
          await recovery.caseSaved('a.sacm', 'case-b');
          expect([...reports.values()].map((each) => [each.savedAt, each.caseDigest]).sort()).toEqual([[savedAt, 'case-b'], [900, 'case-b']].sort());
          await recovery.confirmed();
          expect([...reports.values()].map((each) => each.savedAt)).toEqual([savedAt]);
        });
      }
    });

    describe('kept before a save that is refused (#1803)', () => {
      it('is there again, and is the case’s', async () => {
        const { reports, recovery } = await handedOver();
        await recovery.handOver('a.sacm', '{"savedAt":950}', 950, 'case-a');
        await recovery.withdrawn();
        expect([...reports.values()]).toEqual([KEPT]);
        await recovery.confirmed();
        expect(reports.size).toBe(0);
      });

      it('by the name alone, stays until the save is made', async () => {
        const { reports, store } = memory();
        const recovery = createWebRecovery(fakeCore({ revision: 4, modified: false }).core, store);
        await recovery.found('a.sacm');
        await recovery.handOver('a.sacm', KEPT.report, 900, null);
        await recovery.reviewStands();
        await recovery.handOver('a.sacm', '{"savedAt":950}', 950, 'case-a');
        await recovery.withdrawn();
        expect([...reports.values()]).toEqual([{ ...KEPT, caseDigest: null }]);
        await recovery.handOver('a.sacm', '{"savedAt":950}', 950, 'case-a');
        await recovery.reviewStands();
        expect([...reports.keys()]).toEqual([at('a.sacm', 'case-a')]);
      });

      it('is there again though the file is given up meanwhile', async () => {
        const { reports, recovery } = await handedOver();
        await recovery.handOver('a.sacm', '{"savedAt":950}', 950, 'case-a');
        const giving = recovery.giveUp();
        await recovery.withdrawn();
        await giving;
        expect([...reports.values()]).toEqual([KEPT]);
      });

      it('that cannot be put back, is by the next save refused, and nothing is said to be kept meanwhile', async () => {
        const { reports, store, recovery } = await handedOver();
        await recovery.handOver('a.sacm', '{"savedAt":950}', 950, 'case-a');
        const { deleteReport } = store;
        store.deleteReport = async () => Promise.reject(new Error('quota'));
        await recovery.withdrawn();
        // The refused one is still there, beside the case's.
        expect(reports.size).toBe(2);
        expect(recovery.keepsReports()).toBe(false);
        store.deleteReport = deleteReport;
        await recovery.handOver('a.sacm', '{"savedAt":970}', 970, 'case-a');
        await recovery.withdrawn();
        expect([...reports.values()]).toEqual([KEPT]);
        await recovery.confirmed();
        expect(reports.size).toBe(0);
      });

      it('handed over as another file of its name opens, is not that one’s', async () => {
        const { reports, store, recovery } = await handedOver();
        const { putReport } = store;
        let write: (() => void) | null = null;
        store.putReport = async (...what) => {
          await new Promise<void>((resolve) => (write = resolve));
          return putReport(...what);
        };
        const handing = recovery.handOver('a.sacm', '{"savedAt":950}', 950, 'case-a');
        await recovery.giveUp();
        const finding = recovery.found('a.sacm');
        await expect.poll(() => write).not.toBeNull();
        write!();
        await Promise.all([handing, finding]);
        expect(await recovery.report()).toBeNull();
        await recovery.confirmed();
        expect([...reports.values()]).toMatchObject([{ savedAt: 900 }, { savedAt: 950 }]);
      });

      it('is not put over one another tab keeps by then', async () => {
        const { reports, recovery } = await handedOver();
        await recovery.handOver('a.sacm', '{"savedAt":950}', 950, 'case-a');
        const theirs = { report: '{"savedAt":970}', savedAt: 970, caseDigest: 'case-a' };
        reports.set(at('a.sacm', 'case-a'), theirs);
        await recovery.withdrawn();
        expect([...reports.values()]).toEqual([theirs]);
      });
    });

    it('finds nothing for a file that a later open overtook', async () => {
      const { recovery } = await handedOver();
      await recovery.giveUp();
      expect(await recovery.found('a.sacm')).toBeNull();
      const looking = recovery.waiting('a.sacm', 'case-a');
      await recovery.giveUp();
      expect(await looking).toBeNull();
      expect(await recovery.report()).toBeNull();
    });
  });

  it('sets aside a copy that cannot be read and says so', async () => {
    const { copies, aside, store } = memory();
    copies.set('a.sacm', 'from a later version');
    const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 9);
    expect(await recovery.found('a.sacm')).toEqual({ result: 'unreadable', code: 'AF-RECOVER-002' });
    expect(copies.has('a.sacm')).toBe(false);
    expect(aside).toEqual([{ name: 'a.sacm', copy: 'from a later version', at: 9, earlier: true }]);
    expect(await recovery.found('a.sacm')).toBeNull();
  });

  it('discards a copy that cannot be read when asked, the one told last, and never otherwise (#1783)', async () => {
    const { copies, aside, store } = memory();
    copies.set('a.sacm', 'later, its own');
    aside.push({ name: 'a.sacm', copy: 'later, beside', at: 3, earlier: true }, { name: 'a.sacm', copy: 'broken', at: 2, earlier: true });
    const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 5);
    const there = () => aside.map((each) => each.copy).sort();
    expect(await recovery.found('a.sacm')).toMatchObject({ code: 'AF-RECOVER-002' });
    // Kept: the next is asked for, and a Discard is of that one alone.
    expect(await recovery.next?.()).toMatchObject({ code: 'AF-RECOVER-002' });
    await recovery.discard();
    await recovery.discard();
    expect(there()).toEqual(['broken', 'later, its own']);
    expect(await recovery.next?.()).toMatchObject({ code: 'AF-RECOVER-003' });
    const { deleteAside } = store;
    store.deleteAside = async () => Promise.reject(new Error('blocked'));
    await expect(recovery.discard()).rejects.toThrow('blocked');
    store.deleteAside = deleteAside;
    await recovery.keep('a.sacm', 1);
    await recovery.saved('a.sacm');
    await recovery.giveUp();
    await recovery.discard();
    expect(there()).toEqual(['broken', 'later, its own']);
    // The one a later version may read is told again at the next opening, and goes then.
    expect(await recovery.found('a.sacm')).toBeNull();
    expect(await recovery.next?.()).toMatchObject({ code: 'AF-RECOVER-002' });
    await recovery.discard();
    expect(there()).toEqual(['broken']);
    expect(await recovery.next?.()).toBeNull();
  });

  it('does not mark a copy found for a file that a later open overtook', async () => {
    const { copies, store } = memory();
    copies.set('a.sacm', 'ok crashed');
    let release: () => void = () => undefined;
    const slow = store.get;
    store.get = async (name) => {
      if (name === 'a.sacm') await new Promise<void>((resolve) => (release = resolve));
      return slow(name);
    };
    const recovery = createWebRecovery(fakeCore({ revision: 2, modified: true }).core, store);
    const first = recovery.found('a.sacm');
    await recovery.giveUp();
    const second = recovery.found('b.sacm');
    release();
    expect(await first).toBeNull();
    expect(await second).toBeNull();
    // b's changes are kept: nothing is held for a.
    expect(await recovery.keep('b.sacm', 2)).toEqual({ result: 'kept' });
    expect(copies.get('a.sacm')).toBe('ok crashed');
  });

  it('holds a copy that cannot be read and could not be set aside, so nothing removes it', async () => {
    const { copies, store } = memory();
    copies.set('a.sacm', 'from a later version');
    store.setAside = async () => Promise.reject(new Error('blocked'));
    const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
    // Not said to be set aside: it is where it was.
    expect(await recovery.found('a.sacm')).toEqual({ result: 'unreadable', code: 'AF-RECOVER-010' });
    expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'skipped' });
    await recovery.giveUp();
    expect(copies.get('a.sacm')).toBe('from a later version');
  });

  it('keeps new changes beside a copy that cannot be read nor set aside, and says while it cannot (#1783)', async () => {
    const { copies, aside, store } = memory();
    copies.set('a.sacm', 'broken');
    const { put } = store;
    store.setAside = async () => Promise.reject(new Error('blocked'));
    store.put = async () => Promise.reject(new Error('blocked'));
    const recovery = createWebRecovery(fakeCore({ revision: 2, modified: true }).core, store, () => 7);
    await recovery.found('a.sacm');
    expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'refused', code: 'AF-RECOVER-004' });
    expect(copies.get('a.sacm')).toBe('broken');
    store.put = put;
    expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
    expect(copies.get('a.sacm')).toBe('broken');
    expect(aside).toMatchObject([{ copy: 'ok copy of a.sacm at 2' }]);
  });

  it('says a discard that failed, and does not offer the copy again until the file is next opened (#1783)', async () => {
    const { aside, copies, store } = memory();
    aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
    store.deleteAside = async () => Promise.reject(new Error('blocked'));
    const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
    await recovery.found('a.sacm');
    await recovery.next?.();
    await expect(recovery.discard()).rejects.toThrow('blocked');
    expect(await recovery.next?.()).toBeNull();
    await recovery.found('a.sacm');
    expect(await recovery.next?.()).toMatchObject({ result: 'found' });
    // The file's own, too.
    copies.set('a.sacm', 'ok crashed');
    store.delete = async () => Promise.reject(new Error('blocked'));
    await recovery.found('a.sacm');
    await expect(recovery.discard()).rejects.toThrow('blocked');
  });

  it('two tabs on one file keep a copy each, and each left by a crash is offered (#1828)', async () => {
    const { copies, aside, store } = memory();
    let time = 10;
    const states = [1, 2].map((revision) => ({ revision, modified: true }));
    const [first, second] = states.map((state) => createWebRecovery(fakeCore(state).core, store, () => (time += 1)));
    await first!.found('a.sacm');
    await second!.found('a.sacm');
    expect(await first!.keep('a.sacm', 1)).toEqual({ result: 'kept' });
    expect(await second!.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
    const there = () => [copies.get('a.sacm'), ...aside.map((each) => each.copy)];
    expect(there()).toEqual(['ok copy of a.sacm at 1', 'ok copy of a.sacm at 2']);
    // In turns, each over its own.
    states[0]!.revision = 3;
    expect(await first!.keep('a.sacm', 3)).toEqual({ result: 'kept' });
    states[1]!.revision = 4;
    expect(await second!.keep('a.sacm', 4)).toEqual({ result: 'kept' });
    expect(there()).toEqual(['ok copy of a.sacm at 3', 'ok copy of a.sacm at 4']);
    // Both end; each is offered, then gone once discarded.
    const { core } = fakeCore({ revision: 1, modified: false });
    const later = createWebRecovery(core, store);
    expect(await later.found('a.sacm')).toMatchObject({ result: 'found' });
    await later.discard();
    expect(there()).toEqual([undefined, 'ok copy of a.sacm at 4']);
    expect(await later.next?.()).toMatchObject({ result: 'found' });
    // The tab goes on after all: what it writes is not what was shown.
    states[1]!.revision = 5;
    await second!.keep('a.sacm', 5);
    await expect(later.discard()).rejects.toThrow('another');
    expect(there()).toEqual([undefined, 'ok copy of a.sacm at 5']);
  });

  it('no other copy is said where the one restored is alone (#1828)', async () => {
    const { aside, store } = memory();
    aside.push({ name: 'a.sacm', copy: 'ok crashed', at: 5, earlier: true });
    const state = { revision: 1, modified: true };
    const recovery = createWebRecovery(fakeCore(state).core, store, () => 9);
    expect(await recovery.found('a.sacm')).toBeNull();
    expect(await recovery.next?.()).toMatchObject({ result: 'found' });
    await recovery.restore();
    expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'kept' });
    // Once another tab's is there, it is said, once.
    aside.push({ name: 'a.sacm', copy: 'ok another tab’s', at: 6, earlier: true });
    state.revision = 2;
    expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
    state.revision = 3;
    expect(await recovery.keep('a.sacm', 3)).toEqual({ result: 'kept' });
    expect(aside.map((each) => each.copy)).toEqual(['ok copy of a.sacm at 3', 'ok another tab’s']);
  });

  it('a tab whose copy another tab restored and wrote over keeps the next beside it (#1828)', async () => {
    const { copies, aside, store } = memory();
    const states = [1, 2].map((revision) => ({ revision, modified: true }));
    const [first, second] = states.map((state) => createWebRecovery(fakeCore(state).core, store, () => 9));
    await first!.found('a.sacm');
    await first!.keep('a.sacm', 1);
    await second!.found('a.sacm');
    await second!.restore();
    await second!.keep('a.sacm', 2);
    const of = [copies.get('a.sacm'), ...aside.map((each) => each.copy)];
    states[0]!.revision = 3;
    await first!.keep('a.sacm', 3);
    const all = [copies.get('a.sacm'), ...aside.map((each) => each.copy)];
    expect(all).toHaveLength(of.length + 1);
    expect(all).toEqual(expect.arrayContaining([...of, 'ok copy of a.sacm at 3']));
  });

  describe('the copy of a tab at work (#1828)', () => {
    const none = { result: 'refused', code: 'AF-RECOVER-001' };
    const changed = { result: 'refused', code: 'AF-RECOVER-012' };
    const atWork = { result: 'unreadable', code: 'AF-RECOVER-011' };

    it('is neither offered, restored, discarded nor removed in another, and is offered once that one is gone', async () => {
      for (const how of ['save', 'keep', 'giveUp'] as const) {
        const { copies, aside, store } = memory();
        const { open, tab } = browser();
        const first = createWebRecovery(fakeCore({ revision: 1, modified: true }).core, store, () => 5, tab('first'));
        await first.found('a.sacm');
        expect(await first.keep('a.sacm', 1)).toEqual({ result: 'kept' });

        const state = { revision: 2, modified: true };
        const second = createWebRecovery(fakeCore(state).core, store, () => 7, tab('second'));
        expect(await second.found('a.sacm')).toBeNull();
        // Said once that another tab is at work.
        expect(await second.next?.()).toEqual(atWork);
        expect(await second.next?.()).toBeNull();
        expect(await second.restore()).toEqual(none);
        await second.discard();
        expect(await second.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
        // Nor is the second's in a third.
        const third = createWebRecovery(fakeCore(state).core, store, () => 8, tab('third'));
        expect(await third.found('a.sacm')).toBeNull();
        expect(await third.next?.()).toEqual(atWork);
        expect(await third.next?.()).toBeNull();
        state.modified = false;
        if (how === 'save') await second.saved('a.sacm');
        else if (how === 'keep') await second.keep('a.sacm', 2);
        else await second.giveUp();
        expect([...copies.values()], how).toEqual(['ok copy of a.sacm at 1']);
        expect(aside, how).toEqual([]);

        open.delete('first');
        expect(await third.found('a.sacm')).toMatchObject({ result: 'found' });
        expect(await third.restore()).toMatchObject({ result: 'applied' });
        await third.giveUp();
        expect(copies.size).toBe(0);
      }
    });

    it('is not waited for: the case is there, and kept, as soon as without it', async () => {
      const { copies, keepers, store } = memory();
      const { open, tab } = browser();
      copies.set('a.sacm', 'ok before');
      keepers.set('a.sacm', 'first');
      open.add('first');
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: true }).core, store, () => 5, tab('second'));
      vi.useFakeTimers();
      try {
        // No timer runs here: any wait would never end.
        expect(await recovery.found('a.sacm')).toBeNull();
        expect(await recovery.next?.()).toEqual(atWork);
        expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'setAside' });
      } finally {
        vi.useRealTimers();
      }
    });

    it('that ends its page between the read of a copy and the look at its lock is asked for again', async () => {
      for (const how of ['wrote', 'removed'] as const) {
        const { copies, keepers, store } = memory();
        const { open, tab } = browser();
        copies.set('a.sacm', 'ok older');
        keepers.set('a.sacm', 'first');
        open.add('first');
        const second = tab('second');
        const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 5, {
          ...second,
          open: async () => {
            // Its last write or its close, and its end, after the copy was read.
            if (open.delete('first')) {
              if (how === 'wrote') copies.set('a.sacm', 'ok newer');
              else copies.delete('a.sacm');
            }
            return second.open();
          },
        });
        const found = await recovery.found('a.sacm');
        if (how === 'removed') {
          expect(found).toBeNull();
          continue;
        }
        expect(found).toMatchObject({ result: 'found' });
        await recovery.discard();
        expect(copies.size, 'the one offered is the one there').toBe(0);
      }
    });

    it('that could not tell whether it held its lock is neither taken over nor deleted unasked (#1828)', async () => {
      const { copies, aside, unsures, store } = memory();
      const { open, tab } = browser();
      const state = { revision: 1, modified: true };
      const first = createWebRecovery(fakeCore(state).core, store, () => 5, { ...tab('first'), held: async () => false });
      await first.found('a.sacm');
      await first.keep('a.sacm', 1);
      expect([...unsures]).toEqual(['a.sacm']);
      // Its lock is not seen by the other, whose own is held and seen.
      open.delete('first');
      const second = createWebRecovery(fakeCore({ revision: 2, modified: true }).core, store, () => 7, tab('second'));
      expect(await second.found('a.sacm')).toMatchObject({ result: 'found' });
      expect(await second.restore()).toMatchObject({ result: 'applied' });
      expect(await second.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
      state.revision = 3;
      expect(await first.keep('a.sacm', 3)).toEqual({ result: 'kept' });
      await second.giveUp();
      expect([...copies.values()]).toEqual(['ok copy of a.sacm at 3']);
      expect(aside).toEqual([]);
    });

    it('beside the file’s is passed once, and the question after an opening ends (#1828)', async () => {
      const { copies, aside, keepers, store } = memory();
      const { open, tab } = browser();
      copies.set('a.sacm', 'ok first');
      aside.push({ name: 'a.sacm', copy: 'ok second', at: 1, earlier: true });
      keepers.set('a.sacm', 'first').set(1, 'second');
      open.add('first').add('second');
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 5, tab('third'));
      await recovery.found('a.sacm');
      let asked = 0;
      const next = async () => {
        asked += 1;
        if (asked > 9) throw new Error('without end');
        return recovery.next!();
      };
      expect(await nextOffer({ next })).toEqual({ offered: null, refused: null, unreadable: ['AF-RECOVER-011'] });
      expect(asked).toBe(2);
    });

    it('brought back since it was offered in another is neither discarded nor restored there', async () => {
      for (const beside of [false, true]) {
        for (const answer of ['discard', 'restore'] as const) {
          const { copies, aside, keepers, store } = memory();
          const { open, tab } = browser();
          if (beside) aside.push({ name: 'a.sacm', copy: 'ok first', at: 1, earlier: true });
          else copies.set('a.sacm', 'ok first');
          keepers.set(beside ? 1 : 'a.sacm', 'first');
          const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 5, tab('second'));
          await recovery.found('a.sacm');
          if (beside) expect(await recovery.next?.()).toMatchObject({ result: 'found' });
          open.add('first');
          if (answer === 'discard') await expect(recovery.discard()).rejects.toThrow('at work');
          else expect(await recovery.restore()).toEqual(changed);
          expect([...copies.values(), ...aside.map((each) => each.copy)]).toEqual(['ok first']);
          if (answer === 'discard') expect(await recovery.next?.()).toEqual(atWork);
          expect(await recovery.next?.()).toBeNull();
        }
      }
    });

    it('discarded or restored in another tab since it was offered is not restored from memory', async () => {
      const { copies, store } = memory();
      copies.set('a.sacm', 'ok crashed');
      const { core, restored } = fakeCore({ revision: 1, modified: false });
      const recovery = createWebRecovery(core, store, () => 5);
      await recovery.found('a.sacm');
      copies.delete('a.sacm');
      expect(await recovery.restore()).toEqual(none);
      expect(restored).toEqual([]);
    });

    it('beside the file’s that cannot be asked of is said, and one changed meanwhile read again', async () => {
      const { aside, keepers, store } = memory();
      aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
      keepers.set(1, 'gone');
      const { still } = store;
      const { core, restored } = fakeCore({ revision: 1, modified: false });
      const recovery = createWebRecovery(core, store, () => 5);
      store.still = () => Promise.reject(new Error('unknown error'));
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toEqual({ result: 'unreadable', code: 'AF-RECOVER-010' });
      expect(await recovery.next?.()).toBeNull();
      expect(aside).toHaveLength(1);
      store.still = async (...what) => {
        store.still = still;
        aside[0]!.copy = 'ok newer';
        return still(...what);
      };
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toMatchObject({ result: 'found' });
      await recovery.restore();
      expect(restored).toEqual(['ok newer']);
    });

    it('beside the file’s that changes at each look is passed with a word, not asked of for ever', async () => {
      const { aside, keepers, store } = memory();
      aside.push({ name: 'a.sacm', copy: 'ok 0', at: 1, earlier: true });
      keepers.set(1, 'gone');
      let looks = 0;
      const { still } = store;
      store.still = async (...what) => {
        looks += 1;
        if (looks > 9) throw new Error('without end');
        aside[0]!.copy = `ok ${looks}`;
        return still(...what);
      };
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 5);
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toEqual({ result: 'unreadable', code: 'AF-RECOVER-010' });
      expect(looks).toBe(4);
      expect(await recovery.next?.()).toBeNull();
      expect(aside).toHaveLength(1);
    });

    it('under the file’s name that changes at each look is said once, not read for ever, and stays', async () => {
      const { copies, aside, keepers, store } = memory();
      copies.set('a.sacm', 'ok 0');
      keepers.set('a.sacm', 'gone');
      let looks = 0;
      const { still } = store;
      store.still = async (...what) => {
        looks += 1;
        if (looks > 9) throw new Error('without end');
        copies.set('a.sacm', `ok ${looks}`);
        return still(...what);
      };
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: true }).core, store, () => 5);
      expect(await recovery.found('a.sacm')).toEqual({ result: 'unreadable', code: 'AF-RECOVER-010' });
      expect(looks).toBe(4);
      expect(await recovery.restore()).toEqual(none);
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'setAside' });
      expect([copies.get('a.sacm'), aside.length]).toEqual(['ok 4', 1]);
    });

    it('is looked at no more once its file is closed', async () => {
      const { copies, keepers, store } = memory();
      copies.set('a.sacm', 'ok 0');
      keepers.set('a.sacm', 'gone');
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 5);
      const { get } = store;
      let reads = 0;
      store.get = (name) => {
        reads += 1;
        return get(name);
      };
      const { still } = store;
      store.still = async (...what) => {
        await recovery.giveUp();
        copies.set('a.sacm', 'ok 1');
        return still(...what);
      };
      expect(await recovery.found('a.sacm')).toBeNull();
      expect(reads).toBe(1);
      // Nor asked of once it is closed as it is read.
      store.still = vi.fn(still);
      store.get = async (name) => {
        await recovery.giveUp();
        return get(name);
      };
      expect(await recovery.found('a.sacm')).toBeNull();
      expect(store.still).not.toHaveBeenCalled();
    });

    it('that another tab takes just as it is discarded stays, which is said', async () => {
      for (const beside of [false, true]) {
        const { copies, aside, keepers, store } = memory();
        const at = beside ? 1 : 'a.sacm';
        if (beside) aside.push({ name: 'a.sacm', copy: 'ok crashed', at: 1, earlier: true });
        else copies.set('a.sacm', 'ok crashed');
        keepers.set(at, 'gone');
        const { open, tab } = browser();
        const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 5, tab('second'));
        await recovery.found('a.sacm');
        if (beside) await recovery.next?.();
        const remove = beside ? 'deleteAside' : 'delete';
        const real = store[remove] as (...what: unknown[]) => Promise<unknown>;
        Object.assign(store, {
          [remove]: (...what: unknown[]) => {
            keepers.set(at, 'third');
            open.add('third');
            return real(...what);
          },
        });
        await expect(recovery.discard()).rejects.toThrow('another');
        expect([copies.size, aside.length]).toEqual(beside ? [0, 1] : [1, 0]);
      }
    });

    it('gone as it is discarded is discarded', async () => {
      const { copies, store } = memory();
      copies.set('a.sacm', 'ok crashed');
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store, () => 5);
      await recovery.found('a.sacm');
      copies.delete('a.sacm');
      await expect(recovery.discard()).resolves.toBeUndefined();
    });

    it('that cannot be taken is looked at once more: changed or gone is said, and nothing restored', async () => {
      for (const [now, answer] of [['ok newer', changed], [null, none]] as const) {
        const { copies, store } = memory();
        copies.set('a.sacm', 'ok older');
        const { core, restored } = fakeCore({ revision: 1, modified: false });
        const recovery = createWebRecovery(core, store, () => 5);
        await recovery.found('a.sacm');
        store.take = () => Promise.reject(new Error('quota'));
        if (now === null) copies.delete('a.sacm');
        else copies.set('a.sacm', now);
        expect(await recovery.restore()).toEqual(answer);
        expect(restored).toEqual([]);
        expect(copies.get('a.sacm') ?? null).toBe(now);
      }
      // Nor looked at: what was shown is the one thing known.
      const { copies, store } = memory();
      copies.set('a.sacm', 'ok older');
      const { core, restored } = fakeCore({ revision: 1, modified: false });
      const recovery = createWebRecovery(core, store, () => 5);
      await recovery.found('a.sacm');
      store.take = () => Promise.reject(new Error('blocked'));
      store.still = () => Promise.reject(new Error('blocked'));
      expect(await recovery.restore()).toMatchObject({ result: 'applied' });
      expect(restored).toEqual(['ok older']);
      expect(copies.get('a.sacm')).toBe('ok older');
    });

    it('of this tab that could not tell of its lock is so still once it is given back', async () => {
      const { copies, keepers, unsures, store } = memory();
      copies.set('a.sacm', 'ok crashed');
      keepers.set('a.sacm', 'second');
      unsures.add('a.sacm');
      const { core } = fakeCore({ revision: 1, modified: false });
      core.restore = () => JSON.stringify({ result: 'refused', code: 'AF-RECOVER-003' });
      const recovery = createWebRecovery(core, store, () => 5, browser().tab('second'));
      await recovery.found('a.sacm');
      expect(await recovery.restore()).toMatchObject({ code: 'AF-RECOVER-003' });
      expect([...unsures]).toEqual(['a.sacm']);
    });

    it('rewritten since it was asked about is said to have changed, with no locks too', async () => {
      const { copies, store } = memory();
      copies.set('a.sacm', 'ok older');
      const { core, restored } = fakeCore({ revision: 1, modified: false });
      const recovery = createWebRecovery(core, store, () => 5, { id: 'second', held: () => Promise.resolve(false), open: () => Promise.resolve(null) });
      await recovery.found('a.sacm');
      copies.set('a.sacm', 'ok newer');
      expect(await recovery.restore()).toEqual(changed);
      expect(restored).toEqual([]);
      expect(copies.get('a.sacm')).toBe('ok newer');
      expect(await recovery.found('a.sacm')).toMatchObject({ result: 'found' });
      expect(await recovery.restore()).toMatchObject({ result: 'applied' });
      expect(restored).toEqual(['ok newer']);
    });

    it('taken for a file closed meanwhile, or that the core refuses, is given back, tried twice', async () => {
      for (const closed of [true, false]) {
        const { copies, keepers, store } = memory();
        copies.set('a.sacm', 'ok crashed');
        keepers.set('a.sacm', 'gone');
        const { core, restored } = fakeCore({ revision: 1, modified: false });
        core.restore = () => JSON.stringify({ result: 'refused', code: 'AF-RECOVER-003' });
        const recovery = createWebRecovery(core, store, () => 5);
        const { take } = store;
        let took = 0;
        store.take = async (...what) => {
          took += 1;
          if (took === 2) throw new Error('unknown error');
          const answer = await take(...what);
          if (took === 1 && closed) void recovery.giveUp();
          return answer;
        };
        await recovery.found('a.sacm');
        expect(await recovery.restore()).toMatchObject({ result: 'refused' });
        expect(restored).toEqual([]);
        expect(took).toBe(3);
        expect(keepers.get('a.sacm')).toBe('gone');
      }
    });

    it('is restored once though the store fails as it is taken, and stays then', async () => {
      const { copies, aside, store } = memory();
      copies.set('a.sacm', 'ok crashed');
      store.take = () => Promise.reject(new Error('quota'));
      const { core, restored } = fakeCore({ revision: 1, modified: true });
      const recovery = createWebRecovery(core, store, () => 7);
      await recovery.found('a.sacm');
      expect(await recovery.restore()).toMatchObject({ result: 'applied' });
      expect(restored).toEqual(['ok crashed']);
      expect(await recovery.restore()).toEqual(none);
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'setAside' });
      await recovery.giveUp();
      expect(copies.get('a.sacm')).toBe('ok crashed');
      expect(aside).toEqual([]);
    });

    it('is another’s still where the core restores nothing of it', async () => {
      const { copies, keepers, store } = memory();
      copies.set('a.sacm', 'ok crashed');
      keepers.set('a.sacm', 'gone');
      const { core } = fakeCore({ revision: 1, modified: false });
      core.restore = () => JSON.stringify({ result: 'refused', code: 'AF-RECOVER-003' });
      const recovery = createWebRecovery(core, store, () => 7, browser().tab('second'));
      await recovery.found('a.sacm');
      expect(await recovery.restore()).toEqual({ result: 'refused', code: 'AF-RECOVER-003' });
      expect(keepers.get('a.sacm')).toBe('gone');
      await recovery.discard();
      expect(copies.size).toBe(0);
    });

    it('beside the file’s that holds what the file does is offered once, there still or not', async () => {
      const { aside, store } = memory();
      aside.push({ name: 'a.sacm', copy: 'ok same', at: 1, earlier: true });
      const { core } = fakeCore({ revision: 1, modified: false });
      core.restore = () => JSON.stringify({ result: 'unchanged' });
      const recovery = createWebRecovery(core, store, () => 7, { id: 'second', held: async () => false, open: async () => null });
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toMatchObject({ result: 'found' });
      await recovery.restore();
      expect(await recovery.next?.()).toBeNull();
      expect(aside).toHaveLength(1);
    });

    it('left by a crash and offered in two tabs is taken by one: the other is refused it, and keeps its own beside', async () => {
      for (const beside of [false, true]) {
        const { copies, aside, keepers, store } = memory();
        const { tab } = browser();
        if (beside) aside.push({ name: 'a.sacm', copy: 'ok crashed', at: 1, earlier: true });
        else copies.set('a.sacm', 'ok crashed');
        const at = beside ? 1 : 'a.sacm';
        keepers.set(at, 'gone');
        const states = [1, 2].map((revision) => ({ revision, modified: true }));
        const [first, second] = states.map((state, i) => createWebRecovery(fakeCore(state).core, store, () => 5 + i, tab(`tab ${i}`)));
        for (const each of [first!, second!]) {
          await each.found('a.sacm');
          if (beside) await each.next?.();
        }
        expect(await first!.restore()).toMatchObject({ result: 'applied' });
        expect(await second!.restore()).toEqual(changed);
        expect(keepers.get(at)).toBe('tab 0');
        await second!.keep('a.sacm', 2);
        await first!.keep('a.sacm', 1);
        const all = () => [...copies.values(), ...aside.map((each) => each.copy)].sort();
        expect(all()).toEqual(['ok copy of a.sacm at 1', 'ok copy of a.sacm at 2']);
        await first!.giveUp();
        expect(all()).toEqual(['ok copy of a.sacm at 2']);
        await second!.giveUp();
        expect(all()).toEqual([]);
      }
    });

    it('where that cannot be told is offered, and stays when it is restored, until it is discarded', async () => {
      const unknown: Tabs[] = [
        { id: 'third', held: async () => false, open: async () => null },
        { id: 'third', held: async () => true, open: async () => null },
        { id: 'third', held: async () => false, open: async () => new Set() },
        { id: 'third', held: () => Promise.reject(new Error('no locks')), open: () => Promise.reject(new Error('no locks')) },
      ];
      for (const tabs of unknown) {
        const { copies, aside, keepers, store } = memory();
        copies.set('a.sacm', 'ok crashed');
        keepers.set('a.sacm', 'first');
        const state = { revision: 2, modified: true };
        const recovery = createWebRecovery(fakeCore(state).core, store, () => 7, tabs);
        for (let i = 0; i < 2; i += 1) {
          expect(await recovery.found('a.sacm')).toMatchObject({ result: 'found' });
          expect(await recovery.restore()).toMatchObject({ result: 'applied' });
          expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
          expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'kept' });
          expect(aside).toHaveLength(1);
          await recovery.giveUp();
          expect(aside).toEqual([]);
          expect(copies.get('a.sacm')).toBe('ok crashed');
        }
        await recovery.found('a.sacm');
        await recovery.discard();
        expect(copies.size).toBe(0);
      }
    });

    it('that a restore finds to hold what the file does is removed only where it is no other’s', async () => {
      for (const known of [true, false]) {
        const { copies, keepers, store } = memory();
        copies.set('a.sacm', 'ok same');
        keepers.set('a.sacm', 'first');
        const { core } = fakeCore({ revision: 1, modified: false });
        core.restore = () => JSON.stringify({ result: 'unchanged' });
        const recovery = createWebRecovery(core, store, () => 7, { id: 'second', held: async () => known, open: async () => (known ? new Set() : null) });
        await recovery.found('a.sacm');
        await recovery.restore();
        expect(copies.has('a.sacm')).toBe(!known);
      }
    });

    it('beside one that is not read just now is offered all the same', async () => {
      const { copies, aside, store } = memory();
      copies.set('a.sacm', 'ok crashed');
      aside.push({ name: 'a.sacm', copy: 'ok beside', at: 1, earlier: true });
      store.get = () => Promise.reject(new Error('unknown error'));
      const { core, restored } = fakeCore({ revision: 1, modified: false });
      const recovery = createWebRecovery(core, store, () => 7);
      expect(await recovery.found('a.sacm')).toEqual({ result: 'unreadable', code: 'AF-RECOVER-010' });
      expect(await recovery.next?.()).toMatchObject({ result: 'found' });
      expect(await recovery.restore()).toMatchObject({ result: 'applied' });
      expect(restored).toEqual(['ok beside']);
      await recovery.giveUp();
      expect(copies.get('a.sacm')).toBe('ok crashed');
      expect(aside).toEqual([]);
    });
  });

  describe('the tabs, by the browser’s locks (#1828)', () => {
    afterEach(() => void vi.unstubAllGlobals());

    it('are those whose pages hold their locks, this one among them', async () => {
      const held: { name: string }[] = [{ name: 'another application’s' }];
      const locks = {
        request: async (name: string, work: () => Promise<unknown>) => {
          // Granted a moment after it is asked for.
          await new Promise((resolve) => setTimeout(resolve, 5));
          const one = { name };
          held.push(one);
          await work();
          held.splice(held.indexOf(one), 1);
        },
        query: async () => ({ held: [...held], pending: [] }),
      };
      vi.stubGlobal('navigator', { locks });
      const [first, second] = [holdTab(), holdTab()];
      expect(first.id).not.toBe(second.id);
      expect(await tabsOf(first.id).held()).toBe(true);
      expect(await tabsOf(second.id).open()).toEqual(new Set([first.id, second.id]));
      first.letGo();
      await new Promise((resolve) => setTimeout(resolve, 5));
      expect(await tabsOf(second.id).open()).toEqual(new Set([second.id]));
    });

    it('are at work no more as their page is left, and again where it is brought back', async () => {
      const held: { name: string }[] = [];
      const locks = {
        request: async (name: string, work: () => Promise<unknown>) => {
          const one = { name };
          held.push(one);
          await work();
          held.splice(held.indexOf(one), 1);
        },
        query: async () => ({ held: [...held], pending: [] }),
      };
      const page = new EventTarget();
      vi.stubGlobal('navigator', { locks });
      vi.stubGlobal('addEventListener', page.addEventListener.bind(page));
      vi.stubGlobal('removeEventListener', page.removeEventListener.bind(page));
      const tab = holdTab();
      const settled = () => new Promise((resolve) => setTimeout(resolve, 5));
      expect(held).toHaveLength(1);
      page.dispatchEvent(new Event('pagehide'));
      await settled();
      expect(held).toHaveLength(0);
      const shown = (persisted: boolean) => page.dispatchEvent(Object.assign(new Event('pageshow'), { persisted }));
      shown(false);
      expect(held).toHaveLength(0);
      shown(true);
      expect(held).toHaveLength(1);
      expect(await tabsOf(tab.id).held()).toBe(true);
      tab.letGo();
      await settled();
      shown(true);
      expect(held).toHaveLength(0);
    });

    it('that could not say at first whether its own lock is held is asked again', async () => {
      let held: { name: string }[] | null = null;
      const asked: string[] = [];
      const locks = {
        request: async (name: string) => void asked.push(name),
        query: async () => (held ? { held } : Promise.reject(new Error('not now'))),
      };
      vi.stubGlobal('navigator', { locks });
      const tabs = tabsOf(holdTab().id);
      expect(await tabs.held()).toBe(false);
      held = asked.map((name) => ({ name }));
      expect(await tabs.held()).toBe(true);
      // Left and brought back, and its lock not given again.
      held = [];
      expect(await tabs.held()).toBe(false);
    });

    it('are not known where the browser has no locks, refuses them or does not answer, and a copy is kept there', async () => {
      const refuses = () => Promise.reject(new Error('denied'));
      const silent = () => new Promise<never>(() => undefined);
      for (const locks of [undefined, { request: refuses, query: refuses }, { request: silent, query: silent }, { request: refuses, query: async () => ({ held: [] }) }]) {
        vi.stubGlobal('navigator', { locks });
        const tabs = tabsOf(holdTab().id);
        expect(await tabs.held()).toBe(false);
        const { copies, store } = memory();
        const recovery = createWebRecovery(fakeCore({ revision: 1, modified: true }).core, store, () => 5, tabs);
        expect(await recovery.found('a.sacm')).toBeNull();
        expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'kept' });
        expect(copies.size).toBe(1);
      }
    });
  });

  describe('a copy another tab writes meanwhile (#1783)', () => {
    it('is still offered when it takes the place of one read as damaged', async () => {
      const { aside, store } = memory();
      aside.push({ name: 'a.sacm', copy: 'broken', at: 5, earlier: true });
      const { passOver } = store;
      store.passOver = async (...given) => {
        aside[0]!.copy = 'ok another tab’s';
        return passOver(...given);
      };
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toEqual({ result: 'unreadable', code: 'AF-RECOVER-003' });
      expect(aside).toEqual([{ name: 'a.sacm', copy: 'ok another tab’s', at: 5, earlier: true }]);
    });

    it('is not deleted as the one read before it is set aside', async () => {
      const { copies, aside, store } = memory();
      copies.set('a.sacm', 'broken');
      const { setAside } = store;
      store.setAside = async (...given) => {
        store.setAside = setAside;
        copies.set('a.sacm', 'ok another tab’s');
        return setAside(...given);
      };
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      expect(await recovery.found('a.sacm')).toMatchObject({ result: 'found' });
      expect(copies.get('a.sacm')).toBe('ok another tab’s');
      expect(aside).toEqual([]);
    });

    it('is left, not written over, where the one there could not be read at first', async () => {
      const { copies, aside, store } = memory();
      copies.set('a.sacm', 'ok crashed');
      const { get, put } = store;
      let fails = 2;
      store.get = async (name) => {
        fails -= 1;
        if (fails >= 0) throw new Error('unknown error');
        return get(name);
      };
      store.put = async (...given) => {
        copies.set('a.sacm', 'ok another tab’s');
        return put(...given);
      };
      const recovery = createWebRecovery(fakeCore({ revision: 2, modified: true }).core, store, () => 7);
      await recovery.found('a.sacm');
      expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
      expect(aside).toMatchObject([{ copy: 'ok copy of a.sacm at 2' }]);
      expect(copies.get('a.sacm')).toBe('ok another tab’s');
    });

    it('stays when the one offered is discarded', async () => {
      const { copies, store } = memory();
      copies.set('a.sacm', 'ok crashed');
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      await recovery.found('a.sacm');
      copies.set('a.sacm', 'ok another tab’s');
      await expect(recovery.discard()).rejects.toThrow('another');
      expect(copies.get('a.sacm')).toBe('ok another tab’s');
    });

    it('is not taken for the session’s where a copy set aside is restored', async () => {
      const { copies, aside, store } = memory();
      aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
      const state = { revision: 1, modified: true };
      const recovery = createWebRecovery(fakeCore(state).core, store, () => 7);
      await recovery.found('a.sacm');
      await recovery.next?.();
      copies.set('a.sacm', 'ok another tab’s');
      await recovery.restore();
      // Neither removed by a save or a close, nor written over by a keep.
      await recovery.saved('a.sacm', true);
      expect(copies.get('a.sacm')).toBe('ok another tab’s');
      expect(aside).toEqual([]);
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'setAside' });
      expect(copies.get('a.sacm')).toBe('ok another tab’s');
      expect(aside.map((each) => each.copy)).toEqual(['ok copy of a.sacm at 1']);
    });
  });

  describe('the place under the file’s name is the session’s only for what it wrote there itself (#1783)', () => {
    const OTHER = 'ok another tab’s';
    /** The store, a core as `state` has it, and the file `a.sacm` opened with `there` under its name. */
    async function opened(state: Parameters<typeof fakeCore>[0], there?: string) {
      const memo = memory();
      if (there !== undefined) memo.copies.set('a.sacm', there);
      const { core } = fakeCore(state);
      const recovery = createWebRecovery(core, memo.store, () => 7);
      await recovery.found('a.sacm');
      return { ...memo, core, recovery };
    }
    /** Holds the next call of `method`, until released; `fails`: it fails then. */
    function hold(store: RecoveryStore, method: 'setAside' | 'put' | 'earlier', fails = false) {
      const real = store[method] as (...given: unknown[]) => Promise<unknown>;
      let release: () => void = () => undefined;
      let begin: () => void = () => undefined;
      const begun = new Promise<void>((resolve) => (begin = resolve));
      const until = new Promise<void>((resolve) => (release = resolve));
      Object.assign(store, {
        [method]: async (...given: unknown[]) => {
          Object.assign(store, { [method]: real });
          begin();
          await until;
          if (fails) throw new Error('blocked');
          return real(...given);
        },
      });
      return { begun, release };
    }

    it('the keep that follows a Discard leaves another tab’s copy', async () => {
      const { copies, recovery } = await opened({ revision: 1, modified: false }, 'ok crashed');
      copies.set('a.sacm', OTHER);
      await expect(recovery.discard()).rejects.toThrow('another');
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'skipped' });
      await recovery.saved('a.sacm');
      await recovery.giveUp();
      expect(copies.get('a.sacm')).toBe(OTHER);
    });

    it('a file closed unchanged leaves the copy another tab wrote since', async () => {
      const { copies, recovery } = await opened({ revision: 1, modified: false });
      copies.set('a.sacm', OTHER);
      await recovery.giveUp();
      expect(copies.get('a.sacm')).toBe(OTHER);
    });

    for (const [how, does] of [
      ['a save', (recovery: ReturnType<typeof createWebRecovery>) => recovery.saved('a.sacm', true)],
      ['a close', (recovery: ReturnType<typeof createWebRecovery>) => recovery.giveUp()],
    ] as const) {
      it(`${how} after a restore leaves another tab’s copy`, async () => {
        const { copies, recovery } = await opened({ revision: 1, modified: false }, 'ok crashed');
        copies.set('a.sacm', OTHER);
        await recovery.restore();
        await does(recovery);
        expect(copies.get('a.sacm')).toBe(OTHER);
      });

      it(`${how} after changes were kept leaves the copy another tab wrote over them`, async () => {
        const { copies, recovery } = await opened({ revision: 1, modified: true });
        await recovery.keep('a.sacm', 1);
        copies.set('a.sacm', OTHER);
        await does(recovery);
        expect(copies.get('a.sacm')).toBe(OTHER);
      });

      it(`${how} removes the session’s own copy, restored or kept, after a reload too`, async () => {
        const { copies, core, store, recovery } = await opened({ revision: 1, modified: true });
        await recovery.keep('a.sacm', 1);
        // The page loaded again, the copy found and restored.
        const again = createWebRecovery(core, store, () => 8);
        expect(await again.found('a.sacm')).toMatchObject({ result: 'found' });
        await again.restore();
        await does(again);
        expect(copies.size).toBe(0);
        await again.found('a.sacm');
        await again.keep('a.sacm', 1);
        await again.keep('a.sacm', 1);
        await does(again);
        expect(copies.size).toBe(0);
      });
    }

    it('nothing unsaved any more removes the session’s own copy', async () => {
      const state = { revision: 1, modified: false };
      const { copies, recovery } = await opened(state, 'ok crashed');
      await recovery.restore();
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'removed' });
      expect(copies.size).toBe(0);
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'skipped' });
    });

    it('a write leaves another tab’s copy, and says so once (#1828)', async () => {
      const { copies, aside, recovery } = await opened({ revision: 1, modified: true });
      await recovery.keep('a.sacm', 1);
      expect(aside).toEqual([]);
      copies.set('a.sacm', OTHER);
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'setAside' });
      expect(copies.get('a.sacm')).toBe(OTHER);
      expect(aside).toEqual([{ name: 'a.sacm', copy: 'ok copy of a.sacm at 1', at: 7, earlier: true }]);
      expect(await recovery.next?.()).toBeNull();
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'kept' });
      expect(aside).toHaveLength(1);
      await recovery.saved('a.sacm', true);
      expect(aside).toEqual([]);
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'kept' });
      expect(copies.get('a.sacm')).toBe(OTHER);
    });

    it('a close while changes are being written removes them', async () => {
      const { copies, store, recovery } = await opened({ revision: 1, modified: true });
      const { begun, release } = hold(store, 'put');
      const keeping = recovery.keep('a.sacm', 1);
      await begun;
      const closing = recovery.giveUp();
      release();
      await Promise.all([keeping, closing]);
      expect(copies.size).toBe(0);
    });

    it('a close while a copy that cannot be read is set aside leaves what is there by then', async () => {
      const { copies, store, core } = await opened({ revision: 1, modified: false });
      copies.set('a.sacm', 'broken');
      const { begun, release } = hold(store, 'setAside');
      const recovery = createWebRecovery(core, store);
      const looking = recovery.found('a.sacm');
      await begun;
      copies.set('a.sacm', OTHER);
      const closing = recovery.giveUp();
      release();
      await Promise.all([looking, closing]);
      expect(copies.get('a.sacm')).toBe(OTHER);
    });

    it('nothing is kept while an earlier copy is looked for, and none over the one offered', async () => {
      const { copies, aside, store, recovery } = await opened({ revision: 1, modified: true });
      aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
      const { begun, release } = hold(store, 'earlier');
      const next = recovery.next?.();
      await begun;
      const keeping = recovery.keep('a.sacm', 1);
      release();
      expect(await next).toMatchObject({ result: 'found' });
      expect(await keeping).toEqual({ result: 'skipped' });
      expect(copies.size).toBe(0);
      await recovery.restore();
      await recovery.keep('a.sacm', 1);
      expect(copies.size).toBe(0);
      expect(aside.map((each) => each.copy)).toEqual(['ok copy of a.sacm at 1']);
    });

    it('one restored takes the place of what the session kept before it was offered', async () => {
      const { copies, aside, recovery } = await opened({ revision: 1, modified: true });
      await recovery.keep('a.sacm', 1);
      aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
      await recovery.next?.();
      await recovery.restore();
      expect(copies.size).toBe(0);
      expect(aside.map((each) => each.copy)).toEqual(['ok older']);
      await recovery.saved('a.sacm', true);
      expect(aside).toEqual([]);
    });
  });

  for (const [what, does] of [
    ['a save', (recovery: ReturnType<typeof createWebRecovery>) => recovery.saved('a.sacm', true)],
    ['a keep', (recovery: ReturnType<typeof createWebRecovery>) => recovery.keep('a.sacm', 2)],
  ] as const) {
    it(`${what} that waited for a look does nothing to another file opened by the same name (#1783)`, async () => {
      const { copies, store } = memory();
      const { get } = store;
      let failed: () => void = () => undefined;
      const once = new Promise<void>((resolve) => (failed = resolve));
      store.get = async () => {
        store.get = get;
        failed();
        throw new Error('unknown error');
      };
      const state = { revision: 2, modified: true };
      const recovery = createWebRecovery(fakeCore(state).core, store, () => 7);
      const looking = recovery.found('a.sacm');
      await once;
      const waiting = does(recovery);
      await recovery.giveUp();
      expect(await recovery.found('a.sacm')).toBeNull();
      state.revision = 9;
      expect(await recovery.keep('a.sacm', 9)).toEqual({ result: 'kept' });
      state.revision = 2;
      await Promise.all([looking, waiting]);
      expect(copies.get('a.sacm')).toBe('ok copy of a.sacm at 9');
    });
  }

  it('a core that fails reading a copy leaves it where it is, and what waited for the look fails with it (#1783)', async () => {
    const { copies, aside, store } = memory();
    copies.set('a.sacm', 'ok crashed');
    const { core } = fakeCore({ revision: 2, modified: true });
    aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
    const { readRecovery } = core;
    for (const answers of [() => { throw new Error('unreachable'); }, () => 'no JSON']) {
      core.readRecovery = answers;
      const recovery = createWebRecovery(core, store, () => 7);
      const looking = recovery.found('a.sacm');
      const keeping = recovery.keep('a.sacm', 2);
      const saving = recovery.saved('a.sacm', true);
      for (const each of await Promise.allSettled([looking, keeping, saving])) expect(each.status).toBe('rejected');
      expect(await recovery.next?.()).toBeNull();
      await recovery.giveUp();
      expect(copies.get('a.sacm')).toBe('ok crashed');
    }
    // A keep asked after it is made beside the copy.
    const recovery = createWebRecovery(core, store, () => 7);
    await recovery.found('a.sacm').catch(() => null);
    expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
    expect(aside).toMatchObject([{ copy: 'ok older' }, { copy: 'ok copy of a.sacm at 2', earlier: true }]);
    core.readRecovery = readRecovery;
  });

  it('a copy the core cannot judge, the file being closed by then, is left as it is', async () => {
    const { copies, aside, store } = memory();
    const { core } = fakeCore({ revision: 1, modified: false });
    core.readRecovery = () => JSON.stringify({ result: 'unreadable', code: 'AF-RECOVER-001' });
    const recovery = createWebRecovery(core, store);
    copies.set('a.sacm', 'ok crashed');
    aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
    expect(await recovery.found('a.sacm')).toBeNull();
    expect(await recovery.next?.()).toBeNull();
    expect(copies.get('a.sacm')).toBe('ok crashed');
    expect(aside).toEqual([{ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true }]);
  });

  it('a copy that restores nothing and cannot be deleted is not offered again in the same opening', async () => {
    const { aside, store } = memory();
    aside.push({ name: 'a.sacm', copy: 'ok same', at: 2, earlier: true }, { name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
    store.deleteAside = async () => Promise.reject(new Error('blocked'));
    const { core } = fakeCore({ revision: 1, modified: false });
    const tried: string[] = [];
    core.restore = (bytes) => {
      tried.push(new TextDecoder().decode(bytes));
      return JSON.stringify({ result: 'unchanged' });
    };
    const recovery = createWebRecovery(core, store);
    await recovery.found('a.sacm');
    while (tried.length < 5 && (await recovery.next?.())) await recovery.restore();
    expect(tried).toEqual(['ok same', 'ok older']);
  });

  it('writes nothing over a copy still being looked for (#1783)', async () => {
    const { copies, store } = memory();
    copies.set('a.sacm', 'ok crashed');
    const { get } = store;
    let failed: () => void = () => undefined;
    const once = new Promise<void>((resolve) => (failed = resolve));
    store.get = async () => {
      store.get = get;
      failed();
      throw new Error('unknown error');
    };
    const recovery = createWebRecovery(fakeCore({ revision: 2, modified: true }).core, store);
    const looking = recovery.found('a.sacm');
    await once;
    const keeping = recovery.keep('a.sacm', 2);
    expect(await looking).toMatchObject({ result: 'found' });
    expect(await keeping).toEqual({ result: 'skipped' });
    expect(copies.get('a.sacm')).toBe('ok crashed');
  });

  it('a save answered once another file is open writes nothing of it under the name before (#1783)', async () => {
    const { copies, store } = memory();
    const { get } = store;
    let failed: () => void = () => undefined;
    const once = new Promise<void>((resolve) => (failed = resolve));
    store.get = async () => {
      store.get = get;
      failed();
      throw new Error('unknown error');
    };
    const recovery = createWebRecovery(fakeCore({ revision: 2, modified: true }).core, store);
    const looking = recovery.found('a.sacm');
    await once;
    const saving = recovery.saved('a.sacm');
    await recovery.giveUp();
    await recovery.found('b.sacm');
    await looking;
    await saving;
    expect(copies.has('a.sacm')).toBe(false);
    expect(await recovery.keep('b.sacm', 2)).toEqual({ result: 'kept' });
    await recovery.giveUp();
    expect(copies.has('b.sacm')).toBe(false);
  });

  it('offers a copy a version before 0.8.0 set aside, where it can be read, and says nothing of one that cannot (#1783)', async () => {
    const { aside, store } = memory();
    aside.push({ name: 'a.sacm', copy: 'ok older', at: 1 }, { name: 'a.sacm', copy: 'broken', at: 2 }, { name: 'a.sacm', copy: 'later', at: 3 });
    const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
    await recovery.found('a.sacm');
    expect(await recovery.next?.()).toMatchObject({ result: 'found' });
    await recovery.discard();
    expect(await recovery.next?.()).toBeNull();
    // The one a later version may read is looked at again then.
    expect(aside).toEqual([{ name: 'a.sacm', copy: 'broken', at: 2, earlier: false }, { name: 'a.sacm', copy: 'later', at: 3 }]);
  });

  it('removes a copy that restores nothing', async () => {
    const { copies, store } = memory();
    copies.set('a.sacm', 'ok same');
    const { core } = fakeCore({ revision: 1, modified: false });
    core.restore = () => JSON.stringify({ result: 'unchanged' });
    const recovery = createWebRecovery(core, store);
    await recovery.found('a.sacm');
    expect(await recovery.restore()).toEqual({ result: 'unchanged' });
    expect(copies.has('a.sacm')).toBe(false);
  });

  it('says a copy that cannot be written is not kept', async () => {
    const { store } = memory();
    store.put = async () => Promise.reject(new Error('quota'));
    const recovery = createWebRecovery(fakeCore({ revision: 1, modified: true }).core, store);
    expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'refused', code: 'AF-RECOVER-004' });
  });

  it('neither offers nor keeps a copy for a new case, until another file opens', async () => {
    const { copies, store } = memory();
    const state = { revision: 3, modified: true };
    // Another tab's new case, or one a crash left, under the same name.
    copies.set('New case.sacm', 'ok copy of another new case');
    const recovery = createWebRecovery(fakeCore(state).core, store, () => 7);
    await recovery.giveUp();
    recovery.unplaced();
    expect(await recovery.found('New case.sacm')).toBeNull();
    expect(await recovery.keep('New case.sacm', 3)).toEqual({ result: 'skipped' });
    await recovery.discard();
    await recovery.saved('New case.sacm');
    await recovery.giveUp();
    expect(copies.get('New case.sacm')).toBe('ok copy of another new case');
    // A file opened after it is looked for and kept again.
    expect(await recovery.found('a.sacm')).toBeNull();
    expect(await recovery.keep('a.sacm', 3)).toEqual({ result: 'kept' });
  });

  describe('a copy that cannot be read when the file opens (#1747)', () => {
    /** A store that fails its next `reads` reads of a copy. */
    function failing(reads: number) {
      const kept = memory();
      const fail = { reads };
      const get = kept.store.get;
      kept.store.get = async (name) => {
        if (fail.reads > 0) {
          fail.reads -= 1;
          throw new Error('unknown error');
        }
        return get(name);
      };
      // A write reads what is there first, in its own transaction.
      const put = kept.store.put;
      kept.store.put = async (...given) => {
        await kept.store.get(given[0]);
        return put(...given);
      };
      return { ...kept, fail };
    }

    it('is read again, and offered', async () => {
      const { copies, store } = failing(1);
      copies.set('a.sacm', 'ok crashed');
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      expect(await recovery.found('a.sacm')).toMatchObject({ result: 'found' });
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'skipped' });
      expect(copies.get('a.sacm')).toBe('ok crashed');
    });

    it('is said, and neither removed, saved over nor given up', async () => {
      const { copies, store } = failing(Infinity);
      copies.set('a.sacm', 'ok crashed');
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      expect(await recovery.found('a.sacm')).toEqual({ result: 'unreadable', code: 'AF-RECOVER-010' });
      expect(await recovery.next?.()).toBeNull();
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'skipped' });
      await recovery.saved('a.sacm');
      await recovery.saved('a.sacm', true);
      await recovery.discard();
      await recovery.giveUp();
      expect(copies.get('a.sacm')).toBe('ok crashed');
    });

    it('keeps the changes made since beside it once the store answers, and offers it at the next open', async () => {
      const { copies, aside, store, fail } = failing(3);
      copies.set('a.sacm', 'ok crashed');
      const state = { revision: 2, modified: true };
      const { core, restored } = fakeCore(state);
      const recovery = createWebRecovery(core, store, () => 7);
      expect(await recovery.found('a.sacm')).toMatchObject({ code: 'AF-RECOVER-010' });
      // Still not read: nothing is written in its place.
      expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'refused', code: 'AF-RECOVER-004' });
      expect(copies.get('a.sacm')).toBe('ok crashed');
      expect(fail.reads).toBe(0);
      expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
      expect(copies.get('a.sacm')).toBe('ok crashed');
      expect(aside).toEqual([{ name: 'a.sacm', copy: 'ok copy of a.sacm at 2', at: 7, earlier: true }]);
      expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'kept' });
      state.modified = false;
      await recovery.saved('a.sacm');
      await recovery.giveUp();

      expect(await recovery.found('b.sacm')).toBeNull();
      expect(await recovery.next?.()).toBeNull();
      expect(aside).toEqual([]);
      expect(await recovery.found('a.sacm')).toMatchObject({ result: 'found' });
      expect(await recovery.restore()).toMatchObject({ result: 'applied' });
      expect(restored).toEqual(['ok crashed']);
      // The session's copy from then on.
      expect(copies.get('a.sacm')).toBe('ok crashed');
      expect(await recovery.next?.()).toBeNull();
    });

    it('set aside, goes alone when it is discarded, and the next is offered', async () => {
      const { copies, aside, store } = memory();
      aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true }, { name: 'a.sacm', copy: 'broken', at: 2, earlier: true }, { name: 'a.sacm', copy: 'ok newer', at: 3, earlier: true });
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      expect(await recovery.found('a.sacm')).toBeNull();
      expect(await recovery.next?.()).toMatchObject({ result: 'found' });
      await recovery.discard();
      expect(aside.map((each) => each.at)).toEqual([1, 2]);
      expect(await recovery.next?.()).toEqual({ result: 'unreadable', code: 'AF-RECOVER-003' });
      expect(await recovery.next?.()).toMatchObject({ result: 'found' });
      await recovery.discard();
      expect(await recovery.next?.()).toBeNull();
      expect(copies.size).toBe(0);
      // The one that cannot be read is kept, and said no more.
      expect(aside).toEqual([{ name: 'a.sacm', copy: 'broken', at: 2, earlier: false }]);
      expect(await recovery.found('a.sacm')).toBeNull();
      expect(await recovery.next?.()).toBeNull();
    });

    it('that cannot be read, nor marked so, is said once while the file is open, and kept', async () => {
      const { aside, store } = memory();
      aside.push({ name: 'a.sacm', copy: 'broken', at: 2, earlier: true });
      store.passOver = () => Promise.reject(new Error('full'));
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toEqual({ result: 'unreadable', code: 'AF-RECOVER-003' });
      expect(await recovery.next?.()).toBeNull();
      expect(aside).toHaveLength(1);
    });

    it('of a later version is said once at each opening, and offered by the version that reads it', async () => {
      const { copies, aside, store } = memory();
      copies.set('a.sacm', 'later, its own');
      aside.push({ name: 'a.sacm', copy: 'later, set aside', at: 2, earlier: true });
      const { core } = fakeCore({ revision: 1, modified: false });
      const recovery = createWebRecovery(core, store, () => 5);
      const unknown = { result: 'unreadable', code: 'AF-RECOVER-002' };
      expect(await recovery.found('a.sacm')).toEqual(unknown);
      expect(await recovery.next?.()).toEqual(unknown);
      expect(await recovery.next?.()).toBeNull();
      await recovery.giveUp();

      const { core: later } = fakeCore({ revision: 1, modified: false });
      later.readRecovery = () => JSON.stringify({ result: 'found', name: 'a.sacm', writtenAt: 1, baseMatches: true });
      const updated = createWebRecovery(later, store);
      expect(await updated.found('a.sacm')).toBeNull();
      expect(await updated.next?.()).toMatchObject({ result: 'found' });
      await updated.discard();
      expect(await updated.next?.()).toMatchObject({ result: 'found' });
      await updated.discard();
      expect(aside).toEqual([]);
    });

    it('is not removed by a keep of nothing asked before the file is closed', async () => {
      const { copies, store } = failing(2);
      copies.set('a.sacm', 'ok crashed');
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      await recovery.found('a.sacm');
      const keeping = recovery.keep('a.sacm', 1);
      await recovery.giveUp();
      expect(await keeping).toEqual({ result: 'skipped' });
      expect(copies.get('a.sacm')).toBe('ok crashed');
    });

    it('leaves no copy of the session behind for a case saved while it is read again', async () => {
      const { copies, aside, store } = failing(2);
      copies.set('a.sacm', 'ok crashed');
      const state = { revision: 2, modified: true };
      const recovery = createWebRecovery(fakeCore(state).core, store);
      await recovery.found('a.sacm');
      const keeping = recovery.keep('a.sacm', 2);
      state.modified = false;
      await recovery.saved('a.sacm');
      await keeping;
      expect(copies.get('a.sacm')).toBe('ok crashed');
      expect(aside).toEqual([]);
    });

    it('is not offered in the same opening, over what is kept since', async () => {
      const { copies, aside, store } = failing(2);
      copies.set('a.sacm', 'ok crashed');
      const recovery = createWebRecovery(fakeCore({ revision: 2, modified: true }).core, store, () => 7);
      await recovery.found('a.sacm');
      expect(await recovery.keep('a.sacm', 2)).toEqual({ result: 'setAside' });
      expect(await recovery.next?.()).toBeNull();
      expect(copies.get('a.sacm')).toBe('ok crashed');
      expect(aside).toHaveLength(1);
    });

    it('nor the report brought back dropped, for a file given up before its copy is written', async () => {
      const { reports, store } = memory();
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: true }).core, store);
      await recovery.found('a.sacm');
      await recovery.handOver('a.sacm', '{}', 1, 'd');
      const bringing = recovery.broughtBack();
      await recovery.giveUp();
      await bringing;
      expect(reports.size).toBe(1);
    });

    it('set aside, is listed again when that fails, then said once, and offered at the next open', async () => {
      const { aside, store } = memory();
      aside.push({ name: 'a.sacm', copy: 'ok older', at: 1, earlier: true });
      const { earlier } = store;
      let fails = 1;
      store.earlier = async (name) => {
        fails -= 1;
        if (fails >= 0) throw new Error('unknown error');
        return earlier(name);
      };
      const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, store);
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toMatchObject({ result: 'found' });
      await recovery.giveUp();
      fails = 2;
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toEqual({ result: 'unreadable', code: 'AF-RECOVER-010' });
      expect(await recovery.next?.()).toBeNull();
      await recovery.giveUp();
      await recovery.found('a.sacm');
      expect(await recovery.next?.()).toMatchObject({ result: 'found' });
      expect(aside).toHaveLength(1);
    });

    it('writes nothing for a file given up while the copy is read again', async () => {
      const { copies, aside, store } = failing(2);
      copies.set('a.sacm', 'ok crashed');
      const recovery = createWebRecovery(fakeCore({ revision: 2, modified: true }).core, store);
      await recovery.found('a.sacm');
      const keeping = recovery.keep('a.sacm', 2);
      await recovery.giveUp();
      expect(await keeping).toEqual({ result: 'skipped' });
      expect(copies.get('a.sacm')).toBe('ok crashed');
      expect(aside).toEqual([]);
    });

    it('is not spoken of where the storage never answers, and the changes not kept are said', async () => {
      const { store } = failing(Infinity);
      const blocked = () => Promise.reject(new Error('blocked'));
      store.probe = blocked;
      store.put = blocked;
      store.delete = blocked;
      store.earlier = blocked;
      const state = { revision: 1, modified: false };
      const recovery = createWebRecovery(fakeCore(state).core, store);
      expect(await recovery.found('a.sacm')).toBeNull();
      expect(await recovery.next?.()).toBeNull();
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'skipped' });
      state.modified = true;
      expect(await recovery.keep('a.sacm', 1)).toEqual({ result: 'refused', code: 'AF-RECOVER-004' });
    });
  });
});

/** The part of IndexedDB the copies are kept with: stores in maps, each transaction undone where it is aborted. */
function fakeIndexedDb() {
  const stores: Record<string, Map<IDBValidKey, Record<string, unknown>>> = { copies: new Map(), 'set-aside': new Map(), reports: new Map() };
  /** A key of several parts, as one of a map here. */
  const one = (key: IDBValidKey): IDBValidKey => (Array.isArray(key) ? JSON.stringify(key) : key);
  const used: string[] = [];
  let next = 1;
  /** Thrown by the next call of the method named. */
  const fails = { method: '' };
  const transaction = () => {
    used.push('transaction');
    const before = Object.fromEntries(Object.entries(stores).map(([name, held]) => [name, new Map(held)]));
    const events: Record<string, (() => void) | undefined> = {};
    let waiting = 0;
    let over = false;
    const end = (event: string) => {
      if (over) return;
      over = true;
      if (event === 'onabort') Object.assign(stores, before);
      events[event]?.();
    };
    // Committed once nothing more is asked of it.
    const idle = () => setTimeout(() => waiting === 0 && end('oncomplete'));
    const answered = (made: { result?: unknown; onsuccess?: () => void }, result: () => unknown) => {
      waiting += 1;
      setTimeout(() => {
        made.result = result();
        made.onsuccess?.();
        waiting -= 1;
        idle();
      });
      return made;
    };
    const objectStore = (name: string) => {
      const held = () => stores[name]!;
      const call = (method: string, result: () => unknown) => {
        used.push(method);
        if (fails.method === method) {
          fails.method = '';
          throw new Error(`${method} failed`);
        }
        return answered({}, result);
      };
      const keyOf = (value: Record<string, unknown>, key?: IDBValidKey) => key ?? (name === 'copies' ? (value.name as string) : name === 'reports' ? one(value.key as string[]) : next++);
      const write = (value: Record<string, unknown>, at: IDBValidKey) => {
        held().set(at, value);
        return at;
      };
      return {
        get: (key: IDBValidKey) => call('get', () => held().get(one(key))),
        getAll: () => call('getAll', () => [...held().values()]),
        getAllKeys: () => call('getAllKeys', () => [...held().keys()]),
        put: (value: Record<string, unknown>, key?: IDBValidKey) => call('put', () => write(value, keyOf(value, key))),
        // Refused, and the transaction undone, where the key is taken.
        add: (value: Record<string, unknown>) => {
          const at = keyOf(value);
          if (!held().has(at)) return call('add', () => write(value, at));
          const made: { error?: unknown; onerror?: () => void } = { error: new Error('ConstraintError') };
          waiting += 1;
          setTimeout(() => {
            made.onerror?.();
            end('onabort');
          });
          return made;
        },
        delete: (key: IDBValidKey) => call('delete', () => void held().delete(one(key))),
        openCursor: () => {
          const entries = [...held()];
          const made: { result?: unknown; onsuccess?: () => void } = {};
          const step = (at: number): unknown => {
            const entry = entries[at];
            return entry ? { primaryKey: entry[0], value: entry[1], continue: () => void answered(made, () => step(at + 1)) } : null;
          };
          used.push('openCursor');
          return answered(made, () => step(0));
        },
      };
    };
    return Object.assign(events, { objectStore, abort: () => end('onabort'), error: null });
  };
  const open = () => {
    const made: { result?: unknown; onsuccess?: () => void } = {};
    setTimeout(() => {
      made.result = { transaction, close: () => undefined };
      made.onsuccess?.();
    });
    return made;
  };
  return { stores, used, fails, indexedDB: { open } };
}

describe('the copies in the browser’s store (#1783)', () => {
  let db: ReturnType<typeof fakeIndexedDb>;
  beforeEach(() => {
    db = fakeIndexedDb();
    vi.stubGlobal('indexedDB', db.indexedDB);
  });
  afterEach(() => void vi.unstubAllGlobals());

  /** As one is read that no tab is known to keep. */
  const held = (copy: string, by: string | null = null): Held => ({ copy, by, unsure: false });
  const tab = (id: string, held = true): Keeper => ({ id, held });
  const setAsideNow = () => [...db.stores['set-aside']!];
  it('are set aside or deleted only as they were read', async () => {
    db.stores.copies!.set('a.sacm', { name: 'a.sacm', copy: 'newer' });
    expect(await indexedDbRecovery.setAside('a.sacm', held('read before'), 7, true)).toBeNull();
    await indexedDbRecovery.delete('a.sacm', held('read before'));
    expect(await indexedDbRecovery.get('a.sacm')).toEqual(held('newer'));
    expect(setAsideNow()).toEqual([]);
    expect(await indexedDbRecovery.setAside('a.sacm', held('newer'), 7, true)).toBe(1);
    expect(setAsideNow()).toEqual([[1, { name: 'a.sacm', copy: 'newer', setAsideAt: 7, earlier: true }]]);
    expect(await indexedDbRecovery.get('a.sacm')).toBeUndefined();
    db.stores.copies!.set('a.sacm', { name: 'a.sacm', copy: 'newest' });
    await indexedDbRecovery.delete('a.sacm', held('newest'));
    expect(await indexedDbRecovery.get('a.sacm')).toBeUndefined();
  });

  it('are written over only where they are the session’s, and another’s is kept beside (#1828)', async () => {
    expect(await indexedDbRecovery.put('a.sacm', 'one', null, 7, tab('me'))).toBeNull();
    expect(await indexedDbRecovery.put('a.sacm', 'two', { copy: 'one', key: null }, 7, tab('me'))).toBeNull();
    expect(setAsideNow()).toEqual([]);
    const key = (await indexedDbRecovery.put('a.sacm', 'three', { copy: 'one', key: null }, 8, tab('me')))!;
    expect(setAsideNow()).toEqual([[key, { name: 'a.sacm', copy: 'three', setAsideAt: 8, earlier: true, by: 'me' }]]);
    expect(await indexedDbRecovery.put('a.sacm', 'four', { copy: 'three', key }, 9, tab('me'))).toBe(key);
    expect(setAsideNow()).toEqual([[key, { name: 'a.sacm', copy: 'four', setAsideAt: 9, earlier: true, by: 'me' }]]);
    expect(await indexedDbRecovery.get('a.sacm')).toEqual(held('two', 'me'));
    // Another tab restored it and went on in its place: one more.
    expect(await indexedDbRecovery.put('a.sacm', 'five', { copy: 'three', key }, 10, tab('me'))).not.toBe(key);
    expect(setAsideNow().map(([, each]) => each.copy)).toEqual(['four', 'five']);
    // Marked as not to be offered, and deleted, only while it holds what it did.
    await indexedDbRecovery.passOver(key, 'three');
    expect((await indexedDbRecovery.earlier('a.sacm')).map((each) => each.copy)).toContain('four');
    await indexedDbRecovery.deleteAside(key, held('three', 'me'));
    expect(setAsideNow()).toHaveLength(2);
    await indexedDbRecovery.deleteAside(key, held('four', 'me'));
    expect(setAsideNow()).toHaveLength(1);
  });

  it('are listed though a record among them is none, and a listing that fails is answered', async () => {
    const held = db.stores['set-aside']! as Map<IDBValidKey, unknown>;
    held.set(1, null);
    held.set(2, { name: 'a.sacm', copy: 'good', setAsideAt: 2, earlier: true });
    held.set(3, { name: 'a.sacm', setAsideAt: 3, earlier: true });
    expect(await indexedDbRecovery.earlier('a.sacm')).toEqual([{ key: 2, copy: 'good', by: null, unsure: false, unmarked: false }]);
    held.set(4, Object.defineProperty({ copy: 'x' }, 'name', { get: () => { throw new Error('malformed'); } }));
    await expect(indexedDbRecovery.earlier('a.sacm')).rejects.toThrow('malformed');
  });

  it('are listed one after another, never all read at once, those of older versions too', async () => {
    for (const [at, name, earlier] of [[1, 'a.sacm', true], [2, 'b.sacm', true], [3, 'a.sacm', undefined], [4, 'a.sacm', false]] as const) {
      db.stores['set-aside']!.set(at, { name, copy: `copy ${at}`, setAsideAt: at, ...(earlier === undefined ? {} : { earlier }) });
    }
    expect(await indexedDbRecovery.earlier('a.sacm')).toEqual([
      { key: 3, copy: 'copy 3', by: null, unsure: false, unmarked: true },
      { key: 1, copy: 'copy 1', by: null, unsure: false, unmarked: false },
    ]);
    expect(db.used).not.toContain('getAll');
  });

  it('a report is moved, or removed, in one step, and only while it is there (#1803)', async () => {
    const report = (savedAt: number, caseDigest: string) => ({ report: `at ${savedAt}`, savedAt, caseDigest });
    const kept = () => [...db.stores.reports!.values()].map((each) => [each.caseDigest, each.savedAt]);
    const two = { ...report(2, 'case-a'), id: await indexedDbRecovery.putReport('a.sacm', report(2, 'case-a')) };
    const three = { ...report(3, 'case-b'), id: await indexedDbRecovery.putReport('a.sacm', report(3, 'case-b')) };
    const to = { name: 'a.sacm', caseDigest: 'case-b' };
    const another = { ...two, report: 'another' };
    expect(await indexedDbRecovery.moveReport(another, to)).toBeNull();
    await indexedDbRecovery.deleteReport(another);
    // One of its steps failing leaves it.
    db.fails.method = 'put';
    await expect(indexedDbRecovery.moveReport(two, to)).rejects.toThrow('put failed');
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(kept()).toEqual([['case-a', 2], ['case-b', 3]]);
    const begun = db.used.length;
    // Known by the same id since, to a tab that was offered it before.
    expect(await indexedDbRecovery.moveReport(two, to)).toBe(two.id);
    expect(kept()).toEqual([['case-b', 2], ['case-b', 3]]);
    expect(db.used.slice(begun).filter((each) => each === 'transaction')).toHaveLength(1);
    await indexedDbRecovery.deleteReport(three);
    expect(kept()).toEqual([['case-b', 2]]);
    // A record that is none hides no other, and none is read all at once.
    (db.stores.reports! as Map<IDBValidKey, unknown>).set('x', null);
    expect(await indexedDbRecovery.reports('a.sacm', 'case-b')).toEqual([{ ...report(2, 'case-b'), id: two.id }]);
    expect(db.used).not.toContain('getAll');
  });

  it('are taken by one tab alone, and known as the session’s by its tab as by their text (#1828)', async () => {
    expect(await indexedDbRecovery.put('a.sacm', 'one', null, 7, tab('first'))).toBeNull();
    expect(await indexedDbRecovery.get('a.sacm')).toEqual(held('one', 'first'));
    const key = (await indexedDbRecovery.put('a.sacm', 'one', null, 8, tab('second')))!;
    // The same text, and yet not the other's to write over or remove.
    expect(await indexedDbRecovery.put('a.sacm', 'two', { copy: 'one', key: null }, 9, tab('second'))).not.toBeNull();
    await indexedDbRecovery.delete('a.sacm', held('one', 'second'));
    await indexedDbRecovery.deleteAside(key, held('one', 'first'));
    expect(await indexedDbRecovery.setAside('a.sacm', held('one', 'second'), 9, true)).toBeNull();
    expect(await indexedDbRecovery.get('a.sacm')).toEqual(held('one', 'first'));
    for (const [at, only] of [[null, held('one', 'first')], [key, held('one', 'second')]] as const) {
      expect(await indexedDbRecovery.still('a.sacm', at, only)).toBe('still');
      expect(await indexedDbRecovery.take('a.sacm', at, only, { by: 'third' })).toBe('taken');
      expect(await indexedDbRecovery.still('a.sacm', at, only)).toBe('another');
      expect(await indexedDbRecovery.take('a.sacm', at, only, { by: 'fourth' })).toBe('another');
    }
    expect(await indexedDbRecovery.get('a.sacm')).toEqual(held('one', 'third'));
    expect(await indexedDbRecovery.earlier('a.sacm')).toContainEqual({ key, copy: 'one', by: 'third', unsure: false, unmarked: false });
    expect(await indexedDbRecovery.take('b.sacm', null, held('one'), { by: 'third' })).toBe('gone');
    expect(await indexedDbRecovery.still('b.sacm', null, held('one'))).toBe('gone');
    // Of a tab that could not tell of its lock, until another takes it.
    await indexedDbRecovery.put('b.sacm', 'two', null, 9, tab('first', false));
    expect(await indexedDbRecovery.get('b.sacm')).toEqual({ ...held('two', 'first'), unsure: true });
    const unsure = { ...held('two', 'first'), unsure: true };
    // It could tell by then, and wrote the same: not the copy that was read.
    expect(await indexedDbRecovery.still('b.sacm', null, held('two', 'first'))).toBe('another');
    expect(await indexedDbRecovery.delete('b.sacm', held('two', 'first'))).toBe('another');
    expect(await indexedDbRecovery.still('b.sacm', null, unsure)).toBe('still');
    // Its own, as it is known to that tab, whatever it could tell.
    expect(await indexedDbRecovery.still('b.sacm', null, { copy: 'two', by: 'first' })).toBe('still');
    // Taken, and given back as it was.
    expect(await indexedDbRecovery.take('b.sacm', null, unsure, { by: 'third' })).toBe('taken');
    expect(await indexedDbRecovery.get('b.sacm')).toEqual(held('two', 'third'));
    expect(await indexedDbRecovery.take('b.sacm', null, held('two', 'third'), unsure)).toBe('taken');
    expect(await indexedDbRecovery.get('b.sacm')).toEqual(unsure);
    expect(await indexedDbRecovery.take('b.sacm', null, unsure, { by: null })).toBe('taken');
    expect(await indexedDbRecovery.get('b.sacm')).toEqual(held('two'));
  });

  it('say what deleting one came to, and one with no tab’s id as its keeper is offered (#1828)', async () => {
    await indexedDbRecovery.put('a.sacm', 'one', null, 7, tab('first'));
    const key = (await indexedDbRecovery.put('a.sacm', 'two', null, 8, tab('second')))!;
    expect(await indexedDbRecovery.delete('a.sacm', held('one', 'other'))).toBe('another');
    expect(await indexedDbRecovery.delete('a.sacm', held('one', 'first'))).toBe('deleted');
    expect(await indexedDbRecovery.delete('a.sacm', held('one', 'first'))).toBe('gone');
    expect(await indexedDbRecovery.deleteAside(key, held('one', 'second'))).toBe('another');
    expect(await indexedDbRecovery.deleteAside(key, held('two', 'second'))).toBe('deleted');
    expect(await indexedDbRecovery.deleteAside(key, held('two', 'second'))).toBe('gone');
    for (const by of [NaN, {}, 5]) {
      (db.stores.copies! as Map<IDBValidKey, unknown>).set('a.sacm', { name: 'a.sacm', copy: 'ok odd', by });
      const { core, restored } = fakeCore({ revision: 1, modified: false });
      const recovery = createWebRecovery(core, indexedDbRecovery, () => 5);
      expect(await recovery.found('a.sacm')).toMatchObject({ result: 'found' });
      expect(await recovery.restore()).toMatchObject({ result: 'applied' });
      expect(restored).toEqual(['ok odd']);
    }
    // Nor does a record whose text is none, read as another each time, hold the look for ever.
    (db.stores.copies! as Map<IDBValidKey, unknown>).set('a.sacm', { name: 'a.sacm', copy: NaN });
    const recovery = createWebRecovery(fakeCore({ revision: 1, modified: false }).core, indexedDbRecovery, () => 5);
    expect(await recovery.found('a.sacm')).toEqual({ result: 'unreadable', code: 'AF-RECOVER-010' });
  });

  it('are left as they were where a step fails after another was made', async () => {
    db.stores.copies!.set('a.sacm', { name: 'a.sacm', copy: 'broken' });
    db.fails.method = 'delete';
    await expect(indexedDbRecovery.setAside('a.sacm', held('broken'), 7, true)).rejects.toThrow('delete failed');
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(await indexedDbRecovery.get('a.sacm')).toEqual(held('broken'));
    expect(db.stores['set-aside']!.size).toBe(0);
  });
});

describe('the reports several tabs keep for one case, in the browser’s store (#1821)', () => {
  let db: ReturnType<typeof fakeIndexedDb>;
  beforeEach(() => {
    db = fakeIndexedDb();
    vi.stubGlobal('indexedDB', db.indexedDB);
  });
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  const kept = () => [...db.stores.reports!.values()].map((each) => each.savedAt).sort();
  const text = (savedAt: number) => `{"savedAt":${savedAt}}`;
  /** A tab, its case nothing unsaved: `open` opens the file of `digest` and answers what is offered. */
  function tab(state: Parameters<typeof fakeCore>[0] = { revision: 1, modified: false }) {
    const recovery = createWebRecovery(fakeCore(state).core, indexedDbRecovery);
    const open = async (digest: string | null, name = 'a.sacm') => {
      await recovery.giveUp();
      await recovery.found(name);
      return (await recovery.waiting(name, digest))?.savedAt ?? null;
    };
    const save = async (savedAt: number, digest: string | null = 'case-a') => {
      expect(await recovery.handOver('a.sacm', text(savedAt), savedAt, digest)).toBe(true);
      await recovery.reviewStands();
    };
    return { recovery, open, save, state };
  }

  it('are all kept, the newest offered, and the next at the next opening once it is discarded or opened', async () => {
    const [first, second, third] = [tab(), tab(), tab()];
    for (const each of [first, second, third]) expect(await each.open('case-a')).toBeNull();
    await first.save(100);
    await second.save(200);
    await third.save(300);
    expect(kept()).toEqual([100, 200, 300]);
    const again = tab();
    expect(await again.open('case-a')).toBe(300);
    await again.recovery.discarded();
    expect(await again.open('case-a', 'a (1).sacm')).toBe(200);
    await again.recovery.broughtBack();
    expect(await again.open('case-a')).toBe(100);
    await again.recovery.discarded();
    expect(await again.open('case-a')).toBeNull();
    expect(kept()).toEqual([]);
  });

  it('are all listed at one opening, the newest first, and each opened or discarded by its id alone', async () => {
    const tabs = [tab(), tab(), tab(), tab()];
    for (const each of tabs) await each.open('case-a');
    for (const [n, each] of tabs.entries()) await each.save(100 * (n + 1));
    const { recovery, open } = tab();
    await open('case-a');
    const listed = await recovery.all('a.sacm', 'case-a');
    expect(listed.map((each) => each.savedAt)).toEqual([400, 300, 200, 100]);
    const [, third, second] = listed;
    await recovery.discarded(third!.id);
    expect(kept()).toEqual([100, 200, 400]);
    expect(await recovery.report(third!.id)).toBeNull();
    expect((await recovery.report(second!.id))?.savedAt).toBe(200);
    await recovery.broughtBack(second!.id);
    // The others stay, for the next opening, and for the case as it is saved on.
    expect(kept()).toEqual([100, 400]);
    await recovery.caseSaved('a.sacm', 'case-b');
    await recovery.confirmed();
    for (const digest of ['case-a', 'case-b']) {
      const later = tab();
      await later.open(digest);
      expect((await later.recovery.all('a.sacm', digest)).map((each) => each.savedAt)).toEqual([400, 100]);
    }
  });

  it('are all kept by the name alone too, after those of the file’s own bytes', async () => {
    const [first, second, third] = [tab(), tab(), tab()];
    for (const each of [first, second, third]) await each.open(null);
    await first.save(100, null);
    await second.save(200, null);
    await third.save(50);
    const again = tab();
    for (const next of [50, 200, 100]) {
      expect(await again.open('case-a')).toBe(next);
      await again.recovery.discarded();
    }
    expect(kept()).toEqual([]);
  });

  it('a tab’s next save takes the place of its own alone, and Save Review removes its own alone', async () => {
    const [first, second] = [tab(), tab()];
    await first.open('case-a');
    await second.open('case-a');
    await first.save(100);
    await second.save(200);
    await second.save(300);
    expect(kept()).toEqual([100, 300]);
    await first.recovery.confirmed();
    expect(kept()).toEqual([300]);
  });

  it('two saves that overlap and are both refused leave the last good one, as does a tab that dies in between', async () => {
    const [first, second] = [tab(), tab()];
    await first.open('case-a');
    await second.open('case-a');
    await first.save(100);
    await first.recovery.handOver('a.sacm', text(200), 200, 'case-a');
    // Not known to be saved yet: the last good one is there beside it.
    expect(kept()).toEqual([100, 200]);
    await second.recovery.handOver('a.sacm', text(300), 300, 'case-a');
    await first.recovery.withdrawn();
    await second.recovery.withdrawn();
    expect(kept()).toEqual([100]);
    // It is the first tab's still: Save Review there removes it.
    await first.recovery.confirmed();
    expect(kept()).toEqual([]);
  });

  it('one found and not answered is not removed by a save or Save Review of the review open', async () => {
    const first = tab();
    await first.open('case-a');
    await first.save(100);
    // As where a recovery copy is restored: the report is not asked about.
    const second = tab();
    expect(await second.open('case-a')).toBe(100);
    await second.save(200);
    await second.recovery.confirmed();
    expect(kept()).toEqual([100]);
  });

  it('those not answered follow the case to its later files, and are offered for the earlier one too', async () => {
    for (const savedAt of [100, 200]) {
      const each = tab();
      await each.open('case-a', `at-${savedAt}.sacm`);
      await each.save(savedAt);
    }
    const goingOn = tab();
    expect(await goingOn.open('case-a')).toBe(200);
    await goingOn.recovery.broughtBack();
    await goingOn.recovery.caseSaved('a.sacm', 'case-b');
    await goingOn.save(300, 'case-b');
    await goingOn.recovery.caseSaved('a.sacm', 'case-c');
    for (const digest of ['case-a', 'case-b']) expect(await tab().open(digest)).toBe(100);
    const later = tab();
    expect(await later.open('case-c')).toBe(300);
    await later.recovery.discarded();
    expect(await later.open('case-c')).toBe(100);
    await later.recovery.discarded();
    expect(await later.open('case-a')).toBeNull();
    expect(kept()).toEqual([]);
  });

  /** A tab still on a version before keeps `savedAt`: by the case's name and digest, over what is there. */
  const older = (savedAt: number, key = ['a.sacm', 'case-a']) =>
    db.stores.reports!.set(JSON.stringify(key), { key, name: 'a.sacm', report: text(savedAt), savedAt, caseDigest: key[1] ?? null });

  it('one a tab of a version before keeps takes the place of no other, nor is it removed for the one it wrote over', async () => {
    const mine = tab();
    await mine.open('case-a');
    await mine.save(100);
    older(200);
    expect(kept()).toEqual([100, 200]);
    // Offered here, and written over there before the answer.
    const again = tab();
    expect(await again.open('case-a')).toBe(200);
    older(300);
    await again.recovery.discarded();
    expect(kept()).toEqual([100, 300]);
    // Made this tab's and following its case, it is out of that version's reach.
    expect(await again.open('case-a')).toBe(300);
    again.state.refuses = true;
    await again.recovery.broughtBack();
    await again.recovery.caseSaved('a.sacm', 'case-b');
    older(400, ['a.sacm', 'case-b']);
    expect(kept()).toEqual([100, 300, 400]);
    await again.recovery.confirmed();
    expect(kept()).toEqual([100, 400]);
  });

  for (const [what, saves] of [['Save Review', false], ['a Save', true]] as const) {
    it(`one kept is not removed by ${what} of another review opened in its place, and follows the case`, async () => {
      const { recovery, open, save } = tab();
      await open('case-a');
      await save(100);
      await recovery.reportOpened('{"by":"another"}');
      await recovery.caseSaved('a.sacm', 'case-b');
      if (saves) await save(200, 'case-b');
      await recovery.confirmed();
      expect(kept()).toEqual([100]);
      for (const digest of ['case-a', 'case-b']) expect(await tab().open(digest)).toBe(100);
    });
  }

  it('one offered in two openings, its reading waiting in the first, is not opened into the second', async () => {
    const first = tab();
    await first.open('case-a');
    await first.save(100);
    const { recovery, open } = tab();
    expect(await open('case-a')).toBe(100);
    vi.spyOn(indexedDbRecovery, 'reportKept').mockRejectedValueOnce(new Error('unknown'));
    const reading = recovery.report();
    expect(await open('case-a')).toBe(100);
    expect(await reading).toBeNull();
    expect((await recovery.report())?.savedAt).toBe(100);
  });

  it('one a version before wrote in the place of one that could not be deleted is offered', async () => {
    older(100);
    const { recovery, open } = tab();
    expect(await open('case-a')).toBe(100);
    db.fails.method = 'delete';
    await recovery.broughtBack();
    expect(await open('case-a')).toBeNull();
    older(200);
    expect(await open('case-a')).toBe(200);
  });

  it('two of the same text are two: each tab removes and moves its own', async () => {
    const [first, second] = [tab(), tab()];
    for (const each of [first, second]) await each.open('case-a');
    await first.save(100);
    await second.save(100);
    await second.recovery.caseSaved('a.sacm', 'case-b');
    await first.recovery.confirmed();
    expect([...db.stores.reports!.values()].map((each) => [each.savedAt, each.caseDigest])).toEqual([[100, 'case-b']]);
    await second.recovery.confirmed();
    expect(kept()).toEqual([]);
  });

  it('those that could not be read as the file opened follow it to the files saved once they can be', async () => {
    const first = tab();
    await first.open('case-a');
    await first.save(100);
    const { recovery, open, save } = tab();
    await open('other');
    const listed = vi.spyOn(indexedDbRecovery, 'reports').mockRejectedValue(new Error('unknown'));
    await expect(open('case-a')).rejects.toThrow('unknown');
    listed.mockRestore();
    await save(200);
    await recovery.caseSaved('a.sacm', 'case-b');
    await recovery.caseSaved('a.sacm', 'case-c');
    await recovery.confirmed();
    for (const digest of ['case-a', 'case-b', 'case-c']) expect(await tab().open(digest)).toBe(100);
  });

  it('those not answered are kept for the file they were of and the last fifty saved', async () => {
    const first = tab();
    await first.open('case-a');
    await first.save(100);
    const goingOn = tab();
    await goingOn.open('case-a');
    for (let file = 1; file <= 52; file += 1) await goingOn.recovery.caseSaved('a.sacm', `later-${file}`);
    expect([...db.stores.reports!.values()][0]!.also).toHaveLength(50);
    // The oldest saved again is not the next to go.
    await goingOn.recovery.caseSaved('a.sacm', 'later-3');
    await goingOn.recovery.caseSaved('a.sacm', 'later-53');
    expect(await tab().open('later-4')).toBeNull();
    expect(await tab().open('later-2')).toBeNull();
    for (const digest of ['case-a', 'later-3', 'later-52']) expect(await tab().open(digest)).toBe(100);
    // Fifty-four saves, some 4.7 s on a desktop machine with or without coverage: more than the 5 s every test has when the machine is busy.
  }, 20_000);

  it('those of a file are neither offered in nor kept for another opened before its digest is known', async () => {
    const [first, second] = [tab(), tab()];
    await first.open('case-a');
    await first.save(100);
    await second.open('case-b');
    await second.save(200, 'case-b');
    const { recovery, open } = tab();
    await open('other');
    let known: (digest: string) => void = () => undefined;
    const digest = new Promise<string>((resolve) => (known = resolve));
    const looking = recovery.waiting('a.sacm', digest);
    expect(await open('case-b')).toBe(200);
    known('case-a');
    expect(await looking).toBeNull();
    expect((await recovery.report())?.savedAt).toBe(200);
    await recovery.discarded();
    expect(kept()).toEqual([100]);
    // Nor is what the case before was saved as the later one's.
    let saved: (digest: string) => void = () => undefined;
    expect(await open('case-a')).toBe(100);
    await open('case-c');
    await first.save(300, 'case-c');
    expect(await open('case-c')).toBe(300);
    await recovery.giveUp();
    const following = recovery.caseSaved('a.sacm', new Promise<string>((resolve) => (saved = resolve)));
    expect(await open('case-c')).toBe(300);
    saved('case-d');
    await following;
    expect(await tab().open('case-d')).toBeNull();
  });

  it('one whose reading waits while another file opens is not opened into that one', async () => {
    const [first, second] = [tab(), tab()];
    await first.open('case-a');
    await first.save(100);
    await second.open('case-b');
    await second.save(200, 'case-b');
    const { recovery, open } = tab();
    expect(await open('case-a')).toBe(100);
    vi.spyOn(indexedDbRecovery, 'reportKept').mockRejectedValueOnce(new Error('unknown'));
    const reading = recovery.report();
    expect(await open('case-b')).toBe(200);
    expect(await reading).toBeNull();
    expect(kept()).toEqual([100, 200]);
  });

  it('one handed over before its digest is known, as another file opens, is not that one’s', async () => {
    const { recovery, open } = tab();
    await open('case-a');
    let known: (digest: string) => void = () => undefined;
    const handing = recovery.handOver('a.sacm', text(100), 100, new Promise<string>((resolve) => (known = resolve)));
    await open('case-b');
    known('case-a');
    expect(await handing).toBe(true);
    await recovery.reviewStands();
    await recovery.confirmed();
    expect(kept()).toEqual([100]);
    expect(await open('case-a')).toBe(100);
  });

  it('a record that is not whole hides none of the others, and is left', async () => {
    const first = tab();
    await first.open('case-a');
    await first.save(100);
    const whole = { name: 'a.sacm', report: '{}', savedAt: 900, caseDigest: 'case-a' };
    const broken = [{ ...whole, savedAt: undefined }, { ...whole, savedAt: 'now' }, { ...whole, savedAt: Infinity }, { ...whole, caseDigest: 'case-b', also: {} }, { ...whole, also: [1] }, { ...whole, caseDigest: undefined }, { ...whole, name: 7 }];
    broken.forEach((each, number) => db.stores.reports!.set(`broken-${number}`, { ...each, key: ['broken', '', String(number)] }));
    db.stores.reports!.set('broken-key', whole);
    db.stores.reports!.set('broken-date', { ...whole, key: ['a.sacm', new Date(0)] });
    const { recovery, open } = tab();
    expect(await open('case-a')).toBe(100);
    await recovery.discarded();
    expect(await open('case-a')).toBeNull();
    expect(db.stores.reports!.size).toBe(broken.length + 2);
  });

  it('a store that has kept a report has answered: that it does not later is said', async () => {
    vi.spyOn(indexedDbRecovery, 'probe').mockRejectedValue(new Error('unknown'));
    vi.spyOn(indexedDbRecovery, 'get').mockRejectedValue(new Error('unknown'));
    vi.spyOn(indexedDbRecovery, 'reports').mockRejectedValue(new Error('unknown'));
    const { open, save } = tab();
    expect(await open('case-a')).toBeNull();
    await save(100);
    await expect(open('case-a')).rejects.toThrow('unknown');
  });

  it('one kept by a version before is offered, and goes, as before', async () => {
    older(100);
    const { recovery, open } = tab();
    expect(await open('case-a')).toBe(100);
    await recovery.discarded();
    expect(kept()).toEqual([]);
  });

  it('are read once more where the store fails, and then said not to be read, neither opening nor removing one', async () => {
    const first = tab();
    await first.open('case-a');
    await first.save(100);
    const { recovery, open } = tab();
    await open('other');
    const listed = vi.spyOn(indexedDbRecovery, 'reports');
    listed.mockRejectedValueOnce(new Error('unknown'));
    expect(await open('case-a')).toBe(100);
    const read = vi.spyOn(indexedDbRecovery, 'reportKept');
    read.mockRejectedValueOnce(new Error('unknown'));
    expect((await recovery.report())?.savedAt).toBe(100);
    read.mockRejectedValue(new Error('unknown'));
    await expect(recovery.report()).rejects.toThrow('unknown');
    listed.mockRejectedValue(new Error('unknown'));
    await expect(open('case-a')).rejects.toThrow('unknown');
    listed.mockRestore();
    read.mockRestore();
    expect(kept()).toEqual([100]);
    expect(await open('case-a')).toBe(100);
  });

  it('a Discard that fails leaves it, offered at the next opening', async () => {
    const first = tab();
    await first.open('case-a');
    await first.save(100);
    expect(await first.open('case-a')).toBe(100);
    db.fails.method = 'delete';
    await expect(first.recovery.discarded()).rejects.toThrow('delete failed');
    expect(await first.open('case-a')).toBe(100);
  });
});
