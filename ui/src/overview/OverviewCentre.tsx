// The Assurance Overview as a part of the workspace (step 1 of
// docs/roadmap/interface-views.md): what it reads of the core, and its state
// for the file open, which looking at the diagram keeps. It is there while a
// file is open and, not shown, draws nothing and asks the core nothing. What
// is shown in the centre is the workspace's to say; another file starts it
// anew, by its `key`.

import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import type { Core, KeptSuggestion } from '../core/Core';
import { suggestedElsewhere } from './change';
import type { ChangeShown, Deciding } from './ChangeView';
import { OverviewView, type OverviewViewProps } from './OverviewView';
import { useImpact, useOverview } from './useOverview';

/** What the user made of the change file held: which of it and the review is shown, the reports opened, and the reasons typed for a decision and not recorded. */
interface Looked {
  at: number;
  shown: ChangeShown;
  opened: ReadonlySet<string>;
  drafts: ReadonlyMap<string, string>;
}

const looked = (at: number): Looked => ({ at, shown: 'change', opened: new Set(), drafts: new Map() });

interface OverviewCentreProps extends Omit<OverviewViewProps, 'core' | 'overview' | 'change' | 'others'> {
  core: Core | null;
  shown: boolean;
  /** The change file held (#1489), counted from 1 so that another in its place is read; 0 with none. */
  changeAt: number;
  onCloseChange: () => void;
  /** What agents suggested, of any change file. */
  suggestions: readonly KeptSuggestion[] | undefined;
  decide: Deciding['decide'];
  undecide: Deciding['undecide'];
  accept: Deciding['accept'];
  dismiss: (report: Pick<KeptSuggestion, 'question' | 'name'> & { artifact: string }, suggestion: KeptSuggestion['suggestion']) => Promise<string | null>;
  client: (name: string) => string;
  recordedAs: ReactNode;
  time: (at: number) => string;
}

export function OverviewCentre({ core, shown, changeAt, onCloseChange, suggestions, decide, undecide, accept, dismiss, client, recordedAs, time, ...view }: OverviewCentreProps) {
  const { version } = view;
  const overview = useOverview(core, shown, version);
  const held = changeAt > 0;
  const impact = useImpact(core, shown && held, `${version}|${changeAt}`);
  const [kept, setLook] = useState(() => looked(changeAt));
  // Another change file, or none, starts what was made of the last one anew.
  const look = kept.at === changeAt ? kept : looked(changeAt);
  if (look !== kept) setLook(look);
  // Not while the file held is still read: which are for another change is not known until then.
  const others = useMemo(() => (held && !impact ? [] : suggestedElsewhere(suggestions ?? [], held ? impact : null)), [held, impact, suggestions]);
  // The overview opened for a change file takes the focus once it says what it affects.
  const changeFocus = useRef(false);
  useEffect(() => {
    changeFocus.current = changeAt > 0;
  }, [changeAt]);
  useEffect(() => {
    const heading = changeFocus.current && impact ? document.getElementById('overview-change') : null;
    if (!heading) return;
    changeFocus.current = false;
    heading.focus();
  }, [impact, overview]);

  if (!shown || !core) return null;
  return (
    <OverviewView
      {...view}
      core={core}
      overview={overview}
      others={{ suggestions: others, client, dismiss: ({ report, question, name, suggestion }) => dismiss({ artifact: report, question, name }, suggestion) }}
      change={
        held && impact
          ? {
              impact,
              shown: look.shown,
              onShown: (shown) => setLook((now) => ({ ...now, shown })),
              onClose: onCloseChange,
              opened: look.opened,
              onOpen: (id) =>
                setLook((now) => {
                  const opened = new Set(now.opened);
                  if (!opened.delete(id)) opened.add(id);
                  return { ...now, opened };
                }),
              deciding: {
                decide,
                undecide,
                accept,
                dismiss,
                client,
                drafts: look.drafts,
                onDraft: (question, reason) =>
                  setLook((now) => {
                    const drafts = new Map(now.drafts);
                    if (reason === null) drafts.delete(question);
                    else drafts.set(question, reason);
                    return { ...now, drafts };
                  }),
                recordedAs,
                time,
              },
            }
          : null
      }
    />
  );
}
