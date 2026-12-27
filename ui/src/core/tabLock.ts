// Which tabs of this browser are at work (#1828): each page holds a lock of
// its own (Web Locks) while its core runs, and the browser lets go of it
// however the page ends. The recovery copies, kept in the worker, say which
// tab keeps them by it (webRecovery.ts): one whose lock is held is of a tab
// at work, any other is one a crash left. The page holds it and not the
// worker, as a worker busy when its page goes may hold it for seconds after,
// and one stopped by Cancel is followed by another that keeps its copies.

const TAB_LOCK = 'assurance-forge-recovery-tab:';

/** How long a browser may take to answer of its locks before it is taken to have none, in milliseconds. */
const ANSWERS_WITHIN = 1000;

/** The tabs as the recovery copies ask of them. */
export interface Tabs {
  /** This tab's id, its lock held; null where the browser has no locks. */
  id(): Promise<string | null>;
  /** The ids of the tabs whose locks are held; null where that cannot be told. */
  open(): Promise<ReadonlySet<string> | null>;
}

/** An id no other has. */
export function newId(): string {
  return [...crypto.getRandomValues(new Uint32Array(4))].map((each) => each.toString(16).padStart(8, '0')).join('');
}

/** The browser's locks, which a page served without https may not have. */
const locksHere = () => (globalThis.navigator as Partial<Navigator> | undefined)?.locks;

/** Holds a lock for the page, asked for at once and held until `letGo` or the page's end. */
export function holdTab(): { id: string; letGo: () => void } {
  const id = newId();
  let letGo = () => undefined as void;
  const held = new Promise<void>((resolve) => (letGo = resolve));
  // Refused, or with no locks, the worker sees that none is held.
  void locksHere()
    ?.request(TAB_LOCK + id, () => held)
    .catch(() => undefined);
  return { id, letGo };
}

const later = (ms: number) => new Promise<null>((resolve) => setTimeout(() => resolve(null), ms));

/** The tabs as the worker of the page that holds the lock `mine` sees them. */
export function tabsOf(mine: string): Tabs {
  const open = async (): Promise<ReadonlySet<string> | null> => {
    const locks = locksHere();
    if (!locks) return null;
    try {
      const all = await Promise.race([locks.query(), later(ANSWERS_WITHIN)]);
      const names = all && [...(all.held ?? [])].map((each) => each.name ?? '');
      return names && new Set(names.filter((name) => name.startsWith(TAB_LOCK)).map((name) => name.slice(TAB_LOCK.length)));
    } catch {
      return null;
    }
  };
  let known: Promise<string | null> | null = null;
  // The page asked for it before it made the worker's calls: it is held, or soon is.
  const find = async () => {
    const since = Date.now();
    for (;;) {
      const held = await open();
      if (held === null) return null;
      if (held.has(mine)) return mine;
      if (Date.now() - since > ANSWERS_WITHIN) return null;
      await later(20);
    }
  };
  return { id: () => (known ??= find()), open };
}
