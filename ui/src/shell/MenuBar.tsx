// The menu bar: File, Edit, Element and View, on the way to the plan of
// docs/architecture/menu-bar.md (#1453), which replaces D9's File, Edit and View. Element
// is the selection's context menu, the same items. File starts a new case, opens a file, a recent one, saves what is open (Save As…
// where the shell has a save dialog), exports the diagram, and closes it.
// Edit undoes and redoes, and sets the user's name for reviews (RT10); adding is on the canvas's context menu. View holds the panels, each on or off for the user
// (Claims and evidence off at first, CS11), Development mode (DL18), and Appearance ▸ Theme and
// Language, as in the C++ application. At the bar's end, which build this is (#1266).

import { Fragment, type ReactNode } from 'react';
import type { RecentFile } from '../core/Core';
import type { ThemeChoice, Language, MessageKey } from '../i18n/messages';
import { BUILD, buildLabel, type BuildName } from './build';
import { MESSAGES } from '../i18n/messages';
import { AgentIcon, ExternalLink, MenuBar as DatumMenuBar, MenuBarMenu, MenuItem, MenuSection, MenuSeparator, Popover, StatusBarButton, Submenu } from '../design';
import { findNextShortcut, findPreviousShortcut, findShortcut, newCaseShortcut as newCaseKey, openShortcut, type FindCommand, redoShortcut, saveAsShortcut, saveShortcut, undoShortcut } from './shortcuts';

export interface PanelChoice {
  id: string;
  name: string;
}

