// The browser's recovery copies (plan decisions R1 to R8). The core makes and
// reads each copy; this keeps it in this browser's IndexedDB, by the file's
// name, as recent files are kept: on this machine, never sent anywhere. A
// copy that cannot be read is set aside under another key (R7). Without
// IndexedDB (a private window, blocked site data) no copy is kept, and the
// status says so once (R8). Beside them, the review's report handed over
// as the second download of the case's Save (SG5 of the agent save plan),
// kept until the review is saved beyond doubt.

import type { EditResult, FoundRecovery, KeepResult, RecoveryCopy, Recovery } from './Core';

/** What the core is asked: af-wasm's methods, answering the contract's JSON. */
export interface RecoveryCore {
  recoveryCopy(name: string, writtenAt: number): string;
  readRecovery(copy: Uint8Array): string;
  restore(copy: Uint8Array): string;
}

/** Where the copies are kept: IndexedDB in the page, a map in the tests. */
export interface RecoveryStore {
  get(name: string): Promise<string | undefined>;
  put(name: string, copy: string): Promise<void>;
  delete(name: string): Promise<void>;
  /** Keeps `copy` where no copy is looked for, and removes it from `name`. */
  setAside(name: string, copy: string, at: number): Promise<void>;
  /** Opens the store once, writing nothing: rejects where this browser keeps nothing (a private window, blocked site data). */
  probe(): Promise<void>;
  /**
   * The report handed over with the Save of the case `name` whose file has
   * the digest `caseDigest`, if one is kept. Reports are kept by both, so
   * two cases of one name keep two; one with no digest by the name alone.
   */
  getReport(name: string, caseDigest: string | null): Promise<HandedReport | undefined>;
  /**
   * A report kept for the case file of digest `caseDigest` under any name,
   * with the name it was kept under: a browser renames a repeated download
   * (`case (1).sacm.xmi`), and the same bytes are the same case.
   */
  reportFor(caseDigest: string): Promise<{ name: string; report: HandedReport } | undefined>;
  /** Keeps `report` for the case `name` of its `caseDigest`, in place of one kept for that file. */
  putReport(name: string, report: HandedReport): Promise<void>;
  deleteReport(name: string, caseDigest: string | null): Promise<void>;
}

/**
 * A review's report as the case's Save handed it over: its text, the
 * `savedAt` it holds, and the SHA-256 digest of the case's file that Save
 * handed over with it (or saved after it in the same session), which is
 * the case it is offered for; null where the browser gave none, offered
 * for a file of the case's name.
 */
export interface HandedReport {
  report: string;
  savedAt: number;
  caseDigest: string | null;
}

