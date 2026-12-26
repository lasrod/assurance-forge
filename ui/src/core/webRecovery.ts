// The browser's recovery copies (plan decisions R1 to R8). The core makes and
// reads each copy; this keeps it in this browser's IndexedDB, by the file's
// name, as recent files are kept: on this machine, never sent anywhere. A
// copy that cannot be read is set aside under another key (R7). Without
// IndexedDB (a private window, blocked site data) no copy is kept, and the
// status says so once (R8). A copy that could not be read is not known to be
// gone: nothing is written or removed in its place until it has been read
// (#1747), and then it is set aside, to be offered when the file is next
// opened, as on the desktop (I5 of the agent save plan). Beside them, the review's report handed over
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
  /** Deletes the copy of `name`; with `only`, where it is that one: another tab may have written another since it was read (#1783). */
  delete(name: string, only?: string): Promise<void>;
  /**
   * Keeps `copy` where no copy is looked for, and removes it from `name`, in
   * one step; `earlier`: another session's, which `earlier` lists, or one a
   * later version may read. Answers its key; null, nothing done, where the
   * copy of `name` is another by then (#1783).
   */
  setAside(name: string, copy: string, at: number, earlier: boolean): Promise<IDBValidKey | null>;
  /**
   * The copies of `name` set aside as an earlier session's, the newest
   * first; `unmarked`, by a version before 0.8.0, which did not say whether
   * a copy is one or could not be read.
   */
  earlier(name: string): Promise<{ key: IDBValidKey; copy: string; unmarked: boolean }[]>;
  /** Keeps the copy set aside as `key`, which `earlier` lists no more: one that cannot be read. */
  passOver(key: IDBValidKey): Promise<void>;
  deleteAside(key: IDBValidKey): Promise<void>;
  /** Puts the copy set aside as `key` back as the copy of `name`, in one step; rejects, both left, where one is there. */
  putBack(name: string, copy: string, key: IDBValidKey): Promise<void>;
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

/** AF-RECOVER-002: not a copy this version reads; a later one may, so it is offered again. */
const UNKNOWN = 'AF-RECOVER-002';

/** AF-RECOVER-010: the store did not answer whether it holds a copy of the file opened, or one set aside (#1747); the interface's word. */
const NOT_KNOWN = 'AF-RECOVER-010';

/** How long after a read of the copies that failed they are read again, in milliseconds. */
const READ_AGAIN = 100;

