// The welcome page: what the window shows while no file is open (#1486). It
// says what the application is, on one side, and starts work in one click on
// the other. With no recent file the example and the user's own agent lead;
// with some, they do, and nothing else is filled. One block of panel on the
// frame, in DATUM's parts. A file dragged over the window outlines the
// block, which takes it (R11 of docs/roadmap/ui-text.md), and what a pattern
// is and what the browser keeps are behind a (?).
//
// Its words claim no more than is built: the agent is the user's own, over
// MCP, no model is built in, and nothing here says a review shows a system
// to be safe.

import { Fragment, useLayoutEffect, useRef, useState, type DragEvent, type ReactNode, type RefObject } from 'react';
import type { RecentFile } from '../core/Core';
import { storedDate } from '../shared/storedDate';
import { BrandMark } from './BrandMark';
import { buildLine } from './build';
import { AgentIcon, BookOpen, Button, ClipboardCheck, FilePlus, FileText, FolderOpen, HelpTip, LayoutTemplate, ListBox, MessagesSquare, Workflow } from '../design';
import type { Language, MessageKey } from '../i18n/messages';
import { newCaseKeyShortcuts, newCaseShortcut as newCaseKey, openKeyShortcuts, openShortcut } from './shortcuts';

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
  /** The agents dialog, where the user's own agent is set up; none where the shell has no agents. */
  onAgents: (() => void) | null;
  recent: readonly RecentFile[];
  /** Whether the list has been read, so an empty one means there are none. */
  recentRead: boolean;
  onRecent: (id: string) => void;
  onClearRecent: () => void;
  /** The list holds copies of the files (the browser), which the page says. */
  keepsCopies: boolean;
  /** What was last chosen here, kept while the page is away: a file that does not open brings the page back, and focus to it (#1571). */
  chosen: RefObject<WelcomeChoice | null>;
  /** Cancel can bring us here without a choice on this page. */
  cancelled: boolean;
}

/** A choice of the welcome page that opens something: a button by its `data-start`, or a recent file. */
export type WelcomeChoice = { start: string } | { recent: string };

/** What the application is for, in the order of the work. */
const CAPABILITIES = [
  { icon: Workflow, name: 'capabilityBuild', about: 'capabilityBuildAbout' },
  { icon: ClipboardCheck, name: 'capabilityReview', about: 'capabilityReviewAbout' },
  { icon: MessagesSquare, name: 'capabilityChallenge', about: 'capabilityChallengeAbout' },
] as const;

/** Whether a drag carries files: a drag of text or of a link is not dropped here. */
function carriesFiles(event: DragEvent): boolean {
  return Array.from(event.dataTransfer?.types ?? []).includes('Files');
}

/**
 * The folder a recent file is in, from its path: the name beside it says
 * the rest (#1079). A path that does not end in the name is shown whole.
 */
export function folderOf(location: string, name: string): string {
  if (name === '' || !location.endsWith(name)) return location;
  const folder = location.slice(0, location.length - name.length);
  const last = folder.at(-1);
  if (last !== '/' && last !== '\\') return location;
  // A root keeps its separator: `/`, `C:\`, `\\?\C:\`.
  const trimmed = folder.slice(0, -1);
  return trimmed === '' || /^(\\\\\?\\)?[A-Za-z]:$/.test(trimmed) ? folder : trimmed;
}

/** Where a folder may break first: after each separator. */
const PATH_BREAKS = /(?<=[\\/])/;
/** Where a headline in Japanese may break: at each `|` its message marks, which is not shown. */
const PHRASE_BREAKS = /\|/;
/** Where a file's name may break first: after an underscore, a full stop or a hyphen. */
const NAME_BREAKS = /(?<=[_.-])/;

/**
 * `text` with a place to break after each of `after`, so a folder wraps
 * between its parts and a name between its words, before either breaks
 * inside one; the rest may still break anywhere, as a word longer than the
 * line must. The words heard are the same.
 */
function breakable(text: string, after: RegExp): ReactNode {
  const parts = text.split(after);
  return parts.map((part, index) => (
    <Fragment key={index}>
      {part}
      {index < parts.length - 1 && <wbr />}
    </Fragment>
  ));
}

/** A word of a folder's name that a browser would break after a hyphen, short enough for any line. */
const HYPHENED = /([^\s\\/]*-[^\s\\/]*)/;
const HYPHENED_WHOLE_MAX = 20;

/**
 * The folder `path`, broken first after its separators and between words:
 * "2026-12" is kept whole, which a browser would end a line inside. A word
 * longer than a line may have to be is left to break. The words heard are
 * the same: each piece stays inline.
 */
function folder(path: string): ReactNode {
  return path.split(PATH_BREAKS).map((part, index) => (
    <Fragment key={index}>
      {index > 0 && <wbr />}
      {part.split(HYPHENED).map((piece, at) =>
        piece.includes('-') && piece.length <= HYPHENED_WHOLE_MAX ? (
          <span key={at} className="af-recent-whole">
            {piece}
          </span>
        ) : (
          piece
        ),
      )}
    </Fragment>
  ));
}

