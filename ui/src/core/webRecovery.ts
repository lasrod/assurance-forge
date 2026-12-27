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

import type { EditResult, FoundRecovery, KeepResult, KeptReview, RecoveryCopy, Recovery } from './Core';
import { newId, type Tabs } from './tabLock';

/** What the core is asked: af-wasm's methods, answering the contract's JSON. */
export interface RecoveryCore {
  recoveryCopy(name: string, writtenAt: number): string;
  readRecovery(copy: Uint8Array): string;
  restore(copy: Uint8Array): string;
}

/**
 * A copy as it was read: its text, and the tab that keeps it (null: not said,
 * as versions before 0.9.0 leave it); `unsure` where that tab could not tell
 * whether its lock was held as it wrote it: that the lock is not held then
 * does not say that the tab is gone (#1828).
 */
export interface Held {
  copy: string;
  by: string | null;
  /** Left out where it is not asked, as of a tab's own copy. */
  unsure?: boolean;
}

/** What is there by then of a copy read before: it still, none, or another, or it with another keeper. */
export type There = 'still' | 'gone' | 'another';

/** What deleting a copy came to: `another` is there by then, and stays. */
export type Removal = 'deleted' | 'gone' | 'another';

/** The tab that writes a copy, and whether its lock is known to be held. */
export interface Keeper {
  id: string;
  held: boolean;
}

/** A session's copy in the store: its text, and its key where it is kept beside another's of its name (null: under the name). */
export interface OwnCopy {
  copy: string;
  key: IDBValidKey | null;
}

