// The Assurance Overview's component as a view of the centre
// (docs/roadmap/interface-views.md): what it reads of the core, and its state
// for the file open, which looking at the diagram keeps. It is there while a
// file is open and, not shown, draws nothing and asks the core nothing. What
// is shown in the centre is the workspace's to say; another file starts it
// anew, by its `key`.

import { useEffect, useImperativeHandle, useMemo, useRef, useState } from 'react';
import { clientName } from '../agents/agentNames';
import type { CentreViewProps } from '../shared/centreView';
import { CHANGES_BYTES_MAX, changesTooLarge, readCapped } from '../shell/fileCaps';
import { suggestedElsewhere } from './change';
import type { ChangeShown } from './ChangeView';
import { OverviewView } from './OverviewView';
import { useImpact, useOverview } from './useOverview';
import { overviewWords } from './words';

/** Review ▸ Open Change File…, by its action. */
export const OPEN_CHANGES = 'openChanges';

/** What the user made of the change file held: which of it and the review is shown, the reports opened, and the reasons typed for a decision and not recorded. */
interface Looked {
  at: number;
  shown: ChangeShown;
  opened: ReadonlySet<string>;
  drafts: ReadonlyMap<string, string>;
}

const looked = (at: number): Looked => ({ at, shown: 'change', opened: new Set(), drafts: new Map() });

export function OverviewCentre({ core, shown, actions, show, version, language, title, outline, descriptions, packages, showElement, showModule, openPanel, review, changeFile }: CentreViewProps) {
  const t = useMemo(() => overviewWords(language), [language]);
  const client = (name: string) => clientName(name, t);
  const overview = useOverview(core, shown, version);
  // The change file held (#1489), counted from 1 so that another in its place is read; 0 with none.
  const [changeAt, setChangeAt] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  // Held, never written to the file. Only once it is does the overview show
  // itself: a dialog cancelled or a file refused leaves the user where they were.
  const openChanges = async (read: Parameters<typeof changeFile.open>[0]) => {
    if (!(await changeFile.open(read))) return;
    setChangeAt((at) => at + 1);
    show();
  };
  useImperativeHandle(actions, () => ({
    [OPEN_CHANGES]: () => {
      const dialog = core.openChangesDialog;
      if (dialog) void openChanges(() => dialog());
      else input.current?.click();
    },
  }));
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

  return (
    <>
      {/* There also while the overview is hidden: what the menu's entry presses in a browser. A case opened while its dialog is up ends it, as in the desktop: the file was chosen for the one before. */}
      <input
        ref={input}
        type="file"
        accept=".json"
        hidden
        data-testid="open-changes-file"
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = '';
          if (!file) return;
          // One over its cap is refused by its size, unread (SD14).
          void openChanges((on) => readCapped(file, CHANGES_BYTES_MAX).then((read) => (read.kind === 'bytes' ? on.openChangesBytes(read.bytes) : changesTooLarge())));
        }}
      />
      {shown && (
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
                  onClose: () => {
                    setChangeAt(0);
                    void changeFile.close();
                  },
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
      )}
    </>
  );
}
