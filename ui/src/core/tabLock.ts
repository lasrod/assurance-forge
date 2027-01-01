// Which tabs of this browser are at work (#1828): each page holds a lock of
// its own (Web Locks) while its core runs, and the browser lets go of it
// however the page ends. The recovery copies, kept in the worker, say which
// tab keeps them by its id (webRecovery.ts): one whose lock is held is of a
// tab at work, any other is one a crash left. The page holds it and not the
// worker, as a worker busy when its page goes may hold it for seconds after,
// and one stopped by Cancel is followed by another that keeps its copies.

const TAB_LOCK = 'assurance-forge-recovery-tab:';

/** How long a browser may take to answer of its locks before that is not known, in milliseconds. */
const ANSWERS_WITHIN = 1000;

/** The tabs as the recovery copies ask of them. */
export interface Tabs {
  /** This tab's id, which its copies have whether its lock is known to be held or not. */
  id: string;
  /** Whether this tab's lock is held, so that another tab can tell that it is at work; asked again where it was not. */
  held(): Promise<boolean>;
  /** The ids of the tabs whose locks are held; null where that cannot be told. */
  open(): Promise<ReadonlySet<string> | null>;
}

/** An id no other has. */
export function newId(): string {
  return [...crypto.getRandomValues(new Uint32Array(4))].map((each) => each.toString(16).padStart(8, '0')).join('');
}

/** The browser's locks, which a page served without https may not have. */
const locksHere = () => (globalThis.navigator as Partial<Navigator> | undefined)?.locks;

/**
 * Holds a lock for the page, asked for at once and held until `letGo` or the
 * page's end. It is let go of as the page is left, before the browser has
 * taken the page down, so that a page loaded again does not meet it; and
 * taken again where the browser brings the page back as it was.
 */
export function holdTab(): { id: string; letGo: () => void } {
  const id = newId();
  let release = () => undefined as void;
  const hold = () => {
    const held = new Promise<void>((resolve) => (release = resolve));
    // Refused, or with no locks, the worker sees that none is held.
    void locksHere()
      ?.request(TAB_LOCK + id, () => held)
      .catch(() => undefined);
  };
  hold();
  const left = () => release();
  const back = (event: PageTransitionEvent) => {
    if (event.persisted) hold();
  };
  globalThis.addEventListener?.('pagehide', left);
  globalThis.addEventListener?.('pageshow', back);
  return {
    id,
    letGo: () => {
      globalThis.removeEventListener?.('pagehide', left);
      globalThis.removeEventListener?.('pageshow', back);
      release();
    },
  };
}

const later = (ms: number) => new Promise<null>((resolve) => setTimeout(() => resolve(null), ms));

/** The tabs as the worker of the page that holds the lock of `id` sees them. */
export function tabsOf(id: string): Tabs {
  const open = async (): Promise<ReadonlySet<string> | null> => {
    const locks = locksHere();
    if (!locks) return null;
    try {
      const all = await Promise.race([locks.query(), later(ANSWERS_WITHIN)]);
      const names = all && (all.held ?? []).map((each) => each.name ?? '');
      return names && new Set(names.filter((name) => name.startsWith(TAB_LOCK)).map((name) => name.slice(TAB_LOCK.length)));
    } catch {
      return null;
    }
  };
  // The page asked for it before it made this worker: it is held, or soon is.
  const find = async (within: number): Promise<boolean> => {
    for (const since = Date.now(); ; await later(20)) {
      const all = await open();
      if (all === null) return false;
      if (all.has(id)) return true;
      if (Date.now() - since > within) return false;
    }
  };
  let asked = false;
  return {
    id,
    // Asked each time, as the page may have been left and brought back since,
    // and its lock not given again; waited for the first time alone.
    held: () => {
      const within = asked ? 0 : ANSWERS_WITHIN;
      asked = true;
      return find(within);
    },
    open,
  };
}