interface MenuBarProps {
  t: (key: MessageKey) => string;
  canOpen: boolean;
  /** The core is still starting: why Open… is unavailable, if it is, said when it is chosen (UT5). */
  starting: boolean;
  onOpen: () => void;
  /** File ▸ New Case (W51), available as Open… is. */
  onNewCase: () => void;
  /** File ▸ New pattern… (W64). */
  onNewPattern: () => void;
  /** Whether the window hands Ctrl+N (⌘N) to the page, so the menu shows it. */
  newCaseShortcut: boolean;
  recent: readonly RecentFile[];
  onRecent: (id: string) => void;
  /**
   * File ▸ Import GSN Metamodel File… (GF-2): with why not, when the file
   * open is no GSN Metamodel file. Null, unavailable, while nothing is open.
   */
  importGsn?: { reason: string | null; onAction: () => void } | null;
  /** A file is open, so there is one to save and to close. */
  canClose: boolean;
  onClose: () => void;
  onSave: () => void;
  /** Why Save and Save As… are unavailable for the file open, or null when they are not: a file open read only (GF-1). */
  saveReason?: string | null;
  /** File ▸ Save As…, or null where the shell has no save dialog (the browser). */
  onSaveAs: (() => void) | null;
  /** Review ▸ Save Review, Save Review As… (null in the browser), Open Review… and Export Review as Markdown… (RR6, RR7, RR10; MB3). */
  onSaveReview: () => void;
  onSaveReviewAs: (() => void) | null;
  onOpenReview: () => void;
  /** The files the case cites by `href` (SF2 of docs/roadmap/modular-files.md); null when it cites none. */
  onLinkedFiles: (() => void) | null;
  /** Null until the review has been read: there is nothing to export yet. */
  onExportReview: (() => void) | null;
  /** File ▸ Export ▸ Diagram as SVG… (X1), while a file is open; `exportReason` says why it is unavailable, if it is (a proposal shown). */
  onExportSvg: () => void;
  exportReason: string | null;
  /** File ▸ Export ▸ Interactive Diagram… (X3), unavailable as Diagram as SVG… is. */
  onExportPage: () => void;
  /** File ▸ Export ▸ Diagram for a Website… (X5): the website kit. */
  onExportKit: () => void;
  /** What Undo and Redo can do now; null while nothing is open. */
  history: { canUndo: boolean; canRedo: boolean } | null;
  onUndo: () => void;
  onRedo: () => void;
  /** Edit ▸ Find…, Next Result, Previous Result and Back (#1918); null while nothing is open. */
  find: { hasResults: boolean; hasPlace: boolean; onCommand: (command: FindCommand) => void; onBack: () => void } | null;
  /** Review ▸ Your name for reviews… (RT10, MB3): the name what the user files and decides is recorded under. */
  onReviewerName: () => void;
  /** What the views of the centre add to the menus (docs/roadmap/interface-views.md, IV6), such as Review ▸ Open Change File… (#1489); `reason` says why one cannot be chosen now. */
  viewEntries: readonly { menu: 'review'; id: string; name: string; /** As a view's `letter` in `centre`. */ letter: string; reason: string | null; onAction: () => void }[];
  /** Help ▸ Open the Example (MB7): the welcome page's example case. */
  onExample: () => void;
  /** Help ▸ Keyboard Shortcuts… (MB7). */
  onShortcuts: () => void;
  /** Opens What's New, from Help and from the version in the bar (#1577). */
  onWhatsNew: () => void;
  /** Help ▸ About Assurance Forge… (MB7). */
  onAbout: () => void;
  /**
   * File ▸ Add a second language…, or Second language… once the case has
   * one (#1322, MB4): the language it is written in besides English, for the
   * session; with why not, when it cannot be chosen. Null while nothing is
   * open.
   */
  secondLanguage?: { has: boolean; reason: string | null; onAction: () => void } | null;
  /**
   * Every panel, and the ones on: in the workspace, in their docks, whether
   * their tab is chosen or their dock closed. Unchecked, a panel is not there
   * at all. Null while there is no workspace. `onSizes` opens Panel Sizes…
   * (#1295), and `sizesReason` says why it cannot be opened now.
   */
  panels: { all: readonly PanelChoice[]; on: readonly string[]; onChange: (on: string[]) => void; onSizes: () => void; sizesReason: string | null } | null;
  theme: ThemeChoice;
  onThemeChange: (theme: ThemeChoice) => void;
  language: Language;
  onLanguageChange: (language: Language) => void;
  /** Review ▸ Agents… (milestone 5, step 2, DL5; MB3); null where the shell has no link to agents. */
  onAgents: (() => void) | null;
  /** View ▸ Development mode (DL18): what is for developing the review, such as the review packet, is shown only while it is on. */
  development: boolean;
  onDevelopmentChange: (on: boolean) => void;
  hideRecent: boolean;
  onHideRecentChange: (on: boolean) => void;
  /** View ▸ Draw shared elements once (#996): a shared leaf drawn once, with a line from each node that uses it, rather than under each. */
  sharedOnce: boolean;
  onSharedOnceChange: (on: boolean) => void;
  /** View ▸ the views of the centre (#1488), such as the overview, and the diagram, each by its id; the diagram is a choice while a view is offered. */
  centre: { views: readonly { id: string; name: string; /** What its mnemonic is the first letter of: its English name. */ letter: string; offered: boolean }[]; shown: string; onChange: (id: string) => void };
  /**
   * Element (#1453, MB2): the selection's menu, the items its context menu
   * has, asked of the core when the menu opens. `items` is null while it is
   * closed; `checking` while the core has not answered; `unavailable` says
   * why a view offers nothing. Null while nothing is open.
   */
  element?: {
    items: ReactNode;
    checking: boolean;
    unavailable: string | null;
    onOpenChange: (open: boolean) => void;
    onAction: (id: string) => void;
  } | null;
  /**
   * Review (#1453, MB3): asking an agent about the element selected, each
   * null while no agent can be reached, and filing a finding on it; with why
   * not, when one cannot be. Null while nothing is open.
   */
  /**
   * The agents button at the bar's end (#1464): the state in words, its
   * glyph's tone, and why it waits, if it does. Null where the shell has no
   * link to agents.
   */
  agentsButton?: { label: string; tone: 'neutral' | 'success' | 'warning' | 'error'; unavailable: string | null; onClick: () => void } | null;
  /**
   * The beta stamp at the bar's end: how the link to report a problem opens
   * (the desktop's shell, or a new tab). Null, no stamp, where the build is
   * not a beta.
   */
  beta?: { report: Partial<Parameters<typeof ExternalLink>[0]> } | null;
  review?: {
    askReview: { reason: string | null; onAction: () => void } | null;
    askChallenge: { reason: string | null; onAction: () => void } | null;
    newFinding: { reason: string | null; onAction: () => void };
  } | null;
}

