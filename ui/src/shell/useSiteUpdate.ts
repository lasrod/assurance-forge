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

/** Whether `state` says that a file fetched after the start did not come: a new build may be why. */
function notFetched(state: DocumentState): boolean {
  return state.kind === 'exampleMissing' || state.kind === 'fontsMissing' || state.kind === 'fontsFailed' || (state.kind === 'svgExportRefused' && state.code === 'AF-EXPORT-007');
}

/**
 * `state`, but a file that did not come is said once the site has answered
 * whether it has another build, and as that where it has: said once, with
 * the cause it has. Until then the message before it stays.
 */
export function useKnownCause(state: DocumentState, site: SiteUpdate = siteUpdate): DocumentState {
  const [answer, setAnswer] = useState<{ of: DocumentState; said: DocumentState } | null>(null);
  useEffect(() => {
    if (!notFetched(state)) return;
    let current = true;
    void site.ask().then((updated) => {
      if (current) setAnswer({ of: state, said: updated ? { kind: 'updatedMeanwhile' } : state });
    });
    return () => {
      current = false;
    };
  }, [state, site]);
  const before = useRef<DocumentState>(state);
  const said = !notFetched(state) ? state : answer?.of === state ? answer.said : before.current;
  before.current = said;
  return said;
}
