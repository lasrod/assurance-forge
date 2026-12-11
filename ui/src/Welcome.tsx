// The welcome page: what the window shows while no file is open. It starts
// work in one click: open a file, start a new case, open the example, or
// open a recent file again. One block of panel on the frame, in DATUM's
// parts: the product's name over a line, buttons for the actions, a list
// for the files. No sentence under the buttons (W1 to W5 of
// docs/roadmap/ui-text.md): a file dragged over the window outlines the
// block, which takes it (R11), and what a pattern is and what the browser
// keeps are behind a (?).

import { useLayoutEffect, useRef, useState, type DragEvent } from 'react';
import type { RecentFile } from './core/Core';
import { Button, FilePlus, FileText, FolderOpen, HelpTip, ListBox } from './design';
import type { Language, MessageKey } from './i18n/messages';
import { newCaseKeyShortcuts, newCaseShortcut as newCaseKey, openKeyShortcuts, openShortcut } from './shortcuts';
// The application's mark (assets/icon.png), 96 px high: drawn at 48.
import markUrl from './welcome-mark.png';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

interface WelcomeProps {
  t: T;
  language: Language;
  /** Nothing can be opened into until the core has started. */
  ready: boolean;
  onOpen: () => void;
  /** A new case, with one Goal to build under (W51). */
  onNewCase: () => void;
  onNewPattern: () => void;
  /** Whether the window hands Ctrl+N (⌘N) to the page, so the page shows it. */
  newCaseShortcut: boolean;
  onExample: () => void;
  recent: readonly RecentFile[];
  onRecent: (id: string) => void;
  onClearRecent: () => void;
  /** The list holds copies of the files (the browser), which the page says. */
  keepsCopies: boolean;
}

/** Whether a drag carries files: a drag of text or of a link is not dropped here. */
function carriesFiles(event: DragEvent): boolean {
  return Array.from(event.dataTransfer?.types ?? []).includes('Files');
}

/** When a file was opened, as a date in the interface language. */
export function openedOn(openedAt: number, language: Language): string {
  return new Intl.DateTimeFormat(language, { dateStyle: 'medium' }).format(new Date(openedAt));
}

