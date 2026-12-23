// The Japanese faces on their way after the start (#1124): the browser
// fetches them once the interface turns to Japanese or a case needs them,
// and draws such a case only once they are in. Meanwhile, after 300 ms (as an
// open is shown), the status bar shows their bytes as they arrive, with the
// start's progress (startProgress.ts) and DATUM's bar. A failure is said by
// what waited for them; the bar goes.

import { useEffect, useState, useSyncExternalStore } from 'react';
import { ProgressBar } from '../design';
import type { FacesWait } from '../core/facesOnDemand';
import type { MessageKey } from '../i18n/messages';
import { OPENING_SHOWN_AFTER } from './OpeningProgress';
import { percent, phase, type StartProgress, type StartSnapshot } from '../core/startProgress';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Whether `snapshot` is a fetch on its way: begun since `first`, the store as it was made, and neither done nor failed. */
export function facesFetching(snapshot: StartSnapshot, first: StartSnapshot): boolean {
  return snapshot !== first && phase(snapshot) === 'loading';
}

/**
 * Whether the faces are on their way and have been for 300 ms, and the
 * percentage of their bytes (null while a size is not known).
 */
export function useFacesShown(progress: StartProgress | undefined): { shown: boolean; value: number | null } {
  const snapshot = useSyncExternalStore(progress?.subscribe ?? noStore, progress?.snapshot ?? noSnapshot);
  const [first] = useState(snapshot);
  const fetching = progress !== undefined && facesFetching(snapshot, first);
  const [shownFor, setShownFor] = useState<StartSnapshot | null>(null);
  useEffect(() => {
    if (!fetching) return;
    const timer = setTimeout(() => setShownFor(first), OPENING_SHOWN_AFTER);
    return () => {
      clearTimeout(timer);
      setShownFor(null);
    };
  }, [fetching, first]);
  return { shown: fetching && shownFor !== null, value: percent(snapshot) };
}

/** Whether the diagram waits for the faces (facesOnDemand.ts): what an open says it waits for. */
export function useFacesWaiting(wait: FacesWait | undefined): boolean {
  return useSyncExternalStore(wait?.subscribe ?? noStore, wait?.waiting ?? notWaiting);
}

const notWaiting = () => false;
const noStore = () => () => undefined;
const EMPTY: StartSnapshot = { files: {}, movedAt: 0, failed: false };
const noSnapshot = () => EMPTY;

/**
 * The faces' progress in the status bar, on its own: while an open waits
 * for them, the open's progress says so instead (OpeningProgress.tsx), so
 * one bar tells what the open waits for.
 */
export function FacesProgress({ value, t }: { value: number | null; t: T }) {
  return (
    <div className="af-faces-progress" data-testid="faces-progress">
      <ProgressBar
        inline
        label={t('fontsLoading')}
        value={value ?? 0}
        indeterminate={value === null}
        indeterminateLabel={t('startupLoading')}
        longestValueLabel="100%"
      />
    </div>
  );
}