export function createWebRecovery(core: RecoveryCore, store: RecoveryStore, now: () => number = Date.now): WebRecovery {
  // The copy found for the file just opened, while it is to be decided on.
  // `aside`, where it is when it is one set aside by an earlier session.
  let found: { name: string; copy: string; aside?: { key: IDBValidKey; said: FoundRecovery } } | null = null;
  // The file open whose copy could not be read (#1747), or not set aside, or
  // is another tab's (#1783): one may be there, and is not the session's.
  let unread: string | null = null;
  // A copy was set aside for this session's, which the next keep says.
  let asideUnsaid = false;
  // The copies set aside that are not offered again while this file is open:
  // each one that cannot be read or was set aside in it, or all once one is
  // restored, or they could not be listed.
  let passed: Set<IDBValidKey> | 'all' = new Set();
  // The name of the file open, whose copy is the session's.
  let current: string | null = null;
  // Counts the files looked for and given up: a look that a later open or
  // close overtook must not mark its copy found for the file open now.
  let generation = 0;
  // The look for the copy of the file being opened, while it is on its way:
  // nothing is written before it is known what is there (#1783).
  let looking: Promise<unknown> | null = null;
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
  // Whether the store has ever answered: one that never does (a private
  // window, blocked site data) holds no copy worth a word at each open.
  let works = false;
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
  const probed = store.probe().then(
    () => {
      works = true;
      failing ??= false;
    },
    () => void (failing ??= true),
  );
  const passOver = (key: IDBValidKey) => {
    if (passed !== 'all') passed.add(key);
  };
  /**
   * Removes the copy of `name`, unless one that could not be read may be
   * there as it is done, or was as it was asked and the file is given up
   * since, which forgets that. A keep before it may have read that one
   * meanwhile and written the session's, which goes. `only`: that copy
   * alone. Answers whether it was removed.
   */
  const removing = (name: string, only?: string): Promise<boolean> => {
    const held = unread === name;
    const open = generation;
    return queue(async () => {
      if (unread === name || (held && open !== generation)) return false;
      await store.delete(name, only);
      return true;
    });
  };
  const remove = (name: string, only?: string) => removing(name, only).catch(() => undefined);
  /**
   * Writes the copy of `name`. Where the one there could not be read, it is
   * read again first, and set aside whole: while it cannot be, nothing is
   * written (#1747). Nor is anything once the file is given up meanwhile.
   * Answers whether it was written.
   */
  const put = (name: string, copy: string): Promise<boolean> => {
    const open = generation;
    return noting(
      queue(async () => {
        if (open !== generation) return false;
        if (unread === name) {
          for (;;) {
            const earlier = await store.get(name);
            if (open !== generation) return false;
            if (earlier === undefined) break;
            const key = await store.setAside(name, earlier, now(), true);
            if (open !== generation) return false;
            // Another is there by then, another tab's: that one (#1783).
            if (key === null) continue;
            passOver(key);
            asideUnsaid = true;
            break;
          }
          unread = null;
        }
        await store.put(name, copy);
        return true;
      }),
    );
  };
  /** What `read` gives, read once more when the store fails, as it may for a moment. */
  const twice = async <T>(read: () => Promise<T>): Promise<T> => {
    const get = async () => {
      const answer = await queue(read);
      works = true;
      return answer;
    };
    try {
      return await get();
    } catch {
      await new Promise((resolve) => setTimeout(resolve, READ_AGAIN));
      return get();
    }
  };
  /** Looks for the copy of the file `name` just opened. */
  const find = async (name: string): Promise<FoundRecovery | null> => {
    found = null;
    // The file is the session's once the look is done: a copy found by a
    // look still on its way is not given up unseen.
    current = null;
    unread = null;
    asideUnsaid = false;
    passed = new Set();
    const mine = ++generation;
    for (;;) {
      let copy: string | undefined;
      try {
        copy = await twice(() => store.get(name));
      } catch {
        // Not known to be gone: its place is held (#1747).
        await probed;
        if (mine !== generation) return null;
        current = name;
        unread = name;
        return works ? { result: 'unreadable', code: NOT_KNOWN } : null;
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
      let key: IDBValidKey | null;
      try {
        key = await queue(() => store.setAside(name, kept, now(), said.code === UNKNOWN));
      } catch {
        // Not set aside, and so not said to be: it stays where it is, its
        // place held as one that could not be read is. The next keep tries
        // again, and says so when it cannot (R7, R8; #1783).
        if (mine !== generation) return null;
        unread = name;
        return { result: 'unreadable', code: NOT_KNOWN };
      }
      if (mine !== generation) return key === null ? null : said;
      if (key !== null) {
        passOver(key);
        return said;
      }
      // Another is there by then, another tab's: that one is looked at.
    }
  };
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
      const look = find(name);
      looking = look;
      try {
        return await look;
      } finally {
        if (looking === look) looking = null;
      }
    },
    restore: async (): Promise<EditResult> => {
      if (!found) return { result: 'refused', code: 'AF-RECOVER-001' };
      const { name, copy, aside } = found;
      const result = JSON.parse(core.restore(encode(copy))) as EditResult;
      if (result.result === 'unchanged') {
        // The copy holds what the file holds: nothing to keep it for.
        found = null;
        await (aside ? queue(() => store.deleteAside(aside.key)).catch(() => undefined) : remove(name, copy));
      } else if (result.result !== 'refused') {
        // The copy is the session's now, its findings too ('reviewed'): the
        // next one is written over it. No other is offered over it until
        // the file is opened again, as on the desktop.
        found = null;
        passed = 'all';
        // One that cannot be put back stays aside, offered again then, and
        // the one there, another tab's, is not the session's (#1783).
        const open = generation;
        if (aside) {
          await queue(() => store.putBack(name, copy, aside.key)).catch(() => {
            if (open === generation) unread = name;
          });
        }
      }
      return result;
    },
    discard: async () => {
      if (!found) return;
      const { name, copy, aside } = found;
      found = null;
      try {
        await (aside ? queue(() => store.deleteAside(aside.key)) : removing(name, copy));
      } catch (error) {
        // There still: said, and offered again when the file is next opened (#1783).
        if (aside) passOver(aside.key);
        throw error;
      }
    },
    next: async () => {
      if (found) return found.aside?.said ?? null;
      if (placeless || current === null || unread !== null || passed === 'all') return null;
      const name = current;
      const mine = generation;
      let copies: Awaited<ReturnType<RecoveryStore['earlier']>>;
      try {
        copies = await twice(() => store.earlier(name));
      } catch {
        if (mine !== generation || found) return null;
        // They stay where they are, offered when the file is next opened:
        // said once, and not of a store that has never answered (#1747).
        passed = 'all';
        return works ? { result: 'unreadable', code: NOT_KNOWN } : null;
      }
      if (mine !== generation || found) return null;
      const not = passed;
      for (const next of copies) {
        if (not.has(next.key)) continue;
        const said = JSON.parse(core.readRecovery(encode(next.copy))) as FoundRecovery;
        if (said.result === 'found') {
          found = { name, copy: next.copy, aside: { key: next.key, said } };
          return said;
        }
        // Said now, and kept (R7): not at the next open, unless a later
        // version may read it.
        not.add(next.key);
        if (said.code !== UNKNOWN) await queue(() => store.passOver(next.key)).catch(() => undefined);
        if (mine !== generation) return null;
        // One a version before 0.8.0 set aside was said then (#1783).
        if (!next.unmarked) return said;
      }
      return null;
    },
    keep: async (name, revision): Promise<KeepResult> => {
      if (looking) {
        await looking.catch(() => undefined);
        // Another file was opened by then.
        if (current !== name) return { result: 'skipped' };
      }
      if (found || placeless) return { result: 'skipped' };
      const answer = JSON.parse(core.recoveryCopy(name, now())) as RecoveryCopy;
      if (answer.result === 'refused') return answer;
      if (answer.revision !== revision) return { result: 'skipped' };
      current = name;
      try {
        if (answer.result === 'remove') {
          return { result: (await removing(name)) ? 'removed' : 'skipped' };
        }
        const { copy } = answer;
        if (!(await put(name, copy))) return { result: 'skipped' };
        const setAside = asideUnsaid;
        asideUnsaid = false;
        return { result: setAside ? 'setAside' : 'kept' };
      } catch {
        return { result: 'refused', code: NOT_WRITTEN };
      }
    },
    giveUp: async () => {
      generation += 1;
      placeless = false;
      const name = current;
      const undecided = found !== null || (unread !== null && unread === name);
      found = null;
      unread = null;
      asideUnsaid = false;
      current = null;
      ours = null;
      if (name !== null && !undecided) await remove(name);
    },
    // The browser saves under the name the file has, so the session's copy
    // is the one under that name.
    saved: async (name, reviewAnswered = false) => {
      if (looking) {
        await looking.catch(() => undefined);
        // Another file was opened by then, and the core would answer of it.
        if (current !== name) return;
      }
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
        if (answer.result === 'remove') await remove(kept.of);
        else if (!(await put(kept.of, answer.copy))) return;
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

/** Visits what `store` holds one after another, so that no more than one is in memory for it (#1783). */
function eachOf<T>(store: IDBObjectStore, visit: (key: IDBValidKey, value: T) => void): Promise<void> {
  return new Promise((resolve, reject) => {
    const made = store.openCursor();
    made.onsuccess = () => {
      const at = made.result;
      if (!at) {
        resolve();
        return;
      }
      visit(at.primaryKey, at.value as T);
      at.continue();
    };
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
    // What `work` throws says it first.
    done.catch(() => undefined);
    let result: T;
    try {
      result = await work(...names.map((each) => transaction.objectStore(each)));
    } catch (error) {
      // What it wrote before goes too (#1783).
      try {
        transaction.abort();
      } catch {
        // Aborted already, by the request that failed.
      }
      throw error;
    }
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

/** A copy set aside: one that cannot be read, or an `earlier` session's or a later version's (absent in those of builds before). */
interface SetAside extends Kept {
  setAsideAt: number;
  earlier?: boolean;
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
  delete: (name, only) =>
    stores('readwrite', async (copies) => {
      if (only !== undefined && (await request(copies.get(name) as IDBRequest<Kept | undefined>))?.copy !== only) return;
      await request(copies.delete(name));
    }),
  setAside: (name, copy, at, earlier) =>
    stores('readwrite', async (copies, aside) => {
      if ((await request(copies.get(name) as IDBRequest<Kept | undefined>))?.copy !== copy) return null;
      const key = await request(aside.add({ name, copy, setAsideAt: at, earlier } satisfies SetAside));
      await request(copies.delete(name));
      return key;
    }),
  earlier: (name) =>
    stores('readonly', async (_copies, aside) => {
      const found: { at: number; key: IDBValidKey; copy: string; unmarked: boolean }[] = [];
      await eachOf<SetAside>(aside, (key, each) => {
        if (each.name === name && each.earlier !== false) found.push({ at: each.setAsideAt, key, copy: each.copy, unmarked: each.earlier === undefined });
      });
      return found.sort((a, b) => b.at - a.at).map(({ key, copy, unmarked }) => ({ key, copy, unmarked }));
    }),
  passOver: (key) =>
    stores('readwrite', async (_copies, aside) => {
      const kept = await request(aside.get(key) as IDBRequest<SetAside | undefined>);
      if (kept) await request(aside.put({ ...kept, earlier: false } satisfies SetAside, key));
    }),
  deleteAside: (key) =>
    stores('readwrite', async (_copies, aside) => {
      await request(aside.delete(key));
    }),
  putBack: (name, copy, key) =>
    stores('readwrite', async (copies, aside) => {
      // Refused where one is there, and then nothing is deleted.
      await request(copies.add({ name, copy } satisfies Kept));
      await request(aside.delete(key));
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