export function Welcome({ t, language, ready, onOpen, onNewCase, onNewPattern, newCaseShortcut, onExample, recent, onRecent, onClearRecent, keepsCopies }: WelcomeProps) {
  // A file dragged over the page outlines the block (R11). The window takes
  // the drop; entering and leaving each child is counted, so the outline
  // stays while the pointer crosses them.
  const [dragging, setDragging] = useState(false);
  const inside = useRef(0);
  // Clearing the list takes the button with it: focus goes to Open, which
  // stays, rather than to the page (#1065). The status line says it is done.
  // Once the list is gone, so a clear that fails leaves focus where it was.
  // The list comes back from the core after each clear, emptied or not: the
  // clear is over then, so a list emptied later for another reason moves nothing.
  const open = useRef<HTMLButtonElement>(null);
  const clearing = useRef(false);
  const clearRecent = () => {
    // Before the core has started there is nothing to clear, and no list comes back.
    if (!ready) return;
    clearing.current = true;
    onClearRecent();
  };
  useLayoutEffect(() => {
    if (!clearing.current) return;
    clearing.current = false;
    if (recent.length > 0) return;
    const active = document.activeElement;
    if (active === null || active === document.body) open.current?.focus();
  }, [recent]);
  const leave = () => {
    inside.current = 0;
    setDragging(false);
  };
  return (
    <main
      className="af-welcome"
      aria-labelledby="af-welcome-title"
      data-testid="welcome"
      onDragEnter={(event) => {
        if (!carriesFiles(event)) return;
        inside.current += 1;
        setDragging(true);
      }}
      onDragLeave={(event) => {
        if (!carriesFiles(event)) return;
        inside.current = Math.max(0, inside.current - 1);
        if (inside.current === 0) setDragging(false);
      }}
      // The window opens the file: the outline goes with the drag.
      onDropCapture={leave}
      onDragEndCapture={leave}
    >
      <div className="af-welcome-block" data-dropping={dragging || undefined}>
        <header className="af-welcome-header">
          {/* Decoration: the heading beside it already names the product. */}
          <img className="af-welcome-mark" src={markUrl} alt="" width={93} height={96} />
          <div className="af-welcome-name">
            <h1 id="af-welcome-title" className="af-welcome-title">
              Assurance Forge
            </h1>
            <p className="af-welcome-tagline">{t('tagline')}</p>
          </div>
        </header>
        <div className="af-welcome-columns">
          <section className="af-welcome-start" aria-labelledby="af-welcome-start">
            <h2 id="af-welcome-start" className="af-welcome-heading">
              {t('start')}
            </h2>
            <ul className="af-welcome-actions">
              <li>
                <div className="af-welcome-action">
                  <Button
                    ref={open}
                    variant="primary"
                    icon={<FolderOpen aria-hidden="true" />}
                    onClick={onOpen}
                    unavailable={!ready}
                    aria-keyshortcuts={openKeyShortcuts()}
                  >
                    {t('openFile')}
                  </Button>
                  {/* The key the File menu shows for the same command. */}
                  <kbd className="af-welcome-shortcut">{openShortcut()}</kbd>
                </div>
              </li>
              <li>
                <div className="af-welcome-action">
                  <Button
                    icon={<FilePlus aria-hidden="true" />}
                    onClick={onNewCase}
                    unavailable={!ready}
                    aria-keyshortcuts={newCaseShortcut ? newCaseKeyShortcuts() : undefined}
                  >
                    {t('newCase')}
                  </Button>
                  {newCaseShortcut && <kbd className="af-welcome-shortcut">{newCaseKey()}</kbd>}
                </div>
              </li>
              <li>
                <div className="af-welcome-action">
                  <Button icon={<FilePlus aria-hidden="true" />} onClick={onNewPattern} unavailable={!ready} data-testid="welcome-new-pattern">
                    {t('newPattern')}
                  </Button>
                  <HelpTip label={t('newPatternAbout')} text={t('newPatternHint')} data-testid="welcome-new-pattern-tip" />
                </div>
              </li>
              <li>
                <div className="af-welcome-action">
                  <Button icon={<FileText aria-hidden="true" />} onClick={onExample} unavailable={!ready}>
                    {t('openExample')}
                  </Button>
                </div>
              </li>
            </ul>
          </section>
          <section className="af-welcome-files" aria-labelledby="af-welcome-recent">
            <div className="af-welcome-heading-row">
              <h2 id="af-welcome-recent" className="af-welcome-heading">
                {t('recentFiles')}
              </h2>
              {/* What the browser keeps, beside the heading rather than in it (W5). */}
              {keepsCopies && recent.length > 0 && <HelpTip label={t('recentCopiesAbout')} text={t('recentCopies')} data-testid="welcome-recent-tip" />}
            </div>
            {recent.length === 0 ? (
              <p className="af-welcome-empty">{t('noRecent')}</p>
            ) : (
              <>
                {/* A list of things to open (DATUM's ListBox with an action, #1066):
                    the arrows, Home and End only move, and Enter, Space or a
                    click opens the file that has the focus. */}
                <ListBox
                  label={t('recentFiles')}
                  className="af-welcome-recent"
                  onAction={onRecent}
                  items={recent.map((file) => {
                    const where = file.location ?? openedOn(file.openedAt, language);
                    return {
                      value: file.id,
                      icon: <FileText aria-hidden="true" />,
                      label: (
                        <span className="af-recent">
                          <span className="af-recent-name">{file.name}</span>
                          {/* A long path is cut short; pointing at it shows the rest. */}
                          <span className="datum-meta af-recent-where" title={where}>
                            {where}
                          </span>
                        </span>
                      ),
                      // On one line: beside a long path it would shrink to a word a line.
                      meta: <span className="af-tree-meta">{t('recentMeta', { nodes: t('countNodes', { count: file.nodes }), edges: t('countEdges', { count: file.edges }) })}</span>,
                      disabled: !ready,
                    };
                  })}
                />
                <div className="af-welcome-foot">
                  <Button variant="ghost" onClick={clearRecent}>
                    {t('clearRecent')}
                  </Button>
                </div>
              </>
            )}
          </section>
        </div>
      </div>
    </main>
  );
}
