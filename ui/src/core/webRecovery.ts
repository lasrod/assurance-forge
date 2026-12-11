// The browser's recovery copies (plan decisions R1 to R8). The core makes and
// reads each copy; this keeps it in this browser's IndexedDB, by the file's
// name, as recent files are kept: on this machine, never sent anywhere. A
// copy that cannot be read is set aside under another key (R7). Without
// IndexedDB (a private window, blocked site data) no copy is kept, and the
// status says so once (R8).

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
}

/** The recovery the page uses, and what the browser core tells it of opens, closes and saves. */
export interface WebRecovery extends Recovery {
  /** The open file is given up by the user's choice (Close, opening another): its copy goes, unless it is one found and not yet decided on. */
  giveUp(): Promise<void>;
  /**
   * The case or its review is saved as `name`: its copy goes (R3), unless
   * the core still keeps one, the review's changes not being saved (RR8),
   * which is written now; or the report handed over with the case's Save
   * is not confirmed (`handOver`), whose copy is put back.
   */
  saved(name: string): Promise<void>;
  /**
   * The review's report, saved at `savedAt`, is about to be handed over as
   * the second download of the case's Save (SG5 of the agent save plan),
   * which Chromium may block unseen: a copy of the case and its review as
   * they are now is kept, and put back in place of removing it, until
   * `confirmed` (decided by the user on 11 December 2026).
   */
  handOver(name: string, savedAt: number): Promise<void>;
  /** When the report handed over by `handOver` was saved; null when none waits. */
  handedOverAt(): number | null;
  /** The review is saved beyond doubt: by Save Review, or opened from the report handed over. Its copy goes as R3 says. */
  confirmed(): void;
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
  // The copy kept when the review's report was handed over with the case's
  // Save (SG5), until the review is saved beyond doubt.
  let handedOver: { name: string; copy: string; savedAt: number } | null = null;
  // Writes run one after another, in the order asked.
  let writing: Promise<unknown> = Promise.resolve();
  const queue = <T>(work: () => Promise<T>): Promise<T> => {
    const next = writing.then(work, work);
    writing = next.catch(() => undefined);
    return next;
  };
  const encode = (text: string) => new TextEncoder().encode(text);
  const remove = (name: string) => queue(() => store.delete(name)).catch(() => undefined);
  const put = (name: string, copy: string) => queue(() => store.put(name, copy));
  // A copy the core no longer keeps goes, but the one kept for a report
  // handed over and not confirmed, which is put back.
  const settle = (name: string) => {
    const kept = handedOver?.name === name ? handedOver.copy : null;
    return kept !== null ? put(name, kept) : queue(() => store.delete(name));
  };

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
          if (handedOver?.name === name) {
            await settle(name);
            return { result: 'kept' };
          }
          await queue(() => store.delete(name));
          return { result: 'removed' };
        }
        const { copy } = answer;
        await queue(() => store.put(name, copy));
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
      // A report handed over and not confirmed: its copy is put back over
      // any later one, whose changes the user gave up.
      if (name !== null && !undecided) await settle(name).catch(() => undefined);
      handedOver = null;
    },
    // The browser saves under the name the file has, so the session's copy
    // is the one under that name.
    saved: async (name) => {
      if (found || placeless) return;
      current = name;
      const answer = JSON.parse(core.recoveryCopy(name, now())) as RecoveryCopy;
      if (answer.result === 'refused') return;
      const kept = answer.result === 'keep' ? answer.copy : null;
      await (kept !== null ? put(name, kept) : settle(name)).catch(() => undefined);
    },
    handOver: async (name, savedAt) => {
      if (found || placeless) return;
      // Asked before the review is marked saved: the core's copy holds it.
      const answer = JSON.parse(core.recoveryCopy(name, now())) as RecoveryCopy;
      if (answer.result !== 'keep') return;
      current = name;
      handedOver = { name, copy: answer.copy, savedAt };
      await put(name, answer.copy).catch(() => undefined);
    },
    handedOverAt: () => handedOver?.savedAt ?? null,
    confirmed: () => {
      handedOver = null;
    },
    unplaced: () => {
      placeless = true;
    },
  };
}

const DATABASE = 'assurance-forge-recovery';
const COPIES = 'copies';
const ASIDE = 'set-aside';
const VERSION = 1;

function request<T>(made: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    made.onsuccess = () => resolve(made.result);
    made.onerror = () => reject(made.error ?? new Error('indexeddb'));
  });
}

function database(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const opening = indexedDB.open(DATABASE, VERSION);
    opening.onupgradeneeded = () => {
      const db = opening.result;
      if (!db.objectStoreNames.contains(COPIES)) db.createObjectStore(COPIES, { keyPath: 'name' });
      if (!db.objectStoreNames.contains(ASIDE)) db.createObjectStore(ASIDE, { autoIncrement: true });
    };
    opening.onsuccess = () => resolve(opening.result);
    opening.onerror = () => reject(opening.error ?? new Error('indexeddb'));
    opening.onblocked = () => reject(new Error('indexeddb-blocked'));
  });
}

async function stores<T>(mode: IDBTransactionMode, work: (copies: IDBObjectStore, aside: IDBObjectStore) => Promise<T>): Promise<T> {
  const db = await database();
  try {
    const transaction = db.transaction([COPIES, ASIDE], mode);
    const done = new Promise<void>((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onerror = () => reject(transaction.error ?? new Error('indexeddb'));
      transaction.onabort = () => reject(transaction.error ?? new Error('indexeddb-abort'));
    });
    const result = await work(transaction.objectStore(COPIES), transaction.objectStore(ASIDE));
    // A write is kept once its transaction has committed.
    await done;
    return result;
  } finally {
    db.close();
  }
}

interface Kept {
  name: string;
  copy: string;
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
};