/** The recovery the page uses, and what the browser core tells it of opens, closes and saves. */
export interface WebRecovery extends Recovery {
  /** The open file is given up by the user's choice (Close, opening another): its copy goes, unless it is one found and not yet decided on. */
  giveUp(): Promise<void>;
  /**
   * The case or its review is saved as `name`: its copy goes (R3), unless
   * the core still keeps one, the review's changes not being saved (RR8),
   * which is written now. A copy the core refuses is no copy: the save
   * stands, and the old one goes. A core that fails making it leaves the
   * old one, as a crash does (#1154). `reviewAnswered`: the case alone,
   * saved from the closing question, where the review was saved or given
   * up: no copy keeps it.
   */
  saved(name: string, reviewAnswered?: boolean): Promise<void>;
  /**
   * The review's report, holding `savedAt`, was handed over as the second
   * download of the case `name`'s Save (SG5 of the agent save plan), which
   * Chromium may block unseen: the report is kept, the review alone, until
   * the review is saved beyond doubt (decided by the user on 11 December
   * 2026), for the case whose file has the digest `caseDigest` (null: any
   * file of that name). Not for a new case, which keeps nothing (NC3).
   * Whether it is kept: only then may the review be marked saved (I1).
   */
  handOver(name: string, report: string, savedAt: number, caseDigest: string | null): Promise<boolean>;
  /**
   * The report kept for the file `name` just opened, when its bytes have
   * the digest `caseDigest` of the case it was kept for; null otherwise,
   * and one kept for another file of that name stays kept.
   */
  waiting(name: string, caseDigest: string | null): Promise<HandedReport | null>;
  /** The report kept for the case open; null when none is. */
  report(): Promise<HandedReport | null>;
  /**
   * Whether the case's Save can keep the review here: not for a new case,
   * which keeps nothing (NC3), nor while this browser keeps nothing (the
   * last write to its store failed: a private window, blocked site data).
   */
  keepsReports(): boolean;
  /** The case open is saved as `name`, as the file of digest `caseDigest`: a report kept for it follows it. */
  caseSaved(name: string, caseDigest: string | null): Promise<void>;
  /** The review is saved by Save Review: the report kept for the case open goes. */
  confirmed(): Promise<void>;
  /** The report just handed over is not the review's (it changed meanwhile, and its save was refused): it goes. */
  withdrawn(): Promise<void>;
  /**
   * The review was brought back from the report kept: a copy of it is
   * written now, and then the report goes; while no copy could be written
   * it stays, to be offered again.
   */
  broughtBack(): Promise<void>;
  /** A report holding `savedAt` was opened by Open Review…: the one kept for the file open goes, if it is that one. */
  reportOpened(savedAt: number | null): Promise<void>;
  /**
   * What opens next is a new case (NC3), after `giveUp`: none is looked for
   * and none is kept until another file opens. Every new case has one name
   * and one content, so a copy under that name could be another tab's, or
   * one a crash left, and would be offered, discarded or written over as
   * this case's. The desktop keeps none for a case with no path either.
   */
  unplaced(): void;
}

const NOT_WRITTEN = 'AF-RECOVER-004';