/** `text` with no break between its words: "8 nodes" stays one piece. */
function unbroken(text: string): string {
  return text.replaceAll(' ', '\u00a0');
}

/** When a file was opened, as a date in the interface language. */
export function openedOn(openedAt: number, language: Language): string | null {
  const date = storedDate(openedAt);
  return date && new Intl.DateTimeFormat(language, { dateStyle: 'medium' }).format(date);
}

export function Welcome({ t, language, ready, onOpen, onNewCase, onNewPattern, newCaseShortcut, onExample, onAgents, recent, recentRead, onRecent, onClearRecent, keepsCopies, chosen, cancelled }: WelcomeProps) {
  // The page goes while a file opens, and the focus with it. Back because
  // the file did not open, it focuses what was chosen, or Open where a
  // recent file has gone from the list (#1571).
  const page = useRef<HTMLDivElement>(null);
  const recentNow = useRef(recent);
  useLayoutEffect(() => {
    recentNow.current = recent;
  }, [recent]);
  const open = useRef<HTMLButtonElement>(null);
  useLayoutEffect(() => {
    // A cancelled startup or replacement open has no Welcome choice.
    // The Cancel button just disappeared, so give the user Open again.
    const last = chosen.current ?? (cancelled ? { start: 'open' } : null);
    chosen.current = null;
    if (last === null || (document.activeElement !== null && document.activeElement !== document.body)) return;
    const file = 'recent' in last ? recentNow.current.findIndex((each) => each.id === last.recent) : -1;
    const wanted = 'start' in last ? `[data-start="${last.start}"]` : `.af-welcome-recent [role="option"][data-index="${file}"]`;
    (page.current?.querySelector<HTMLElement>(wanted) ?? open.current)?.focus();
    // Only as the page comes back.
  }, [chosen, cancelled]);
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
  const returning = recent.length > 0;
  // Between the core starting and its list, neither page is shown, so a
  // returning user never sees the first page flash by.
  const waiting = ready && !recentRead;
  const openAction = (
    <div className="af-welcome-action">
      <Button ref={open} data-start="open" icon={<FolderOpen aria-hidden="true" />} onClick={onOpen} unavailable={!ready} aria-keyshortcuts={openKeyShortcuts()}>
        {t('openFile')}
      </Button>
      {/* The key the File menu shows for the same command. */}
      <kbd className="af-welcome-shortcut">{openShortcut()}</kbd>
    </div>
  );
  const newCaseAction = (
    <div className="af-welcome-action">
      <Button data-start="case" icon={<FilePlus aria-hidden="true" />} onClick={onNewCase} unavailable={!ready} aria-keyshortcuts={newCaseShortcut ? newCaseKeyShortcuts() : undefined}>
        {t('newCase')}
      </Button>
      {newCaseShortcut && <kbd className="af-welcome-shortcut">{newCaseKey()}</kbd>}
    </div>
  );
  const newPatternAction = (
    <div className="af-welcome-action">
      <Button data-start="pattern" icon={<LayoutTemplate aria-hidden="true" />} onClick={onNewPattern} unavailable={!ready} data-testid="welcome-new-pattern">
        {t('newPattern')}
      </Button>
      <HelpTip label={t('newPatternAbout')} text={t('newPatternHint')} data-testid="welcome-new-pattern-tip" />
    </div>
  );
  // Leads the first page, as it needs no file and no knowledge; beside a
  // list of the user's own files nothing is filled, and the list leads.
  const exampleButton = (
    <Button
      data-start="example"
      variant={returning ? undefined : 'primary'}
      icon={<BookOpen aria-hidden="true" />}
      onClick={onExample}
      unavailable={!ready}
      aria-describedby={returning ? undefined : 'af-welcome-example-about'}
    >
      {t('openExample')}
    </Button>
  );
  const agentButton = onAgents && (
    <Button icon={<AgentIcon aria-hidden="true" />} onClick={onAgents} unavailable={!ready} aria-describedby={returning ? undefined : 'af-welcome-agent-about'}>
      {t('connectAgent')}
    </Button>
  );
  return (
    // In the window's main landmark (#1068), as the case is.
    <div
      ref={page}
      className="af-welcome"
      data-testid="welcome"
      onClickCapture={(event) => {
        const start = (event.target as Element).closest<HTMLElement>('[data-start]')?.dataset.start;
        if (start !== undefined) chosen.current = { start };
      }}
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
        <div className="af-welcome-body">
          <header className="af-welcome-intro">
            <div className="af-welcome-lockup">
              {/* The product's mark, hidden: the heading beside it already names the product. */}
              <BrandMark className="af-welcome-mark" />
              <h1 id="af-welcome-title" className="af-welcome-title">
                Assurance Forge
              </h1>
            </div>
            <p className="af-welcome-statement">{breakable(t('welcomeStatement'), PHRASE_BREAKS)}</p>
            <p className="af-welcome-lead">{t('welcomeLead')}</p>
          </header>
          {/* Before the capabilities in the page's order, so in one column the
              work is reached first; they hold nothing to focus. */}
          {/* Each section has a key: without one React turns a button of the
              list into one of the first page, with the focus it had. */}
          <div className="af-welcome-work" data-waiting={waiting || undefined}>
            {returning ? (
              <>
                <section key="files" className="af-welcome-files" aria-labelledby="af-welcome-recent">
                  <div className="af-welcome-heading-row">
                    <div className="af-welcome-heading-name">
                      <h2 id="af-welcome-recent" className="af-welcome-heading">
                        {t('recentFiles')}
                      </h2>
                      {/* What the browser keeps, beside the heading rather than in it (W5). */}
                      {keepsCopies && <HelpTip label={t('recentCopiesAbout')} text={t('recentCopies')} data-testid="welcome-recent-tip" />}
                    </div>
                    <div className="af-welcome-heading-action">{openAction}</div>
                  </div>
                  {/* A list of things to open (DATUM's ListBox with an action, #1066):
                      the arrows, Home and End only move, and Enter, Space or a
                      click opens the file that has the focus. */}
                  <ListBox
                    label={t('recentFiles')}
                    className="af-welcome-recent"
                    onAction={(id) => {
                      chosen.current = { recent: id };
                      onRecent(id);
                    }}
                    items={recent.map((file) => {
                      const date = file.location === null ? openedOn(file.openedAt, language) : null;
                      const where = file.location !== null ? folderOf(file.location, file.name) : date ? t('recentOpened', { date }) : t('dateUnavailable');
                      // Heard as one name until DATUM's items take a description
                      // (lasrod/datum-ui#136): the parts kept apart by a pause
                      // only a screen reader hears (#1079).
                      const pause = <span className="af-visually-hidden">{t('recentPause')}</span>;
                      return {
                        value: file.id,
                        icon: <FileText aria-hidden="true" />,
                        label: (
                          <span className="af-recent">
                            <span className="af-recent-name">
                              {breakable(file.name, NAME_BREAKS)}
                              {pause}
                            </span>
                            {/* Whole, wrapped as the name is: nothing is behind a pointer (#1078). */}
                            <span className="datum-meta af-recent-where">
                              {folder(where)}
                              {pause}
                            </span>
                          </span>
                        ),
                        // On one line where there is room: beside a long folder it
                        // would shrink to a word a line. Where the block is narrow
                        // it gives way between the counts, never inside one (#1078).
                        meta: <span className="af-tree-meta">{t('recentMeta', { nodes: unbroken(t('countNodes', { count: file.nodes })), edges: unbroken(t('countEdges', { count: file.edges })) })}</span>,
                        disabled: !ready,
                      };
                    })}
                  />
                  <div className="af-welcome-foot">
                    <Button variant="ghost" onClick={clearRecent}>
                      {t('clearRecent')}
                    </Button>
                  </div>
                </section>
                <section key="start" className="af-welcome-start" aria-labelledby="af-welcome-start">
                  <h2 id="af-welcome-start" className="af-welcome-heading">
                    {t('start')}
                  </h2>
                  <div className="af-welcome-actions">
                    {newCaseAction}
                    {newPatternAction}
                    {exampleButton}
                    {agentButton}
                  </div>
                </section>
              </>
            ) : (
              <section key="first" className="af-welcome-start" aria-labelledby="af-welcome-start">
                <h2 id="af-welcome-start" className="af-welcome-heading">
                  {t('start')}
                </h2>
                <div className="af-welcome-lead-action">
                  {exampleButton}
                  <p id="af-welcome-example-about">{t('exploreExampleAbout')}</p>
                </div>
                {agentButton && (
                  <div className="af-welcome-lead-action">
                    {agentButton}
                    <p id="af-welcome-agent-about">{t('connectAgentAbout')}</p>
                  </div>
                )}
                <div className="af-welcome-actions af-welcome-own">
                  {newCaseAction}
                  {openAction}
                  {newPatternAction}
                </div>
              </section>
            )}
          </div>
          <section className="af-welcome-capabilities" aria-labelledby="af-welcome-capabilities">
            {/* Seen in the three under it; heard, it says what they are. */}
            <h2 id="af-welcome-capabilities" className="af-visually-hidden">
              {t('capabilities')}
            </h2>
            <ul>
              {CAPABILITIES.map(({ icon: Icon, name, about }) => (
                <li key={name}>
                  <Icon aria-hidden="true" />
                  <div>
                    <h3>{t(name)}</h3>
                    <p>{t(about)}</p>
                  </div>
                </li>
              ))}
            </ul>
          </section>
          <footer className="datum-meta af-welcome-footer">
            <p>{t('welcomeStandards')}</p>
            {/* Which build this is (#562): the version, the commit's date, the commit. */}
            <p data-testid="welcome-build">{buildLine(t)}</p>
          </footer>
        </div>
      </div>
    </div>
  );
}