/**
 * The window's banner: a landmark, so a screen reader that moves by
 * landmark reaches the menus as it does the page and the status bar (#1068).
 */
/**
 * A menu's or an item's mnemonic (DATUM decisions/0073): the first letter of its English label, so English draws
 * no mark and typing reaches what English typeahead reaches, and Japanese shows it after the label, ファイル(F).
 */
const mnemonic = (key: MessageKey) => firstLetter(MESSAGES.en[key]);
const firstLetter = (label: string): string | undefined => /^[A-Za-z0-9]/.exec(label)?.[0];

export function MenuBar(props: MenuBarProps) {
  return (
    <header className="af-menubar">
      <Menus {...props} />
      <div className="af-menubar-end">
        {/* Whether agents are on, and which is at work, always in view (#1464): opens Agents…. */}
        {props.agentsButton && (
          <StatusBarButton
            tone={props.agentsButton.tone}
            unavailable={props.agentsButton.unavailable !== null}
            reason={props.agentsButton.unavailable ?? undefined}
            title={props.t('agentsStatusTip')}
            onClick={props.agentsButton.unavailable === null ? props.agentsButton.onClick : undefined}
            data-testid="agents-button"
          >
            {/* Found by its shape in every state, as the menus' agent items are. */}
            <AgentIcon aria-hidden="true" className="af-agents-button-icon" />
            {props.agentsButton.label}
          </StatusBarButton>
        )}
        {props.beta && <Beta t={props.t} report={props.beta.report} />}
        {/* Always there, so that a screenshot says which build it is of (#1266). */}
        <Build t={props.t} onWhatsNew={props.onWhatsNew} />
      </div>
    </header>
  );
}

/** Where a problem with the beta is reported. */
export const REPORT_PROBLEM = 'https://github.com/lasrod/assurance-forge/issues/new/choose';

/**
 * The beta stamp: says, on the pointer resting on it, that the application is
 * still being tested, and opens, on a click, where to report a problem.
 */
export function Beta({ t, report }: { t: MenuBarProps['t']; report: Partial<Parameters<typeof ExternalLink>[0]> }) {
  return (
    <Popover
      label={t('betaAbout')}
      placement="bottom"
      description={t('betaText')}
      trigger={
        <StatusBarButton tone="warning" title={t('betaTip')} className="af-beta" data-testid="beta">
          {t('betaStamp')}
        </StatusBarButton>
      }
    >
      <p className="af-beta-report">
        <ExternalLink href={REPORT_PROBLEM} {...report} data-testid="beta-report">
          {t('betaReport')}
        </ExternalLink>
      </p>
    </Popover>
  );
}

/**
 * Which build is running (#1266), and, pressed, what is new in it (#1577). A
 * release shows its version alone, so what the number is, is said to a
 * screen reader.
 */
export function Build({ t, build = BUILD, onWhatsNew }: { t: MenuBarProps['t']; build?: BuildName; onWhatsNew: () => void }) {
  return (
    <div className="datum-meta af-build">
      <StatusBarButton title={t('whatsNewTitle')} onClick={onWhatsNew} data-testid="build">
        {build.channel === 'release' && <span className="af-visually-hidden">{t('buildVersion')} </span>}
        {buildLabel(t, build).map((part, at) => (
          <Fragment key={at}>
            {at > 0 && ' · '}
            <span className="af-build-part">{part}</span>
          </Fragment>
        ))}
      </StatusBarButton>
    </div>
  );
}