export function createWebRecovery(core: RecoveryCore, store: RecoveryStore, now: () => number = Date.now): WebRecovery {
  // The copy found for the file just opened, while it is to be decided on.
  let found: { name: string; copy: string } | null = null;
  // The name of the file open, whose copy is the session's.
  let current: string | null = null;
  // Counts the files looked for and given up: a look that a later open or
  // close overtook must not mark its copy found for the file open now.
  let generation = 0;
  // A new case is open (NC3): no copy is looked for or kept.
  let placeless = false;
  // The report kept that is the case open's, by the case's name and its
  // file's digest: handed over by its Save in this session, or found for
  // its file's bytes.
  // `name` and `caseDigest` are its key; `of`, the name of the case open
  // it is for, which may be another (a download renamed).
  let ours: { name: string; caseDigest: string | null; of: string } | null = null;
  // The report kept for the case open, if it is its.
  const mine = () => (ours !== null && ours.of === current ? ours : null);
  // The store's last answer: null until it has opened once (probed at
  // start), true when the last write failed: nothing is kept here then.
  let failing: boolean | null = null;
  const noting = async <T>(work: Promise<T>): Promise<T> => {
    try {
      const done = await work;
      failing = false;
      return done;
    } catch (error) {
      failing = true;
      throw error;
    }
  };
  // Writes run one after another, in the order asked.
  let writing: Promise<unknown> = Promise.resolve();
  const queue = <T>(work: () => Promise<T>): Promise<T> => {
    const next = writing.then(work, work);
    writing = next.catch(() => undefined);
    return next;
  };
  const encode = (text: string) => new TextEncoder().encode(text);
  // Whether this browser keeps anything is not known until the store opens;
  // a write's answer, earlier or later, is the newer word.
  void store.probe().then(
    () => void (failing ??= false),
    () => void (failing ??= true),
  );
  const remove = (name: string) => queue(() => store.delete(name)).catch(() => undefined);
  const put = (name: string, copy: string) => noting(queue(() => store.put(name, copy)));
  const getReport = async (name: string, caseDigest: string | null): Promise<HandedReport | null> => {
    try {
      return (await queue(() => store.getReport(name, caseDigest))) ?? null;
    } catch {
      return null;
    }
  };
  const dropReport = (kept: { name: string; caseDigest: string | null } | null) =>
    kept === null ? Promise.resolve() : queue(() => store.deleteReport(kept.name, kept.caseDigest)).catch(() => undefined);

  return {
    found: async (name) => {
      if (placeless) return null;
      found = null;
      // The file is the session's once the look is done: a copy found by a
      // look still on its way is not given up unseen.
      current = null;
      const mine = ++generation;
      let copy: string | undefined;
      try {
        copy = await queue(() => store.get(name));
      } catch {
        copy = undefined;
      }
      if (mine !== generation) return null;
      current = name;
      if (copy === undefined) return null;
      const said = JSON.parse(core.readRecovery(encode(copy))) as FoundRecovery;
      if (said.result === 'found') {
        found = { name, copy };
        return said;
      }
      const kept = copy;
      try {
        await queue(() => store.setAside(name, kept, now()));
      } catch {
        // Not set aside: it stays where it is, held as found, so nothing is
        // written over it or removes it; it cannot be restored (R7).
        if (mine === generation) found = { name, copy: kept };
      }
      return said;
    },
    restore: async (): Promise<EditResult> => {
      if (!found) return { result: 'refused', code: 'AF-RECOVER-001' };
      const { name, copy } = found;
      const result = JSON.parse(core.restore(encode(copy))) as EditResult;
      if (result.result === 'unchanged') {
        // The copy holds what the file holds: nothing to keep it for.
        found = null;
        await remove(name);
      } else if (result.result !== 'refused') {
        // The copy is the session's now, its findings too ('reviewed'): the
        // next one is written over it.
        found = null;
      }
      return result;
    },
    discard: async () => {
      if (!found) return;
      const { name } = found;
      found = null;
      await remove(name);
    },
    keep: async (name, revision): Promise<KeepResult> => {
      if (found || placeless) return { result: 'skipped' };
      const answer = JSON.parse(core.recoveryCopy(name, now())) as RecoveryCopy;
      if (answer.result === 'refused') return answer;
      if (answer.revision !== revision) return { result: 'skipped' };
      current = name;
      try {
        if (answer.result === 'remove') {
          await queue(() => store.delete(name));
          return { result: 'removed' };
        }
        const { copy } = answer;
        await put(name, copy);
        return { result: 'kept' };
      } catch {
        return { result: 'refused', code: NOT_WRITTEN };
      }
    },
    giveUp: async () => {
      generation += 1;
      placeless = false;
      const name = current;
      const undecided = found !== null;
      found = null;
      current = null;
      ours = null;
      if (name !== null && !undecided) await remove(name);
    },
    // The browser saves under the name the file has, so the session's copy
    // is the one under that name.
    saved: async (name, reviewAnswered = false) => {
      if (found || placeless) return;
      let kept: string | null = null;
      if (!reviewAnswered) {
        // A core that fails here, a trap above all, may be half changed:
        // the copy kept before stays, as a crash leaves it, and the call
        // fails though the case was marked saved (#1154).
        const answer = JSON.parse(core.recoveryCopy(name, now())) as RecoveryCopy;
        if (answer.result === 'keep') kept = answer.copy;
      }
      current = name;
      if (kept !== null) {
        try {
          await put(name, kept);
          return;
        } catch {
          // Not written: the copy from before the save holds an older
          // case, and goes, as for a refusal (I3).
        }
      }
      await remove(name);
    },
    handOver: async (name, report, savedAt, caseDigest) => {
      if (placeless) return false;
      try {
        await noting(queue(() => store.putReport(name, { report, savedAt, caseDigest })));
      } catch {
        return false;
      }
      // It is the case's report now: one kept for it under another key (by
      // the name alone) is older.
      const was = mine();
      ours = { name, caseDigest, of: name };
      if (was !== null && (was.name !== name || was.caseDigest !== caseDigest)) await dropReport(was);
      return true;
    },
    waiting: async (name, caseDigest) => {
      if (placeless) return null;
      // A look that a later open or close overtook finds nothing for the file open now.
      const looked = generation;
      // The one kept for this file's bytes, under this name or another (a
      // download renamed), else one kept by the name alone.
      let key = { name, caseDigest };
      let kept = caseDigest === null ? null : await getReport(name, caseDigest);
      if (kept === null && caseDigest !== null) {
        const elsewhere = await queue(() => store.reportFor(caseDigest)).catch(() => undefined);
        if (elsewhere) {
          key = { name: elsewhere.name, caseDigest };
          kept = elsewhere.report;
        }
      }
      if (kept === null) {
        key = { name, caseDigest: null };
        kept = await getReport(name, null);
      }
      if (looked !== generation || kept === null) return null;
      ours = { ...key, of: name };
      return kept;
    },
    report: async () => {
      const kept = mine();
      return kept === null ? null : getReport(kept.name, kept.caseDigest);
    },
    caseSaved: async (name, caseDigest) => {
      const was = mine();
      if (was === null || (was.name === name && was.caseDigest === caseDigest)) return;
      const kept = await getReport(was.name, was.caseDigest);
      if (kept === null) return;
      // Kept for the file saved now, and then no longer for the one before.
      try {
        await noting(queue(() => store.putReport(name, { ...kept, caseDigest })));
      } catch {
        return;
      }
      ours = { name, caseDigest, of: name };
      await dropReport(was);
    },
    confirmed: async () => {
      await dropReport(mine());
      ours = null;
    },
    withdrawn: async () => {
      await dropReport(mine());
      ours = null;
    },
    broughtBack: async () => {
      const kept = mine();
      if (kept === null || found || placeless) return;
      // The copy is the case open's, under its name. A core that fails
      // here writes and removes nothing, as `saved` (#1154).
      const answer = JSON.parse(core.recoveryCopy(kept.of, now())) as RecoveryCopy;
      // Nothing unsaved (an emptied review over one saved empty): nothing
      // to keep, and the report goes. A copy refused keeps it.
      if (answer.result === 'refused') return;
      try {
        if (answer.result === 'keep') await put(kept.of, answer.copy);
        else await remove(kept.of);
      } catch {
        return;
      }
      await dropReport(kept);
    },
    keepsReports: () => !placeless && failing === false,
    reportOpened: async (savedAt) => {
      const kept = mine();
      if (kept === null || savedAt === null) return;
      // That report opened from where the browser put it was downloaded.
      if ((await getReport(kept.name, kept.caseDigest))?.savedAt === savedAt) await dropReport(kept);
    },
    unplaced: () => {
      placeless = true;
    },
  };
}

