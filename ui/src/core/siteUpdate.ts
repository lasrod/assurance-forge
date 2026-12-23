// Whether the site has another build than this page (#1568). A page left
// open over a deploy keeps running the build it was opened with, and the
// files it fetches only on first use may be gone. The site is asked when the
// page is returned to after a while, and when such a fetch fails: its own
// version.json, with nothing about the case, and never on a timer. In the
// desktop application that file comes with it, and always names its build.

import { siteBuild, updated, type SiteBuild } from './siteBuild';

/** How long since the site was last asked before a return to the page asks again. */
export const ASK_AGAIN_MS = 30 * 60_000;

/** How long a site that could not be asked is left before a return asks again: the network may not be back yet. */
export const RETRY_MS = 60_000;

export interface SiteUpdate {
  subscribe(listener: () => void): () => void;
  /** Whether the site is known to have another build. Once it is, it stays so: only a reload ends it. */
  known(): boolean;
  /** Asks the site now, unless it is known; one question at a time. False where it could not be asked. */
  ask(): Promise<boolean>;
  /** The page is returned to: asks if the site was last asked, or the page opened, long enough ago. */
  returned(): void;
}

/** A [`SiteUpdate`] for a page built from `commit`; empty, for a build made without git, never asks. */
export function createSiteUpdate(commit: string, read: () => Promise<SiteBuild | null> = siteBuild, now: () => number = () => Date.now()): SiteUpdate {
  let known = false;
  let askedAt = now();
  let asking: Promise<boolean> | null = null;
  const listeners = new Set<() => void>();
  const ask = (): Promise<boolean> => {
    if (known || !commit) return Promise.resolve(known);
    askedAt = now();
    asking ??= read()
      .then((site) => {
        if (site === null) askedAt = now() - ASK_AGAIN_MS + RETRY_MS;
        known = updated(site, { commit });
        if (known) for (const listener of listeners) listener();
        return known;
      })
      .finally(() => (asking = null));
    return asking;
  };
  return {
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    known: () => known,
    ask,
    returned() {
      if (now() - askedAt >= ASK_AGAIN_MS) void ask();
    },
  };
}