function Menus({
  t,
  canOpen,
  starting,
  onOpen,
  onNewCase,
  onNewPattern,
  newCaseShortcut,
  recent,
  onRecent,
  importGsn = null,
  canClose,
  onClose,
  onSave,
  saveReason = null,
  onSaveAs,
  onSaveReview,
  onSaveReviewAs,
  onOpenReview,
  viewEntries,
  onLinkedFiles,
  onExportReview,
  onExportSvg,
  exportReason,
  onExportPage,
  onExportKit,
  history,
  onUndo,
  onRedo,
  find,
  onReviewerName,
  onExample,
  onShortcuts,
  onWhatsNew,
  onAbout,
  secondLanguage = null,
  panels,
  theme,
  onThemeChange,
  language,
  onLanguageChange,
  onAgents,
  development,
  onDevelopmentChange,
  hideRecent,
  onHideRecentChange,
  sharedOnce,
  onSharedOnceChange,
  centre,
  element = null,
  review = null,
}: MenuBarProps) {
  const inReview = viewEntries.filter((entry) => entry.menu === 'review');
  const viewOffered = centre.views.some((view) => view.offered);
  return (
    <DatumMenuBar label={t('menu')}>
      <MenuBarMenu id="file" label={t('file')} mnemonic={mnemonic('file')}>
        <MenuItem mnemonic={mnemonic('newCaseMenu')}
          id="newCase"
          shortcut={newCaseShortcut ? newCaseKey() : undefined}
          textValue={t('newCaseMenu')}
          unavailable={!canOpen}
          reason={!canOpen && starting ? t('starting') : undefined}
          onAction={onNewCase}
        >
          {t('newCaseMenu')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('newPatternMenu')}
          id="newPattern"
          textValue={t('newPatternMenu')}
          unavailable={!canOpen}
          reason={!canOpen && starting ? t('starting') : undefined}
          onAction={onNewPattern}
        >
          {t('newPatternMenu')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('open')}
          id="open"
          shortcut={openShortcut()}
          textValue={t('open')}
          unavailable={!canOpen}
          reason={!canOpen && starting ? t('starting') : undefined}
          onAction={onOpen}
        >
          {t('open')}
        </MenuItem>
        {recent.length > 0 ? (
          <Submenu id="recent" label={t('openRecent')} mnemonic={mnemonic('openRecent')}>
            {recent.map((file) => (
              <MenuItem key={file.id} id={`recent:${file.id}`} textValue={file.name} unavailable={!canOpen} onAction={() => onRecent(file.id)}>
                {file.name}
              </MenuItem>
            ))}
          </Submenu>
        ) : (
          <MenuItem mnemonic={mnemonic('openRecent')} id="recent" unavailable reason={t(hideRecent ? 'recentHidden' : 'noRecent')}>
            {t('openRecent')}
          </MenuItem>
        )}
        <MenuItem mnemonic={mnemonic('importGsnMenu')}
          id="importGsn"
          textValue={t('importGsnMenu')}
          unavailable={importGsn === null || importGsn.reason !== null}
          reason={importGsn?.reason ?? undefined}
          onAction={() => importGsn?.onAction()}
        >
          {t('importGsnMenu')}
        </MenuItem>
        <MenuSeparator />
        <MenuItem mnemonic={mnemonic('save')} id="save" shortcut={saveShortcut()} textValue={t('save')} unavailable={!canClose || saveReason !== null} reason={canClose && saveReason !== null ? saveReason : undefined} onAction={onSave}>
          {t('save')}
        </MenuItem>
        {onSaveAs && (
          <MenuItem mnemonic={mnemonic('saveAs')} id="saveAs" shortcut={saveAsShortcut()} textValue={t('saveAs')} unavailable={!canClose || saveReason !== null} reason={canClose && saveReason !== null ? saveReason : undefined} onAction={onSaveAs}>
            {t('saveAs')}
          </MenuItem>
        )}
        <MenuSeparator />
        <MenuItem mnemonic={mnemonic('linkedMenu')}
          id="linkedFiles"
          textValue={t('linkedMenu')}
          unavailable={!onLinkedFiles}
          reason={canClose && !onLinkedFiles ? t('linkedNone') : undefined}
          onAction={() => onLinkedFiles?.()}
        >
          {t('linkedMenu')}
        </MenuItem>
        {/* The languages the case is written in change its file, as its links do (MB4). */}
        {secondLanguage && (
          <MenuItem mnemonic={mnemonic(secondLanguage.has ? 'secondLanguageMenu' : 'secondLanguageAdd')} id="secondLanguage" unavailable={secondLanguage.reason !== null} reason={secondLanguage.reason ?? undefined} onAction={secondLanguage.onAction}>
            {t(secondLanguage.has ? 'secondLanguageMenu' : 'secondLanguageAdd')}
          </MenuItem>
        )}
        <Submenu id="export" label={t('exportMenu')} mnemonic={mnemonic('exportMenu')}>
          <MenuItem mnemonic={mnemonic('exportSvgMenu')}
            id="exportSvg"
            textValue={t('exportSvgMenu')}
            unavailable={!canClose || exportReason !== null}
            reason={canClose && exportReason !== null ? exportReason : undefined}
            onAction={onExportSvg}
          >
            {t('exportSvgMenu')}
          </MenuItem>
          <MenuItem mnemonic={mnemonic('exportPageMenu')}
            id="exportPage"
            textValue={t('exportPageMenu')}
            unavailable={!canClose || exportReason !== null}
            reason={canClose && exportReason !== null ? exportReason : undefined}
            onAction={onExportPage}
          >
            {t('exportPageMenu')}
          </MenuItem>
          <MenuItem mnemonic={mnemonic('exportKitMenu')}
            id="exportKit"
            textValue={t('exportKitMenu')}
            unavailable={!canClose || exportReason !== null}
            reason={canClose && exportReason !== null ? exportReason : undefined}
            onAction={onExportKit}
          >
            {t('exportKitMenu')}
          </MenuItem>
        </Submenu>
        <MenuSeparator />
        <MenuItem mnemonic={mnemonic('close')} id="close" unavailable={!canClose} onAction={onClose}>
          {t('close')}
        </MenuItem>
      </MenuBarMenu>
      <MenuBarMenu id="edit" label={t('edit')} mnemonic={mnemonic('edit')}>
        <MenuItem mnemonic={mnemonic('undo')}
          id="undo"
          shortcut={undoShortcut()}
          textValue={t('undo')}
          unavailable={!history?.canUndo}
          onAction={onUndo}
        >
          {t('undo')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('redo')}
          id="redo"
          shortcut={redoShortcut()}
          textValue={t('redo')}
          unavailable={!history?.canRedo}
          onAction={onRedo}
        >
          {t('redo')}
        </MenuItem>
        <MenuSeparator />
        <MenuItem mnemonic={mnemonic('findMenu')} id="find" shortcut={findShortcut()} textValue={t('findMenu')} unavailable={!find} reason={find ? undefined : t('findNoCase')} onAction={() => find?.onCommand('find')}>
          {t('findMenu')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('findNext')} id="find-next" shortcut={findNextShortcut()} textValue={t('findNext')} unavailable={!find?.hasResults} reason={t(find ? 'findNoResults' : 'findNoCase')} onAction={() => find?.onCommand('next')}>
          {t('findNext')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('findPrevious')} id="find-previous" shortcut={findPreviousShortcut()} textValue={t('findPrevious')} unavailable={!find?.hasResults} reason={t(find ? 'findNoResults' : 'findNoCase')} onAction={() => find?.onCommand('previous')}>
          {t('findPrevious')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('findBack')} id="find-back" unavailable={!find?.hasPlace} reason={t(find ? 'findBackNone' : 'findNoCase')} onAction={() => find?.onBack()}>
          {t('findBack')}
        </MenuItem>
      </MenuBarMenu>
      <MenuBarMenu id="element" label={t('menuElement')} mnemonic={mnemonic('menuElement')} onOpenChange={element?.onOpenChange} onAction={element ? (id) => element.onAction(String(id)) : undefined}>
        {!element && (
          <MenuItem mnemonic={mnemonic('elementNothing')} id="element-none" unavailable reason={t('elementNoFile')}>
            {t('elementNothing')}
          </MenuItem>
        )}
        {element?.unavailable && (
          <MenuItem mnemonic={mnemonic('elementNothing')} id="element-read-only" unavailable reason={element.unavailable}>
            {t('elementNothing')}
          </MenuItem>
        )}
        {element && !element.unavailable && element.checking && (
          <MenuItem mnemonic={mnemonic('checking')} id="element-checking" unavailable reason={t('checking')}>
            {t('checking')}
          </MenuItem>
        )}
        {element && !element.unavailable && !element.checking && element.items}
      </MenuBarMenu>
      <MenuBarMenu id="review" label={t('menuReview')} mnemonic={mnemonic('menuReview')}>
        {/* Asking an agent, on the element selected, while one can be reached (DL16). */}
        {review?.askReview && (
          <MenuItem mnemonic={mnemonic('askReview')}
            id="askReview"
            icon={<AgentIcon aria-hidden="true" />}
            textValue={t('askReview')}
            unavailable={review.askReview.reason !== null}
            reason={review.askReview.reason ?? undefined}
            onAction={review.askReview.onAction}
          >
            {t('askReview')}
          </MenuItem>
        )}
        {review?.askChallenge && (
          <MenuItem mnemonic={mnemonic('askChallenge')}
            id="askChallenge"
            icon={<AgentIcon aria-hidden="true" />}
            textValue={t('askChallenge')}
            unavailable={review.askChallenge.reason !== null}
            reason={review.askChallenge.reason ?? undefined}
            onAction={review.askChallenge.onAction}
          >
            {t('askChallenge')}
          </MenuItem>
        )}
        <MenuItem mnemonic={mnemonic('reviewNewFinding')}
          id="newFinding"
          unavailable={!review || review.newFinding.reason !== null}
          reason={review ? (review.newFinding.reason ?? undefined) : t('reviewNoFile')}
          onAction={() => review?.newFinding.onAction()}
        >
          {t('reviewNewFinding')}
        </MenuItem>
        <MenuSeparator />
        <MenuItem mnemonic={mnemonic('openReview')} id="openReview" unavailable={!canClose} reason={canClose ? undefined : t('reviewNoFile')} onAction={onOpenReview}>
          {t('openReview')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('saveReview')} id="saveReview" unavailable={!canClose} reason={canClose ? undefined : t('reviewNoFile')} onAction={onSaveReview}>
          {t('saveReview')}
        </MenuItem>
        {onSaveReviewAs && (
          <MenuItem mnemonic={mnemonic('saveReviewAs')} id="saveReviewAs" unavailable={!canClose} reason={canClose ? undefined : t('reviewNoFile')} onAction={onSaveReviewAs}>
            {t('saveReviewAs')}
          </MenuItem>
        )}
        <MenuItem mnemonic={mnemonic('exportReview')} id="exportReview" unavailable={!canClose || !onExportReview} reason={canClose ? undefined : t('reviewNoFile')} onAction={() => onExportReview?.()}>
          {t('exportReview')}
        </MenuItem>
        <MenuSeparator />
        {inReview.map((entry) => (
          <MenuItem key={entry.id} mnemonic={firstLetter(entry.letter)} id={entry.id} unavailable={entry.reason !== null} reason={entry.reason ?? undefined} onAction={entry.onAction}>
            {entry.name}
          </MenuItem>
        ))}
        {inReview.length > 0 && <MenuSeparator />}
        <MenuItem mnemonic={mnemonic('reviewerNameMenu')} id="reviewerName" onAction={onReviewerName}>
          {t('reviewerNameMenu')}
        </MenuItem>
        {onAgents && (
          <MenuItem mnemonic={mnemonic('agentsMenu')} id="agents" onAction={onAgents}>
            {t('agentsMenu')}
          </MenuItem>
        )}
      </MenuBarMenu>
      <MenuBarMenu id="view" label={t('view')} mnemonic={mnemonic('view')}>
        {panels && (
          <MenuSection
            title={t('panels')}
            selection="multiple"
            selected={panels.all.filter((panel) => panels.on.includes(panel.id)).map((panel) => panel.id)}
            onSelectionChange={panels.onChange}
          >
            {panels.all.map((panel) => (
              <MenuItem key={panel.id} id={panel.id}>
                {panel.name}
              </MenuItem>
            ))}
          </MenuSection>
        )}
        {panels && (
          <MenuItem mnemonic={mnemonic('panelSizesMenu')} id="panelSizes" unavailable={panels.sizesReason !== null} reason={panels.sizesReason ?? undefined} onAction={panels.onSizes}>
            {t('panelSizesMenu')}
          </MenuItem>
        )}
        {panels && <MenuSeparator />}
        {/* The centre's switch (#1488). */}
        <MenuSection
          label={t('overviewView')}
          selection="single"
          selected={viewOffered ? [centre.shown] : []}
          onSelectionChange={([next]) => centre.onChange(next ?? 'diagram')}
        >
          {centre.views.map((view) => (
            <MenuItem key={view.id} mnemonic={firstLetter(view.letter)} id={view.id} unavailable={!view.offered}>
              {view.name}
            </MenuItem>
          ))}
          <MenuItem mnemonic={mnemonic('diagram')} id="diagram" unavailable={!viewOffered}>{t('diagram')}</MenuItem>
        </MenuSection>
        <MenuSeparator />
        <MenuSection
          label={t('drawSharedOnce')}
          selection="multiple"
          selected={sharedOnce ? ['sharedOnce'] : []}
          onSelectionChange={(on) => onSharedOnceChange(on.includes('sharedOnce'))}
        >
          <MenuItem mnemonic={mnemonic('drawSharedOnce')} id="sharedOnce">{t('drawSharedOnce')}</MenuItem>
        </MenuSection>
        <MenuSection
          label={t('developmentMode')}
          selection="multiple"
          selected={development ? ['development'] : []}
          onSelectionChange={(on) => onDevelopmentChange(on.includes('development'))}
        >
          <MenuItem mnemonic={mnemonic('developmentMode')} id="development">{t('developmentMode')}</MenuItem>
        </MenuSection>
        <MenuSection
          label={t('hideRecent')}
          selection="multiple"
          selected={hideRecent ? ['hideRecent'] : []}
          onSelectionChange={(on) => onHideRecentChange(on.includes('hideRecent'))}
        >
          <MenuItem mnemonic={mnemonic('hideRecent')} id="hideRecent">{t('hideRecent')}</MenuItem>
        </MenuSection>
        <Submenu id="appearance" label={t('appearance')} mnemonic={mnemonic('appearance')}>
          <Submenu id="theme" label={t('theme')} mnemonic={mnemonic('theme')}>
            <MenuSection
              label={t('theme')}
              selection="single"
              selected={[theme]}
              onSelectionChange={([next]) => {
                if (next === 'system' || next === 'light' || next === 'dark') onThemeChange(next);
              }}
            >
              <MenuItem mnemonic={mnemonic('themeSystem')} id="system">{t('themeSystem')}</MenuItem>
              <MenuItem mnemonic={mnemonic('themeLight')} id="light">{t('themeLight')}</MenuItem>
              <MenuItem mnemonic={mnemonic('themeDark')} id="dark">{t('themeDark')}</MenuItem>
            </MenuSection>
          </Submenu>
          <Submenu id="language" label={t('language')} mnemonic={mnemonic('language')}>
            <MenuSection
              label={t('language')}
              selection="single"
              selected={[language]}
              onSelectionChange={([next]) => {
                if (next === 'en' || next === 'ja') onLanguageChange(next);
              }}
            >
              <MenuItem mnemonic={mnemonic('english')} id="en">{t('english')}</MenuItem>
              <MenuItem mnemonic={mnemonic('japanese')} id="ja">{t('japanese')}</MenuItem>
            </MenuSection>
          </Submenu>
        </Submenu>
      </MenuBarMenu>
      <MenuBarMenu id="help" label={t('menuHelp')} mnemonic={mnemonic('menuHelp')}>
        <MenuItem mnemonic={mnemonic('keysMenuItem')} id="shortcuts" onAction={onShortcuts}>
          {t('keysMenuItem')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('openExample')} id="openExample" unavailable={!canOpen} reason={!canOpen && starting ? t('starting') : undefined} onAction={onExample}>
          {t('openExample')}
        </MenuItem>
        <MenuSeparator />
        <MenuItem mnemonic={mnemonic('whatsNewMenu')} id="whatsNew" onAction={onWhatsNew}>
          {t('whatsNewMenu')}
        </MenuItem>
        <MenuItem mnemonic={mnemonic('aboutMenu')} id="about" onAction={onAbout}>
          {t('aboutMenu')}
        </MenuItem>
      </MenuBarMenu>
    </DatumMenuBar>
  );
}