const DATABASE = 'assurance-forge-recovery';
const COPIES = 'copies';
const ASIDE = 'set-aside';
// The reports kept have a database of their own: adding a store to the
// copies' would raise its version, and a tab still on an earlier build,
// which opens it at version 1, could keep no copy (VersionError).
const REPORTS_DATABASE = 'assurance-forge-reports';
const REPORTS = 'reports';

function request<T>(made: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    made.onsuccess = () => resolve(made.result);
    made.onerror = () => reject(made.error ?? new Error('indexeddb'));
  });
}

/**
 * Opens `name` at the version it has (1 when it is made), with `names`
 * made when it is made: no build raises a version another build opens.
 */
function database(name: string, names: { store: string; keyPath?: string }[]): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const opening = indexedDB.open(name);
    opening.onupgradeneeded = () => {
      const db = opening.result;
      for (const { store, keyPath } of names) {
        if (!db.objectStoreNames.contains(store)) db.createObjectStore(store, keyPath ? { keyPath } : { autoIncrement: true });
      }
    };
    opening.onsuccess = () => resolve(opening.result);
    opening.onerror = () => reject(opening.error ?? new Error('indexeddb'));
    opening.onblocked = () => reject(new Error('indexeddb-blocked'));
  });
}

async function within<T>(
  db: Promise<IDBDatabase>,
  names: string[],
  mode: IDBTransactionMode,
  work: (...stores: IDBObjectStore[]) => Promise<T>,
): Promise<T> {
  const opened = await db;
  try {
    const transaction = opened.transaction(names, mode);
    const done = new Promise<void>((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onerror = () => reject(transaction.error ?? new Error('indexeddb'));
      transaction.onabort = () => reject(transaction.error ?? new Error('indexeddb-abort'));
    });
    const result = await work(...names.map((each) => transaction.objectStore(each)));
    // A write is kept once its transaction has committed.
    await done;
    return result;
  } finally {
    opened.close();
  }
}

