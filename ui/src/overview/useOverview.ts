// The overview read from the core while it is shown (#1488): again at each
// revision of the case or the review, what was read before staying until then.

import { useEffect, useState } from 'react';
import type { ChangeImpact, Core, Diagram, Overview } from '../core/Core';

export function useOverview(core: Core | null, shown: boolean, version: string): Overview | null {
  const [read, setRead] = useState<Overview | null>(null);
  useEffect(() => {
    if (!core || !shown) {
      setRead(null);
      return;
    }
    let current = true;
    core.overview().then(
      (overview) => {
        if (current) setRead(overview);
      },
      () => undefined,
    );
    return () => {
      current = false;
    };
  }, [core, shown, version]);
  return read;
}

/** The pictures of `ids`, modules' or nodes', at the case's `version`. */
export function usePictures(core: Core, ids: readonly string[], version: string): ReadonlyMap<string, Diagram> {
  const [read, setRead] = useState<ReadonlyMap<string, Diagram>>(new Map());
  const wanted = JSON.stringify(ids);
  useEffect(() => {
    let current = true;
    const asked = JSON.parse(wanted) as string[];
    if (asked.length === 0) {
      setRead(new Map());
      return;
    }
    core.overviewPictures(asked).then(
      (pictures) => {
        if (current) setRead(new Map(pictures?.map((picture) => [picture.id, picture.diagram]) ?? []));
      },
      () => undefined,
    );
    return () => {
      current = false;
    };
  }, [core, wanted, version]);
  return read;
}

/** What the change file held affects (#1489), again at each `version`; null while `held` is false, or with nothing read yet. */
export function useImpact(core: Core | null, held: boolean, version: string): ChangeImpact | null {
  const [read, setRead] = useState<ChangeImpact | null>(null);
  useEffect(() => {
    if (!core || !held) {
      setRead(null);
      return;
    }
    let current = true;
    core.changeImpact().then(
      (impact) => {
        if (current) setRead(impact);
      },
      () => undefined,
    );
    return () => {
      current = false;
    };
  }, [core, held, version]);
  return read;
}
