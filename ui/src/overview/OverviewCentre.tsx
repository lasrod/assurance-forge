// The Assurance Overview's component as a view of the centre
// (docs/roadmap/interface-views.md): what it reads of the core, and its state
// for the file open, which looking at the diagram keeps. It is there while a
// file is open and, not shown, draws nothing and asks the core nothing. What
// is shown in the centre is the workspace's to say; another file starts it
// anew, by its `key`.

import { useEffect, useMemo, useRef, useState } from 'react';
import { clientName } from '../agents/agentNames';
import type { CentreViewProps } from '../shared/centreView';
import { suggestedElsewhere } from './change';
import type { ChangeShown } from './ChangeView';
import { OverviewView } from './OverviewView';
import { useImpact, useOverview } from './useOverview';
import { overviewWords } from './words';

/** What the user made of the change file held: which of it and the review is shown, the reports opened, and the reasons typed for a decision and not recorded. */
interface Looked {
  at: number;
  shown: ChangeShown;
  opened: ReadonlySet<string>;
  drafts: ReadonlyMap<string, string>;
}

const looked = (at: number): Looked => ({ at, shown: 'change', opened: new Set(), drafts: new Map() });

export function OverviewCentre({ core, shown, version, language, title, outline, descriptions, packages, showElement, showModule, openPanel, review, changeFile }: CentreViewProps) {
  const t = useMemo(() => overviewWords(language), [language]);
  const client = (name: string) => clientName(name, t);
  const overview = useOverview(core, shown, version);
  const changeAt = changeFile.at;
  const held = changeAt > 0;
  const impact = useImpact(core, shown && held, `${version}|${changeAt}`);
  const [kept, setLook] = useState(() => looked(changeAt));
  // Another change file, or none, starts what was made of the last one anew.
  const look = kept.at === changeAt ? kept : looked(changeAt);
  if (look !== kept) setLook(look);
  // Not while the file held is still read: which are for another change is not known until then.
  const others = useMemo(() => (held && !impact ? [] : suggestedElsewhere(review.suggestions ?? [], held ? impact : null)), [held, impact, review.suggestions]);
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

  if (!shown) return null;
  return (
    <OverviewView
      core={core}
      overview={overview}
      outline={outline}
      descriptions={descriptions}
      packages={packages}
      title={title}
      version={version}
      t={t}
      onShow={showElement}
      onModule={showModule}
      onProblems={() => openPanel('problems')}
      onAsk={review.ask}
      unopened={review.unopened}
      others={{ suggestions: others, client, dismiss: ({ report, question, name, suggestion }) => review.dismiss({ artifact: report, question, name }, suggestion) }}
      change={
        held && impact
          ? {
              impact,
              shown: look.shown,
              onShown: (shown) => setLook((now) => ({ ...now, shown })),
              onClose: changeFile.close,
              opened: look.opened,
              onOpen: (id) =>
                setLook((now) => {
                  const opened = new Set(now.opened);
                  if (!opened.delete(id)) opened.add(id);
                  return { ...now, opened };
                }),
              deciding: {
                decide: review.decide,
                undecide: review.undecide,
                accept: review.accept,
                dismiss: review.dismiss,
                client,
                drafts: look.drafts,
                onDraft: (question, reason) =>
                  setLook((now) => {
                    const drafts = new Map(now.drafts);
                    if (reason === null) drafts.delete(question);
                    else drafts.set(question, reason);
                    return { ...now, drafts };
                  }),
                recordedAs: review.recordedAs,
                time: (at) => new Date(at).toLocaleString(language),
              },
            }
          : null
      }
    />
  );
}