const copiesDb = () =>
  database(DATABASE, [
    { store: COPIES, keyPath: 'name' },
    { store: ASIDE },
  ]);
const stores = <T>(mode: IDBTransactionMode, work: (copies: IDBObjectStore, aside: IDBObjectStore) => Promise<T>): Promise<T> =>
  within(copiesDb(), [COPIES, ASIDE], mode, (copies, aside) => work(copies, aside));
const reportsDb = () => database(REPORTS_DATABASE, [{ store: REPORTS, keyPath: 'key' }]);
const reportStore = <T>(mode: IDBTransactionMode, work: (reports: IDBObjectStore) => Promise<T>): Promise<T> =>
  within(reportsDb(), [REPORTS], mode, (reports) => work(reports));

/** The key a report is kept by: its case's name and file digest, or the name alone. */
const reportKey = (name: string, caseDigest: string | null): IDBValidKey => (caseDigest === null ? [name] : [name, caseDigest]);

interface Kept {
  name: string;
  copy: string;
}

interface KeptReport extends HandedReport {
  key: IDBValidKey;
  name: string;
}

/** The copies in this browser's IndexedDB, in a database of their own. */
export const indexedDbRecovery: RecoveryStore = {
  get: (name) => stores('readonly', async (copies) => (await request(copies.get(name) as IDBRequest<Kept | undefined>))?.copy),
  put: (name, copy) =>
    stores('readwrite', async (copies) => {
      await request(copies.put({ name, copy } satisfies Kept));
    }),
  delete: (name) =>
    stores('readwrite', async (copies) => {
      await request(copies.delete(name));
    }),
  setAside: (name, copy, at) =>
    stores('readwrite', async (copies, aside) => {
      await request(aside.add({ name, copy, setAsideAt: at }));
      await request(copies.delete(name));
    }),
  probe: async () => {
    // Both opened, and each that opened closed, whichever failed.
    const opened = await Promise.allSettled([copiesDb(), reportsDb()]);
    for (const each of opened) if (each.status === 'fulfilled') each.value.close();
    const failed = opened.find((each) => each.status === 'rejected');
    if (failed) throw failed.reason;
  },
  getReport: (name, caseDigest) =>
    reportStore('readonly', async (reports) => {
      const kept = await request(reports.get(reportKey(name, caseDigest)) as IDBRequest<KeptReport | undefined>);
      return kept ? { report: kept.report, savedAt: kept.savedAt, caseDigest: kept.caseDigest } : undefined;
    }),
  reportFor: (caseDigest) =>
    reportStore('readonly', async (reports) => {
      const all = await request(reports.getAll() as IDBRequest<KeptReport[]>);
      const kept = all.find((each) => each.caseDigest === caseDigest);
      return kept ? { name: kept.name, report: { report: kept.report, savedAt: kept.savedAt, caseDigest: kept.caseDigest } } : undefined;
    }),
  putReport: (name, { report, savedAt, caseDigest }) =>
    reportStore('readwrite', async (reports) => {
      await request(reports.put({ key: reportKey(name, caseDigest), name, report, savedAt, caseDigest } satisfies KeptReport));
    }),
  deleteReport: (name, caseDigest) =>
    reportStore('readwrite', async (reports) => {
      await request(reports.delete(reportKey(name, caseDigest)));
    }),
};