/** Where the copies are kept: IndexedDB in the page, a map in the tests. */
export interface RecoveryStore {
  get(name: string): Promise<Held | undefined>;
  /**
   * Writes `copy` as the copy of `name` of the session in the tab `by` at the
   * time `at`, in one step with what it finds there: over `own`, the
   * session's before, where that is as it was and that tab's, else under the name where nothing is, else beside
   * the one there, another's, which is left as it is and which `earlier`
   * then lists `copy` with (#1828). Answers its key, null under the name.
   */
  put(name: string, copy: string, own: OwnCopy | null, at: number, by: Keeper): Promise<IDBValidKey | null>;
  /**
   * Makes the copy of `name`, or the one set aside as `key`, that of the tab `to` names,
   * in one step and only where it is `only` still, so that no two tabs take
   * one (#1828): `another` where it is another by then, `gone` where none is
   * there.
   */
  take(name: string, key: IDBValidKey | null, only: Held, to: Omit<Held, 'copy'>): Promise<'taken' | 'another' | 'gone'>;
  /** Whether the copy of `name`, or the one set aside as `key`, is `only` still. */
  still(name: string, key: IDBValidKey | null, only: Held): Promise<There>;
  /** Deletes the copy of `name` where it is `only`: another tab may have written another (#1783). */
  delete(name: string, only: Held): Promise<Removal>;
  /**
   * Keeps the copy `only` where no copy is looked for, and removes it from
   * `name`, in one step; `earlier`: another session's, which `earlier` lists, or one a
   * later version may read. Answers its key; null, nothing done, where the
   * copy of `name` is another by then (#1783).
   */
  setAside(name: string, only: Held, at: number, earlier: boolean): Promise<IDBValidKey | null>;
  /**
   * The copies of `name` set aside as an earlier session's or kept beside another, the newest
   * first; `unmarked`, by a version before 0.8.0, which did not say whether
   * a copy is one or could not be read.
   */
  earlier(name: string): Promise<({ key: IDBValidKey; unmarked: boolean } & Held)[]>;
  /** Keeps the copy set aside as `key`, which `earlier` lists no more, where it is `only` still, one that cannot be read: the tab that wrote it may have gone on (#1828). */
  passOver(key: IDBValidKey, only: string): Promise<void>;
  /** Deletes the one set aside as `key` where it is `only` still: the tab that wrote it may have gone on (#1828). */
  deleteAside(key: IDBValidKey, only: Held): Promise<Removal>;
  /** Opens the store once, writing nothing: rejects where this browser keeps nothing (a private window, blocked site data). */
  probe(): Promise<void>;
  /**
   * The reports kept for the case file of digest `caseDigest`, under any
   * name, as a browser renames a repeated download (`case (1).sacm.xmi`) and
   * the same bytes are the same case; then those kept by the name `name`
   * alone; the newest first of each.
   */
  reports(name: string, caseDigest: string | null): Promise<KeptHanded[]>;
  /** Whether `kept` is kept, its text as it was. */
  reportKept(kept: KeptHanded): Promise<boolean>;
  /**
   * Keeps `report` for the case `name` of its `caseDigest`, in a place of its
   * own: no other kept for that case is touched, one of the same text
   * neither (#1821). Answers its id.
   */
  putReport(name: string, report: HandedReport): Promise<string>;
  /** Deletes `kept`, unless another's text is in its place by then. */
  deleteReport(kept: KeptHanded): Promise<void>;
  /** Deletes every report whose text is `report`. */
  deleteReportsOf(report: string): Promise<void>;
  /** Keeps `kept` for the case at `to`, no longer for the one before. Answers its id by then, null when it is not there. */
  moveReport(kept: KeptHanded, to: ReportPlace): Promise<string | null>;
  /** Keeps each of `those` for the file of digest `caseDigest` too, in one step. */
  alsoFor(those: readonly KeptHanded[], caseDigest: string): Promise<void>;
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

/** A report in the store: `id` says which record it is, whatever its text (#1821). */
export interface KeptHanded extends HandedReport {
  id: string;
}

/** Where a report is kept: under its case's name and its file's digest. */
export interface ReportPlace {
  name: string;
  caseDigest: string | null;
}

/** The recovery the page uses, and what the browser core tells it of opens, closes and saves. */
export interface WebRecovery extends Recovery {
  /** The open file is given up by the user's choice (Close, opening another): its copy goes, unless it is one found and not yet decided on. */
  giveUp(): Promise<void>;
  /**
   * The case or its review is saved as `name`: its copy goes (R3), unless
   * the core still keeps one, the review's changes not being saved (RR8),
   * which is written now. One the core refuses, or that cannot be written,
   * leaves the old one, which alone holds the review then (#1795), as does a
   * core that fails making it (#1154). `reviewAnswered`: the case alone,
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
   * Whether it is kept: only then may the review be marked saved (I1), and
   * `reviewStands` or `withdrawn` says whether it was. It is of the case
   * open when it is called, whatever opens while the digest is awaited.
   */
  handOver(name: string, report: string, savedAt: number, caseDigest: string | null | Promise<string | null>): Promise<boolean>;
  /**
   * The reports kept for the file `name` just opened, those whose case has
   * the digest `caseDigest` of its bytes first, the newest first; one kept
   * for another file of that name stays kept. None is this session's until
   * it is brought back: until then no save removes it, and all are kept
   * for the files the case is saved as too (#1821). Rejects where the store
   * cannot be read: they are looked for again as the case is saved. For the
   * case open when it is called: none once another is, though the digest or
   * the store answers later.
   */
  waiting(name: string, caseDigest: string | null | Promise<string | null>): Promise<KeptReview[]>;
  /**
   * The report just handed over stays: the review is marked saved by it, or
   * another file opened while it was kept. The one this session kept before
   * goes: the later one, which the store has whole, is of the same review.
   */
  reviewStands(): Promise<void>;
  /** The report `id`, one offered for the case open; null when it is gone, or another file opened meanwhile. Rejects where the store cannot be read. */
  report(id: string): Promise<HandedReport | null>;
  /**
   * Whether the case's Save can keep the review here: not for a new case,
   * which keeps nothing (NC3), nor while this browser keeps nothing (the
   * last write to its store failed: a private window, blocked site data).
   */
  keepsReports(): boolean;
  /** The case open is saved as `name`, as the file of digest `caseDigest`: its report follows it, and those offered and not answered are kept for that file too. */
  caseSaved(name: string, caseDigest: string | null | Promise<string | null>): Promise<void>;
  /** The review is saved by Save Review: the report this session kept for it goes. */
  confirmed(): Promise<void>;
  /** The report offered as `id` is discarded. Rejects where it could not be, and is offered at the next opening. */
  discarded(id: string): Promise<void>;
  /** The report just handed over is not the review's (it changed meanwhile, and its save was refused): it goes, and the one kept before it stays. */
  withdrawn(): Promise<void>;
  /**
   * The review was brought back from the report kept as `id`: a copy of it is
   * written now, and then the report goes; while no copy could be written
   * it stays, to be offered again.
   */
  broughtBack(id: string): Promise<void>;
  /**
   * The report `text` was opened by Open Review…, and so was downloaded: it
   * is kept no longer, for any tab. Another this session kept is no longer
   * of the review open: no save removes it, and it is offered later (#1821).
   */
  reportOpened(text: string): Promise<void>;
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

/** AF-RECOVER-001: nothing is open in the core, the file being closed by then: it says nothing of the copy. */
const NOTHING_OPEN = 'AF-RECOVER-001';

/** AF-RECOVER-002: not a copy this version reads; a later one may, so it is offered again. */
const UNKNOWN = 'AF-RECOVER-002';

/** AF-RECOVER-010: the store did not answer whether it holds a copy of the file opened, or one set aside (#1747); the interface's word. */
const NOT_KNOWN = 'AF-RECOVER-010';

/** How many of the later files of a case a report not answered is kept for: the last ones saved (#1821). */
const LATER_FILES = 50;

/** How long after a read of the copies that failed they are read again, in milliseconds. */
const READ_AGAIN = 100;

/** AF-RECOVER-011: another tab at work keeps a copy of changes to the file, which is that tab's (#1828). */
const AT_WORK = 'AF-RECOVER-011';

/** AF-RECOVER-012: another tab has used or changed the copy since it was offered: it is not restored from memory (#1828). */
const CHANGED = 'AF-RECOVER-012';

/** How often the copy of a file, or the list of those set aside, is read again in one look, as one changed meanwhile. */
const LOOKS_AGAIN = 3;

/**
 * One opening of a file, and the only copy that is its own (#1783): the text
 * it last wrote or restored, where it is kept. Any other text there is
 * another session's: neither deleted nor written over (#1828).
 * It is of the opening, not of the name, as another file may have that name.
 */
interface Session {
  own: ({ name: string } & OwnCopy) | null;
  /** It has asked for a write, which may make one its own. */
  writes: boolean;
}

export function createWebRecovery(core: RecoveryCore, store: RecoveryStore, tabs: Tabs, now: () => number = Date.now): WebRecovery {
  const me = async (): Promise<Keeper> => ({ id: tabs.id, held: await tabs.held().catch(() => false) });
  /**
   * Whose the copy `held` is: `ours` to take over or delete, this tab's or
   * one a crash left; `theirs`, of a tab at work; or `unclear`, as where the
   * browser has no locks: offered, and neither taken over nor deleted unasked.
   */
  const whose = async (held: Held): Promise<'ours' | 'theirs' | 'unclear'> => {
    if (held.by === tabs.id) return 'ours';
    const open = await tabs.open().catch(() => null);
    if (held.by !== null && open?.has(held.by)) return 'theirs';
    return open !== null && !held.unsure && (await me()).held ? 'ours' : 'unclear';
  };
  /**
   * What is known of the copy of `name` kept as `key`, read as `held`: not
   * offered where it is of a tab at work, nor where that tab wrote another,
   * or removed it, between the read and its end (`changed`: read it again).
   * Rejects where the store does not say.
   */
  const offers = async (name: string, key: IDBValidKey | null, held: Held): Promise<'offered' | 'atWork' | 'changed'> => {
    if (held.by === null || held.by === tabs.id) return 'offered';
    if ((await whose(held)) === 'theirs') return 'atWork';
    return (await twice(() => store.still(name, key, held))) === 'still' ? 'offered' : 'changed';
  };
  // The copy found for the file just opened, while it is to be decided on.
  // `aside`, where it is when it is one set aside by an earlier session.
  let found: { name: string; held: Held; aside?: { key: IDBValidKey; said: FoundRecovery } } | null = null;
  // The copy told last as one that cannot be read, where it is set aside,
  // until another is asked for: Discard deletes it (#1783).
  let refused: { key: IDBValidKey; held: Held } | null = null;
  // The copy of the file open could not be read (#1747) or set aside, and
  // that is said. Those beside it are offered all the same (#1828).
  let unread = false;
  // A tab at work keeps a copy of the file: said once, after those offered.
  let atWork = false;
  // Copies may be there that could not be asked of: said once, before that.
  let unknown = false;
  // Another's copy of the file is beside this session's (#1828): `unsaid`,
  // the next keep says so, `said` once while the file is open.
  let other: 'none' | 'unsaid' | 'said' = 'none';
  // The copies set aside that are not offered again while this file is open:
  // each one that cannot be read or was set aside in it, or all once one is
  // restored, or they could not be listed.
  let passed: Set<IDBValidKey> | 'all' = new Set();
  // The name of the file open, whose copy is the session's.
  let current: string | null = null;
  // The opening the copies are of: a look or a write that a later open or
  // close overtook is of another.
  let session: Session = { own: null, writes: false };
  // The look for a copy, of the file being opened or set aside by an earlier
  // session, while it is on its way: nothing is written before it is known
  // what is there (#1783).
  let looking: Promise<unknown> | null = null;
  // A new case is open (NC3): no copy is looked for or kept.
  let placeless = false;
  // The report kept that is this session's: handed over by a Save in it, or
  // brought back. `of`, the case open it is for.
  interface Ours extends KeptHanded {
    name: string;
    of: string;
  }
  let ours: Ours | null = null;
  // The report handed over by a save not known to be made yet, and the
  // session's before it, kept beside it until then (#1821).
  let handing: { kept: Ours; was: Ours | null } | null = null;
  // The session's own that could not be deleted: tried again, and not offered.
  const undeleted = new Map<string, KeptHanded>();
  // The reports found for the file open and not answered: another session's,
  // whoever's each is.
  let waits: { opening: Session; of: string; reports: KeptHanded[] } | null = null;
  // The look for them asked last: an earlier one that answers later is not listened to.
  let lookedFor: object | null = null;
  // The file opened whose reports could not be read: they are looked for
  // again as its case is saved, to be kept for the file saved too.
  let unlisted: { opening: Session; name: string; caseDigest: string | null } | null = null;
  const waitingNow = () => (waits !== null && waits.opening === session ? waits : null);
  const offeredAs = (id: string) => waitingNow()?.reports.find((each) => each.id === id) ?? null;
  const answered = (is: (each: KeptHanded) => boolean) => {
    if (waits !== null) waits.reports = waits.reports.filter((each) => !is(each));
  };
  /** Whether it is one to be deleted still, not what a version before wrote in its place. */
  const goes = (each: KeptHanded) => undeleted.get(each.id)?.report === each.report;
  const given = ({ report, savedAt, caseDigest }: HandedReport): HandedReport => ({ report, savedAt, caseDigest });
  // The session's report for the case open, if it has one.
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
      works = true;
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
  const deleteOwn = async ({ name, copy, key }: { name: string } & OwnCopy) => {
    const held = { copy, by: tabs.id };
    await (key === null ? store.delete(name, held) : store.deleteAside(key, held));
  };
  /** Removes the session's own copy, as it is once the writes before are done, and nothing else. Answers whether there was one. */
  const removing = (): Promise<boolean> => {
    const mine = session;
    // Nothing of its own, nor to be: no wait for what the store is doing.
    if (mine.own === null && !mine.writes) return Promise.resolve(false);
    return queue(async () => {
      if (mine.own === null) return false;
      await deleteOwn(mine.own);
      mine.own = null;
      return true;
    });
  };
  const remove = () => removing().catch(() => undefined);
  /** Whether a copy of `name` that would be offered is there beside the one at `key`; not said where the store does not answer. */
  const another = async (name: string, key: IDBValidKey): Promise<boolean> => {
    try {
      return (await store.get(name)) !== undefined || (await store.earlier(name)).some((each) => each.key !== key);
    } catch {
      return false;
    }
  };
  /**
   * Writes the session's copy of `name`, beside another's there (decided by
   * the maintainer on 27 December 2026, #1828). Not once the file is given
   * up. Answers whether it was written.
   */
  const put = (name: string, copy: string): Promise<boolean> => {
    const mine = session;
    mine.writes = true;
    return noting(
      queue(async () => {
        if (mine !== session) return false;
        const key = await store.put(name, copy, mine.own?.name === name ? mine.own : null, now(), await me());
        // Given up meanwhile, it is that opening's to remove.
        mine.own = { name, copy, key };
        if (mine !== session) return false;
        unread = false;
        if (key !== null) {
          passOver(key);
          // Beside another's when it was made; that one may have gone since.
          if (other === 'none' && (await another(name, key)) && mine === session) other = 'unsaid';
        }
        return true;
      }),
    );
  };
  /** Runs `look`, which what writes waits for. */
  const search = async <T>(look: () => Promise<T>): Promise<T> => {
    const made = look();
    looking = made;
    try {
      return await made;
    } finally {
      if (looking === made) looking = null;
    }
  };
  /**
   * Waits for the look on its way, for what is done with the file `name`:
   * whether that is still the opening it was asked in. A look the core
   * failed fails what waited for it: it is not known what is there.
   */
  const looked = async (name: string): Promise<boolean> => {
    const mine = session;
    await looking;
    return mine === session && current === name;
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
    refused = null;
    // The file is the session's once the look is done: a copy found by a
    // look still on its way is not given up unseen.
    current = null;
    unread = false;
    other = 'none';
    atWork = false;
    unknown = false;
    passed = new Set();
    const mine: Session = { own: null, writes: false };
    session = mine;
    for (let looks = 0; ; looks += 1) {
      if (mine !== session) return null;
      if (looks > LOOKS_AGAIN) {
        // Another at each look: not known what is there, and its place held.
        current = name;
        unread = true;
        return { result: 'unreadable', code: NOT_KNOWN };
      }
      let held: Held | undefined;
      try {
        held = await twice(() => store.get(name));
        if (mine !== session) return null;
        const offer = held && (await offers(name, null, held));
        if (offer === 'changed') continue;
        // One of a tab at work is let be (#1828).
        if (offer === 'atWork') {
          held = undefined;
          if (mine === session) atWork = true;
        }
      } catch {
        // Not known to be gone: its place is held (#1747).
        await probed;
        if (mine !== session) return null;
        current = name;
        unread = true;
        return works ? { result: 'unreadable', code: NOT_KNOWN } : null;
      }
      if (mine !== session) return null;
      current = name;
      if (held === undefined) return null;
      let said: FoundRecovery;
      try {
        said = JSON.parse(core.readRecovery(encode(held.copy))) as FoundRecovery;
      } catch (error) {
        // The core failed: not known what it is, nor asked of the others.
        unread = true;
        passed = 'all';
        throw error;
      }
      if (said.result === 'found') {
        found = { name, held };
        return said;
      }
      if (said.code === NOTHING_OPEN) return null;
      const kept = held;
      let key: IDBValidKey | null;
      try {
        key = await queue(() => store.setAside(name, kept, now(), said.code === UNKNOWN));
      } catch {
        // Not set aside, and so not said to be: it stays where it is, its
        // place held as one that could not be read is. The next keep tries
        // again, and says so when it cannot (R7, R8; #1783).
        if (mine !== session) return null;
        unread = true;
        return { result: 'unreadable', code: NOT_KNOWN };
      }
      if (mine !== session) return key === null ? null : said;
      if (key !== null) {
        passOver(key);
        refused = { key, held: { copy: held.copy, by: null } };
        return said;
      }
      // Another is there by then, another tab's: that one is looked at.
    }
  };
  /** Removes the report `kept`, the session's own, and any it could not before. */
  const dropReport = async (kept: Ours | null) => {
    if (kept !== null) undeleted.set(kept.id, kept);
    for (const [id, each] of [...undeleted]) {
      try {
        await queue(() => store.deleteReport(each));
        undeleted.delete(id);
      } catch {
        // There still, and tried again with the next.
      }
    }
  };

  return {
    found: async (name) => {
      if (placeless) return null;
      return search(() => find(name));
    },
    restore: async (): Promise<EditResult> => {
      if (!found) return { result: 'refused', code: 'AF-RECOVER-001' };
      const copy = found;
      const { name, aside } = copy;
      const mine = session;
      mine.writes = true;
      const key = aside?.key ?? null;
      // Taken first, so that of two tabs asked about one copy one restores
      // it. A store that fails here, or no locks to tell by, leaves it: the
      // next is kept beside it, which says so where it cannot be (#1828).
      const untouched = async () => {
        const there = await store.still(name, key, copy.held);
        return there === 'still' ? ('left' as const) : there;
      };
      const taken = await queue(async () => {
        const is = await whose(copy.held);
        if (is === 'theirs') return 'another';
        if (is === 'ours') return store.take(name, key, copy.held, { by: tabs.id, unsure: !(await me()).held });
        return untouched();
      })
        // It could not be taken: whether it is what was shown is asked by a read alone.
        .catch(() => queue(untouched))
        .catch(() => 'left' as const);
      const before = copy.held;
      if (taken === 'taken') copy.held = { copy: before.copy, by: tabs.id };
      // Not this session's after all: another tab may be offered it.
      const giveBack = async () => {
        if (taken !== 'taken') return;
        const given = await twice(() => store.take(name, key, copy.held, before)).catch(() => 'left' as const);
        if (given === 'taken') copy.held = before;
      };
      if (mine !== session || found !== copy) {
        await giveBack();
        return { result: 'refused', code: 'AF-RECOVER-001' };
      }
      // Taken, written over or discarded in another tab: what was shown is no more.
      if (taken === 'another' || taken === 'gone') {
        found = null;
        if (aside) passOver(aside.key);
        return { result: 'refused', code: taken === 'gone' ? 'AF-RECOVER-001' : CHANGED };
      }
      const result = JSON.parse(core.restore(encode(before.copy))) as EditResult;
      if (result.result === 'refused') {
        // Found still, for another tab too.
        await giveBack();
      } else if (result.result === 'unchanged') {
        // The copy holds what the file holds: nothing to keep it for, unless
        // it is not known whether another tab is at work on it. Not offered
        // again in this opening, there still or not (#1783, #1828).
        found = null;
        if (aside) passOver(aside.key);
        if (taken === 'taken') await queue(() => (key === null ? store.delete(name, copy.held) : store.deleteAside(key, copy.held))).catch(() => undefined);
      } else {
        // The copy is the session's now, its findings too ('reviewed'): the
        // next one is written over it. No other is offered over it until the
        // file is opened again, as on the desktop.
        found = null;
        passed = 'all';
        if (taken === 'taken') {
          await queue(async () => {
            // What the session kept before it was offered is in Undo now.
            const earlier = mine.own;
            mine.own = { name, copy: before.copy, key };
            if (earlier) await deleteOwn(earlier);
          }).catch(() => undefined);
        }
      }
      return result;
    },
    discard: async () => {
      // Asked again now: the page of one offered may have been brought back
      // since, and be at work on it. It stays, which is said.
      const deletes = async (key: IDBValidKey | null, name: string, held: Held) => {
        if ((await whose(held)) === 'theirs') {
          atWork = true;
          throw new Error('at work');
        }
        // Gone by then, it is discarded; another tab's by then, it stays.
        if ((await (key === null ? store.delete(name, held) : store.deleteAside(key, held))) === 'another') throw new Error('another');
      };
      if (refused) {
        const { key, held } = refused;
        refused = null;
        await queue(() => deletes(key, '', held));
        return;
      }
      if (!found) return;
      const { name, held, aside } = found;
      found = null;
      try {
        await queue(() => deletes(aside?.key ?? null, name, held));
      } catch (error) {
        // There still: said, and offered again when the file is next opened (#1783).
        if (aside) passOver(aside.key);
        throw error;
      }
    },
    next: async () => {
      if (found) return found.aside?.said ?? null;
      refused = null;
      // Once no more are offered.
      const none = (): FoundRecovery | null => {
        const code = unknown ? NOT_KNOWN : atWork ? AT_WORK : null;
        if (unknown) unknown = false;
        else atWork = false;
        return code && { result: 'unreadable', code };
      };
      if (placeless || current === null) return null;
      if (passed === 'all') return none();
      const name = current;
      const mine = session;
      return search(async () => {
        type Copies = Awaited<ReturnType<RecoveryStore['earlier']>>;
        const read = () => twice(() => store.earlier(name));
        let copies: Copies;
        try {
          copies = await read();
        } catch {
          if (mine !== session || found) return null;
          // They stay where they are, offered when the file is next opened:
          // said once, and not of a store that has never answered (#1747).
          passed = 'all';
          return works && !unread ? { result: 'unreadable', code: NOT_KNOWN } : null;
        }
        const not = passed as Set<IDBValidKey>;
        let again = 0;
        for (let next; (next = copies.find(({ key }) => !not.has(key))); ) {
          const { key } = next;
          const offer = await offers(name, key, next).catch(() => 'unknown' as const);
          if (mine !== session || found) return null;
          if (offer === 'changed' && again < LOOKS_AGAIN) {
            again += 1;
            // Of a tab that wrote again, or removed it, and ended meanwhile.
            const now = await read().catch(() => null);
            if (mine !== session || found) return null;
            if (now) {
              copies = now;
              continue;
            }
          }
          if (offer !== 'offered') {
            // Not offered again in this opening, and said once.
            not.add(key);
            if (offer === 'atWork') atWork = true;
            else unknown = true;
            continue;
          }
          const said = JSON.parse(core.readRecovery(encode(next.copy))) as FoundRecovery;
          // Closed by then.
          if (said.result === 'unreadable' && said.code === NOTHING_OPEN) return null;
          if (said.result === 'found') {
            found = { name, held: next, aside: { key: next.key, said } };
            return said;
          }
          // Said now, and kept (R7): not at the next open, unless a later
          // version may read it.
          not.add(next.key);
          if (said.code !== UNKNOWN) await queue(() => store.passOver(next.key, next.copy)).catch(() => undefined);
          if (mine !== session) return null;
          // One a version before 0.8.0 set aside was said then (#1783).
          if (next.unmarked) continue;
          refused = { key: next.key, held: next };
          return said;
        }
        return none();
      });
    },
    keep: async (name, revision): Promise<KeepResult> => {
      if (looking && !(await looked(name))) return { result: 'skipped' };
      if (found || placeless) return { result: 'skipped' };
      const answer = JSON.parse(core.recoveryCopy(name, now())) as RecoveryCopy;
      if (answer.result === 'refused') return answer;
      if (answer.revision !== revision) return { result: 'skipped' };
      current = name;
      try {
        if (answer.result === 'remove') {
          return { result: (await removing()) ? 'removed' : 'skipped' };
        }
        const { copy } = answer;
        if (!(await put(name, copy))) return { result: 'skipped' };
        if (other !== 'unsaid') return { result: 'kept' };
        other = 'said';
        return { result: 'setAside' };
      } catch {
        return { result: 'refused', code: NOT_WRITTEN };
      }
    },
    giveUp: async () => {
      placeless = false;
      found = null;
      refused = null;
      unread = false;
      other = 'none';
      current = null;
      ours = null;
      waits = null;
      const removed = remove();
      session = { own: null, writes: false };
      await removed;
    },
    // The browser saves under the name the file has, so the session's copy
    // is the one under that name.
    saved: async (name, reviewAnswered = false) => {
      if (looking && !(await looked(name))) return;
      if (found || placeless) return;
      let kept: string | null = null;
      if (!reviewAnswered) {
        // A core that fails here, a trap above all, may be half changed:
        // the copy kept before stays, as a crash leaves it, and the call
        // fails though the case was marked saved (#1154).
        const answer = JSON.parse(core.recoveryCopy(name, now())) as RecoveryCopy;
        // Refused, there is no new one: the one before may alone hold the review.
        if (answer.result === 'refused') return;
        if (answer.result === 'keep') kept = answer.copy;
      }
      current = name;
      if (kept !== null) {
        try {
          await put(name, kept);
          return;
        } catch {
          // Not written: the copy from before the save is the only place that
          // holds the review, and stays: it is said to be of another case
          // than the file holds if it is offered (R5, #1795).
          return;
        }
      }
      await remove();
    },
    handOver: async (name, report, savedAt, caseDigest) => {
      if (placeless) return false;
      const opening = session;
      const was = mine();
      const digest = await caseDigest;
      let id: string;
      try {
        id = await noting(queue(() => store.putReport(name, { report, savedAt, caseDigest: digest })));
      } catch {
        return false;
      }
      const kept: Ours = { id, name, caseDigest: digest, of: name, report, savedAt };
      handing = { kept, was };
      // Another file open by then has none of its own by this.
      if (opening === session) ours = kept;
      return true;
    },
    reviewStands: async () => {
      if (handing === null) return;
      const { was } = handing;
      handing = null;
      // It is the case's report now: the one this session kept before is
      // older, and the review that one holds is in this one as it went on.
      await dropReport(was);
    },
    waiting: async (name, caseDigest) => {
      if (placeless) return [];
      // A look that a later open or close overtook finds nothing for the file open now.
      const opening = session;
      const look = (lookedFor = {});
      const overtaken = () => opening !== session || look !== lookedFor;
      const digest = await caseDigest;
      if (overtaken()) return [];
      unlisted = null;
      let reports: KeptHanded[];
      try {
        reports = await twice(() => store.reports(name, digest));
      } catch (error) {
        // Not known to be none; not said of a store that has never answered.
        if (!overtaken()) unlisted = { opening, name, caseDigest: digest };
        await probed;
        if (!overtaken() && works) throw error;
        return [];
      }
      if (overtaken()) return [];
      reports = reports.filter((each) => !goes(each));
      waits = { opening, of: name, reports };
      return reports.map(({ id, savedAt }) => ({ id, savedAt }));
    },
    report: async (id) => {
      const opening = session;
      const kept = offeredAs(id);
      if (kept === null || !(await twice(() => store.reportKept(kept)))) return null;
      // Another file is open by then, though it may be offered there too, or
      // that one is answered: it is not opened into it.
      return opening === session && offeredAs(id) === kept ? given(kept) : null;
    },
    caseSaved: async (name, caseDigest) => {
      const opening = session;
      const was = mine();
      // Of the file saved, though it is closed before the digest is known.
      const waited = waitingNow();
      const not = unlisted?.opening === opening ? unlisted : null;
      const digest = await caseDigest;
      let others = waited?.reports ?? [];
      if (not !== null) {
        // Not read as the file opened: read now, but this session's own.
        try {
          const those = await queue(() => store.reports(not.name, not.caseDigest));
          others = those.filter((each) => each.id !== was?.id && !goes(each));
          if (unlisted === not) {
            unlisted = null;
            if (opening === session) waits = { opening, of: not.name, reports: others };
          }
        } catch {
          // Tried again at the next save.
        }
      }
      if (was !== null && (was.name !== name || was.caseDigest !== digest)) {
        // Kept for the file saved now, and no longer for the one before.
        try {
          const id = await noting(queue(() => store.moveReport(was, { name, caseDigest: digest })));
          if (ours === was) ours = { ...was, id: id ?? was.id, name, caseDigest: digest, of: name };
        } catch {
          // It stays where it is.
        }
      }
      if (digest === null || others.length === 0) return;
      // Those not answered are for the file before still, which may be opened
      // again: another tab's may be among them.
      const those = others;
      await noting(queue(() => store.alsoFor(those, digest))).catch(() => undefined);
    },
    confirmed: async () => {
      const kept = mine();
      ours = null;
      await dropReport(kept);
    },
    discarded: async (id) => {
      const offered = offeredAs(id);
      if (offered === null) return;
      await queue(() => store.deleteReport(offered));
      answered((each) => each.id === id);
    },
    withdrawn: async () => {
      if (handing === null) return;
      const { kept, was } = handing;
      handing = null;
      if (ours === kept) ours = was;
      await dropReport(kept);
      // There still: nothing is said to be kept until the store writes again.
      if (undeleted.has(kept.id)) failing = true;
    },
    broughtBack: async (id) => {
      const waited = waitingNow();
      const offered = offeredAs(id);
      if (!waited || !offered || found || placeless) return;
      // It is in the review now, and the session's: while no copy of it is
      // kept it stays, until a save or a Save Review has it.
      const kept: Ours = { ...offered, name: waited.of, of: waited.of };
      ours = kept;
      // The copy is the case open's, under its name. A core that fails
      // here writes and removes nothing, as `saved` (#1154).
      const answer = JSON.parse(core.recoveryCopy(kept.of, now())) as RecoveryCopy;
      // Nothing unsaved (an emptied review over one saved empty): nothing
      // to keep, and the report goes. A copy refused keeps it.
      if (answer.result === 'refused') return;
      try {
        if (answer.result === 'remove') await remove();
        else if (!(await put(kept.of, answer.copy))) return;
      } catch {
        return;
      }
      answered((each) => each.id === kept.id);
      if (ours === kept) ours = null;
      await dropReport(kept);
    },
    keepsReports: () => !placeless && failing === false,
    reportOpened: async (text) => {
      const kept = mine();
      if (kept !== null && kept.report !== text) {
        const waited = waitingNow();
        if (waited) waited.reports.push(kept);
        else waits = { opening: session, of: kept.of, reports: [kept] };
        ours = null;
      }
      try {
        await queue(() => store.deleteReportsOf(text));
      } catch {
        // There still, and offered again.
        return;
      }
      answered((each) => each.report === text);
      if (ours?.report === text) ours = null;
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

/** Visits what `store` holds one after another, not all of it read at once; what `visit` throws ends it (#1783). */
function eachOf<T>(store: IDBObjectStore, visit: (key: IDBValidKey, value: T) => void): Promise<void> {
  return new Promise((resolve, reject) => {
    const made = store.openCursor();
    made.onsuccess = () => {
      const at = made.result;
      if (!at) {
        resolve();
        return;
      }
      try {
        visit(at.primaryKey, at.value as T);
        at.continue();
      } catch (error) {
        reject(error as Error);
      }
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
      // Undone by the browser, what was asked of it may never be answered.
      const undone = new Promise<never>((_resolve, reject) => void done.catch(reject));
      result = await Promise.race([work(...names.map((each) => transaction.objectStore(each))), undone]);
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

/**
 * The key a report is kept by: its case's name as it was handed over, and an
 * id of its own (#1821). Never one of a version before, which was the name
 * alone or with the file's digest: a tab still on such a version writes over
 * what is there, and neither finds nor removes one kept by this key.
 */
function reportKey(name: string): string[] {
  return [name, '', newId()];
}

/** A key of a report as its `id`, and back. */
const idOf = (key: IDBValidKey): string => JSON.stringify(key);
const keyOf = (id: string): IDBValidKey => JSON.parse(id) as IDBValidKey;

interface Kept {
  name: string;
  copy: string;
  /** The tab that keeps it, by its lock; absent in those of builds before 0.9.0, which take no notice of it. */
  by?: string;
  /** That tab could not tell whether its lock was held. */
  unsure?: true;
}

/** The record `each` as it was read, and whether another is there by then. */
const heldBy = (each: Kept): Held => ({
  copy: each.copy,
  // Anything but an id is no tab's.
  by: typeof each.by === 'string' ? each.by : null,
  unsure: Boolean(each.unsure),
});
const thereOf = (each: Kept | undefined, only: Held): There => {
  if (each === undefined) return 'gone';
  const { copy, by, unsure } = heldBy(each);
  return copy === only.copy && by === only.by && (only.unsure === undefined || unsure === only.unsure) ? 'still' : 'another';
};
const isStill = (each: Kept | undefined, only: Held): each is Kept => thereOf(each, only) === 'still';
/** Removes with `remove` what `each` is, where that is `only` still. */
const removal = async (each: Kept | undefined, only: Held, remove: () => IDBRequest): Promise<Removal> => {
  const there = thereOf(each, only);
  if (there !== 'still') return there;
  await request(remove());
  return 'deleted';
};
/** `by` as a record has it. */
const keptBy = (by: Keeper) => ({ by: by.id, ...(by.held ? {} : { unsure: true as const }) });

/** A copy set aside: one that cannot be read, or an `earlier` session's or a later version's (absent in those of builds before). */
interface SetAside extends Kept {
  setAsideAt: number;
  earlier?: boolean;
}

interface KeptReport extends HandedReport {
  key: IDBValidKey;
  name: string;
  /** The digests of the case's later files, saved while the report was not answered. */
  also?: string[];
}

/** Whether `each` is a whole record of a report. */
function isReport(each: Partial<Record<keyof KeptReport, unknown>> | null): boolean {
  return (
    Array.isArray(each?.key) &&
    each.key.every((part) => typeof part === 'string') &&
    typeof each.name === 'string' &&
    typeof each.report === 'string' &&
    typeof each.savedAt === 'number' &&
    // A time a date can be.
    Math.abs(each.savedAt) <= 8.64e15 &&
    (each.caseDigest === null || typeof each.caseDigest === 'string') &&
    (each.also === undefined || (Array.isArray(each.also) && each.also.every((digest) => typeof digest === 'string')))
  );
}

/** The records kept that `is` holds of; one that is no whole record of a report hides none of the others, and is left. */
async function reportsThat(reports: IDBObjectStore, is: (each: KeptReport) => boolean): Promise<KeptReport[]> {
  const those: KeptReport[] = [];
  await eachOf<KeptReport | null>(reports, (_key, each) => {
    if (each !== null && isReport(each) && is(each)) those.push(each);
  });
  return those;
}

/** The record of `kept`, unless it is gone or another's text is in its place, as a version before writes it. */
async function recordOf(reports: IDBObjectStore, kept: KeptHanded): Promise<KeptReport | null> {
  const there = await request(reports.get(keyOf(kept.id)) as IDBRequest<KeptReport | undefined>);
  return there?.report === kept.report ? there : null;
}

/** The copies in this browser's IndexedDB, in a database of their own. */
export const indexedDbRecovery: RecoveryStore = {
  get: (name) =>
    stores('readonly', async (copies) => {
      const there = await request(copies.get(name) as IDBRequest<Kept | undefined>);
      return there && heldBy(there);
    }),
  put: (name, copy, own, at, by) =>
    stores('readwrite', async (copies, aside) => {
      const beside: SetAside = { name, copy, setAsideAt: at, earlier: true, ...keptBy(by) };
      const key = own?.key ?? null;
      const before = own && { copy: own.copy, by: by.id };
      if (key !== null && before && isStill(await request(aside.get(key) as IDBRequest<SetAside | undefined>), before)) {
        await request(aside.put(beside, key));
        return key;
      }
      const there = await request(copies.get(name) as IDBRequest<Kept | undefined>);
      if (there !== undefined && !(own?.key === null && before && isStill(there, before))) return request(aside.add(beside));
      await request(copies.put({ name, copy, ...keptBy(by) } satisfies Kept));
      return null;
    }),
  take: (name, key, only, to) =>
    stores('readwrite', async (copies, aside) => {
      const there = (await request(key === null ? copies.get(name) : aside.get(key))) as Kept | undefined;
      if (there === undefined) return 'gone';
      if (!isStill(there, only)) return 'another';
      const taken: Kept = { ...there };
      delete taken.by;
      delete taken.unsure;
      if (to.by !== null) taken.by = to.by;
      if (to.unsure) taken.unsure = true;
      await request(key === null ? copies.put(taken) : aside.put(taken, key));
      return 'taken';
    }),
  still: (name, key, only) =>
    stores('readonly', async (copies, aside) => thereOf((await request(key === null ? copies.get(name) : aside.get(key))) as Kept | undefined, only)),
  delete: (name, only) =>
    stores('readwrite', async (copies) => removal(await request(copies.get(name) as IDBRequest<Kept | undefined>), only, () => copies.delete(name))),
  setAside: (name, only, at, earlier) =>
    stores('readwrite', async (copies, aside) => {
      if (!isStill(await request(copies.get(name) as IDBRequest<Kept | undefined>), only)) return null;
      const key = await request(aside.add({ name, copy: only.copy, setAsideAt: at, earlier } satisfies SetAside));
      await request(copies.delete(name));
      return key;
    }),
  earlier: (name) =>
    stores('readonly', async (_copies, aside) => {
      const found: ({ at: number; key: IDBValidKey; unmarked: boolean } & Held)[] = [];
      await eachOf<SetAside | null>(aside, (key, each) => {
        // One that is no record of a copy hides none of the others.
        if (typeof each?.copy !== 'string') return;
        if (each.name === name && each.earlier !== false) found.push({ at: each.setAsideAt, key, ...heldBy(each), unmarked: each.earlier === undefined });
      });
      return found.sort((a, b) => b.at - a.at).map(({ key, copy, by, unsure, unmarked }) => ({ key, copy, by, unsure, unmarked }));
    }),
  passOver: (key, only) =>
    stores('readwrite', async (_copies, aside) => {
      const kept = await request(aside.get(key) as IDBRequest<SetAside | undefined>);
      if (kept?.copy === only) await request(aside.put({ ...kept, earlier: false } satisfies SetAside, key));
    }),
  deleteAside: (key, only) =>
    stores('readwrite', async (_copies, aside) => removal(await request(aside.get(key) as IDBRequest<SetAside | undefined>), only, () => aside.delete(key))),
  probe: async () => {
    // Both opened, and each that opened closed, whichever failed.
    const opened = await Promise.allSettled([copiesDb(), reportsDb()]);
    for (const each of opened) if (each.status === 'fulfilled') each.value.close();
    const failed = opened.find((each) => each.status === 'rejected');
    if (failed) throw failed.reason;
  },
  reports: (name, caseDigest) =>
    reportStore('readonly', async (reports) => {
      const ofFile = (each: KeptReport) => caseDigest !== null && (each.caseDigest === caseDigest || each.also?.includes(caseDigest) === true);
      const those = await reportsThat(reports, (each) => ofFile(each) || (each.caseDigest === null && each.name === name));
      return those
        .sort((a, b) => Number(ofFile(b)) - Number(ofFile(a)) || b.savedAt - a.savedAt)
        .map(({ key, report, savedAt, caseDigest: digest }) => ({ id: idOf(key), report, savedAt, caseDigest: digest }));
    }),
  reportKept: (kept) => reportStore('readonly', async (reports) => (await recordOf(reports, kept)) !== null),
  putReport: (name, { report, savedAt, caseDigest }) =>
    reportStore('readwrite', async (reports) => {
      const key = reportKey(name);
      await request(reports.put({ key, name, report, savedAt, caseDigest } satisfies KeptReport));
      return idOf(key);
    }),
  deleteReport: (kept) =>
    reportStore('readwrite', async (reports) => {
      if (await recordOf(reports, kept)) await request(reports.delete(keyOf(kept.id)));
    }),
  deleteReportsOf: (report) =>
    reportStore('readwrite', async (reports) => {
      for (const each of await reportsThat(reports, (kept) => kept.report === report)) await request(reports.delete(each.key));
    }),
  moveReport: (kept, to) =>
    reportStore('readwrite', async (reports) => {
      const there = await recordOf(reports, kept);
      if (!there) return null;
      // Its key stays, so another tab that was offered it finds it still;
      // but one of a version before is taken out of that version's reach.
      const old = (there.key as unknown[]).length < 3;
      const key = old ? reportKey(to.name) : there.key;
      if (old) await request(reports.delete(there.key));
      await request(reports.put({ ...there, ...to, key } satisfies KeptReport));
      return idOf(key);
    }),
  alsoFor: (those, caseDigest) =>
    reportStore('readwrite', async (reports) => {
      for (const kept of those) {
        const there = await recordOf(reports, kept);
        if (!there || there.caseDigest === caseDigest || there.also?.at(-1) === caseDigest) continue;
        // Saved again, a file is the last once more.
        const before = (there.also ?? []).filter((digest) => digest !== caseDigest);
        await request(reports.put({ ...there, also: [...before, caseDigest].slice(-LATER_FILES) } satisfies KeptReport));
      }
    }),
};
