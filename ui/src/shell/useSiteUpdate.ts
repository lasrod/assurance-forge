// The page's side of a new build on the site (#1568, core/siteUpdate.ts):
// when it is asked for, and what a failed fetch is then said to be.

import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createSiteUpdate, type SiteUpdate } from '../core/siteUpdate';
import type { DocumentState } from '../document/documentState';
import { BUILD } from './build';

export const siteUpdate: SiteUpdate = createSiteUpdate(BUILD.commit);

/** Whether the site is known to have another build, asked as the page is returned to. */
export function useSiteUpdate(site: SiteUpdate = siteUpdate): boolean {
  useEffect(() => {
    const returned = () => {
      if (document.visibilityState === 'visible') site.returned();
    };
    document.addEventListener('visibilitychange', returned);
    window.addEventListener('focus', returned);
    return () => {
      document.removeEventListener('visibilitychange', returned);
      window.removeEventListener('focus', returned);
    };
  }, [site]);
  return useSyncExternalStore(site.subscribe, site.known);
}

/** How long a failure waits for the site's answer before it is said without. */
export const ANSWER_WAIT_MS = 1000;

type Failed = Extract<DocumentState, { kind: 'updatedMeanwhile' }>['failed'];

/** What `state` says did not come of the files fetched after the start, for which a new build may be why; null where it says no such thing. */
function notFetched(state: DocumentState): Failed | null {
  switch (state.kind) {
    case 'exampleMissing':
      return 'exampleNotLoaded';
    case 'fontsMissing':
      return 'fontsMissing';
    case 'fontsFailed':
      return state.open ? 'fontsFailed' : 'fontsNotLoaded';
    case 'svgExportRefused':
      return state.code === 'AF-EXPORT-007' ? 'exporterNotLoaded' : null;
    default:
      return null;
  }
}

/**
 * `state`, but a file that did not come is said once the site has answered
 * whether it has another build, and as that where it has: said once, with
 * the cause it has. Until then the message before it stays, but no longer
 * than `ANSWER_WAIT_MS`: a site slow to answer never hides that it failed.
 */
export function useKnownCause(state: DocumentState, site: SiteUpdate = siteUpdate): DocumentState {
  const [answer, setAnswer] = useState<{ of: DocumentState; said: DocumentState } | null>(null);
  useEffect(() => {
    const failed = notFetched(state);
    if (failed === null) return;
    let current = true;
    const late = setTimeout(() => setAnswer({ of: state, said: state }), ANSWER_WAIT_MS);
    void site.ask().then((updated) => {
      clearTimeout(late);
      if (current) setAnswer({ of: state, said: updated ? { kind: 'updatedMeanwhile', failed } : state });
    });
    return () => {
      current = false;
      clearTimeout(late);
    };
  }, [state, site]);
  const before = useRef<DocumentState>(state);
  const said = notFetched(state) === null ? state : answer?.of === state ? answer.said : before.current;
  before.current = said;
  return said;
}
