import { useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type DragEvent, type ReactNode } from 'react';
import { createPortal, flushSync } from 'react-dom';
import { AgentAskDialog } from './agents/AgentAskDialog';
import { AboutDialog, SOURCE } from './shell/AboutDialog';
import { inDesktop } from './core/tauriCore';
import { ArgumentNavigator } from './diagram/ArgumentNavigator';
import { StartupSplash } from './shell/StartupSplash';
import type { StartProgress } from './core/startProgress';
import { AskReviewDialog, type AskReviewFor } from './review/AskReviewDialog';
import { challengeable, findingOpen } from './review/challenges';
import { AgentsDialog } from './agents/AgentsDialog';
import { clientName } from './agents/agentNames';
import { noticeTarget, noticeText, unsettledNews, waitingNews, withNews, type AgentNews } from './agents/agentNotice';
import { agentsButtonState } from './agents/agentsButton';
import { agentsKeptChanged, connectedAgent, loadAgentChallenges, loadAgents, loadFindingsCap, loadSaveOnAccept, saveAgentChallenges, saveAgents, saveFindingsCap, saveSaveOnAccept } from './agents/agents';
import type { AgentAnswer, AgentChallenges, AgentFiled, AgentSaved, Agents, AgentServer, ContractTable, Doubt, RequestKind, DefeatChoice, ExportScope, ExportSplitOffer, ExportTheme, PageReading, PatternUseAsk, ReviewAsk, ReviewScope } from './core/Core';
import { ExportPageDialog } from './export/ExportPageDialog';
import { exportWords as exportWordsOf } from './export/exportWords';
import { kitReadme, kitUnopened } from './export/kitReadme';
import { asked as readingAsked, loadReading, saveReading } from './export/exportReading';
import { ExportSvgDialog, moduleFiles, shownModuleLanguage } from './export/ExportSvgDialog';
import { NO_SPLIT, caseKey, loadSplit, saveSplit, splitRequest, viewKey, type KeptSplit } from './export/exportSplit';
import { DiagramCanvas, useKept, ZOOM_STEP, type LinkPointed, type ProblemPointed, type TermPointed } from './canvas/DiagramCanvas';
import type { DragEnd } from './canvas/drag';
import { useViewport } from './canvas/useViewport';
import type { TextOutcome } from './properties/textDraft';
import type { AcceptedSaved, AcpChoice, ArtifactField, AcpGoal, AcpKind, AcpMark, AddChoice, CseClaim, AwayChoices, LinkedFile, LinkResult, BallGone, ChangeReport, ChangeVerdict, Core, DiagramEdge, DiagramNode, EditLanguages, EditResult, ElementKind, LineEnds, ModuleTargets, MoveTargets, MultiplicityChoices, MultiplicityKind, NodeKind, OutlineRow, Package, PacketResult, Problem, ReviewResult, TextField, TextStyle } from './core/Core';
import { acpGoalItems, acpItems, addItems, awayItems, awaySubItems, challengeItems, challengeSubItems, firstAddItems, moreAddItems, citerNames, contractOffered, heldAddItems, heldLineName, heldText, reasonPhrase, publicOffered, refusalText, type ContractOffer, type PublicOffer } from './diagram/addMenu';
import { AwayDialog, type AwayAsk } from './modules/AwayDialog';
import { ConnectDialog, joinAsked, oneLine, type ConnectAsk, type ConnectMode, type ConnectRow } from './diagram/ConnectDialog';
import { AddCoveredDialog, type CoverAsk } from './panels/AddCoveredDialog';
import { coveredRows } from './properties/Covers';
import { CiteEvidenceDialog, citableName, type CiteAsk } from './panels/CiteEvidenceDialog';
import { moveMenuReason, MoveToModuleDialog, type MoveToModuleAsk } from './modules/MoveToModuleDialog';
import { ReferenceDialog, referenceOffered, type ReferenceAsk } from './panels/ReferenceDialog';
import { canvasRows, rowLine } from './canvas/rows';
import { boundsOf, copyToShow, edgeKey, findEdge, type ProblemMarkSeverity, type ProposedMarks, type RequestedMarks } from './canvas/draw';
import { behindSelection, citedName, declarationWords, ElementProperties, FIRST_FIELD, SECOND_FIELD, type EvidenceShown, type MarkOutcome, type MarksShown } from './properties/ElementProperties';
import type { FurtherDescriptionEdits } from './properties/FurtherDescriptions';
import { PatternProperties, type ParameterActions } from './patterns/PatternProperties';
import { ContractModuleDialog, chosenNames, contractMenuReason, type ContractModuleAsk } from './modules/ContractModuleDialog';
import { ENGLISH_ONLY, nameWrittenIn, type LanguageAction, type LanguageSource } from './languages/languages';
import { ModuleDialog, freshModuleName, type ModuleAsk } from './modules/ModuleDialog';
import { UntaggedDialog, type UntaggedAsk } from './languages/UntaggedDialog';
import { SecondLanguageDialog } from './languages/SecondLanguageDialog';
import { secondRefusal, undoOf as secondUndoOf, type SecondRefusal } from './languages/secondLanguage';
import { PATTERN_UNREADABLE } from './patterns/patternUse';
import { PatternDialog, patternFileName, patternIdentifier, type PatternAsked } from './patterns/PatternDialog';
import { ProblemsPanel, problemElementName, problemName, problemNameLanguage, shown } from './panels/ProblemsPanel';
import { focusDetailsField } from './properties/detailsField';
import { wordProblemQuoting } from './i18n/problems';
import { problemWords } from './panels/problemWords';
import { CsePanel, acpModule, claimTarget, rowModule, type CseActions } from './panels/CsePanel';
import { cseCsv } from './panels/cseExport';
import { LegendPanel, useLegend } from './diagram/LegendPanel';
import { EvidencePanel } from './panels/EvidencePanel';
import { LinkedFilesDialog, LinkedSaveDialog, linkedFileName, linkedIsOwnFile, linkedReason } from './modules/LinkedFilesDialog';
import { ImportDialog, importName, type ImportAsk } from './modules/ImportDialog';
import { RecoveryDialog } from './shell/RecoveryDialog';
import { recoveryReason, unreadableSaid } from './shell/recoveryOffers';
import { ReportWaitingDialog } from './review/ReportWaitingDialog';
import { BesideReviewDialog, LosingDialog, ReplaceReviewDialog, UnsavedDialog } from './shell/UnsavedDialog';
import { reviewMarkdown } from './review/reviewMarkdown';
import { findingsCsv, findingsMarkdown } from './review/findingsExport';
import { reviewName } from './core/reviewFile';
import { AcceptProposalDialog, ProposalBanner, RejectProposalDialog } from './review/ProposalBanner';
import { undoable } from './shell/statusUndo';
import { sharingChanged, sharingText } from './modules/moduleSharing';
import {
  AnchoredTooltip,
  type AnchorRect,
  AgentIcon,
  Button,
  Consequence,
  ChevronDown,
  ChevronUp,
  ContextMenu,
  DatumRoot,
  HelpTip,
  languageName,
  MenuItem,
  MenuSection,
  MenuSeparator,
  PanelLeftClose,
  PanelLeftOpen,
  PanelRightClose,
  PanelRightOpen,
  SegmentedControl,
  PANEL_OF,
  Status,
  StatusBar,
  StatusBarButton,
  StatusBarMessage,
  Notice,
  Popover,
  Submenu,
  Tree,
  Workspace,
  useContextMenu,
  type ContextMenuSource,
  type WorkspaceCopy,
  type TableSort,
  type WorkspaceDock,
  type WorkspaceHandle,
  type WorkspaceLayout,
  type WorkspaceMeasure,
} from './design';
import { initialTheme, isExportRefusal, isMessageKey, nameList, translate, type Language, type MessageKey, type ThemeChoice } from './i18n/messages';
import { IN_NO_LANGUAGE, quoting, slot, type Quoted } from './shared/caseText';
import { wordRefusal } from './i18n/refusals';
import {
  choosePanels,
  isPanel,
  listedPanels,
  keptLayout,
  loadDevelopment,
  loadSharedOnce,
  loadLayout,
  loadPanels,
  loadProblemFilters,
  panelOn,
  saveDevelopment,
  saveSharedOnce,
  saveLayout,
  savePanels,
  saveProblemFilters,
  shownLayout,
  viewShown,
  type PanelChoices,
  type PanelId,
  type ProblemFilters,
} from './shell/layout';
import { activityOf, checkingNode, holdsNotices, nodesUnder, pickedUp, requestNodes, requestProgress, requestState, requestWhat, wholeCase } from './review/reviewRequest';
import { ReviewStatus, reviewStatusText } from './review/ReviewStatus';
import { ReviewRequestStrip } from './review/ReviewRequestStrip';
import { editShortcut, isNewCaseShortcut, isOpenShortcut, saveShortcutOf, selectLineShortcut } from './shell/shortcuts';
import { MenuBar, REPORT_PROBLEM } from './shell/MenuBar';
import { ancestors, explorerTree, lineName, opensOnModules, outlineTree, rowName, type LineEnd, type ProblemCount } from './diagram/outline';
import { UsePatternDialog, type UsePatternAsk } from './patterns/UsePatternDialog';
import { INSTANTIATE_UNREAD, instantiateOffered } from './patterns/instantiate';
import { PatternsPanel } from './patterns/PatternsPanel';
import { usePatternLibrary, type LibraryEntry } from './patterns/patternLibrary';
import { packageKind } from './i18n/packages';
import type { PackageShown } from './properties/PackageProperties';
import { report, reportReads } from './testHook';
import { useFreshness } from './shell/checking';
import { ballsOffered, choiceOffered, choiceRemovalOffered, markOffered, PATTERN_TOPICS } from './patterns/patternEditor';
import { UNTAGGED_UNCHANGED, useCse, useDetails, useDocument, useEditLanguages, useEvidence, useGlossary, useGuidelines, useProposing, useReview, useTermUses, type Connecting, type DocumentState, type EditShown } from './useDocument';
import { addressOpener } from './shared/openAddress';
import { openItems } from './shell/openItems';
import { hrefOf } from './shared/addresses';
import { drawnName, kindName, saidBeside } from './shared/nodeNames';
import { FindingDialog, reviewRefusal, type Filing, type FindingRefusal } from './review/FindingDialog';
import { PacketDialog, type PacketFor } from './review/PacketDialog';
import { loadReviewer, saveReviewer } from './review/reviewer';
import { acceptedSavedWords, isReportCode, reviewModifiedTip, saveReason, savedWords } from './shell/saveWords';
import { itemKey, ReviewPanel, type ReviewActions, type ReviewReveal } from './review/ReviewPanel';
import { RecordedAs, ReviewerNameDialog } from './review/ReviewerDialog';
import { afterGoneWords, proposalWords, touching, type TermName } from './review/proposalWords';
import { elementName } from './i18n/problems';
import { GuidelinesPanel, type GuidelineReveal, type GuidelinesOrder } from './panels/GuidelinesPanel';
import { AddTermDialog } from './panels/AddTermDialog';
import { GlossaryPanel, termPlace, type GlossaryActions, type GlossaryMode, type GlossaryReveal } from './panels/GlossaryPanel';
import { definitionOf, hasTerms, statementTerms } from './panels/terms';
import { Welcome } from './shell/Welcome';
import { ContractTableView } from './modules/ContractTableView';
import { OverviewView } from './overview/OverviewView';
import { unknownWords, VERDICTS, type ChangeShown } from './overview/ChangeView';
import { useImpact, useOverview } from './overview/useOverview';
import { ZoomBar } from './diagram/ZoomBar';
import { OpeningProgress, openingLabel, useOpeningShown } from './shell/OpeningProgress';
import { FacesProgress, useFacesShown, useFacesWaiting } from './shell/FacesProgress';
import type { FacesWait } from './core/facesOnDemand';
import { CASE_BYTES_MAX, CHANGES_BYTES_MAX, PATTERN_BYTES_MAX, changesTooLarge, REPORT_BYTES_MAX, readCapped, reportTooLarge } from './shell/fileCaps';

// The page: the workspace and what is in it. What it shows comes from two
// places: the open document's answers from the core (useDocument.ts), and the
// view of the canvas and its selection (canvas/useViewport.ts).

/** The Case Explorer's row for the file itself, above its packages. */
const FILE_ROW = ':file';
/** The architecture view's canvas opens no menu and removes nothing (CA13). */
const noMenu = () => undefined;
const noRemoval = () => undefined;
// How long the pointer rests on a use of a term before its definition shows
// (L5): chosen in the spike over DATUM's 600 ms, since the definition is what
// pointing at a term is for.
const TERM_DELAY_MS = 300;
/** How long the pointer rests on a web address drawn in a node before the address shows (#1038, CS6). */
const LINK_DELAY_MS = 600;
/** The menu item that removes the node; the others are the kinds to add. */
const REMOVE = 'remove';
/** The menu item that opens a web address (#1038, CS5): its id is this, then the address. */
const OPEN_ADDRESS = 'open-address:';
/** Open evidence where no location is a web address: unavailable, with why. */
const OPEN_NONE = 'open-none';
// The Element menu's one item when the selection offers nothing (#1453).
const ELEMENT_NOTHING = 'element-nothing';
/** Remove an ACP of the line, by its Claim's SACM id. */
const REMOVE_ACP = 'removeAcp:';
/** Remove an ACP of the line and its confidence argument, by its Claim's SACM id (R6). */
const REMOVE_ACP_ARGUMENT = 'removeAcpArgument:';
/** Remove the line itself (W37). */
const REMOVE_LINE = 'removeLine';
/** Link an ACP of the line to a goal that exists, by its Claim's SACM id. */
const LINK_ACP = 'linkAcp:';
/** The menu items of a move: start one, make it here, give it up. */
const MOVE = 'move';
const MOVE_HERE = 'moveHere';
const MOVE_CANCEL = 'moveCancel';
/** The menu item that gives a node another parent (W47): chosen as a move is. */
const CONNECT = 'connect';
/** What the banner says while a connection is chosen, by its side. */
const CONNECT_PROMPTS: Record<ConnectMode, MessageKey> = { other: 'connectPrompt', first: 'connectFirstPrompt', child: 'connectChildPrompt' };
/** The menu item that connects an element under the node (W96; #1324): chosen as a move is. */
const CONNECT_CHILD = 'connectChild';
/** Cite existing evidence… on a Solution's menu (#1380, W101). */
const CITE_EVIDENCE = 'citeEvidence';
/** Move to Module… on a node's menu (W105, #1359). */
const MOVE_TO_MODULE = 'moveToModule';
/** The kind question's items, where either line is allowed (#1324). */
const JOIN_SUPPORT = 'joinSupport';
const JOIN_CONTEXT = 'joinContext';
/** The node's menu item that selects the line that places its row (#1291): Alt+↑'s. */
const SELECT_LINE = 'selectLine';
/** Each panel's name, in View ▸ Panels and its dock's name, and inside a sentence. */
const PANEL_WORDS: Record<PanelId, [MessageKey, MessageKey]> = {
  caseExplorer: ['caseExplorer', 'caseExplorerInText'],
  argumentNavigator: ['argumentNavigator', 'argumentNavigatorInText'],
  elementProperties: ['elementProperties', 'elementPropertiesInText'],
  patternProperties: ['patternProperties', 'patternPropertiesInText'],
  problems: ['problems', 'problemsInText'],
  glossary: ['glossary', 'glossaryInText'],
  evidence: ['evidence', 'evidenceInText'],
  guidelines: ['sccgGuidelines', 'sccgGuidelinesInText'],
  review: ['review', 'reviewInText'],
  patterns: ['patternsPanel', 'patternsPanelInText'],
  cse: ['cse', 'cseInText'],
  legend: ['legend', 'legendInText'],
};
/** The menu item that marks a Goal undeveloped, or clears the mark. */
const UNDEVELOPED = 'undeveloped';
/** The Case Explorer's menu items (W57 to W59). */
const NEW_MODULE = 'new-module';
const NEW_MODULE_INSIDE = 'new-module-inside';
const ARCHITECTURE_VIEW = 'architecture-view';
const WHOLE_CASE = 'whole-case';
const CASE_MODULES = 'case-modules';
const RENAME_MODULE = 'rename-module';
const RENAME_CASE = 'rename-case';
const REMOVE_MODULE = 'remove-module';
/** The Case Explorer's item that removes a pattern's copy from the case (W82). */
const REMOVE_PATTERN = 'remove-pattern';
const NEW_CONTRACT_MODULE = 'new-contract-module';
/** The menu item that marks a node uninstantiated, or clears the mark (W54). */
const UNINSTANTIATED = 'uninstantiated';
/** The menu items that add a choice below a Goal and remove one (W83, W85; pattern plan G5). */
const ADD_CHOICE = 'add-choice';
const REMOVE_CHOICE = 'remove-choice';
/** The menu item that makes a node public, or private (W67, MX16). */
const PUBLIC = 'public';
/** The menu item that marks a Goal to be supported by contract, or clears the mark (W70, MX18). */
const CONTRACT = 'supported-by-contract';
/** A line's ball (W55): the submenu, and its choices by this prefix and `none`, `many` or `optional`. */
const MULTIPLICITY = 'multiplicity';
const MULTIPLICITY_CHOICE = 'multiplicity:';
/** The words of each ball in the menu. */
const BALL_WORDS: Record<MultiplicityKind | 'none', MessageKey> = {
  none: 'multiplicityNone',
  many: 'multiplicityMany',
  optional: 'multiplicityOptional',
};
/** The menu items that challenge a node or a line: this prefix and the challenger's kind. */
const CHALLENGE = 'challenge:';
/** Mark Defeated, or Clear Defeat, on a node or a line (W87, W88). */
const DEFEAT = 'defeat';
/** An away element of a kind, chosen in a dialog (W60). */
const AWAY = 'away:';
/** A module reference, its module chosen in a dialog (W68). */
const MODULE_REFERENCE = 'moduleReference';
const ACP = 'acp:';
/** A Solution's or Context's Add ACP, which says why it is not yet. */
const ACP_NODE = 'acpNode';
/** Ask an agent to review… (DL16). */
const ASK_REVIEW = 'askReview';
const ASK_CHALLENGE = 'askChallenge';
/** Use pattern… on a Goal, or on the empty canvas (W80). */
const USE_PATTERN = 'use-pattern';
const INSTANTIATE = 'instantiate';
// A node's menu's submenus (#1450): the rarer additions, and the challenges.
const ADD_MORE = 'add-more';
const CHALLENGE_MENU = 'challenge-menu';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * A move being chosen: the node's places at a revision, its kind and
 * identifier for the status, and whether it is dragged (no prompt is shown,
 * and the choice ends with the drop). `connect`: the node is given another
 * parent there, and keeps the one it has (W47 to W50), or its first
 * (`first`); or, from the parent's side (`child`), the node is the parent
 * and what is chosen is connected under it (W96; #1324). `connecting`: the
 * same targets, with the lines each place takes.
 */
type Moving = { targets: MoveTargets; kind: NodeKind; identifier: string; dragged: boolean; connect?: ConnectMode; connecting?: Connecting };

/** A text of an element, as Element Properties labels it. */
const TEXT_FIELDS: Record<TextField, MessageKey> = {
  identifier: 'propertyId',
  name: 'propertyName',
  statement: 'propertyStatement',
  multiplicityLabel: 'propertyMultiplicityLabel',
  participant: 'propertyParticipant',
};

/**
 * A line's Multiplicity (W55, pattern plan PT9): a submenu of None, Many and
 * Optional, the ball it carries checked, each refused one saying why. With
 * every one refused, the item alone, saying why. A choice reaches
 * `chooseMenu` through the menu's `onAction`, as every item does: the
 * section's selection only shows the ball it carries.
 */
function multiplicityItem(offered: MultiplicityChoices, t: T) {
  const key = (kind: MultiplicityKind | null) => kind ?? 'none';
  const refused = offered.choices.find((choice) => choice.refusal !== null)?.refusal;
  if (refused && offered.choices.every((choice) => choice.refusal !== null)) {
    return (
      <MenuItem id={MULTIPLICITY} unavailable reason={reasonPhrase(refused, null, t)}>
        {t('multiplicity')}
      </MenuItem>
    );
  }
  return (
    <Submenu id={MULTIPLICITY} label={t('multiplicity')}>
      <MenuSection
        label={t('multiplicity')}
        selection="single"
        selected={[`${MULTIPLICITY_CHOICE}${key(offered.current)}`]}
      >
        {offered.choices.map((choice) => (
          <MenuItem
            key={key(choice.kind)}
            id={`${MULTIPLICITY_CHOICE}${key(choice.kind)}`}
            unavailable={choice.refusal !== null}
            reason={choice.refusal ? reasonPhrase(choice.refusal, null, t) : undefined}
          >
            {t(BALL_WORDS[key(choice.kind)])}
          </MenuItem>
        ))}
      </MenuSection>
    </Submenu>
  );
}

/** A field of Element Properties that an action leaves ready to type in. */
type TypedField = 'name' | 'statement' | 'location';

/** Focuses Element Properties' first field `field` of the element shown, its text selected. */
function typeInto(field: TypedField) {
  const input = document.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-testid="element-${field}"]`);
  input?.focus();
  input?.select();
}

/**
 * The same, for Element Properties just turned on or its dock just opened:
 * tried again at the next frames until the field is there, for a few frames
 * at most.
 */
function typeIntoSoon(field: TypedField, frames = 10) {
  if (document.querySelector(`[data-testid="element-${field}"]`) || frames <= 0) typeInto(field);
  else requestAnimationFrame(() => typeIntoSoon(field, frames - 1));
}

/** Focuses the diagram's canvas: its host, which takes its focus (#1293). */
function focusCanvas() {
  document.querySelector<HTMLElement>('.af-canvas-host')?.focus({ preventScroll: true });
}

/** Why a review report was not saved or opened, in words: its code's, with its arguments. */
function reportReason(code: string, args: readonly string[], t: T): string {
  if (isReportCode(code)) {
    return t(code, { 0: args[0] ?? '', 1: args[1] ?? '', 2: args[2] ?? '' });
  }
  return code.startsWith('AF-REVIEW-') ? reviewRefusal(code, args, t) : code;
}

/** Why a change file was not opened (#1489), in words. */
function changesReason(code: string, args: readonly string[], t: T): string {
  return isMessageKey(code) ? t(code, { 0: args[0] ?? '' }) : code;
}

/** What a line's removal says of the ball that went with it, on the node `identifier`: its mark stays. */
function ballGone(ball: BallGone, identifier: string, t: T): string[] {
  const said = [t(ball.kind === 'many' ? 'ballWentMany' : 'ballWentOptional', { identifier })];
  // The mark is not the ball's (W54): said only where there is one.
  if (ball.marked) said.push(t('ballWentMarked', { identifier }));
  if (ball.labelled) said.push(t('multiplicityLabelRemoved'));
  return said;
}

/** Each state the document is set to says something new: its own key, for the status line's polite region. */
/**
 * The statement's field in the second language, where one is seen and can be
 * typed in: not a read-only element's, whose text is no field, nor one in a
 * closed section (`hidden`, which WebKit's checkVisibility reads as visible).
 * Asked while a dialog is open too, which makes the page behind it inert.
 */
function secondField(): HTMLTextAreaElement | null {
  const field = document.querySelector(`[data-testid="${SECOND_FIELD}"]`);
  return field instanceof HTMLTextAreaElement && !field.readOnly && field.closest('[hidden]') === null && field.checkVisibility({ visibilityProperty: true }) ? field : null;
}

const messageKeys = new WeakMap<DocumentState, number>();
let messagesSaid = 0;
function messageKey(state: DocumentState): number {
  let key = messageKeys.get(state);
  if (key === undefined) {
    messagesSaid += 1;
    key = messagesSaid;
    messageKeys.set(state, key);
  }
  return key;
}

/**
 * The messages a popup at a control says as well (UT3): the status line
 * shows them, with Undo, and leaves saying them to the popup, so a screen
 * reader hears each once (#990). Kept for the message, so the popup closing
 * does not make the status line say it after all.
 */
const saidAtControl = new WeakSet<DocumentState>();

/**
 * What the status line says: the interface's words, with the place of each
 * case text it quotes held by its `slot`, and those texts with their
 * languages (WCAG 3.1.2, #1190).
 */
interface StatusWords {
  text: string;
  tone?: 'error';
  quoted?: Quoted[];
}

/** A status's words on the page: each case text it quotes in a span with its `lang`. */
function statusShown(words: Pick<StatusWords, 'text' | 'quoted'>): ReactNode {
  return words.quoted ? quoting(words.text, words.quoted) : words.text;
}

/** The sentence `key` says, its `name` the case text `name` in `language`. */
function nameWords(t: T, key: MessageKey, name: string, language: string | null | undefined): StatusWords {
  return { text: t(key, { name: slot(0) }), quoted: [{ text: name, language }] };
}

/** The id of the name, in the status bar's chip, of the pattern's copy shown. */
const COPY_NAME_ID = 'af-pattern-copy-name';

/** A package as the status names it: its name in its language, else its id, which is no case text (#1190). */
function packageNamed(item: Package): { name: string; language: string | null | undefined } {
  const name = item.name?.trim();
  return name ? { name, language: item.nameLanguage } : { name: item.id, language: undefined };
}

/** What the status says of an Artifact's name, version or date set (W53; the name, #1362): for its evidence, or for every evidence citing it. */
const ARTIFACT_CHANGED: Record<ArtifactField, { one: MessageKey; shared: MessageKey }> = {
  name: { one: 'artifactNameChanged', shared: 'artifactNameChangedFor' },
  version: { one: 'versionChanged', shared: 'versionChangedFor' },
  date: { one: 'dateChanged', shared: 'dateChangedFor' },
};

function message(state: DocumentState, t: T, language: Language): StatusWords {
  switch (state.kind) {
    case 'starting':
      return { text: t('starting') };
    case 'failed':
      if (state.code === 'font-unreadable') return { text: t('fontUnreadable', { face: state.detail }), tone: 'error' };
      if (state.code === 'font-missing') return { text: t('fontMissing'), tone: 'error' };
      return { text: t('failed'), tone: 'error' };
    // The Welcome screen says how to start (R11).
    case 'empty':
      return { text: '' };
    case 'recentCleared':
      return { text: t('recentCleared') };
    case 'openCancelled':
      return { text: state.name ? t('openCancelled', { name: state.name }) : t('openCancelledUnnamed') };
    case 'recentGone':
      return { text: t('recentGone'), tone: 'error' };
    case 'libraryGone':
      return { text: t('libraryGone'), tone: 'error' };
    case 'unreadable':
      return { text: t('unreadable'), tone: 'error' };
    case 'relayoutFailed':
      return { text: t('relayoutFailed'), tone: 'error' };
    case 'fontsMissing':
      return { text: t('fontsMissing'), tone: 'error' };
    case 'fontsFailed':
      return { text: t(state.open ? 'fontsFailed' : 'fontsNotLoaded'), tone: 'error' };
    case 'added': {
      const said = [
        state.module
          ? t('awayAdded', { kind: kindName(state.added, t), identifier: state.identifier, module: state.module })
          : t('added', { kind: kindName(state.added, t), identifier: state.identifier }),
      ];
      // The line it joins as a premise keeps its description (#944).
      if (state.described && state.described.length > 0) said.push(t('premisesKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'acpAdded':
      return { text: t('acpAdded', { identifier: state.identifier }) };
    case 'acpLinked':
      return { text: t('acpLinked', { label: state.label }) };
    case 'acpRemoved':
      return { text: t(state.withArgument ? 'acpRemovedWithArgument' : 'acpRemoved', { label: state.label }) };
    case 'lineRemoved': {
      const said = [
        state.acps.length > 0
          ? t('lineRemovedWithAcps', { from: state.from, to: state.to, acps: state.acps.join(t('listSeparator')) })
          : t('lineRemoved', { from: state.from, to: state.to }),
      ];
      // The ball on it went with it, and its label (W37, W55).
      if (state.ball) said.push(...ballGone(state.ball, state.to, t));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'challenged':
      return { text: t(state.added === 'solution' ? 'counterEvidenceAdded' : 'counterGoalAdded', { identifier: state.identifier }) };
    case 'textChanged':
      return { text: t('textChanged', { field: t(TEXT_FIELDS[state.field]) }) };
    case 'patternTextChanged':
      return { text: t('textChanged', { field: t(PATTERN_TOPICS[state.topic].label) }) };
    case 'packageDescriptionChanged':
      return { text: t('textChanged', { field: t('propertyStatement') }) };
    case 'furtherDescription':
      return {
        text: t(state.action === 'added' ? 'furtherDescriptionAdded' : state.action === 'changed' ? 'furtherDescriptionChanged' : 'furtherDescriptionRemoved', { n: state.place }),
      };
    case 'statementLanguage': {
      // Each language named in the interface's (#1307); a text in none said so.
      const named = (tag: string | null) => (tag ? languageName(tag, language) : '');
      const from = named(state.from);
      const to = named(state.to);
      const said = [
        state.action === 'remove'
          ? state.from
            ? t('statementRemoved', { language: from })
            : t('statementRemovedNone')
          : state.action === 'swap'
            ? t('statementSwapped', { from, to })
            : state.action === 'replace'
              ? t(state.from ? 'statementReplacedStatus' : 'statementReplacedStatusNone', { from, to })
              : t(state.from ? 'statementMoved' : 'statementMovedNone', { from, to }),
      ];
      // What the diagram shows changed with it (LG5).
      if (state.shownNow !== undefined) said.push(state.shownNow ? t('statementShownNow', { language: named(state.shownNow) }) : t('statementShownNone'));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'labelMarked':
      return {
        text: [t('textChanged', { field: t('propertyMultiplicityLabel') }), t('markedUninstantiated', { identifier: state.identifier })].join(t('sentenceJoin')),
      };
    case 'removed': {
      const said = [
        state.more === 0
          ? t('removed', { kind: kindName(state.removed, t), identifier: state.identifier })
          : t('removedWithMore', { kind: kindName(state.removed, t), identifier: state.identifier, count: state.more }),
      ];
      // What went with it besides the elements under it (R4): ACPs, its
      // citations in interfaces, and an interface left with nothing, whose
      // module shares everything again (MX16).
      if (state.acps.length > 0) said.push(t('removedWithAcps', { acps: state.acps.join(t('listSeparator')) }));
      if (state.publications.length > 0) said.push(t('removedFromInterface', { identifiers: state.publications.join(t('listSeparator')) }));
      for (const module of state.sharedAgain) said.push(t('moduleSharedAgain', { module }));
      // A line that lost it as a premise keeps its description (#929).
      if (state.described.length > 0) said.push(t('removedKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'moved': {
      const said = [
        state.to === null
          ? t('movedToTop', { kind: kindName(state.moved, t), identifier: state.identifier })
          : t('moved', { kind: kindName(state.moved, t), identifier: state.identifier, to: state.to }),
      ];
      // To the top level, its line went, and the ball on it (W21, W55).
      if (state.ball) said.push(...ballGone(state.ball, state.identifier, t));
      // A line that gained or lost it as a premise keeps its description (#937).
      if (state.described.length > 0) said.push(t('premisesKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'movedToModule':
      return {
        text:
          state.more > 0
            ? t('movedToModuleWithMore', { kind: kindName(state.moved, t), identifier: state.identifier, count: state.more, module: state.module })
            : t('movedToModule', { kind: kindName(state.moved, t), identifier: state.identifier, module: state.module }),
      };
    case 'connected': {
      const said = [t(state.first ? 'connectedFirst' : 'connected', { kind: kindName(state.connected, t), identifier: state.identifier, to: state.to })];
      if (state.described.length > 0) said.push(t('premisesKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'challengeMoved':
      return { text: t('challengeMoved', { identifier: state.identifier, to: state.to }) };
    case 'undevelopedSet':
      return {
        text: t(state.undeveloped ? (state.wasContract ? 'markedUndevelopedReplaced' : 'markedUndeveloped') : 'clearedUndeveloped', {
          identifier: state.identifier,
        }),
      };
    case 'contractSet':
      return {
        text: t(
          state.supportedByContract ? (state.wasUndeveloped ? 'markedSupportedByContractReplaced' : 'markedSupportedByContract') : 'clearedSupportedByContract',
          { identifier: state.identifier },
        ),
      };
    case 'secondLanguage':
      return { text: state.language === null ? t('secondLanguageEnglishOnly') : t('secondLanguageChosen', { language: languageName(state.language, language) }) };
    case 'untaggedTagged':
      return { text: t('untaggedTagged', { count: state.count, language: languageName(state.language, language) }) };
    case 'declarationCleared':
      return { text: t('declarationCleared', { line: heldLineName(state, t), declaration: declarationWords(state.declaration, t) }) };
    case 'defeatSet':
      if (state.line)
        return { text: t(state.defeated ? 'markedLineDefeated' : 'clearedLineDefeat', { from: state.line.from, to: state.line.to }) };
      return { text: t(state.defeated ? 'markedDefeated' : 'clearedDefeat', { identifier: state.identifier }) };
    case 'uninstantiatedSet':
      return { text: t(state.uninstantiated ? 'markedUninstantiated' : 'clearedUninstantiated', { identifier: state.identifier }) };
    case 'awayTextCleared':
      return { text: t('awayTextCleared', { identifier: state.identifier }) };
    case 'publicSet':
      if (state.module !== undefined && state.isPublic && state.cited)
        return { text: t('madePublicNarrowedCited', { identifier: state.identifier, module: state.module, names: state.cited }) };
      if (state.module !== undefined)
        return { text: t(state.isPublic ? 'madePublicNarrowed' : 'clearedPublicShared', { identifier: state.identifier, module: state.module }) };
      return { text: t(state.isPublic ? 'madePublic' : 'clearedPublic', { identifier: state.identifier }) };
    case 'multiplicitySet': {
      // What the ball did, then what came with it: the mark (PT6), the label gone.
      const named = state.choice === null ? state.identifier : t('choiceName', { identifier: state.choice });
      const said = [t(state.multiplicity === null ? 'multiplicityCleared' : state.multiplicity === 'many' ? 'multiplicitySetMany' : 'multiplicitySetOptional', { identifier: named })];
      if (state.marked) said.push(t('markedUninstantiated', { identifier: state.identifier }));
      if (state.unlabelled) said.push(t('multiplicityLabelRemoved'));
      // W91: a choice's mark, which nothing else needed, went with its ball.
      if (state.unmarked) said.push(t('clearedUninstantiated', { identifier: named }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'choiceAdded':
      return { text: t('choiceAdded', { goal: state.goal }) };
    case 'choiceRemoved':
      return { text: t('choiceRemoved') };
    case 'strategyFolded':
      return { text: t('strategyFolded', { strategy: state.strategy, goal: state.goal }) };
    // A name quoted from the case, in its language (#1190).
    case 'termAdded':
      return nameWords(t, state.newGlossary ? 'termAddedNewGlossary' : 'termAdded', state.name, state.language);
    case 'termRemoved':
      return nameWords(t, 'termRemoved', state.name, state.language);
    case 'parameterDeclared':
      return { text: t('parameterDeclared', { token: state.token }) };
    case 'parameterRemoved':
      return { text: t('parameterRemoved', { token: state.token }) };
    case 'patternUsed':
      return nameWords(t, 'usePatternUsed', state.name, state.language);
    case 'categoryAdded':
      return nameWords(t, 'categoryAdded', state.name, state.language);
    case 'categoryRemoved':
      return nameWords(t, 'categoryRemoved', state.name, state.language);
    case 'glossaryChanged':
      return { text: t('glossaryChanged') };
    // Shared with other evidence (EV8): the change is theirs too, and said so.
    case 'locationChanged':
      return { text: state.shared ? t('locationChangedFor', { identifiers: nameList(language, state.shared) }) : t('locationChanged') };
    case 'artifactChanged':
      if (state.shared) return { text: t(ARTIFACT_CHANGED[state.field].shared, { identifiers: nameList(language, state.shared) }) };
      return { text: t(ARTIFACT_CHANGED[state.field].one) };
    // Cited (W101, #1380): with the others citing it, whom an edit of it changes too (EV8).
    case 'evidenceCited': {
      const key: MessageKey = state.resource
        ? state.shared.length > 0
          ? 'evidenceCitedResourceShared'
          : 'evidenceCitedResource'
        : state.shared.length > 0
          ? 'evidenceCitedArtifactShared'
          : 'evidenceCitedArtifact';
      return {
        text: t(key, { identifier: state.identifier, name: slot(0), identifiers: nameList(language, [...state.shared]) }),
        quoted: [{ text: state.name, language: state.language }],
      };
    }
    // No longer cited (W104, #1380): by whom it still is, or by no Solution, whose problem then follows.
    case 'evidenceUncited': {
      const still = state.still.length > 0;
      const key: MessageKey = state.resource
        ? still
          ? 'evidenceUncitedResourceStill'
          : 'evidenceUncitedResource'
        : still
          ? 'evidenceUncitedArtifactStill'
          : 'evidenceUncitedArtifact';
      return {
        text: t(key, { identifier: state.identifier, name: slot(0), identifiers: nameList(language, [...state.still]) }),
        quoted: [{ text: state.name, language: state.language }],
      };
    }
    // What a report covers (W106, #1489): the report and the thing covered, each in its language.
    case 'coversChanged': {
      const key: MessageKey = state.change === 'added' ? 'coversAdded' : state.change === 'version' ? 'coversVersionChanged' : 'coversStopped';
      return {
        text: t(key, { report: slot(0), name: slot(1), version: state.version }),
        quoted: [
          { text: state.report, language: state.reportLanguage },
          { text: state.name, language: state.language },
        ],
      };
    }
    case 'resourceRemoved':
      return state.name === null ? { text: t('resourceRemovedUnnamed') } : nameWords(t, 'resourceRemoved', state.name, state.language);
    case 'artifactRemoved':
      return state.name === null ? { text: t('artifactRemovedUnnamed') } : nameWords(t, 'artifactRemoved', state.name, state.language);
    case 'moduleAdded':
      return { text: t('moduleAdded', { name: state.name }) };
    case 'moduleAddedInside':
      return { text: t('moduleAddedInside', { name: state.name, inside: state.inside }) };
    case 'contractModuleAdded':
      return { text: t('contractModuleAdded', { name: state.name, modules: state.modules.join(t('listSeparator')) }) };
    case 'moduleRenamed':
      return { text: t(state.contract ? 'contractModuleRenamed' : 'moduleRenamed', { name: state.name }) };
    case 'moduleRemoved':
      return { text: t(state.contract ? 'contractModuleRemoved' : 'moduleRemoved', { name: state.name }) };
    case 'caseRenamed':
      // Its name shown is what it was when its language alone changed (LG6).
      if (state.retagged && state.language) return { text: t('caseNameLanguage', { language: languageName(state.language, language) }) };
      return nameWords(t, 'caseRenamed', state.name, state.language);
    case 'patternRemoved':
      return nameWords(t, 'patternRemoved', state.name, state.language);
    case 'renumbered':
      return { text: t('renumbered', { identifiers: state.identifiers.join(t('listSeparator')) }) };
    case 'repaired': {
      const said = [t('repaired', { kind: state.repaired ? kindName(state.repaired, t) : '', identifier: state.identifier }).trim()];
      // The line it leaves keeps its description (#944).
      if (state.described.length > 0) said.push(t('premisesKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'undone':
      return { text: t('undone') };
    case 'redone':
      return { text: t('redone') };
    case 'editRefused': {
      // A proposal's refusal is the review's (AF-REVIEW-012 to 018).
      // #940: refused for what a line holds, the line and its declaration by name.
      // A restore's refusal is the recovery copy's (AF-RECOVER-*).
      const reason = state.code.startsWith('AF-REVIEW-')
        ? reviewRefusal(state.code, [], t)
        : state.code.startsWith('AF-RECOVER-')
          ? recoveryReason(state.code, t)
          : state.held
          ? heldText(state.held.line, state.held.change, t)
          : refusalText(state.code, state.about, t, state.citedBy && citerNames(state.citedBy, t));
      return { text: t('editRefused', { reason }), tone: 'error' };
    }
    case 'saved':
      // SF8: a save to another folder says which references it rewrote;
      // SG5 of the agent save plan: then how the review's report fared.
      return savedWords(state, t, (code) => reportReason(code, [], t));
    case 'imported':
      return { text: t(state.downloaded ? 'importedDownloaded' : 'imported', { source: state.source, name: state.name }) };
    case 'saveRefused':
      return { text: t('saveRefused', { reason: saveReason(state.code, state.document, t) }), tone: 'error' };
    case 'reviewSaved':
      return {
        text: state.markdown
          ? t(state.downloaded ? 'reviewExportDownloaded' : 'reviewExported', { name: state.name })
          : t(state.downloaded ? 'reviewDownloaded' : 'reviewSaved', { name: state.name }),
      };
    case 'findingsExported':
      return { text: t(state.downloaded ? 'reviewExportDownloaded' : 'findingsExported', { name: state.name }) };
    case 'cseExported':
      return { text: t(state.downloaded ? 'reviewExportDownloaded' : 'cseExported', { name: state.name }) };
    case 'cseExportRefused':
      return { text: t('cseNotWritten', { reason: reportReason(state.code, [], t) }), tone: 'error' };
    case 'findingsExportRefused':
      return { text: t('findingsNotWritten', { reason: reportReason(state.code, [], t) }), tone: 'error' };
    case 'reviewSaveRefused':
      return { text: t('reviewNotSaved', { reason: reportReason(state.code, [], t) }), tone: 'error' };
    case 'svgExported':
      // The interactive page says what it is and holds (X10, X11 of the UI text plan); the kit, where to read how it goes on a site (X5).
      if (state.as === 'page') return { text: t(state.downloaded ? 'pageExportDownloaded' : 'pageExported', { name: state.name }) };
      if (state.as === 'kit') return { text: t(state.downloaded ? 'kitExportDownloaded' : 'kitExported', { name: state.name }) };
      return { text: t(state.downloaded ? 'svgExportDownloaded' : 'svgExported', { name: state.name }) };
    case 'svgExportRefused': {
      return { text: t('svgNotExported', { reason: isExportRefusal(state.code) ? t(state.code) : state.code }), tone: 'error' };
    }
    case 'reviewOpened': {
      // Each count with its noun, which agrees with it (#780).
      const held = {
        findings: t('countFindings', { count: state.findings }),
        marks: t('countChecksFoundNothing', { count: state.marks }),
        proposals: t('countProposals', { count: state.proposals }),
      };
      return {
        text:
          state.stale + state.orphaned === 0
            ? t('reviewOpened', held)
            : t('reviewOpenedChanged', { ...held, stale: state.stale, orphaned: state.orphaned }),
      };
    }
    case 'reviewOpenRefused':
      return { text: t('reviewNotOpened', { reason: reportReason(state.code, state.arguments, t) }), tone: 'error' };
    case 'changesOpened':
      return { text: t('changesOpened', { name: state.name, again: t('changesReports', { count: state.again }), unknown: unknownWords(state.unknown, t) }) };
    case 'changesRefused':
      return { text: t('changesNotOpened', { reason: changesReason(state.code, state.arguments, t) }), tone: 'error' };
    case 'changesClosed':
      return { text: t('changesClosed') };
    case 'restored':
      return { text: t('restored') };
    case 'findingsRestored':
      return { text: t('findingsRestored') };
    case 'proposalShown':
      return { text: t('proposalShownStatus', { id: state.id }) };
    case 'proposalClosed':
      return { text: t('proposalClosedStatus', { id: state.id }) };
    case 'proposalAccepted': {
      // What the public marks it set changed in modules' sharing, as a mark
      // made from the menu says it (MX16, #753).
      const accepted = [t('proposalAcceptedStatus', { id: state.ids.join(t('listSeparator')) }), ...(state.modules ?? []).map((each) => sharingText(each, t))].join(t('sentenceJoin'));
      // Saved on accept (SG9 of the agent save plan): the accept was made
      // whatever the save says, and a save refused says why, as an error.
      return state.saved ? acceptedSavedWords(accepted, state.saved, t, (code) => reportReason(code, [], t)) : { text: accepted };
    }
    case 'proposalRejected':
      return { text: t('proposalRejectedStatus', { id: state.ids.join(t('listSeparator')) }) };
    case 'proposalRemoved':
      return { text: t('proposalRemovedStatus', { id: state.id }) };
    case 'proposalRemade':
      return { text: t('proposalRemadeStatus', { id: state.id }) };
    case 'markSet':
      return { text: t('markSetStatus', { node: state.node, pass: state.pass }) };
    case 'changeDecided':
      return { text: t('changesDecidedStatus', { name: state.name ?? t('changesNoName'), decision: t(state.verdict === null ? 'changesUndecided' : VERDICTS[state.verdict]) }) };
    case 'markRemoved':
      return { text: t('markRemovedStatus', { node: state.node, pass: state.pass }) };
    case 'markTaken':
      return { text: t('markTakenStatus', { node: state.node, pass: state.pass }) };
    case 'linkedRead':
      return { text: t('linkedReadDone', { name: state.document }) };
    case 'linkedNotRead':
      return { text: t('linkedNotRead', { name: state.document, reason: linkedReason(state, t) }), tone: 'error' };
    case 'linkedWrongName':
      return { text: t('linkedWrongName', { name: linkedFileName(state.document), chosen: state.chosen }), tone: 'error' };
    case 'agentSaved':
      if (state.case !== null && state.review !== null) return { text: t('agentSavedBoth', { client: state.client, case: state.case }) };
      if (state.case !== null) return { text: t('agentSavedCase', { client: state.client, case: state.case }) };
      return { text: t('agentSavedReview', { client: state.client, review: state.review ?? '' }) };
    case 'agentFiled':
      return {
        text:
          state.what === 'mark'
            ? t('agentFiledMark', { client: state.client, node: state.node })
            : state.what === 'proposal'
              ? t('agentFiledProposal', { client: state.client, id: state.id })
              : state.what === 'citation'
                ? t('agentCitedFinding', { client: state.client, id: state.id, node: state.node })
                : state.what === 'noLongerApplies'
                  ? t('agentNoLongerApplies', { client: state.client, id: state.id, node: state.node })
                : state.what === 'amended'
                  ? t('agentAmendedFinding', { client: state.client, id: state.id })
                  : state.what === 'withdrawn'
                    ? t('agentWithdrewFinding', { client: state.client, id: state.id })
                    : t('agentFiledFinding', { client: state.client, id: state.id, node: state.node }),
      };
    case 'reviewAsked':
      return { text: t('reviewAskedStatus', { id: state.id }) };
    case 'challengeAsked':
      return { text: t('challengeAskedStatus', { id: state.id }) };
    case 'challengeRecorded':
      return { text: t(state.refuted ? 'challengeRefutedRecordedStatus' : 'challengeRecordedStatus', { id: state.finding, identifier: state.identifier, counteredBy: state.counteredBy ?? '' }) };
    case 'pairingCopied':
      return state.copied ? { text: t('agentsPairingCopied') } : { text: t('packetCopyFailed'), tone: 'error' };
    case 'setupCopied':
      return state.copied ? { text: t('agentsSetupCopied', { client: state.client }) } : { text: t('packetCopyFailed'), tone: 'error' };
    case 'addressOpening':
      return { text: t(state.inBrowser ? 'addressOpeningBrowser' : 'addressOpeningTab', { address: state.address }) };
    case 'addressFailed':
      // The shell's codes (af_desktop::address): no opener, an address the
      // case does not hold, or one that is not a web address that opens.
      return {
        text: t(state.code === 'address-unopened' ? 'addressUnopened' : state.code === 'address-not-held' ? 'addressNotHeld' : 'addressRefused', { address: state.address }),
        tone: 'error',
      };
    case 'agentFileOpened':
      if (state.which === 'bundle') return state.opened ? { text: t('agentsBundleOpened') } : { text: t('agentsBundleNotOpened'), tone: 'error' };
      if (state.which === 'vscode' || state.which === 'cursor') {
        // The desktop's shell opened the client's install link, or could not.
        const client = state.which === 'vscode' ? 'VS Code' : 'Cursor';
        return state.opened ? { text: t('agentsInstallOpened', { client }) } : { text: t('agentsInstallNotOpened', { client }), tone: 'error' };
      }
      return state.opened ? { text: t('agentsPluginShown') } : { text: t('agentsPluginNotShown'), tone: 'error' };
    case 'agentInstallAsked':
      return { text: t('agentsInstallAsked', { client: state.which === 'vscode' ? 'VS Code' : 'Cursor' }) };
    case 'requestCopied':
      return state.copied ? { text: t('reviewRequestCopied') } : { text: t('packetCopyFailed'), tone: 'error' };
    case 'agentsTurnedOn':
      return { text: t('agentsTurnedOn') };
    case 'agentChallengesNotSet':
      return { text: t('agentsChallengesNotSet'), tone: 'error' };
    case 'agentFindingsCapNotSet':
      return { text: t('agentsFindingsCapNotSet'), tone: 'error' };
    case 'agentAlwaysStopped':
      return state.stopped
        ? { text: t('agentsAlwaysStopped', { client: state.client }) }
        : { text: t('agentsAlwaysNotStopped', { client: state.client }), tone: 'error' };
    case 'findingConfirmed':
      return { text: t('findingStillApplies', { id: state.id }) };
    case 'findingRemoved':
      return { text: t('findingRemovedStatus', { id: state.id }) };
    case 'proposalWhySaved':
      return { text: t(state.cleared ? 'proposalWhyClearedStatus' : 'proposalWhySavedStatus', { id: state.id }) };
    case 'reviewCancelled':
      return { text: t(state.challenge ? 'challengeCancelledStatus' : 'reviewCancelledStatus', { id: state.id, count: state.findings }) };
    case 'reviewRequestRefused':
      return { text: state.text, tone: 'error' };
    case 'recoveryDiscarded':
      return { text: t('recoveryDiscarded') };
    case 'reportDiscarded':
      return { text: t('reportDiscarded') };
    case 'recoverySetAside':
      return { text: unreadableSaid(state.codes, t) ?? '', tone: 'error' };
    case 'recoveryNotKept':
      return { text: t('recoveryNotKept', { reason: recoveryReason(state.code, t) }), tone: 'error' };
    case 'recoveryEarlierSetAside':
      return { text: t('recoveryEarlierSetAside') };
    case 'result': {
      const result = state.result;
      // The counts come with the problem list, after the diagram (RS7).
      if (result.result === 'opened') return { text: t('opened', { nodes: t('countNodes', { count: result.nodes }), edges: t('countEdges', { count: result.edges }) }) };
      // A new case not made had no file to open: its words say so alone.
      if (result.code === 'AF-NEW-001') return { text: wordRefusal(result, language), tone: 'error' };
      return { text: t('notOpened', { reason: wordRefusal(result, language) }), tone: 'error' };
    }
  }
}

/**
 * The application. `progress`, the start's (#1110), shows the startup
 * splash over it until the core is ready; without it, as in the tests that
 * render the application, there is none.
 */
export function App({
  start,
  initialLanguage,
  progress,
  japaneseProgress,
  facesWait,
}: {
  start: (language: Language) => Promise<Core>;
  initialLanguage: Language;
  progress?: StartProgress;
  /** The Japanese faces fetched after the start (#1124). */
  japaneseProgress?: StartProgress;
  /** Whether the diagram waits for them, which an open then says (#1124). */
  facesWait?: FacesWait;
}) {
  const [language, setLanguage] = useState<Language>(initialLanguage);
  const [layout, setLayout] = useState<WorkspaceLayout>(loadLayout);
  const [theme, setTheme] = useState<ThemeChoice>(() => initialTheme(location.search));
  const input = useRef<HTMLInputElement>(null);

  // View ▸ Draw shared elements once (#996): the core lays the diagram out
  // again when it changes.
  const [sharedOnce, setSharedOnceOn] = useState(loadSharedOnce);
  const setSharedOnce = (on: boolean) => {
    setSharedOnceOn(on);
    saveSharedOnce(on);
  };
  const doc = useDocument(start, initialLanguage, language, sharedOnce);
  // A pattern file (R24): the pattern editor's commands are offered (TP19),
  // and the words that name the file open say "the pattern" (#838).
  const isPattern = doc.pattern !== null;
  const t: T = useCallback((key, values) => translate(language, key, values, isPattern), [language, isPattern]);
  const { core, state, diagram, outline, packages, fileName, recent, reading, asked, history, opened } = doc;
  // A link of Element Properties asks that the canvas take the focus once the
  // package it shows is shown (`focusWhenShown`, #877). Any other diagram
  // asked for since, or another file, takes that back: the diagram arriving
  // later must not take the focus from where the user went (#883 review).
  const focusOnShow = useRef<{ package: string | null } | null>(null);
  // The Assurance Overview in place of the diagram (#1488). Held with the
  // file it was chosen for, so another file opens in its diagram. An element
  // or a package shown from elsewhere is shown in the diagram, which comes
  // back for it, also when it was the one shown or selected already.
  const [overviewOf, setOverviewOf] = useState<typeof opened | null>(null);
  // A change file held beside the file it was opened for (#1489), counted so
  // that another in its place is read, which of the two is shown, the reports
  // opened, and the reasons typed for a decision and not recorded, which
  // looking at the evidence in the diagram keeps.
  const [changes, setChanges] = useState<{ of: typeof opened; at: number; shown: ChangeShown; opened: ReadonlySet<string>; drafts: ReadonlyMap<string, string> } | null>(null);
  const showPackage = (id: string | null) => {
    setOverviewOf(null);
    focusOnShow.current = null;
    return doc.showPackage(id);
  };
  const showArchitecture = (id: string | null) => {
    setOverviewOf(null);
    focusOnShow.current = null;
    return doc.showArchitecture(id);
  };
  useEffect(() => {
    focusOnShow.current = null;
  }, [opened]);
  const view = useViewport(diagram, opened);
  const { viewport, selected, setSelected, centreSize, moveView, onCentreSize, fitAll, zoomBy, selectAndShow: selectInView, refitIfFitted, followEdit } =
    view;
  const selectAndShow = (id: string) => {
    setOverviewOf(null);
    selectInView(id);
  };
  // While a key moves the selection on the canvas, what is read for it
  // waits for the key to rest (#1293): the selection follows at once.
  const [keysMoving, setKeysMoving] = useState(false);
  // The row last chosen in the Navigator, for the canvas's active row: a
  // node's own row and its copies under second parents select one node.
  const [navigatorRow, setNavigatorRow] = useState<{ key: string } | null>(null);
  const restingSelected = useKept(selected, keysMoving);
  const details = useDetails(core, restingSelected, diagram);
  // The case's two languages, which every text edited is written in (LG2, LG4).
  const [editLanguages, takeEditLanguages] = useEditLanguages(core, diagram);
  // The Glossary tab: the case's terms, and which is chosen there.
  const { value: glossary, checking: glossaryChecking } = useGlossary(core, diagram);
  // The Guidelines tab: the SCCG catalogue, its order, and the guideline
  // chosen, kept here so that another panel can open one (SG4, SG5).
  const guidelines = useGuidelines(core);
  const [guidelinesOrder, setGuidelinesOrder] = useState<GuidelinesOrder>('category');
  const [guidelineReveal, setGuidelineReveal] = useState<GuidelineReveal | null>(null);
  const forgetGuidelineReveal = useCallback(() => setGuidelineReveal(null), []);
  // The pre-checks' candidates about the selected node, of the revision shown (SG5, SG6).
  const selectedCandidates =
    details?.type === 'element' && doc.problems && doc.problems.revision === details.revision
      ? doc.problems.problems.filter((problem) => problem.source === 'guidelines' && problem.elements[0]?.id === details.element.id)
      : [];
  // A guideline opened from Element Properties (SG5): shown in its tab, under
  // the node's role in the role order, the focus following.
  const openGuideline = (id: string, role: string) => {
    setGuidelineReveal({ id, role, focus: true });
    showPanel('guidelines');
  };
  // The review (milestone 4, step 1): read again with the document and with
  // the review's own revision, which the problem list carries (FI6).
  // Read again too once every open proposal is made again after a change
  // of the case (RS6).
  const { value: review, checking: reviewChecking, at: reviewAt } = useReview(core, diagram, doc.problems?.reviewRevision ?? null, opened, doc.rebased);
  // Agents over MCP (milestone 5, step 2): the setting the page keeps,
  // handed to the shell; the questions; what an agent filed (DL5 to DL10).
  const [agents, setAgents] = useState<Agents | null>(null);
  // The shell's link could not be handed the setting at the start (#1464): the agents button says so.
  const [agentsHandOverFailed, setAgentsHandOverFailed] = useState(false);
  const [agentsShown, setAgentsShown] = useState(false);
  // Help ▸ About (MB7).
  const [aboutShown, setAboutShown] = useState(false);
  const [agentServer, setAgentServer] = useState<AgentServer | null>(null);
  const [now, setNow] = useState(() => Date.now());
  const agentFiled = useRef<(what: AgentFiled) => void>(() => undefined);
  const agentSaved = useRef<(what: AgentSaved) => void>(() => undefined);
  // What an agent filed that the user has not been to see: the notice asks
  // whether to show it (DL8). Another file, a report opened in place of the
  // review or a recovery copy restored starts with none: their ids are
  // another review's.
  const [agentNews, setAgentNews] = useState<AgentNews[]>([]);
  // What an agent filed that the user has not chosen in the Review tab yet:
  // its row is marked new there.
  const [agentUnseen, setAgentUnseen] = useState<ReadonlySet<string>>(new Set());
  useEffect(() => {
    setAgentNews([]);
    setAgentUnseen(new Set());
  }, [opened]);
  useEffect(() => {
    // A recovery copy restored over the same diagram says findingsRestored.
    if (state.kind !== 'reviewOpened' && state.kind !== 'restored' && state.kind !== 'findingsRestored') return;
    setAgentNews([]);
    setAgentUnseen(new Set());
  }, [state]);
  // What the user has dealt with otherwise goes for good: reopened later, it
  // is not news from the agent again.
  useEffect(() => {
    setAgentNews((before) => {
      const next = unsettledNews(before, review);
      return next.length === before.length ? before : next;
    });
  }, [review]);
  // The setting kept, handed to the shell as the page starts: what the user
  // changes after waits for it, so the hand-over cannot undo the change.
  const agentsHandedOver = useRef<Promise<unknown>>(Promise.resolve());
  /**
   * `step` asked of the agents' link once what was asked of it before has answered, and what is asked after held until
   * it has: a withdrawal of Always and the setting handed over again are never crossed, so neither undoes the other
   * (#1280).
   */
  const agentsInTurn = <T,>(step: () => Promise<T>): Promise<T> => {
    const run = agentsHandedOver.current.then(step);
    agentsHandedOver.current = run.catch(() => undefined);
    return run;
  };
  // An agent's save (SG6 of the agent save plan): said in the status
  // line, and the save state read again, as the user's own Save does.
  agentSaved.current = (what) => {
    doc.agentSaved({ kind: 'agentSaved', client: clientName(what.client, t), case: what.case, review: what.review });
  };
  agentFiled.current = (what) => {
    doc.reviewChanged();
    const row = what.node ? outline.find((candidate) => candidate.id === what.node) : undefined;
    const node = row ? elementName({ id: row.id, identifier: row.identifier, kind: row.kind }, language) : (what.node ?? '');
    doc.sayNews({ kind: 'agentFiled', client: clientName(what.client, t), what: what.kind, id: what.id ?? '', node });
    setAgentNews((before) => withNews(before, { client: what.client, kind: what.kind, id: what.id ?? null, node: what.node ?? null }));
    if ((what.kind === 'finding' || what.kind === 'proposal') && what.id) {
      const key = itemKey(what.kind, what.id);
      setAgentUnseen((before) => new Set([...before, key]));
    }
  };
  useEffect(() => {
    const link = core?.agents;
    if (!link) {
      setAgents(null);
      return;
    }
    let live = true;
    let stop: (() => void) | null = null;
    const kept = loadAgents();
    // Listening first: a question an agent asks as the link starts is heard.
    // When an agent may challenge goes first: no call is answered before
    // the link is on (CR11 of the challenge round).
    const handOver = () =>
      link
        .setChallenges(loadAgentChallenges())
        .catch(() => undefined)
        // The cap on an agent's findings too (#1151): no finding is counted
        // against another before the link is on.
        .then(() => link.setFindingsCap(loadFindingsCap()))
        .catch(() => undefined)
        .then(() => link.set(kept.on, kept.always))
        .then(
        (state) => {
          if (live) setAgents(state);
        },
        // The agents button says so, rather than starting for ever (#1464).
        () => {
          if (live) setAgentsHandOverFailed(true);
        },
      );
    agentsHandedOver.current = link
      .listen(
        () => {
          link.state().then(
            (state) => {
              if (live) setAgents(state);
            },
            () => undefined,
          );
        },
        (what) => agentFiled.current(what),
        (what) => agentSaved.current(what),
      )
      .then(
        (unlisten) => {
          if (live) stop = unlisten;
          else unlisten();
        },
        () => undefined,
      )
      .then(handOver);
    // Always withdrawn in another tab of this origin is withdrawn here too, at
    // once, filing on the case open with it; one given there is not taken up
    // here, which would widen what this tab's user allowed (#1280).
    const keptElsewhere = (event: StorageEvent) => {
      if (!agentsKeptChanged(event)) return;
      const kept = loadAgents().always;
      agentsInTurn(async () => {
        const now = await link.state();
        for (const name of now.always) if (!kept.includes(name)) await link.withdrawAlways(name);
        return link.state();
      }).then(
        (state) => {
          if (live) setAgents(state);
        },
        () => undefined,
      );
    };
    window.addEventListener('storage', keptElsewhere);
    return () => {
      live = false;
      stop?.();
      window.removeEventListener('storage', keptElsewhere);
    };
  }, [core]);
  // Who called lately is said for two minutes: the clock moves it on.
  useEffect(() => {
    if (!agents?.on) return;
    const tick = window.setInterval(() => setNow(Date.now()), 15_000);
    return () => window.clearInterval(tick);
  }, [agents?.on]);
  useEffect(() => {
    setNow(Date.now());
  }, [agents]);
  const setAgentsOn = (on: boolean, then?: (state: Agents | null) => void) => {
    const link = core?.agents;
    if (!link) return;
    // Kept only once the shell has it: the box and what is kept agree. With
    // the clients always allowed as the shell holds them now, not as they
    // were shown: one withdrawn just before is not given back (#1280).
    agentsInTurn(() => link.state().then((now) => link.set(on, now.always)))
      .then(
      (state) => {
        setAgents(state);
        saveAgents({ on: state.on, always: state.always });
        then?.(state);
      },
      () => then?.(null),
    );
  };
  // When an agent may challenge (CR11 of the challenge round), the Agents
  // dialog's choice: kept per user once the core has it, so what the dialog
  // shows is what the core holds.
  const [agentChallenges, setAgentChallengesShown] = useState<AgentChallenges>(loadAgentChallenges);
  const setAgentChallenges = (setting: AgentChallenges) => {
    const link = core?.agents;
    if (!link) return;
    agentsHandedOver.current
      .then(() => link.setChallenges(setting))
      .then(
        () => {
          setAgentChallengesShown(setting);
          saveAgentChallenges(setting);
        },
        // Not taken: the choice stays as it was, and the status says so.
        () => doc.say({ kind: 'agentChallengesNotSet' }),
      );
  };
  // How many findings an agent files before the user is asked
  // whether it may file more (ASVS V2.4.1, #1151), the Agents dialog's
  // number: kept per user once the link has it, as the challenge setting is.
  const [findingsCap, setFindingsCapShown] = useState<number>(loadFindingsCap);
  const setFindingsCap = (cap: number) => {
    const link = core?.agents;
    if (!link) return;
    agentsHandedOver.current
      .then(() => link.setFindingsCap(cap))
      .then(
        // A question it answered goes at once.
        (state) => {
          setAgents(state);
          setFindingsCapShown(cap);
          saveFindingsCap(cap);
        },
        // Not taken: the number stays as it was, and the status says so.
        () => doc.say({ kind: 'agentFindingsCapNotSet' }),
      );
  };
  // The review request's Turn on agents (R10 of the UI text plan): as the
  // dialog's checkbox. In the browser an agent pairs with a code, which the
  // dialog shows: it opens to show it. Not turned on, or on with its link
  // not started, the dialog opens too: it says why.
  const turnOnAgents = () =>
    setAgentsOn(true, (state) => {
      if (state?.on && !state.failed) doc.say({ kind: 'agentsTurnedOn' });
      if (!state?.on || state.failed || state.pairing) setAgentsShown(true);
    });
  const answerAgent = (id: string, answer: AgentAnswer, library: boolean) => {
    const link = core?.agents;
    if (!link) return;
    link.answer(id, answer, library).then(
      (state) => {
        setAgents(state);
        // Always for this client is kept per user (DL7).
        saveAgents({ on: state.on, always: state.always });
      },
      // The question is gone, as when the case changed: what waits now is read again.
      () => {
        link.state().then(setAgents, () => undefined);
      },
    );
  };
  // The dialog shows the agents as the shell has them now.
  const showAgents = () => {
    const link = core?.agents;
    if (!link) return;
    // af-mcp as the desktop has it, for the setup of each client (RA17);
    // none in the browser, or where the shell could not say.
    Promise.all([link.state(), link.server().catch(() => null)]).then(
      ([state, server]) => {
        setAgents(state);
        setAgentServer(server);
        setAgentsShown(true);
      },
      () => undefined,
    );
  };
  const selectedElement = details?.type === 'element' ? details.element : null;
  // The details shown are of a node no longer selected, while the selected
  // one's are read (#737): nothing is filed on it, nor its packet opened.
  const detailsBehind = details !== null && behindSelection(details, selected);
  const selectedFindings =
    selectedElement && review ? review.findings.filter((finding) => finding.node.id === selectedElement.id && findingOpen(finding)) : [];
  // The node a finding is being filed on (FI8), with what is chosen already.
  const [filing, setFiling] = useState<Filing | null>(null);
  // Who started the filing open, told once whether it filed a finding (#1150).
  const filingEnded = useRef<((filed: boolean) => void) | null>(null);
  const endFiling = (filed: boolean) => {
    const ended = filingEnded.current;
    filingEnded.current = null;
    ended?.(filed);
    setFiling(null);
  };
  useEffect(() => {
    endFiling(false);
  }, [opened]);
  const startFiling = (ids: string[], problem: string, ended?: (filed: boolean) => void) => {
    const profile = selectedElement?.sccg?.profile;
    if (!selectedElement || !profile || detailsBehind) {
      ended?.(false);
      return;
    }
    filingEnded.current?.(false);
    filingEnded.current = ended ?? null;
    setFiling({
      node: selectedElement.id,
      name: elementName({ id: selectedElement.id, identifier: selectedElement.identifier, kind: selectedElement.kind }, language),
      profile,
      guidelines: ids,
      problem,
    });
  };
  // The user's name for reviews (FI5, RT10): set in Edit ▸ Your name for
  // reviews…, kept per user, and shown where it is recorded.
  const [reviewer, setReviewerName] = useState(loadReviewer);
  const [naming, setNaming] = useState(false);
  // The files the case cites by `href` (SF2 of docs/roadmap/modular-files.md):
  // listed again for each file opened, each revision, as an edit may cite
  // another, and each layout, as a Save As elsewhere forgets those read;
  // the dialog is open while `linkedShown`.
  const [linked, setLinked] = useState<LinkedFile[]>([]);
  const [linkedShown, setLinkedShown] = useState(false);
  const linkedAt = diagram ? `${diagram.revision}:${diagram.layout}` : null;
  useEffect(() => {
    if (!core || linkedAt === null) {
      setLinked([]);
      return;
    }
    let current = true;
    core.linkedFiles().then(
      (files) => {
        if (current) setLinked(files);
      },
      () => undefined,
    );
    return () => {
      current = false;
    };
  }, [core, opened, linkedAt]);
  const linkedUnread = linked.filter((file) => file.state === 'unread').length;
  const relisted = async () => {
    if (core) setLinked(await core.linkedFiles());
  };
  const linkedAnswer = async (document: string, result: LinkResult) => {
    if (result.result === 'read') doc.say({ kind: 'linkedRead', document });
    else doc.say({ kind: 'linkedNotRead', document, code: result.code, cause: result.cause });
    // Its away elements read through to it now, or say why not (SF3).
    await Promise.all([relisted(), doc.relinked()]);
  };
  // The desktop reads it from the case's folder, the path the row shows.
  const readLinked = (document: string) => {
    const read = core?.readLinkedFile;
    if (!read) return;
    void read(document).then((result) => linkedAnswer(document, result));
  };
  // A file picked or dropped: only one of the name the case cites (SF2),
  // read whole up to a case's cap.
  const pickLinked = (document: string, file: File) => {
    if (!core) return;
    if (file.name !== linkedFileName(document)) {
      doc.say({ kind: 'linkedWrongName', document, chosen: file.name });
      return;
    }
    // The case's own file is never read beside it as another (#970).
    if (linkedIsOwnFile(document, fileName)) {
      void core.linkFailed(document, 'AF-LINKED-008').then(() => linkedAnswer(document, { result: 'refused', code: 'AF-LINKED-008', cause: null }));
      return;
    }
    // Too large or unreadable: recorded, so the row says why (AF-LINKED-003).
    const unreadable = () =>
      core.linkFailed(document, 'AF-LINKED-003').then(() => linkedAnswer(document, { result: 'refused', code: 'AF-LINKED-003', cause: null }));
    void readCapped(file, CASE_BYTES_MAX).then(
      (read) => (read.kind === 'bytes' ? core.linkFile(document, read.bytes).then((result) => linkedAnswer(document, result)) : unreadable()),
      unreadable,
    );
  };
  const setReviewer = (name: string) => {
    setReviewerName(name);
    saveReviewer(name);
  };
  const named = reviewer.trim() === '' ? null : reviewer.trim();
  const recordedAs = <RecordedAs name={named} t={t} onChange={() => setNaming(true)} />;
  // A profile's passes, as the catalogue gives them: the Review tab's Checked
  // counts a node once each has filed, as the request strip does (RP2).
  const profilePasses = useCallback(
    (profile: string) => {
      const catalogue = guidelines && guidelines !== 'unavailable' ? guidelines : null;
      return catalogue?.profiles.find((each) => each.id === profile)?.passes.map((pass) => pass.id) ?? null;
    },
    [guidelines],
  );
  // A pass of a profile in words: its name, or the whole profile (PK7).
  const passName = (profile: string | null | undefined, pass: string | null) => {
    if (pass === null) return t('packetOnePass');
    const catalogue = guidelines && guidelines !== 'unavailable' ? guidelines : null;
    return catalogue?.profiles.find((each) => each.id === profile)?.passes.find((each) => each.id === pass)?.displayName ?? pass;
  };
  // A finding open in a pass marked as having found nothing takes the mark
  // away (PK7), however it came to be open there: said in the status, from
  // what the core says it took away.
  const sayUnmarked = (result: ReviewResult, profile: string | null = null) => {
    if (result.result !== 'done') return;
    const [taken] = result.unmarked;
    if (!taken) return;
    const mark = review?.marks.find((each) => each.node.id === taken.node && each.pass === taken.pass);
    const name = mark ? elementName(mark.node, language) : taken.node;
    const of = profile ?? review?.findings.find((finding) => finding.node.id === taken.node)?.profile ?? null;
    doc.say({ kind: 'markTaken', node: name, pass: passName(of, taken.pass) });
  };
  const fileFinding = async (ids: string[], problem: string, repair: string, doubt: Doubt | null): Promise<FindingRefusal | null> => {
    if (!filing) return null;
    const fix = repair.trim() === '' ? null : repair;
    const editing = filing.edit;
    // With a kind of doubt, a challenge (CR4 of the challenge round).
    const result = await doc.changeReview((on) =>
      editing
        ? on.editFinding(editing, ids, problem, fix, Date.now())
        : doubt
          ? on.fileChallenge(filing.node, ids, problem, fix, doubt, named, Date.now())
          : on.fileFinding(filing.node, ids, problem, fix, named, Date.now()),
    );
    if (result.result === 'refused') return { code: result.code, text: reviewRefusal(result.code, result.arguments, t) };
    sayUnmarked(result, filing.profile);
    endFiling(true);
    return null;
  };
  // A node's review packet (PK6), and its passes marked as having found
  // nothing (PK7).
  const [packetFor, setPacketFor] = useState<PacketFor | null>(null);
  useEffect(() => {
    setPacketFor(null);
  }, [opened]);
  // View ▸ Development mode (DL18): the review packet is shown only while it
  // is on, and turning it off closes the packet's dialog.
  const [development, setDevelopmentOn] = useState(loadDevelopment);
  const setDevelopment = (on: boolean) => {
    setDevelopmentOn(on);
    saveDevelopment(on);
    if (!on) setPacketFor(null);
  };
  const openPacket = () => {
    if (!selectedElement || detailsBehind) return;
    setPacketFor({ node: selectedElement.id, name: selectedName() });
  };
  const fetchPacket = useCallback(
    (node: string, intent: string | null) =>
      core ? core.packet(node, intent) : Promise.resolve<PacketResult>({ result: 'refused', code: 'AF-REVIEW-010', arguments: [] }),
    [core],
  );
  // The selected node's name, as the review packet and a mark's status line say it.
  const selectedName = () =>
    selectedElement ? elementName({ id: selectedElement.id, identifier: selectedElement.identifier, kind: selectedElement.kind }, language) : '';
  const marking = async (node: string, name: string, pass: string | null, on: boolean): Promise<string | null> => {
    // The node is the one selected: the packet's dialog is modal, and Element Properties shows the selected one's passes (#1305).
    const profile = selectedElement?.sccg?.profile;
    const result = await doc.changeReview((runs) => (on ? runs.markNothingFound(node, pass, named, Date.now()) : runs.removeMark(node, pass)));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    doc.say({ kind: on ? 'markSet' : 'markRemoved', node: name, pass: passName(profile, pass) });
    return null;
  };
  // What a person decides of a report a change affects (WC8), kept in the review.
  const decideOn = async (report: ChangeReport, verdict: ChangeVerdict, reason: string): Promise<string | null> => {
    const result = await doc.changeReview((runs) => runs.decideChange(report.artifact, report.question, verdict, reason.trim() === '' ? null : reason.trim(), named, Date.now()));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    doc.say({ kind: 'changeDecided', name: report.name, verdict });
    return null;
  };
  const undecideOn = async (report: ChangeReport): Promise<string | null> => {
    const result = await doc.changeReview((runs) => runs.undecideChange(report.artifact, report.question));
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    doc.say({ kind: 'changeDecided', name: report.name, verdict: null });
    return null;
  };
  // Ask an agent to review… (DL16): offered while the user's own agents can
  // reach the case (Agents (MCP) on, in the desktop). Asking is a change to
  // the review, as filing is: the request is kept in it, and in its report
  // and recovery copy, the next replacing it. The page shows the active one
  // in the Review tab and on the diagram until it is withdrawn, and tells
  // the shell it and the node selected, which an agent reads with
  // `review_request` when the user asks it to in its chat. Nothing is
  // copied: the user asks in their own words.
  const agentsReach = !!core?.agents && agents?.on === true;
  // Held with the file it was made on: one of an earlier file is none, from
  // the render that shows the new file.
  const [askingFor, setAskingFor] = useState<{ about: AskReviewFor; kind: RequestKind; of: typeof opened } | null>(null);
  // File ▸ Close leaves `opened` as it was: with no case open there is no
  // request either.
  const caseOpen = diagram !== null;
  const askingReview = caseOpen && askingFor?.of === opened ? askingFor.about : null;
  useEffect(() => {
    if (caseOpen) return;
    setAskingFor(null);
  }, [caseOpen]);
  const askingKind: RequestKind = askingFor?.kind ?? 'review';
  const setAskingReview = (about: AskReviewFor | null, kind: RequestKind = 'review') => setAskingFor(about ? { about, kind, of: opened } : null);
  // The review's active request, as the shell is told it. The review is of
  // the file open (`useReview`), so the shell is never told the last case's
  // request after the case changed.
  const activeRequest = caseOpen ? (review?.requests.find((request) => request.status.status === 'active') ?? null) : null;
  const reviewAsk = useMemo<ReviewAsk | null>(
    () => (activeRequest ? { id: activeRequest.id, scope: activeRequest.scope, nodes: activeRequest.nodes, at: activeRequest.at } : null),
    // A new review read holds the same request again: told once, unless
    // what it is changed (another report opened in place of the review).
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [activeRequest?.id, activeRequest?.at, activeRequest?.scope, activeRequest?.nodes.join(' ')],
  );
  const selectedNode = selected !== null && diagram?.diagram.nodes.some((node) => node.id === selected) ? selected : null;
  useEffect(() => {
    const link = core?.agents;
    if (!link || !agentsReach) return;
    link.tell(reviewAsk, selectedNode, fileName ?? null).catch(() => undefined);
  }, [core, agentsReach, reviewAsk, selectedNode, fileName]);
  const nodeName = (id: string) => {
    const row = outline.find((candidate) => candidate.id === id && !candidate.reference);
    return row ? elementName({ id: row.id, identifier: row.identifier, kind: row.kind }, language) : id;
  };
  /** Ask an agent to review… or, with `challenge`, Ask an agent to challenge… (CR3 of the challenge round), about the node `id`. */
  const startAskReview = (id: string, kind: RequestKind = 'review') => {
    setAskingReview({ node: id, name: nodeName(id), under: nodesUnder(outline, id).length, whole: wholeCase(outline).length }, kind);
  };
  const askReview = async (scope: ReviewScope) => {
    const about = askingReview;
    if (!about) return;
    const kind = askingKind;
    setAskingReview(null);
    const nodes = requestNodes(outline, about.node, scope);
    const at = Date.now();
    const result = await doc.changeReview((on) => (kind === 'challenge' ? on.askChallenge(scope, nodes, named, at) : on.askReview(scope, nodes, named, at)));
    if (result.result === 'refused') {
      doc.say({ kind: 'reviewRequestRefused', text: reviewRefusal(result.code, result.arguments, t) });
      return;
    }
    doc.say({ kind: kind === 'challenge' ? 'challengeAsked' : 'reviewAsked', id: result.finding ?? '' });
    // Where it is kept: the Review tab, with how to start it.
    showPanel('review');
  };
  // How far the request has come: a node is checked once every pass of its
  // profile has filed since it was asked, by anyone (RP2). A node no longer
  // in the case, and a neutral node, which has no profile and so no packet,
  // cannot be: they are left out, of the count and of the marks.
  // A challenge request counts its nodes challenged, and the challenges
  // open on them (CR10 of the challenge round).
  const reviewKind: RequestKind = activeRequest?.kind ?? 'review';
  const reviewProgress = useMemo(() => (reviewAsk ? requestProgress(reviewAsk, review, reviewKind) : null), [reviewAsk, review, reviewKind]);
  // What agents did on the request, as the core measured it from the
  // calls it answered (step 2): what waiting, in progress and quiet are
  // read from (RP3), and the node being checked. Not any call: a call for
  // another request, or for none, is not activity on this one.
  const reviewActivity = reviewAsk ? activityOf(reviewAsk, agents?.activity) : null;
  // In the browser, whether af-mcp was paired since agents were turned on:
  // dialing again is then a pairing lost, not one still to be made.
  const [agentsPaired, setAgentsPaired] = useState(false);
  const pairingState = agents?.pairing?.state ?? null;
  useEffect(() => {
    if (pairingState === 'connected') setAgentsPaired(true);
    else if (pairingState === null) setAgentsPaired(false);
  }, [pairingState]);
  // The request's state, said in the status bar (RP1, RP3): derived, never set.
  const reviewState =
    reviewAsk && reviewProgress
      ? requestState(
          reviewAsk,
          reviewProgress,
          { on: agentsReach, listening: agents?.listening ?? false, pairing: agents?.pairing ?? null, paired: agentsPaired, activity: reviewActivity },
          now,
        )
      : null;
  // What the status bar's review button says, said for a screen reader as
  // the state changes (WCAG 4.1.3): not each count or minute, and not
  // finished, which the Notice says. A cancel is the status line's.
  const [reviewAnnounced, setReviewAnnounced] = useState('');
  const reviewStateSaid = useRef<string | null>(null);
  const reviewStateKey = reviewAsk && reviewState ? `${reviewAsk.id} ${reviewState.state}` : null;
  useEffect(() => {
    if (reviewStateKey === reviewStateSaid.current) return;
    reviewStateSaid.current = reviewStateKey;
    if (!reviewAsk || !reviewProgress || !reviewState || reviewState.state === 'done') return;
    setReviewAnnounced(reviewStatusText({ id: reviewAsk.id, kind: reviewKind, state: reviewState, checked: reviewProgress.checked.size, total: reviewProgress.nodes.length }, t));
    // Once per state of a request.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [reviewStateKey]);
  const requestedMarks = useMemo<RequestedMarks | null>(
    () => (reviewProgress ? { nodes: new Set(reviewProgress.nodes), checked: reviewProgress.checked, being: reviewProgress.being } : null),
    [reviewProgress],
  );
  // "Checking G5" in the strip (step 2): the node an agent last read a
  // packet of or filed on, while it is not checked yet.
  const reviewCheckingNode = checkingNode(reviewState, reviewProgress, reviewActivity?.node);
  /**
   * Cancel review (RP4 to RP7): the request ends, and with it its review;
   * the core refuses agents its nodes until the user asks again. What was
   * filed stays (RP9), and the status line says how many findings. The
   * shell is then told none. A proposal open does not hold it.
   */
  const cancelReviewRequest = async () => {
    if (!reviewAsk) return;
    const id = reviewAsk.id;
    const findings = reviewProgress?.findings ?? 0;
    const result = await doc.changeReview((on) => on.withdrawReviewRequest(id, Date.now()));
    if (result.result === 'refused') doc.say({ kind: 'reviewRequestRefused', text: reviewRefusal(result.code, result.arguments, t) });
    else {
      // The status line says it, a polite region itself.
      doc.say({ kind: 'reviewCancelled', id, findings, challenge: reviewKind === 'challenge' });
    }
  };
  /** Dismiss, once every node is checked. The shell is then told none. */
  const dismissReviewRequest = async () => {
    if (!reviewAsk) return;
    const id = reviewAsk.id;
    const result = await doc.changeReview((on) => on.dismissReviewRequest(id, Date.now()));
    if (result.result === 'refused') doc.say({ kind: 'reviewRequestRefused', text: reviewRefusal(result.code, result.arguments, t) });
  };
  // A request that finishes while the page watches is announced once, in
  // the one Notice (RP10, RP11): finished is read from the filings, never
  // said by the agent. One already done when the case is opened is not.
  const [reviewFinished, setReviewFinished] = useState<{ id: string; kind: RequestKind; checked: number; total: number } | null>(null);
  const reviewUnfinished = useRef(new Set<string>());
  const finishedNow = reviewAsk && reviewProgress?.done ? { id: reviewAsk.id, kind: reviewKind, checked: reviewProgress.checked.size, total: reviewProgress.nodes.length } : null;
  useEffect(() => {
    if (!reviewAsk || !reviewProgress) return;
    if (!reviewProgress.done) reviewUnfinished.current.add(reviewAsk.id);
    else if (finishedNow && reviewUnfinished.current.delete(reviewAsk.id)) setReviewFinished(finishedNow);
    // Once per request, as it becomes done.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [reviewAsk?.id, reviewProgress?.done]);
  // The Notice is the request's: it goes when the request is dismissed,
  // cancelled or replaced, or another review is opened.
  useEffect(() => {
    setReviewFinished((finished) => (finished && finished.id === reviewAsk?.id ? finished : null));
  }, [reviewAsk?.id]);
  useEffect(() => {
    reviewUnfinished.current.clear();
    setReviewFinished(null);
  }, [opened]);
  // What Cancel review asks first, once something was picked up (RP5):
  // what stays, and that the agent is stopped in its own chat.
  const confirmCancel =
    reviewAsk && reviewProgress && pickedUp(reviewAsk, reviewProgress, reviewActivity)
      ? reviewProgress.filed
        ? t(reviewKind === 'challenge' ? 'challengeCancelConfirm' : 'reviewCancelConfirm', { id: reviewAsk.id, count: reviewProgress.findings })
        : t(reviewKind === 'challenge' ? 'challengeCancelConfirmNothing' : 'reviewCancelConfirmNothing', { id: reviewAsk.id })
      : null;
  // What the Review tab does to a finding (FI9); each answers why not, in words.
  const answered = async (run: Parameters<typeof doc.changeReview>[0]) => {
    const result = await doc.changeReview(run);
    if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
    sayUnmarked(result);
    return null;
  };
  const reviewActions: ReviewActions = {
    edit: (finding) => {
      // The node's profile now: what the core checks new guidelines against.
      const profile = finding.profile;
      if (!profile || !guidelines || guidelines === 'unavailable') return t('reviewEditNoProfile');
      filingEnded.current?.(false);
      filingEnded.current = null;
      setFiling({
        node: finding.node.id,
        name: elementName(finding.node, language),
        profile,
        guidelines: finding.guidelines,
        problem: finding.problem,
        repair: finding.repair ?? '',
        edit: finding.id,
      });
      return null;
    },
    resolve: (id, note) => answered((on) => on.resolveFinding(id, named, note.trim() === '' ? null : note, Date.now())),
    // A challenge's three endings (CR7 of the challenge round): fixed or
    // refuted in the review, recorded as a counter goal in the case, one
    // undo step, which the diagram then shows selected.
    resolveChallenge: (id, ending, note) => answered((on) => on.resolveChallenge(id, ending, named, note.trim() === '' ? null : note, Date.now())),
    // Refuted and also recorded in the case (CR8): the same, refuted with its note.
    recordChallenge: async (id, note, refuted) => {
      if (!diagram) return t('reviewRefusedUnavailable');
      const node = review?.findings.find((each) => each.id === id)?.node.id ?? null;
      const refused = await doc.recordChallenge(id, node, named, note.trim() === '' ? null : note, diagram.revision, followEdit, refuted);
      if (!refused) return null;
      // AF-REVIEW-047 and 051 name a node by its id second: said by its name.
      const said = refused.code === 'AF-REVIEW-047' || refused.code === 'AF-REVIEW-051' ? refused.arguments.map((each, index) => (index === 1 ? nodeName(each) : each)) : refused.arguments;
      return reviewRefusal(refused.code, said, t);
    },
    reopen: (id) => answered((on) => on.reopenFinding(id)),
    // Said once done (RV5 of the UI text plan).
    confirm: async (id) => {
      const result = await doc.changeReview((on) => on.confirmFinding(id));
      if (result.result === 'refused') return reviewRefusal(result.code, result.arguments, t);
      // A mark it took is the more urgent news.
      if (result.result === 'done' && result.unmarked.length > 0) sayUnmarked(result);
      else doc.say({ kind: 'findingConfirmed', id });
      return null;
    },
    // Said once done (#1054), as focus goes on to another row; a mark it took is the more urgent news.
    remove: async (id) => {
      const result = await doc.changeReview((on) => on.removeFinding(id));
      if (result.result === 'refused') return { removed: false, refusal: reviewRefusal(result.code, result.arguments, t) };
      if (result.result === 'done' && result.unmarked.length > 0) sayUnmarked(result);
      else doc.say({ kind: 'findingRemoved', id });
      return { removed: true, refusal: null };
    },
    openGuideline: (id, role) => openGuideline(id, role),
    // Set below, with the proposal open.
    propose: null,
    proposals: {
      preview: () => Promise.resolve(),
      accept: () => undefined,
      acceptChain: () => undefined,
      reject: () => undefined,
      setWhy: () => Promise.resolve(null),
      remake: () => Promise.resolve(null),
      remove: () => Promise.resolve({ removed: false, refusal: null }),
      openPattern: () => undefined,
    },
  };
  // The proposal open (milestone 4, step 2): every view is of the case as
  // it leaves it, and every edit goes into it (PP3). What it adds and
  // changes is marked on the diagram of the revision it was read at (PP4).
  const proposalOpen = diagram !== null ? (history?.proposal ?? null) : null;
  const { value: proposing } = useProposing(core, diagram);
  // What the proposal previewed changes, of the revision drawn.
  const proposingShown = proposing && proposing.id === proposalOpen && proposing.revision === diagram?.revision ? proposing : null;
  const proposedMarks = useMemo<ProposedMarks | null>(() => {
    if (!proposing || !diagram || proposing.revision !== diagram.revision) return null;
    const theirs = proposing.after ? [...proposing.after.added, ...proposing.after.changed] : [];
    return { added: new Set(proposing.added), changed: new Set(proposing.changed), theirs: new Set(theirs) };
  }, [proposing, diagram]);
  // The node the Review tab asked to select once the proposal it chose is
  // shown (RT9): on the diagram of that proposal, which may add it.
  const wantedNode = useRef<{ node: string; proposal: string | null } | null>(null);
  useEffect(() => {
    const wanted = wantedNode.current;
    if (!wanted || !diagram || proposalOpen !== wanted.proposal) return;
    wantedNode.current = null;
    showNode(wanted.node);
    // Only once the proposal asked for is the one shown.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [diagram, proposalOpen]);
  // What an edit made from the canvas or its menu changed besides what was
  // chosen (UT3; R4): said in a popup at the node, or where the node or the
  // line removed was drawn, while the status line says it with Undo. Closed
  // by the next action, whose message is another.
  const [canvasSaid, setCanvasSaid] = useState<{ made: number; node: string | null; at: AnchorRect | null; package: string | null } | null>(null);
  useEffect(() => {
    setCanvasSaid(null);
  }, [opened]);
  /** Where the node or the line `id` is drawn now, in client px; null when the diagram shown does not draw it. */
  const drawnAt = useCallback(
    (id: string): AnchorRect | null => {
      const area = document.querySelector('canvas.af-canvas')?.getBoundingClientRect();
      // Of a shared leaf's copies (#996), one in view.
      const copy = diagram && area ? copyToShow(diagram.diagram, id, viewport, area.width, area.height) : undefined;
      const bounds = diagram ? (copy?.bounds ?? boundsOf(diagram.diagram, id)) : null;
      if (!bounds || !viewport || !area) return null;
      const { scale, offsetX, offsetY } = viewport;
      return { x: area.left + offsetX + bounds.x * scale, y: area.top + offsetY + bounds.y * scale, width: bounds.width * scale, height: bounds.height * scale };
    },
    [diagram, viewport],
  );
  // Accept… or Reject… asked of a proposal.
  const [deciding, setDeciding] = useState<{ id: string; how: 'accept' | 'reject' | 'acceptChain' } | null>(null);
  useEffect(() => {
    setDeciding(null);
  }, [opened]);
  const proposal = doc.proposal;
  /** Starts a proposal, answering `finding` if given, with `node` selected. */
  const starting = useRef(false);
  const startProposal = (finding: string | null, node: string | null) => {
    // A second click before the first is answered starts nothing more.
    if (starting.current) return;
    starting.current = true;
    void proposal((on) => on.startProposal(finding, named, Date.now()), undefined, followEdit).then((outcome) => {
      starting.current = false;
      if (outcome === 'applied' && node) setSelected(node);
    });
  };
  const closeProposal = (id: string) => void proposal((on) => on.closeProposal(Date.now()), { kind: 'proposalClosed', id }, followEdit);
  /**
   * Accepts the proposals `ids` with `accept`, saying with it what the
   * public marks they set changed in modules' sharing, as a mark made from
   * the menu says it (MX16; #753): in the status line, and in a popup at the
   * node when it is drawn (UT3). The marks are read on the case before: a
   * proposal shown is closed first, as a step of its own, as the accept
   * would close it, and shown again if the accept is refused.
   */
  const acceptSaying = async (ids: readonly string[], said: Extract<DocumentState, { kind: 'proposalAccepted' }>, accept: (on: Core) => Promise<EditResult>) => {
    const marked = new Set<string>();
    for (const id of ids) {
      for (const change of review?.proposals.find((each) => each.id === id)?.changes ?? []) {
        if (change.command === 'setPublic' && change.elements[0]) marked.add(change.elements[0].id);
      }
    }
    const nodes = [...marked];
    // One that changes nothing is dropped as it closes: it is left to the
    // accept, which refuses it.
    const empty = proposing?.id === proposalOpen && proposing?.commands === 0;
    const open = nodes.length > 0 && proposalOpen !== null && ids.includes(proposalOpen) && !empty ? proposalOpen : null;
    if (open !== null) {
      const closed = await proposal((on) => on.closeProposal(Date.now()), { kind: 'proposalClosed', id: open }, followEdit);
      if (closed !== 'applied') return;
    }
    let made: number | null = null;
    let at: string | null = null;
    // Why the accept was refused, for the status once the proposal is shown again.
    let refused: DocumentState = { kind: 'relayoutFailed' };
    const outcome = await proposal(
      async (on) => {
        if (nodes.length === 0) return accept(on);
        const read = (id: string) => on.element(id).catch(() => null);
        const before = await Promise.all(nodes.map(read));
        const result = await accept(on);
        if (result.result === 'refused') refused = { kind: 'editRefused', code: result.code, about: null };
        if (result.result !== 'applied') return result;
        made = result.revision;
        const after = await Promise.all(nodes.map(read));
        // An away element is reported once what it cites is not public:
        // one made public by the same accept is not, nor one it removed.
        const reported = new Map<string, boolean>();
        for (const was of before) {
          for (const citer of was?.publicNarrowing?.affected ?? []) {
            if (reported.has(citer.id)) continue;
            const away = await read(citer.id);
            const cited = away?.away ? await read(away.away.cites) : null;
            reported.set(citer.id, away !== null && (cited === null || !cited.public));
          }
        }
        said.modules = sharingChanged(
          nodes.map((_, index) => ({ before: before[index], after: after[index] })),
          (citer) => reported.get(citer.id) ?? false,
          t,
        );
        at = nodes.find((_, index) => before[index]?.public !== after[index]?.public) ?? null;
        return result;
      },
      said,
      followEdit,
    );
    if (outcome === 'applied') {
      if (made !== null && (said.modules ?? []).length > 0) setCanvasSaid({ made, node: at, at: null, package: null });
    } else if (open !== null) {
      // Shown again as it was, the refusal still said.
      void proposal((on) => on.openProposal(open), refused, followEdit);
    }
  };
  // A new pattern an agent proposed (TP18 b; pattern templates plan, T8):
  // opened as a new pattern, with no file, in place of the case, which is
  // asked about first as opening another file asks.
  const { openProposedPattern: openProposedPatternWith } = doc;
  const openProposedPattern = (id: string) => {
    const made = review?.proposals.find((each) => each.id === id)?.pattern ?? null;
    const name = made?.name ?? made?.identifier ?? t('newPatternName');
    guardSettled(() => openProposedPatternWith(patternFileName(name, t('newPatternFile')), id));
  };
  // Save when I accept a proposal (SG9 of the agent save plan): kept per
  // user, never in a file, and offered only where the shell saves with the
  // accept in one call (the desktop; not the browser, question 6).
  const [saveOnAccept, setSaveOnAcceptShown] = useState(loadSaveOnAccept);
  const setSaveOnAccept = (on: boolean) => {
    setSaveOnAcceptShown(on);
    saveSaveOnAccept(on);
  };
  const savesOnAccept = typeof core?.acceptProposalSaving === 'function' && typeof core?.acceptChainSaving === 'function';
  /** The accept of `accepting`, its save's outcome put in `said` for the status. */
  const acceptedSaving = async (said: Extract<DocumentState, { kind: 'proposalAccepted' }>, accepting: Promise<AcceptedSaved>): Promise<EditResult> => {
    const { edit, save } = await accepting;
    if (save) said.saved = save;
    return edit;
  };
  const acceptProposal = (id: string, resolve: boolean) => {
    setDeciding(null);
    // The note is written into the finding as a reviewer's note is, in the
    // interface language of the moment: a text kept, not translated (FI13).
    const note = resolve ? t('proposalResolvedNote', { id }) : null;
    // A new pattern is recorded accepted, the case unchanged, then opened:
    // the review's change is asked about with the case's.
    if (review?.proposals.find((each) => each.id === id)?.pattern) {
      void doc.changeReview((on) => on.acceptPatternProposal(id, note, named, Date.now())).then((result) => {
        if (result.result !== 'done') {
          doc.say({ kind: 'editRefused', code: result.code, about: null });
          return;
        }
        openProposedPattern(id);
      });
      return;
    }
    const said: Extract<DocumentState, { kind: 'proposalAccepted' }> = { kind: 'proposalAccepted', ids: [id] };
    const saving = saveOnAccept && savesOnAccept;
    void acceptSaying([id], said, (on) =>
      saving && on.acceptProposalSaving
        ? acceptedSaving(said, on.acceptProposalSaving(id, note, named, Date.now()))
        : on.acceptProposal(id, note, named, Date.now()),
    );
  };
  /** Accepts the chain from `id`, as the Review tab gives it (AU4). */
  const acceptChain = (id: string, resolve: boolean) => {
    setDeciding(null);
    const chain = review?.proposals.find((each) => each.id === id)?.chain ?? [];
    if (chain.length === 0) return;
    const notes = chain.map((each) => (resolve && answeredOpen(each) !== null ? t('proposalResolvedNote', { id: each }) : null));
    const said: Extract<DocumentState, { kind: 'proposalAccepted' }> = { kind: 'proposalAccepted', ids: chain };
    const saving = saveOnAccept && savesOnAccept;
    void acceptSaying(chain, said, (on) =>
      saving && on.acceptChainSaving
        ? acceptedSaving(said, on.acceptChainSaving(chain, notes, named, Date.now()))
        : on.acceptChain(chain, notes, named, Date.now()),
    );
  };
  const rejectProposal = async (id: string, note: string, those: readonly string[] = []) => {
    setDeciding(null);
    if (proposalOpen === id) {
      // One that changes nothing is dropped as it closes: nothing to reject.
      const empty = proposing?.id === id && proposing.commands === 0;
      // The proposal open is closed first: the core does not reject it open.
      const closed = await proposal((on) => on.closeProposal(Date.now()), { kind: 'proposalClosed', id }, followEdit);
      if (closed !== 'applied' || empty) return;
    }
    const why = note.trim() === '' ? null : note;
    const result = await doc.changeReview((on) => on.rejectProposal(id, named, why, Date.now()));
    if (result.result !== 'done') {
      doc.say({ kind: 'editRefused', code: result.code, about: null });
      return;
    }
    // Those built on it, when the user chose to reject them too (AU4):
    // only those the core rejected are said so.
    const rejected = [id];
    for (const each of those) {
      const also = await doc.changeReview((on) => on.rejectProposal(each, named, why, Date.now()));
      if (also.result === 'done') rejected.push(each);
    }
    doc.say({ kind: 'proposalRejected', ids: rejected });
  };
  /** The open finding a proposal answers, which accepting it may resolve. */
  const answeredOpen = (id: string): string | null => {
    const answers = review?.proposals.find((each) => each.id === id)?.answers ?? (proposing?.id === id ? proposing.answers : null);
    const finding = answers ? review?.findings.find((each) => each.id === answers) : undefined;
    // A challenge open again, its counter goal gone, waits as an open one does (CR7).
    return finding && findingOpen(finding) ? finding.id : null;
  };
  reviewActions.propose = proposalOpen ? null : (finding) => startProposal(finding?.id ?? null, finding?.node.id ?? null);
  // A term or category named in a change, from the glossary shown (PP10);
  // a module, from the Case Explorer (W57 to W59).
  const termName: TermName = (id) => {
    for (const held of glossary?.packages ?? []) {
      const term = held.terms.find((each) => each.id === id);
      // With its language (#1190): a term shown by its text is in none (LG7).
      if (term) return term.name !== null ? { name: term.name, language: term.nameLanguage } : { name: term.value, language: IN_NO_LANGUAGE };
      const category = held.categories.find((each) => each.id === id);
      if (category) return category.name === null ? null : { name: category.name, language: category.nameLanguage };
    }
    return null;
  };
  // What the Review tab asks to show (RT9): the proposal chosen, the one
  // shown closed first, as the core opens none while one is open; or the
  // case. Asked again before it is shown, only what was asked last is.
  const previewWanted = useRef<{ id: string | null; node: string | null } | null>(null);
  const previewRun = useRef<Promise<void> | null>(null);
  const preview = (id: string | null, node: string | null): Promise<void> => {
    previewWanted.current = { id, node };
    if (previewRun.current) return previewRun.current;
    const running = (async () => {
      try {
        for (let next = previewWanted.current; next !== null; next = previewWanted.current) {
          previewWanted.current = null;
          const on = core;
          if (!on) return;
          let shown: string | null;
          try {
            shown = (await on.history()).proposal ?? null;
          } catch {
            continue;
          }
          // Shown as asked already: its node selected now.
          if (shown === next.id) {
            if (next.node) showNodeLatest.current(next.node);
            continue;
          }
          // Its node, selected once what was asked for is shown.
          const wanted = next.node ? { node: next.node, proposal: next.id } : null;
          wantedNode.current = wanted;
          const forget = () => {
            if (wantedNode.current === wanted) wantedNode.current = null;
          };
          if (shown !== null) {
            const closed = await proposal((each) => each.closeProposal(Date.now()), { kind: 'proposalClosed', id: shown }, followEdit);
            if (closed !== 'applied') {
              forget();
              continue;
            }
          }
          // Asked for something else meanwhile: that, not this.
          if (previewWanted.current !== null) {
            forget();
            continue;
          }
          if (next.id === null) continue;
          const opened = await proposal((each) => each.openProposal(next.id ?? ''), undefined, followEdit);
          if (opened !== 'applied') forget();
        }
      } finally {
        previewRun.current = null;
      }
    })();
    previewRun.current = running;
    return running;
  };
  // A proposal from the Review tab (PP6, PP7, PP9, RT9).
  reviewActions.proposals = {
    preview,
    accept: (id) => setDeciding({ id, how: 'accept' }),
    acceptChain: (id) => setDeciding({ id, how: 'acceptChain' }),
    reject: (id) => setDeciding({ id, how: 'reject' }),
    openPattern: (id) => openProposedPattern(id),
    setWhy: async (id, why) => {
      const result = await doc.changeReview((on) => on.setProposalWhy(id, why.trim() === '' ? null : why.trim()));
      if (result.result !== 'done') return reviewRefusal(result.code, result.arguments, t);
      // Said once done (#1054): the heading focus goes to says nothing new.
      doc.say({ kind: 'proposalWhySaved', id, cleared: why.trim() === '' });
      return null;
    },
    remake: async (id) => {
      const result = await doc.changeReview((on) => on.remakeProposal(id, Date.now()));
      if (result.result === 'done') {
        doc.say({ kind: 'proposalRemade', id });
        return null;
      }
      // Built on one rejected, removed or stale (AU4): that one, as it is.
      if (result.code === 'AF-REVIEW-033' && result.arguments.length >= 2) {
        return afterGoneWords(result.arguments[0], result.arguments[1], review?.proposals ?? [], t);
      }
      // The change that no longer applies, by its place, in words (PP7).
      const place = Number(result.arguments[1]);
      const made = review?.proposals.find((each) => each.id === id);
      const words = made ? proposalWords(made, t, termName)[place - 1] : undefined;
      if (result.code !== 'AF-REVIEW-014' || words === undefined) return reviewRefusal(result.code, result.arguments, t);
      const own = result.arguments[2];
      return own
        ? t('reviewRefusedNotMadeBecause', { place, change: words, reason: refusalText(own, null, t) })
        : t('reviewRefusedNotMadeAt', { place, change: words });
    },
    remove: async (id) => {
      // The open one is closed first; the core answers what is shown then.
      let code: string | null = null;
      const outcome = await proposal(
        async (on) => {
          const result = await on.removeProposal(id, Date.now());
          if (result.result === 'refused') code = result.code;
          return result;
        },
        undefined,
        followEdit,
      );
      if (outcome === 'applied') {
        doc.say({ kind: 'proposalRemoved', id });
        return { removed: true, refusal: null };
      }
      // Not made: refused, said; or the edit dropped or superseded, which says nothing (#1054).
      if (code === null) return { removed: false, refusal: null };
      const refused: string = code;
      return { removed: false, refusal: refused.startsWith('AF-REVIEW-') ? reviewRefusal(refused, [], t) : refusalText(refused, null, t) };
    },
  };
  // A finding or a proposal opened from another panel: chosen in the Review tab.
  const [reviewReveal, setReviewReveal] = useState<ReviewReveal | null>(null);
  const forgetReviewReveal = useCallback(() => setReviewReveal(null), []);
  const openFinding = (id: string) => {
    setReviewReveal({ kind: 'finding', id });
    showPanel('review');
  };
  const openProposalDetail = (id: string) => {
    setReviewReveal({ kind: 'proposal', id });
    showPanel('review');
  };
  // As the tab's list shows them at first: open, their node there.
  const openFindings = review?.findings.filter((finding) => findingOpen(finding) && finding.state.state !== 'orphaned').length ?? 0;
  // What waits on the user in the review: open findings and undecided proposals.
  const waiting = openFindings + (review?.proposals.filter((proposal) => proposal.status.status === 'open').length ?? 0);
  // The notice's View: what it names, chosen and shown in the Review tab. A
  // proposal chosen there is previewed on the diagram, as any chosen in the
  // tab (RT9); a finding goes back to the case, where the user files and
  // resolves (PP8). An agent goes on filing against the case (AU5).
  // While a review request waits or is worked on, the notices of what is
  // filed are held: they are let go as one Notice once it finishes, goes
  // quiet, is cancelled or loses its agents, so nothing filed is left
  // unannounced (RP11).
  const shownNews = holdsNotices(reviewState) ? [] : waitingNews(agentNews, review);
  // The case's nodes drawn, by identifier: those a finding names are linked in its detail (#1031).
  // An identifier two nodes share names neither: it is not linked.
  const reviewIdentifiers = useMemo(() => {
    const drawn = (outline ?? []).filter((row) => !row.reference && row.identifier);
    const ids = new Map<string, string | null>();
    for (const row of drawn) ids.set(row.identifier, ids.has(row.identifier) && ids.get(row.identifier) !== row.id ? null : row.id);
    return new Map([...ids].filter((entry): entry is [string, string] => entry[1] !== null));
  }, [outline]);
  // What the Review tab says in words: checks by their published names,
  // guidelines with their titles, a node's statement as it is now.
  const reviewWords = {
    passName: (profile: string | null, pass: string | null) => passName(profile, pass),
    guidelineTitle: (id: string) => (guidelines && guidelines !== 'unavailable' ? (guidelines.guidelines.find((each) => each.id === id)?.title ?? null) : null),
    guidelineRule: (id: string) => (guidelines && guidelines !== 'unavailable' ? guidelines.guidelines.find((each) => each.id === id)?.shortRule || null : null),
    statement: (id: string) => outline?.find((row) => row.id === id && !row.reference)?.statement ?? null,
    statementLanguage: (id: string) => outline?.find((row) => row.id === id && !row.reference)?.statementLanguage,
    termName,
    nodeName: (id: string) => (outline?.some((row) => row.id === id && !row.reference) ? nodeName(id) : null),
    identifiers: reviewIdentifiers,
  };
  const viewAgentNews = () => {
    const target = noticeTarget(shownNews);
    const wasFinished = reviewFinished !== null;
    setAgentNews([]);
    setReviewFinished(null);
    if (target) setReviewReveal(target);
    if (target || wasFinished) showPanel('review');
  };
  const dismissAgentNews = () => {
    setAgentNews([]);
    setReviewFinished(null);
  };
  const newsNames = {
    client: (client: string) => clientName(client, t),
    node: (id: string) => {
      const row = outline.find((candidate) => candidate.id === id);
      if (row) return elementName({ id: row.id, identifier: row.identifier, kind: row.kind }, language);
      // An agent files against the case (AU5): while a proposal that
      // removes the node is shown, it is named as it was filed against.
      return review?.findings.find((finding) => finding.node.id === id)?.filedAgainst.identifier ?? id;
    },
  };
  const [glossaryMode, setGlossaryMode] = useState<GlossaryMode>('terms');
  const [glossarySelected, setGlossarySelected] = useState<string | null>(null);
  const [glossaryReveal, setGlossaryReveal] = useState<GlossaryReveal | null>(null);
  const forgetReveal = useCallback(() => setGlossaryReveal(null), []);
  // Add term's dialog, drawn here and not in the Glossary tab, which is made
  // anew where a narrower or wider window puts it in another dock, and would
  // take the dialog and what is typed in it along (#1243); and the term it
  // added, whose definition the tab leaves ready to type in.
  const [addingTerm, setAddingTerm] = useState(false);
  const [termMade, setTermMade] = useState<string | null>(null);
  const forgetTermMade = useCallback(() => setTermMade(null), []);
  // Counts each opening and each end: an add answered after its dialog was
  // cancelled, or opened again, or after another file was opened, shows
  // nothing and takes no focus.
  const termOpenings = useRef(0);
  const endAddTerm = useCallback(() => {
    termOpenings.current += 1;
    setAddingTerm(false);
  }, []);
  useEffect(() => {
    endAddTerm();
    setTermMade(null);
  }, [opened, endAddTerm]);
  // What the Workspace shows now, as it last measured: its docks, and which
  // views show (RS11 reads the Evidence register only while it is used).
  const [measure, setMeasure] = useState<WorkspaceMeasure | null>(null);
  // The Evidence tab: the register, and the column it is sorted by, kept
  // here so that it stays while the tab is not shown. Read only while the
  // tab shows or a Solution is selected, whose locations Element Properties
  // edits: the register holds every Solution's, and was read again at every
  // edit with neither shown (RS11).
  // An away solution is no row of the register (V1): its evidence is the
  // cited one's.
  const solutionSelected =
    details?.type === 'element' && details.element.kind === 'solution' && details.element.away === null;
  const evidenceOn = viewShown(measure, 'evidence') || solutionSelected;
  const { value: evidence, checking: evidenceChecking } = useEvidence(core, diagram, evidenceOn);
  // The pattern library (TP9), read while its tab shows: after useDocument,
  // whose language reaches the core first.
  const library = usePatternLibrary(core, viewShown(measure, 'patterns'), language);
  const { refresh: refreshLibrary } = library;
  // Listed again when a library file is gone, and after a save, which may
  // have written a pattern of a folder: Use pattern… then builds from the
  // file as saved.
  useEffect(() => {
    if (state.kind === 'libraryGone' || state.kind === 'saved') void refreshLibrary();
  }, [state, refreshLibrary]);
  const [evidenceSort, setEvidenceSort] = useState<TableSort | null>(null);
  // Opens a web address out of the case, in the four places (#1038): the
  // desktop's shell, or a new tab, with the status line saying so.
  const opener = useMemo(
    () => addressOpener(core?.openAddress ?? null, doc.say, { browser: t('opensInBrowser'), tab: t('opensInTab') }),
    [core, doc.say, t],
  );
  // Opens one of the product's own addresses, the Guidelines tab's licence
  // (#1081): the desktop's shell, which opens only those, or a new tab.
  const productOpener = useMemo(
    () => addressOpener(core?.openProductAddress ?? null, doc.say, { browser: t('opensInBrowser'), tab: t('opensInTab') }),
    [core, doc.say, t],
  );
  // Cite existing evidence… (#1380, W101): the dialog's ask, while open.
  const [citeAsk, setCiteAsk] = useState<CiteAsk | null>(null);
  // Asked once more while the list is read: the latest ask wins.
  const citeRequest = useRef(0);
  /** Opens Cite existing evidence… for the Solution `id`, with what the file holds now. */
  const openCite = useCallback(
    async (id: string) => {
      const request = ++citeRequest.current;
      const listed = await doc.citableEvidence();
      if (!listed || request !== citeRequest.current) return;
      const identifier = outline.find((row) => row.id === id)?.identifier ?? evidence?.rows.find((row) => row.id === id)?.identifier ?? id;
      setCiteAsk({ evidence: id, identifier, revision: listed.revision, rows: listed.rows });
    },
    [doc, outline, evidence],
  );
  // What the dialog lists is of its revision: another edit closes it.
  if (citeAsk && diagram && citeAsk.revision !== diagram.revision) setCiteAsk(null);
  // Add covered item… (#1489, W106), as Cite existing evidence…: what the file has, read as it opens.
  const [coverAsk, setCoverAsk] = useState<(Pick<CoverAsk, 'artifact' | 'revision' | 'inputs'> & { evidence: string }) | null>(null);
  const coverRequest = useRef(0);
  const openAddCovered = useCallback(
    async (id: string, artifact: string) => {
      const request = ++coverRequest.current;
      const listed = await doc.caseInputs();
      if (!listed || request !== coverRequest.current) return;
      setCoverAsk({ evidence: id, artifact, revision: listed.revision, inputs: listed.inputs });
    },
    [doc],
  );
  if (coverAsk && diagram && coverAsk.revision !== diagram.revision) setCoverAsk(null);
  // The register is read after the diagram, so just after an edit it is of the
  // revision before: the dialog opens once what the report covers is as new
  // as what is listed, and never says of an item what is no longer so.
  const coverShown = useMemo<CoverAsk | null>(() => {
    if (!coverAsk || evidence?.revision !== coverAsk.revision) return null;
    const row = evidence.rows.find((each) => each.id === coverAsk.evidence);
    const report = row?.artifacts.find((each) => each.artifact === coverAsk.artifact);
    if (!row || !report) return null;
    return { ...coverAsk, report: citedName(row, coverAsk.artifact, false), covered: coveredRows(report.covers) };
  }, [coverAsk, evidence]);
  // Another file, even at the same revision: closed, and a list still being read for this one dropped.
  useEffect(() => {
    citeRequest.current += 1;
    setCiteAsk(null);
    coverRequest.current += 1;
    setCoverAsk(null);
  }, [opened]);
  // The selected Solution's row, whose locations Element Properties edits (EV10).
  const selectedEvidence: EvidenceShown = {
    opener,
    row: details?.type === 'element' ? (evidence?.rows.find((row) => row.id === details.element.id) ?? null) : null,
    rows: evidence?.rows ?? [],
    revision: evidence?.revision ?? null,
    onLocation: (id, resource, text, shared, language) => doc.setLocation(id, resource, t('evidence'), text, followEdit, shared, language),
    onArtifact: (id, artifact, field, text, shared, language, onMade) => doc.setArtifact(id, artifact, t('evidence'), field, text, followEdit, shared, language, onMade),
    onCite: (id) => void openCite(id),
    onShowEvidence: (id) => showCiterLatest.current(id),
    onStopCiting: (id, element, said) => doc.stopCiting(id, element, followEdit, said),
    onCovers: (id, artifact, key, version, said) => doc.setCovers(id, artifact, { key, name: null, language: null, version }, followEdit, said),
    onAddCovered: (id, artifact) => void openAddCovered(id, artifact),
  };
  // Which panels are on, each the user's choice from View ▸ Panels, kept as
  // the layout is and never in a file. Claims and evidence is off until the
  // user turns it on (CS11): while it is off the register is not read and
  // nothing names it.
  const [panelChoices, setPanelChoices] = useState<PanelChoices>(loadPanels);
  const cseOn = panelOn(panelChoices, 'cse');
  const { value: cse, checking: cseChecking } = useCse(core, diagram, cseOn);
  const [cseSort, setCseSort] = useState<TableSort | null>(null);
  // The Legend (#1320): read from the core only while its tab is shown.
  const legendShown = viewShown(measure, 'legend');
  const legend = useLegend(core, diagram, legendShown);
  // The Problems panel's filters: the user's own, kept as the layout is (PL8).
  const [problemFilters, setProblemFilters] = useState<ProblemFilters>(loadProblemFilters);
  const filterProblems = (filters: ProblemFilters) => {
    saveProblemFilters(filters);
    setProblemFilters(filters);
  };
  // Where the statements use its terms: Element Properties lists the
  // selected element's (L6), and the canvas underlines them (L5).
  const { value: termUses } = useTermUses(core, diagram);
  // An answer derived from the revision is being made again (RS10): the
  // last one stays, marked as being checked, and its actions are
  // unavailable, so nothing from an older revision is acted on.
  // Older only: a list newer than the diagram (an edit whose picture could not be read) is the case's.
  const ofOlder = (answer: { revision: number } | null) => answer !== null && diagram !== null && answer.revision < diagram.revision;
  // A list asked and not yet answered, or one kept of an older revision (one
  // that could not be read again is not taken for the case's, as a
  // register's is not).
  const problemsFreshness = useFreshness(doc.problemsChecking || ofOlder(doc.problems));
  const glossaryFreshness = useFreshness(glossaryChecking || ofOlder(glossary));
  const evidenceFreshness = useFreshness(evidenceChecking || ofOlder(evidence));
  const cseFreshness = useFreshness(cseChecking || ofOlder(cse));
  // The review carries its own revision, not the case's: it is checked again
  // whenever either changes, from the moment it changes (`reviewStale`)
  // until the review of the problem list's review revision is read.
  const reviewBehind = review !== null && doc.problems !== null && review.revision < doc.problems.reviewRevision;
  const reviewFreshness = useFreshness(reviewChecking || doc.reviewStale || reviewBehind);
  // The open proposals being made again on the case after a change (RS6):
  // each still waiting says so once that has taken 300 ms.
  const proposalsFreshness = useFreshness(doc.rebasing);
  // What the browser's timings wait for after an edit (e2e build only).
  useEffect(
    () =>
      reportReads({
        problems: doc.problems?.revision ?? null,
        evidence: evidenceOn ? (evidence?.revision ?? null) : null,
        glossary: glossary?.revision ?? null,
        termUses: termUses?.revision ?? null,
        review: reviewAt,
      }),
    [doc.problems, evidence, evidenceOn, glossary, termUses, reviewAt],
  );
  // The use of a term the pointer is on, whose definition shows; and one
  // just clicked, whose definition does not show again until the pointer
  // has left it.
  const [termPointed, setTermPointed] = useState<TermPointed | null>(null);
  // A web address drawn in a node's text under the pointer (#1038): its tooltip.
  const [linkPointed, setLinkPointed] = useState<LinkPointed | null>(null);
  // The problem mark under the pointer, and a problem a mark asked the panel to choose (PL5).
  const [problemPointed, setProblemPointed] = useState<ProblemPointed | null>(null);
  const [problemReveal, setProblemReveal] = useState<{ revision: number; row: number } | null>(null);
  const forgetProblemReveal = useCallback(() => setProblemReveal(null), []);
  const termClicked = useRef<string | null>(null);
  // The case has changes that are not saved: the title and the status bar say so.
  const modified = diagram !== null && (history?.modified ?? false);

  // Edit ▸ Undo and Redo, with the view following each.
  const { undo: undoWith, redo: redoWith, addChoices, add, removal, remove: removeWith, setText: setTextWith } = doc;
  const { awayChoices, addAway: addAwayWith, addModuleReference: addReferenceWith } = doc;
  const { moveTargets, move: moveWith, moveRefused, setUndeveloped: setUndevelopedWith, setUninstantiated: setUninstantiatedWith, setPublic: setPublicWith, clearAwayText: clearAwayTextWith, repair: repairWith, renumber: renumberWith } = doc;
  const { setSupportedByContract: setSupportedByContractWith } = doc;
  const { connectTargets, connect: connectWith, connectChildren, connectChild: connectChildWith } = doc;
  const {
    foldStrategy: foldStrategyWith,
    removeResource: removeResourceWith,
    removeArtifact: removeArtifactWith,
    addChoice: addChoiceWith,
    removeChoice: removeChoiceWith,
  } = doc;
  const { acpChoices, addAcp: addAcpWith, acpRemoval, removeAcp: removeAcpWith, linkAcp: linkAcpWith } = doc;
  const { lineRemoval, removeLine: removeLineWith } = doc;
  const { multiplicityChoices, setMultiplicity: setMultiplicityWith } = doc;
  const { addModule: addModuleWith, addModuleInside: addModuleInsideWith, renameModule: renameModuleWith, setCaseName: setCaseNameWith, removeModule: removeModuleWith, removePattern: removePatternWith } = doc;
  const { addContractModule: addContractModuleWith, contractParticipants, contractTable: contractTableOf } = doc;
  const { challengeChoices, challenge: challengeWith, moveChallenge: moveChallengeWith } = doc;
  const { defeatChoice, setDefeated: setDefeatedWith, clearDeclaration: clearDeclarationWith } = doc;
  // The last mark Element Properties says at its control as well as in the
  // status line (UT3): the revision it made, on the element `id`; set with
  // the status line's message.
  const [propertiesSaid, setPropertiesSaid] = useState<{ made: number; id: string } | null>(null);
  useEffect(() => {
    setPropertiesSaid(null);
  }, [opened]);
  /**
   * The undeveloped mark of a Goal set or cleared; the view keeps the Goal
   * in place. `atControl`: a popup at the control says what it replaced.
   */
  const setUndeveloped = useCallback(
    async (id: string, undeveloped: boolean, revision: number, identifier: string, wasContract = false, atControl = false): Promise<MarkOutcome> => {
      let made: number | null = null;
      const outcome = await setUndevelopedWith(
        id,
        undeveloped,
        revision,
        identifier,
        followEdit,
        (at) => {
          made = at;
          if (atControl) setPropertiesSaid({ made: at, id });
        },
        wasContract,
      );
      return { outcome, revision: made };
    },
    [setUndevelopedWith, followEdit],
  );
  /** The uninstantiated mark of a node set or cleared (W54); the view keeps the node in place. */
  const setUninstantiated = useCallback(
    (id: string, uninstantiated: boolean, revision: number, identifier: string, about: NodeKind | null) =>
      setUninstantiatedWith(id, uninstantiated, revision, identifier, about, followEdit),
    [setUninstantiatedWith, followEdit],
  );
  /** The to-be-supported-by-contract mark of a Goal set or cleared (W70, MX18); the view keeps the Goal in place. `atControl`, as `setUndeveloped`'s. */
  const setSupportedByContract = useCallback(
    async (id: string, supportedByContract: boolean, revision: number, identifier: string, wasUndeveloped: boolean, atControl = false): Promise<MarkOutcome> => {
      let made: number | null = null;
      const outcome = await setSupportedByContractWith(id, supportedByContract, revision, identifier, wasUndeveloped, followEdit, (at) => {
        made = at;
        if (atControl) setPropertiesSaid({ made: at, id });
      });
      return { outcome, revision: made };
    },
    [setSupportedByContractWith, followEdit],
  );
  /**
   * The public mark of a node set or cleared (W67, MX16); the view keeps the
   * node in place. `module`, the module it narrows or shares again; `cited`,
   * the away elements a narrowing reports, named; `atControl`, a popup at
   * the control says what it changed.
   */
  const setPublic = useCallback(
    async (id: string, isPublic: boolean, revision: number, identifier: string, about: NodeKind | null, module?: string, cited?: string, atControl = false): Promise<MarkOutcome> => {
      let made: number | null = null;
      const outcome = await setPublicWith(id, isPublic, revision, identifier, about, followEdit, module, cited, (at) => {
        made = at;
        if (atControl) setPropertiesSaid({ made: at, id });
      });
      return { outcome, revision: made };
    },
    [setPublicWith, followEdit],
  );
  // How Element Properties sets a Goal's support marks and a node's public
  // mark (UT7, UT8), and where it offers them: as the node's menu does.
  // A pattern's copy is no module of the case (TP14).
  const argumentPackages = packages.filter((item) => item.kind === 'ArgumentPackage' && !item.pattern).length;
  // A contract relates two or more of the case's own modules (W71): with
  // fewer, New Contract Module… is unavailable and says why (#1308).
  const contractReason = contractMenuReason(argumentPackages);
  // Element Properties names a node's module in a case of several (W105,
  // #1359), by its module identifier: its name, or its id where the name is
  // another module's too, or another module's id (MX5).
  const moduleNames = useMemo(() => {
    if (argumentPackages < 2) return null;
    const modules = packages.filter((item) => item.kind === 'ArgumentPackage' && !item.pattern);
    const ids = new Set(modules.map((item) => item.id));
    const counts = new Map<string, number>();
    for (const item of modules) if (item.name) counts.set(item.name, (counts.get(item.name) ?? 0) + 1);
    return new Map(
      modules.map((item) => [item.id, item.name && counts.get(item.name) === 1 && !ids.has(item.name) ? item.name : item.id]),
    );
  }, [packages, argumentPackages]);
  const selectedMarks: MarksShown = {
    onUndeveloped: setUndeveloped,
    onContract: setSupportedByContract,
    onPublic: setPublic,
    modules: argumentPackages,
  };
  /** A text of an element changed in Element Properties; the view keeps the element in place. */
  const setText = useCallback(
    (id: string, field: TextField, text: string, about: NodeKind, marks?: string, language?: string, onMade?: (revision: number) => void, onRefused?: (code: string) => boolean) =>
      setTextWith(id, field, text, about, followEdit, marks, language, onMade, onRefused),
    [setTextWith, followEdit],
  );
  // A statement's language menu (#1307): the text moved, swapped, made
  // another's, replacing it, or removed; one edit, one undo step. Answers
  // the revision it made, for the popup's Undo, or null.
  const { setStatementLanguage: setStatementLanguageWith } = doc;
  const statementLanguage = useCallback(
    async (id: string, about: NodeKind, source: LanguageSource, action: LanguageAction, shownNow: string | undefined): Promise<number | null> => {
      let made: number | null = null;
      const to = action.kind === 'remove' ? null : action.to;
      const whenHeld = action.kind === 'swap' ? 'swap' : action.kind === 'replace' ? 'replace' : 'refuse';
      const said = { kind: 'statementLanguage' as const, action: action.kind, from: source.lang, to, shownNow };
      const outcome = await setStatementLanguageWith(id, source.from, to, whenHeld, about, said, followEdit, (revision) => {
        made = revision;
        // A replace is said at the control, with Undo: the status line is then quiet about it (#990).
        if (action.kind === 'replace') setPropertiesSaid({ made: revision, id });
      });
      return outcome === 'applied' ? made : null;
    },
    [setStatementLanguageWith, followEdit],
  );
  // A node's further descriptions (#1364): each add, edit and removal one
  // edit and one undo step, said in the status line with its Undo.
  const { furtherDescription: furtherDescriptionWith } = doc;
  const furtherDescriptions = useMemo<FurtherDescriptionEdits>(
    () => ({
      add: (id, about, text, language, place, made) => furtherDescriptionWith(id, { kind: 'add', text, language, place, made }, about, followEdit),
      set: (id, about, key, place, text, language, made) => furtherDescriptionWith(id, { kind: 'set', key, place, text, language, made }, about, followEdit),
      remove: (id, about, key, place) => furtherDescriptionWith(id, { kind: 'remove', key, place }, about, followEdit),
    }),
    [furtherDescriptionWith, followEdit],
  );
  const undo = useCallback(() => undoWith(followEdit), [undoWith, followEdit]);
  // Undo of the edit that made `revision`, from the status line or a popup
  // at the control (UT3): only while it is still the last edit, once the
  // edits on their way are answered (a field left by the click, an Undo
  // pressed twice), so it never takes back another.
  const undoAsked = useRef(false);
  const { settledHistory: settledForUndo } = doc;
  const undoOf = useCallback(
    async (revision: number) => {
      if (undoAsked.current) return;
      undoAsked.current = true;
      try {
        const past = await settledForUndo();
        if (past?.canUndo && past.revision === revision) undo();
      } finally {
        undoAsked.current = false;
      }
    },
    [settledForUndo, undo],
  );
  const redo = useCallback(() => redoWith(followEdit), [redoWith, followEdit]);

  // The add menu while it is open: for a node or the empty canvas, at a point
  // in client coordinates, with the revision its choices are of. Another file
  // being read, or none open, closes it: its choices are of the file before.
  const [addMenu, setAddMenu] = useState<{
    revision: number;
    parent: string | null;
    about: NodeKind | null;
    at: { x: number; y: number };
    source: ContextMenuSource;
    choices: AddChoice[];
    /**
     * For a Goal whose undeveloped mark can be changed: what it is now, its
     * identifier, and whether marking it replaces its to-be-supported-by-contract mark.
     */
    undeveloped?: { marked: boolean; identifier: string; contract: boolean } | null;
    /** For a Goal whose to-be-supported-by-contract mark can be changed (W70, MX18). */
    contract?: ContractOffer | null;
    /**
     * For a node of a known kind: its uninstantiated mark now, and its
     * identifier (W54). Choosing the item asks the core, which says why
     * when the mark cannot be changed.
     */
    uninstantiated?: { marked: boolean; identifier: string } | null;
    /** For a Goal in a pattern file: Add choice, with why it is refused, if it is (W83). */
    choice?: { refusal: string | null; identifier: string } | null;
    /** For a choice: Remove choice, with why it is refused, if it is (W85). */
    choiceRemoval?: { refusal: string | null } | null;
    /** For a node GSN lets an away element repeat, or one public: its public mark (W67, MX16). */
    public?: PublicOffer | null;
    /**
     * The empty canvas's menu where the module shown has its top goal
     * (#1453, MB2): a Goal added there would be a second top goal, so Add
     * Goal is not offered, and New Module… and Use pattern… are.
     */
    goalHidden?: boolean;
    /** The Element menu (#1453) for a selection that offers nothing: why. */
    nothing?: string | null;
    /** A line's menu: the relationship its line is drawn for, and its ends. `parent` is then null. */
    line?: ({ relationship: string } & LineEnds) | null;
    /** The challengers that may challenge the node or the line. */
    challenges?: AddChoice[];
    /**
     * Mark Defeated, or Clear Defeat when it is defeated, with why it is
     * refused, if it is (W87, W88; DF5, DF6).
     */
    defeat?: DefeatChoice | null;
    /** A node's away goal, assumption and justification (W60), with what each may cite. */
    away?: AwayChoices | null;
    /**
     * What an away element chosen goes under: the node, or on the canvas of
     * a contract module shown, that contract module (W72).
     */
    awayParent?: string | null;
    /** A line's ACPs, and the identifier the next one takes. */
    acps?: { identifier: string; choices: AcpChoice[]; goals: AcpGoal[] } | null;
    /** A Solution's or a Context's menu offers Add ACP, which says why not yet. */
    acpNode?: boolean;
    /** A line's menu: the ACPs it carries, which it offers to remove. */
    acpsOn?: { claim: string; label: string; argument: number | null }[];
    /**
     * A node's menu in a file open read-only (GF-1) or a pattern's copy
     * (TP14): it opens what the node's text holds (#1038, CS5), asks an
     * agent where `askable`, and changes nothing.
     */
    reviewOnly?: boolean;
    /** A read-only menu that asks an agent to review or challenge (GF-1, DL16). */
    askable?: boolean;
    /** A support or context line's menu offers Remove Line, which says why when it cannot. */
    removable?: boolean;
    /**
     * In a case of more than one module, the modules the node may be moved
     * into (W105, #1359), or why it cannot be moved into any; 'checking'
     * while the core is asked, which does not hold the menu back; null when
     * it did not answer, or answered of another revision.
     */
    moduleMove?: ModuleTargets | 'checking' | 'failed';
    /** A support or context line's balls (W55), each with why it cannot be chosen. */
    multiplicity?: MultiplicityChoices | null;
    /**
     * A node's menu: the line of the canvas's row it was asked from, which
     * Select Line selects (#1291), as the canvas gave it; none for a root.
     */
    rowLine?: string | null;
  } | null>(null);
  // The node a menu asked for on the canvas selected, while its menu is
  // asked for and open: the Argument Navigator brings its row in once the
  // menu has closed, as DATUM's menu closes at any scroll on the page.
  const [menuSelected, setMenuSelected] = useState<string | null>(null);
  useEffect(() => {
    if (addMenu === null) setMenuSelected(null);
  }, [addMenu]);
  // A menu that never opened, as one a drag or another menu overtook: the
  // next node selected is not held for it.
  useEffect(() => {
    setMenuSelected((held) => (held === selected ? held : null));
  }, [selected]);
  const noDiagram = diagram === null;
  useEffect(() => {
    setAddMenu(null);
  }, [opened]);
  useEffect(() => {
    if (reading || noDiagram) setAddMenu(null);
  }, [reading, noDiagram]);
  // A move being chosen: the node to move and where the core says it may
  // go, at a revision. Another revision on screen, or another file, ends it:
  // its targets are of the document before.
  const [moving, setMoving] = useState<Moving | null>(null);
  // The node being dragged: places that come after it was dropped are not shown.
  const dragged = useRef<string | null>(null);
  // Each move or connection begun: the core's answer to an earlier one is
  // not shown over a later one.
  const choosing = useRef(0);
  // The move of the drag under way, as soon as the core has answered: a drop
  // that comes before the answer is on screen still finds it.
  const dragMove = useRef<Moving | null>(null);
  // A drop that came before the core's answer, kept for it.
  const earlyDrop = useRef<{ id: string; end: DragEnd } | null>(null);
  // With no diagram there is no drag: one the canvas took away with it is over.
  useEffect(() => {
    if (diagram) return;
    dragged.current = null;
    dragMove.current = null;
    earlyDrop.current = null;
  }, [diagram]);
  const shownRevision = diagram?.revision ?? null;
  if (moving && moving.targets.revision !== shownRevision) setMoving(null);
  // Nothing moves or connects in the architecture view (CA13): a Move or
  // Connect chosen before it is shown ends, and a click opens a symbol.
  if (moving && diagram?.architecture === true) setMoving(null);
  /** Whether the node `id` is drawn under another node (a challenge is not). */
  const drawnUnder = useCallback(
    (id: string) => diagram?.diagram.edges.some((edge) => edge.to === id && edge.from !== id && edge.kind !== 'challenge') ?? false,
    [diagram],
  );
  /**
   * Whether the node `id` may be given a parent at all (W47), as the diagram
   * draws it: a node of a known kind other than a Strategy that challenges
   * nothing; `other` under at least one node, `first` under none (#1324).
   * Where it goes is the core's.
   */
  const connectable = useCallback(
    (id: string): 'other' | 'first' | null => {
      const drawn = diagram?.diagram;
      const node = drawn?.nodes.find((candidate) => candidate.id === id);
      if (!drawn || !node || node.kind === 'strategy' || node.kind === 'neutral' || node.kind === 'module' || node.kind === 'contract') return null;
      if (drawn.edges.some((edge) => edge.from === id && edge.kind === 'challenge')) return null;
      return drawnUnder(id) ? 'other' : 'first';
    },
    [diagram, drawnUnder],
  );
  /**
   * Whether an element may be connected under the node `id` (W96): a Goal
   * or a Strategy of this case, not an away goal. What goes under it is the
   * core's, which says why when nothing can.
   */
  const childConnectable = useCallback(
    (id: string) => {
      const node = diagram?.diagram.nodes.find((candidate) => candidate.id === id);
      return !!node && (node.kind === 'goal' || node.kind === 'strategy') && node.away === null;
    },
    [diagram],
  );
  // Either line allowed where the element was chosen: which, asked at the
  // element (#1324). The connection stays chosen until it is answered.
  const [joinAsk, setJoinAsk] = useState<{ current: Moving; to: string; at: { x: number; y: number }; source: ContextMenuSource } | null>(null);
  if (joinAsk && (!moving || joinAsk.current.targets.revision !== shownRevision)) setJoinAsk(null);
  // The same chosen from a list (#1324): open while the connection is.
  const [connectAsk, setConnectAsk] = useState<ConnectAsk | null>(null);
  // Move to Module… (W105, #1359): the dialog's ask, while open; another edit closes it.
  const [moveModuleAsk, setMoveModuleAsk] = useState<MoveToModuleAsk | null>(null);
  if (moveModuleAsk && shownRevision !== null && moveModuleAsk.targets.revision !== shownRevision) setMoveModuleAsk(null);
  // A move made from the dialog: the focus goes to the canvas that shows the node moved.
  const moduleMade = useRef(false);
  // A connection made from the list: the focus goes to the canvas that shows it, not the banner gone.
  const connectMade = useRef(false);
  /**
   * The focus to the canvas once a menu has closed, where it had nowhere to
   * go back to: the kind question opens after the menu it came from (#1324).
   */
  const canvasIfLost = useCallback(() => {
    requestAnimationFrame(() => {
      if (document.activeElement === null || document.activeElement === document.body) document.querySelector<HTMLElement>('.af-canvas-host')?.focus();
    });
  }, []);
  if (connectAsk && (!moving?.connect || connectAsk.revision !== shownRevision)) setConnectAsk(null);
  /**
   * Makes the connection `current` is choosing to the node `to`, by the
   * line `asContext` chose where both were allowed: the node under `to`, or
   * from the parent's side, `to` under the node (W96), an element of
   * another module through an away element.
   */
  const finishConnect = useCallback(
    (current: Moving, to: string, asContext: boolean | null) => {
      const connecting = current.connecting;
      if (!connecting) return;
      const name = (id: string) => outline.find((row) => row.id === id)?.identifier ?? id;
      setMoving(null);
      setJoinAsk(null);
      setConnectAsk(null);
      const target = connecting.nodes.find((node) => node.id === to);
      // Where only one line is allowed, that one: nothing was asked.
      const said = asContext ?? oneLine(target);
      if (current.connect === 'child') {
        // A reused away element is what is connected, and what the status names.
        const child = target?.reuses ?? to;
        const kind = diagram?.diagram.nodes.find((node) => node.id === child)?.kind ?? 'goal';
        connectChildWith(connecting, to, current, { kind, identifier: name(child), first: !drawnUnder(child) }, followEdit, said);
        return;
      }
      connectWith(connecting, to, current, name(to), followEdit, said, current.connect === 'first');
    },
    [outline, diagram, drawnUnder, connectChildWith, connectWith, followEdit],
  );
  const moveMarks = useMemo(
    () =>
      moving
        ? {
            source: moving.targets.id,
            allowed: new Set(moving.targets.nodes.filter((target) => target.refusal === null).map((target) => target.id)),
            lines: moving.targets.lines.length
              ? new Set(moving.targets.lines.filter((line) => line.refusal === null).map((line) => edgeKey(line)))
              : undefined,
          }
        : null,
    [moving],
  );
  /** Moves the node being moved under `to` (null: to the top level), or says why it cannot go there. */
  const moveTo = useCallback(
    (to: string | null, current: Moving | null = moving, source: ContextMenuSource = 'pointer') => {
      if (!current) return;
      const place = to === null ? null : current.targets.nodes.find((target) => target.id === to);
      const refusal = to === null ? current.targets.canvas : place ? place.refusal : 'AF-EDIT-011';
      if (refusal !== null) {
        // The kind a leaf's refusal names is the place's, not the node's moved.
        const kind = to ? (diagram?.diagram.nodes.find((node) => node.id === to)?.kind ?? null) : null;
        // #940: refused for what a line holds, the line by name.
        const line = to === null ? current.targets.canvasHeld : (place?.held ?? null);
        const identifier = outline.find((row) => row.id === current.targets.id)?.identifier ?? current.targets.id;
        moveRefused(refusal, kind, line ? { line, change: { kind: current.connect ? 'connect' : 'move', identifier } } : undefined);
        return;
      }
      if (current.connect) {
        if (!to) return;
        // Either line allowed there: asked at the element, the choice kept until answered.
        if (joinAsked(current.connecting?.nodes.find((target) => target.id === to))) {
          const box = drawnAt(to);
          const at = box ? { x: box.x, y: box.y + box.height + 4 } : (addMenu?.at ?? { x: window.innerWidth / 2, y: window.innerHeight / 2 });
          setJoinAsk({ current, to, at, source });
          return;
        }
        finishConnect(current, to, null);
        return;
      }
      const toIdentifier = to ? (outline.find((row) => row.id === to)?.identifier ?? to) : null;
      setMoving(null);
      // A counter goal or counter evidence: its challenge is moved.
      if (to && current.targets.lines.length) moveChallengeWith(current.targets, to, current, toIdentifier ?? to, followEdit);
      else moveWith(current.targets, to, current, toIdentifier, followEdit);
    },
    [moving, diagram, outline, moveRefused, moveWith, moveChallengeWith, finishConnect, drawnAt, addMenu, followEdit],
  );
  /** Moves the challenge being moved onto the line `edge`, or says why it cannot go there. */
  const moveToLine = useCallback(
    (edge: { relationship: string } & LineEnds, current: Moving | null = moving) => {
      // Only a challenge goes onto a line: for another node, a drop on one
      // is a drop on the canvas, and is given up.
      if (!current || !current.targets.lines.length) return;
      const line = current.targets.lines.find(
        (candidate) => candidate.relationship === edge.relationship && candidate.from === edge.from && candidate.to === edge.to,
      );
      const refusal = line ? line.refusal : 'AF-EDIT-011';
      if (refusal !== null) {
        moveRefused(refusal, null);
        return;
      }
      const name = (id: string) => outline.find((row) => row.id === id)?.identifier ?? id;
      // A challenge line ends at a relationship, which has no identifier: it
      // is named by its challenger, and the view keeps in place the node
      // that challenge is drawn to, not the challenger beside it.
      const drawn = diagram?.diagram.edges;
      const ofChallenge = drawn?.find((candidate) => edgeKey(candidate) === edgeKey(edge))?.toRelationship === true;
      const challenged = ofChallenge ? drawn?.find((candidate) => candidate.relationship === edge.to) : undefined;
      const anchor = challenged && !challenged.toRelationship ? challenged.to : edge.from;
      setMoving(null);
      moveChallengeWith(
        current.targets,
        { relationship: edge.relationship, from: edge.from, to: edge.to },
        current,
        ofChallenge ? t('challengeBy', { from: name(edge.from) }) : t('lineBetween', { from: name(edge.from), to: name(edge.to) }),
        followEdit,
        anchor,
      );
    },
    [moving, diagram, outline, moveRefused, moveChallengeWith, followEdit, t],
  );
  /**
   * Starts choosing where the node `id` goes, from the menu or by a drag;
   * the status says why when it cannot be moved. Answers whether it can.
   */
  const startMove = useCallback(
    async (id: string, byDrag: boolean): Promise<boolean> => {
      // A menu still being asked for does not open into the move.
      menuRequest.current += 1;
      choosing.current += 1;
      dragged.current = byDrag ? id : null;
      dragMove.current = null;
      earlyDrop.current = null;
      const targets = await moveTargets(id);
      const node = diagram?.diagram.nodes.find((candidate) => candidate.id === id);
      if (!targets || !node) {
        // Not movable: the drag is over, and a Goal's menu opens again.
        if (dragged.current === id) dragged.current = null;
        return false;
      }
      const row = outline.find((candidate) => candidate.id === id);
      const move = { targets, kind: node.kind, identifier: row?.identifier ?? id, dragged: byDrag };
      // Dropped, or given up, before the core answered: a drop on a node is
      // made now, as it would have been.
      if (byDrag && dragged.current !== id) {
        // Set by the drop while the core was answering, which narrowing does not see.
        const early = earlyDrop.current as { id: string; end: DragEnd } | null;
        earlyDrop.current = null;
        if (early?.id === id && early.end.on === 'node') moveTo(early.end.id, move);
        if (early?.id === id && early.end.on === 'line') moveToLine(early.end.edge, move);
        return true;
      }
      setSelected(id);
      if (byDrag) dragMove.current = move;
      setMoving(move);
      return true;
    },
    [moveTargets, diagram, outline, setSelected, moveTo, moveToLine],
  );
  /**
   * Starts choosing another parent for the node `id`, or its first, or from
   * the parent's side an element to connect under it (`child`), from the
   * menu, as a move is chosen; the status says why when nothing can be.
   */
  const startConnect = useCallback(
    async (id: string, mode: ConnectMode) => {
      menuRequest.current += 1;
      // A move, a drag or another connection begun after this one wins over
      // its answer.
      const request = ++choosing.current;
      dragged.current = null;
      dragMove.current = null;
      earlyDrop.current = null;
      const targets = await (mode === 'child' ? connectChildren(id) : connectTargets(id));
      if (request !== choosing.current) return;
      const node = diagram?.diagram.nodes.find((candidate) => candidate.id === id);
      if (!targets || !node) return;
      const row = outline.find((candidate) => candidate.id === id);
      setSelected(id);
      setMoving({ targets, kind: node.kind, identifier: row?.identifier ?? id, dragged: false, connect: mode, connecting: targets });
    },
    [connectTargets, connectChildren, diagram, outline, setSelected],
  );
  /**
   * The rows of the list a connection is chosen from (#1324): each element
   * the core allows, once, in the Navigator's order, with its module in the
   * whole case.
   */
  const connectRows = useCallback(
    (current: Moving): ConnectRow[] => {
      const allowed = new Map((current.connecting?.nodes ?? []).filter((target) => target.refusal === null).map((target) => [target.id, target]));
      const nodes = new Map((diagram?.diagram.nodes ?? []).map((node) => [node.id, node]));
      const seen = new Set<string>();
      return outline.flatMap((row) => {
        const target = allowed.get(row.id);
        if (row.reference || seen.has(row.id) || !target || row.id === current.targets.id) return [];
        seen.add(row.id);
        const node = nodes.get(row.id);
        const kind = kindName(node?.kind ?? row.kind, t);
        return [
          {
            id: row.id,
            identifier: row.identifier,
            module: target.module,
            kind: node?.away ? t('connectAway', { kind }) : kind,
            name: row.name,
            nameLanguage: row.nameLanguage,
            statement: row.statement,
            statementLanguage: row.statementLanguage,
            target,
          },
        ];
      });
    },
    [diagram, outline, t],
  );
  /** Opens the list of what the connection being chosen may be made to (#1324). */
  const chooseConnectFromList = useCallback(() => {
    if (!moving?.connect) return;
    connectMade.current = false;
    setConnectAsk({
      mode: moving.connect,
      source: moving.targets.id,
      sourceIdentifier: moving.identifier,
      about: moving.kind,
      revision: moving.targets.revision,
      rows: connectRows(moving),
    });
  }, [moving, connectRows]);
  /**
   * A dragged node was dropped: on a place it may go, it moves there; on one
   * it may not, the status says why. A drop on nothing gives the drag up: a
   * Goal goes to the top level from the menu, not by a drop that missed.
   * The choice ends with the drop either way.
   */
  const endDrag = useCallback(
    (end: DragEnd) => {
      const current = dragMove.current ?? moving;
      const id = dragged.current;
      dragged.current = null;
      dragMove.current = null;
      setMoving(null);
      if (!current) {
        // The core has not answered yet: the drop waits for it.
        if (id !== null) earlyDrop.current = { id, end };
        return;
      }
      if (end.on !== 'node' && end.on !== 'line') return;
      // The argument changed under the drag: its places are of before.
      if (current.targets.revision !== shownRevision) moveRefused('AF-EDIT-009', null);
      else if (end.on === 'line') moveToLine(end.edge, current);
      else moveTo(end.id, current);
    },
    [moving, moveTo, moveToLine, moveRefused, shownRevision],
  );
  /**
   * Opens the menu of a node, or of the empty canvas, at a client point: the
   * node is selected first. It lists what can be added there and, for a
   * node, Remove; with nothing to list, it does not open.
   */
  // Each request for a menu: an answer to an earlier one is dropped.
  const menuRequest = useRef(0);
  // A move begun or ended drops an answer asked for before: the menu it
  // would open is of the other state.
  useEffect(() => {
    menuRequest.current += 1;
  }, [moving]);
  // The package shown, if not the whole case; and whether it is a contract
  // module, whose canvas adds its top away goal (W72).
  const shownPackage = diagram?.package ?? null;
  // The architecture view (CA9) of the package shown, or of the whole case:
  // derived and read-only, nothing is edited in it (CA13).
  const shownArchitecture = diagram?.architecture === true;
  // A pattern package of the case shown: the pattern's diagram, read only
  // as the architecture view is (TP14).
  const shownCopy = packages.find((item) => item.id === shownPackage && item.pattern) ?? null;
  /** What the status bar says of it, its name in its language (#1190). */
  const shownCopyNamed = shownCopy ? packageNamed(shownCopy) : null;
  const shownCopySaid = shownCopyNamed ? statusShown(nameWords(t, 'canvasPattern', shownCopyNamed.name, shownCopyNamed.language)) : null;
  // The same in the chip, whose name describes the canvas: an accessible name would hold it in no language of its own.
  const shownCopyChip = shownCopyNamed ? quoting(t('canvasPattern', { name: slot(0) }), [{ text: shownCopyNamed.name, language: shownCopyNamed.language, id: COPY_NAME_ID }]) : null;
  // A GSN Metamodel file is opened read only (GF-1): the core refuses every
  // edit of it, and nothing is offered. Its code says why.
  const fileReadOnly = (history?.readOnly ?? null) as MessageKey | null;
  const readOnlyView = shownArchitecture || shownCopy !== null || fileReadOnly !== null;
  // Why an edit offered anyway is unavailable on such a file.
  const editReadOnly = fileReadOnly !== null ? t('AF-EDIT-126') : undefined;
  const shownContract = packages.some((item) => item.id === shownPackage && item.kind === 'ArgumentPackageBinding');
  // A contract module shown as its diagram or as its contract table (GSN v3
  // §2:9.4.1, Table 2:9-1; CA14): the table is derived, read-only, and read
  // again for each revision and language. The form is held with the package
  // it is for, so another package shown is its diagram from the first render,
  // and the form goes back to the diagram; so does a table that cannot be read.
  const [tableOf, setTableOf] = useState<string | null>(null);
  const [shownTable, setShownTable] = useState<ContractTable | null>(null);
  const tableShown = shownContract && !shownArchitecture && shownPackage !== null && tableOf === shownPackage;
  const contractForm = tableShown ? 'table' : 'diagram';
  const setContractForm = useCallback(
    (form: 'diagram' | 'table') => setTableOf(form === 'table' ? shownPackage : null),
    [shownPackage],
  );
  useEffect(() => {
    setTableOf((of) => (of === shownPackage ? of : null));
  }, [shownPackage]);
  useEffect(() => {
    if (!tableShown || shownPackage === null) {
      setShownTable(null);
      return;
    }
    let current = true;
    contractTableOf(shownPackage).then(
      (table) => {
        if (current) setShownTable(table);
      },
      () => {
        if (current) setTableOf(null);
      },
    );
    return () => {
      current = false;
    };
  }, [tableShown, shownPackage, contractTableOf, diagram?.revision, language]);
  // The overview (#1488) is of an argument, not of a pattern or its copy.
  const hasOverview = diagram !== null && !isPattern && shownCopy === null;
  const overviewShown = hasOverview && overviewOf === opened;
  const showOverview = (shown: boolean) => setOverviewOf(shown ? opened : null);
  useEffect(() => {
    setOverviewOf(null);
  }, [selected, navigatorRow, shownPackage, shownArchitecture, proposalOpen, opened]);
  // A place or an element to connect is chosen on the canvas, which nothing
  // may cover then: neither the overview nor the contract table.
  useEffect(() => {
    if (moving === null) return;
    setOverviewOf(null);
    setTableOf(null);
  }, [moving]);
  const overviewVersion = `${diagram?.revision ?? 0}|${doc.problems?.revision ?? 0}|${doc.problems?.reviewRevision ?? 0}|${language}`;
  const overview = useOverview(core, overviewShown, overviewVersion);
  const changesHeld = changes !== null && changes.of === opened;
  const impact = useImpact(core, overviewShown && changesHeld, `${overviewVersion}|${changes?.at ?? 0}`);
  // The overview opened for a change file takes the focus once it says what it affects.
  const changeFocus = useRef(false);
  useEffect(() => {
    const heading = changeFocus.current && impact ? document.getElementById('overview-change') : null;
    if (!heading) return;
    changeFocus.current = false;
    heading.focus();
  }, [impact, overview]);
  // What covers the canvas, which stays as it was beneath it.
  const canvasCovered = tableShown || overviewShown;
  // The module shown has its top goal: a Goal that no support line reaches (#1453, MB2).
  const hasTopGoal = useMemo(() => {
    if (!diagram) return false;
    const supported = new Set(diagram.diagram.edges.filter((edge) => edge.kind === 'supportedBy').map((edge) => edge.to));
    const challengers = new Set(diagram.diagram.edges.filter((edge) => edge.kind === 'challenge').map((edge) => edge.from));
    return diagram.diagram.nodes.some((node) => node.kind === 'goal' && node.away === null && !supported.has(node.id) && !challengers.has(node.id));
  }, [diagram]);
  // The empty canvas offers New Module… (#1453, MB2), as the Case Explorer's rows do.
  // Not on a contract module's canvas, which holds its away goal, nor where
  // the canvas takes no Goal (a module of modules), whose menu does not open.
  const canvasModuleOffered = diagram !== null && !isPattern && !shownArchitecture && !shownContract && !moving;
  // The Element menu of the menu bar (#1453) is open: it shows the menu the
  // selection's context menu would, asked of the core as that is.
  const [elementOpen, setElementOpen] = useState(false);
  const elementOpenRef = useRef(false);
  // The request the Element menu made: closing it drops only its own, not a
  // context menu's asked meanwhile.
  const elementRequest = useRef<number | null>(null);
  /** Where no menu opens, the Element menu opens all the same and says so, with why if there is a why. */
  const elementNothing = useCallback(
    (reason: string | null) => {
      if (!elementOpenRef.current) return false;
      // Element's own, so that closing it clears it.
      elementRequest.current = menuRequest.current;
      setAddMenu({ revision: diagram?.revision ?? 0, parent: null, about: null, at: { x: 0, y: 0 }, source: 'keyboard', choices: [], nothing: reason });
      return true;
    },
    [diagram],
  );
  const openAddMenu = useCallback(
    (parent: string | null, at: { x: number; y: number }, source: ContextMenuSource, rowLine: string | null = null) => {
      const request = ++menuRequest.current;
      // A node's menu also challenges it.
      const challengers = parent && !moving ? challengeChoices(parent, null) : Promise.resolve(null);
      // And adds an away element under it, citing another module's (W60);
      // on a contract module's canvas, its top away goal (W72).
      const awayParent = parent ?? (shownContract ? shownPackage : null);
      const aways = awayParent && !moving ? awayChoices(awayParent) : Promise.resolve(null);
      // And marks it defeated, or clears its defeat (W87, W88).
      const defeats = parent && !moving ? defeatChoice(parent, null) : Promise.resolve(null);
      void Promise.all([addChoices(parent), challengers, aways, defeats]).then(([answer, challenged, away, defeat]) => {
        if (!answer || request !== menuRequest.current) {
          if (request === menuRequest.current) elementNothing(null);
          return;
        }
        // While a move is chosen the selection stays the node moved, and
        // the menu opens even with nothing to add: it holds the move.
        if (moving) {
          setAddMenu({ revision: answer.revision, parent, about: null, at, source, choices: [] });
          return;
        }
        if (parent) {
          setSelected(parent);
          setMenuSelected(parent);
        }
        const awayOffered = away !== null && away.revision === answer.revision && awayItems(away.kinds, t).length > 0;
        if (!parent && answer.choices.every((choice) => choice.refusal !== null) && !awayOffered) {
          // A canvas takes only a Goal: when that is refused too, as in a
          // module that holds modules (AF-EDIT-086), no menu opens and the
          // status says why. A contract module's canvas offers its away
          // goal instead, so its own refusal is not said.
          const goal = answer.choices.find((choice) => choice.kind === 'goal')?.refusal;
          // The Element menu opens all the same, and says why (#1453).
          if (elementOpenRef.current) {
            setAddMenu({ revision: answer.revision, parent, about: null, at, source, choices: [], nothing: goal ?? null });
            return;
          }
          if (goal && !shownContract) moveRefused(goal, null);
          return;
        }
        const about = parent ? (diagram?.diagram.nodes.find((node) => node.id === parent)?.kind ?? null) : null;
        // Challenges of another revision than the add choices are not offered.
        const challenges = challenged && challenged.revision === answer.revision ? challenged.choices : [];
        const menu = {
          revision: answer.revision,
          parent,
          about,
          at,
          source,
          choices: answer.choices,
          challenges,
          // Nor a defeat of another revision.
          defeat: defeat && defeat.revision === answer.revision ? defeat : null,
          // Away choices of another revision than the add choices are not offered.
          away: away && away.revision === answer.revision ? away : null,
          awayParent,
          acpNode: about === 'solution' || about === 'context',
          rowLine: parent ? rowLine : null,
          // Not in a pattern, which has no module to lead to: there a Goal is all the canvas offers.
          goalHidden: !parent && hasTopGoal && canvasModuleOffered,
        };
        if (!parent || about === null || about === 'neutral' || !core) {
          setAddMenu(menu);
          return;
        }
        // W105 (#1359): where it may be moved, in a case of several
        // modules. Asked beside the menu, not before it: Move to Module…
        // is unavailable, checking, until the answer is in, which then
        // changes it in place.
        let moduleMove: ModuleTargets | 'checking' | 'failed' | undefined;
        if (argumentPackages > 1 && about !== 'choice') {
          moduleMove = 'checking';
          void core
            .moduleTargets(parent)
            .catch(() => null)
            .then((targets) => {
              moduleMove = targets && targets.revision === answer.revision ? targets : 'failed';
              const answered = moduleMove;
              if (request !== menuRequest.current) return;
              setAddMenu((open) => (open && open.parent === parent && open.revision === answer.revision && open.moduleMove === 'checking' ? { ...open, moduleMove: answered } : open));
            });
        }
        // A Goal's menu also sets or clears its undeveloped mark, where it
        // can be; any GSN element's its uninstantiated mark (W54), saying
        // why when it cannot be.
        void core.element(parent).then(
          (details) =>
            // Not if another menu was asked for, or a move began, meanwhile.
            request === menuRequest.current &&
            !dragged.current &&
            setAddMenu({
              ...menu,
              moduleMove,
              undeveloped:
                details && about === 'goal' && details.undevelopedRefusal === null
                  ? { marked: details.undeveloped, identifier: details.identifier, contract: details.supportedByContract }
                  : null,
              contract: about === 'goal' ? contractOffered(details) : null,
              // In a case, only to clear it (W65).
              uninstantiated: markOffered(details),
              public: publicOffered(details, argumentPackages),
              choice: (() => {
                const offered = choiceOffered(details);
                return offered && details ? { ...offered, identifier: details.identifier } : null;
              })(),
              choiceRemoval: choiceRemovalOffered(details),
            }),
          () => {
            if (request === menuRequest.current) setAddMenu({ ...menu, moduleMove });
          },
        );
      });
    },
    [addChoices, challengeChoices, awayChoices, defeatChoice, diagram, setSelected, moving, moveRefused, core, argumentPackages, shownContract, shownPackage, t, canvasModuleOffered, hasTopGoal, elementNothing],
  );
  /**
   * Opens the menu of a line at a client point: the line is selected first.
   * It lists what may challenge it; with nothing to list, it does not open.
   */
  const openLineMenu = useCallback(
    (edge: DiagramEdge, at: { x: number; y: number }, source: ContextMenuSource) => {
      const request = ++menuRequest.current;
      // While a move is chosen the selection stays the node moved, and the
      // menu holds the move: Move here, where the line takes it, and Cancel.
      // Only a challenge goes onto a line: for another node, nothing opens.
      if (moving) {
        if (!moving.targets.lines.length) {
          elementNothing(null);
          return;
        }
        setAddMenu({
          revision: moving.targets.revision,
          parent: null,
          about: null,
          at,
          source,
          choices: [],
          line: { relationship: edge.relationship, from: edge.from, to: edge.to },
        });
        return;
      }
      setSelected(edgeKey(edge));
      const ends = { from: edge.from, to: edge.to };
      const removable = edge.kind === 'supportedBy' || edge.kind === 'inContextOf';
      void Promise.all([
        challengeChoices(edge.relationship, ends),
        acpChoices(edge.relationship, ends),
        defeatChoice(edge.relationship, ends),
        // A ball goes only on a support or context line (W55).
        removable ? multiplicityChoices(edge.relationship, ends) : Promise.resolve(null),
        // What removing each ACP takes: a confidence argument of its own is
        // offered to go with it, as a second item (R6).
        Promise.all(edge.acps.map((acp) => core?.acpRemoval(edge.relationship, acp.claim).catch(() => null) ?? null)),
      ]).then(([answer, acps, defeated, balls, acpRemovals]) => {
        // A move begun meanwhile changed the request: the answer is dropped.
        if (!answer || request !== menuRequest.current) {
          if (request === menuRequest.current) elementNothing(null);
          return;
        }
        // ACPs of another revision than the challenges are not offered.
        const acpChoices = acps && acps.revision === answer.revision ? acps : null;
        const defeat = defeated && defeated.revision === answer.revision ? defeated : null;
        const all = [...answer.choices, ...(acpChoices?.choices ?? []), ...(defeat ? [defeat] : [])];
        const acpsOn = edge.acps.map((acp, index) => {
          const removed = acpRemovals[index];
          const argument = removed && removed.revision === answer.revision && removed.refusal === null ? removed.argument : null;
          // A tied argument stays: only the ACP is offered.
          return { claim: acp.claim, label: acp.label.text, argument: argument && argument.refusal === null ? argument.nodes.length : null };
        });
        // Nothing may go on it, and nothing to remove: no menu opens, and the
        // status says why. A line that may be removed offers that alone.
        const refused = all.find((choice) => choice.refusal !== null);
        if (all.every((choice) => choice.refusal !== null) && acpsOn.length === 0 && !removable) {
          // The Element menu opens all the same, and says why (#1453).
          if (elementOpenRef.current) {
            setAddMenu({ revision: answer.revision, parent: null, about: null, at, source, choices: [], nothing: refused?.refusal ?? null });
            return;
          }
          if (refused?.refusal) moveRefused(refused.refusal, null);
          return;
        }
        setAddMenu({
          revision: answer.revision,
          parent: null,
          about: null,
          at,
          source,
          choices: [],
          line: { relationship: edge.relationship, from: edge.from, to: edge.to },
          challenges: answer.choices,
          defeat,
          acps: acpChoices && { identifier: acpChoices.identifier, choices: acpChoices.choices, goals: acpChoices.goals },
          acpsOn,
          removable,
          // In a case, None alone where there is a ball to remove (W65).
          multiplicity: balls && balls.revision === answer.revision ? ballsOffered(balls, isPattern) : null,
        });
      });
    },
    [challengeChoices, acpChoices, defeatChoice, multiplicityChoices, setSelected, moving, moveRefused, isPattern, core, elementNothing],
  );

  // An away element being chosen: a module, then an element of it (W60).
  const [awayAsk, setAwayAsk] = useState<AwayAsk | null>(null);
  // Its choices are of the revision the menu opened on: an edit, an undo or
  // an accepted proposal since closes it, as a move chosen is dropped.
  if (awayAsk && shownRevision !== null && awayAsk.revision !== shownRevision) setAwayAsk(null);
  useEffect(() => {
    setAwayAsk(null);
  }, [opened]);
  // A module reference being chosen (W68): closed as an away element's is.
  const [referenceAsk, setReferenceAsk] = useState<ReferenceAsk | null>(null);
  if (referenceAsk && shownRevision !== null && referenceAsk.revision !== shownRevision) setReferenceAsk(null);
  useEffect(() => {
    setReferenceAsk(null);
  }, [opened]);
  /**
   * Removes the node `id` at once (R4): one undo step. What went with it
   * besides (elements under it, ACPs, its citations in interfaces, an
   * interface left with nothing) is said in the status line, and in a popup
   * where the node was drawn, or at `at`, the point its menu opened at (UT3).
   */
  const askRemove = useCallback(
    (id: string, at: AnchorRect | null = null, under: string | null = null) => {
      void removal(id).then((answer) => {
        if (!answer) return;
        const more =
          answer.nodes.length > 1 || answer.acps.length > 0 || answer.publications.length > 0 || answer.sharedAgain.length > 0 || answer.described.length > 0;
        const where = drawnAt(id) ?? at;
        const shownIn = diagram?.package ?? null;
        // Removed from the canvas's row under `under` (a second parent's
        // row, #1293): that parent is selected after, where the user was,
        // in place of the first parent a removal selects.
        const shown: EditShown = (before, next, anchor, added) =>
          followEdit(before, next, anchor, under !== null && next.diagram.nodes.some((node) => node.id === under) ? under : added);
        removeWith(answer, shown, more ? (made) => setCanvasSaid({ made, node: null, at: where, package: shownIn }) : undefined);
      });
    },
    [removal, removeWith, followEdit, drawnAt, diagram],
  );
  /**
   * Removes the ACP that `relationship` carries for `claim` (W35), with its
   * confidence argument when `withArgument`, as the line's menu offers each
   * (R6), from the menu of revision `asked`, if from a menu. The view keeps
   * `anchor`, the line's upper end, in place.
   */
  const askRemoveAcp = useCallback(
    (relationship: string, claim: string, anchor: string, withArgument: boolean, asked: number | null = null) => {
      void acpRemoval(relationship, claim, asked).then((answer) => {
        if (answer) removeAcpWith(relationship, claim, answer, withArgument, anchor, followEdit);
      });
    },
    [acpRemoval, removeAcpWith, followEdit],
  );
  /**
   * Removes a line at once (W37, R4). The ACPs that went with it are said
   * in the status line, and in a popup at `at`, the point its menu opened
   * at, or at the line (UT3). Why it cannot be removed, the status says.
   */
  const askRemoveLine = useCallback(
    (line: { relationship: string } & LineEnds, at: AnchorRect | null = null): Promise<TextOutcome | undefined> => {
      const identifier = (id: string) => outline.find((row) => row.id === id)?.identifier ?? id;
      const named = { from: identifier(line.from), to: identifier(line.to) };
      const { relationship, ...ends } = line;
      // The line selected: once it is gone, the node it placed is (#1291),
      // so the focus never falls to nothing.
      const wasSelected = selected === edgeKey(line);
      const shown: EditShown = (before, next, anchor, added) => {
        followEdit(before, next, anchor, added);
        if (wasSelected && next.diagram.nodes.some((node) => node.id === line.to)) setSelected(line.to);
      };
      return lineRemoval(relationship, ends).then((answer) => {
        if (!answer) return undefined;
        const where = at ?? drawnAt(edgeKey(line));
        const shownIn = diagram?.package ?? null;
        // Answered once it is made: the problem's Repair is at work until then.
        return removeLineWith(
          relationship,
          ends,
          answer,
          named,
          shown,
          answer.acps.length > 0 ? (made) => setCanvasSaid({ made, node: null, at: where, package: shownIn }) : undefined,
        );
      });
    },
    [outline, lineRemoval, removeLineWith, followEdit, drawnAt, diagram, selected, setSelected],
  );
  /** Delete on the canvas: a node, the ACP whose description is selected, or a line. */
  const removeSelected = useCallback(
    (id: string, under: string | null = null) => {
      const lines = diagram?.diagram.nodes.some((node) => node.id === id)
        ? []
        : (diagram?.diagram.edges.filter((edge) => edge.acps.some((acp) => acp.claim === id)) ?? []);
      const [line] = lines;
      const selectedLine = diagram ? findEdge(diagram.diagram, id) : null;
      const choice = diagram?.diagram.nodes.some((node) => node.id === id && node.kind === 'choice') ?? false;
      // Shown by the ACPs of several lines: which goes is chosen from a line's menu.
      if (lines.length > 1) moveRefused('AF-EDIT-032', null);
      // The ACP alone, as the first of its line's menu items (R6).
      else if (line) askRemoveAcp(line.relationship, id, line.from, false);
      else if (selectedLine) void askRemoveLine(selectedLine);
      // A choice is removed as Remove choice removes it (W85), its
      // alternatives kept: the generic removal refuses it (AF-EDIT-114).
      else if (choice && diagram) void removeChoiceWith(id, diagram.revision, followEdit);
      else askRemove(id, null, under);
    },
    [diagram, askRemove, askRemoveAcp, askRemoveLine, moveRefused, removeChoiceWith, followEdit],
  );
  // A counter goal, counter evidence or confidence Claim just added, whose
  // name, or an ACP description's text, is to be ready to type once its
  // details are shown. Set only when the add is shown: a refused add leaves
  // nothing to type in.
  const typeAfter = useRef<{ id: string; field: TypedField } | null>(null);
  // `showPanel`, which is declared below with the workspace.
  const showPanelRef = useRef<(id: PanelId) => void>(() => undefined);
  // `showIn`, which is declared below with the package diagrams.
  const showInRef = useRef<(id: string, pkg: string | null, field?: TypedField) => void>(() => undefined);
  /**
   * The view follows an add. One the package shown does not draw, made
   * under a node of another package, is shown in its own package.
   */
  const followAdded = useCallback(
    (field?: 'name'): EditShown =>
      (before, next, anchor, added) => {
        typeAfter.current = added && field ? { id: added, field } : null;
        followEdit(before, next, anchor, added);
        if (!added || next.package === null || next.diagram.nodes.some((node) => node.id === added)) return;
        void core?.element(added).then((made) => {
          if (made && !made.acpDescription) showInRef.current(added, made.package ?? null, field);
        });
      },
    [followEdit, core],
  );
  const challenged = useMemo(() => followAdded('name'), [followAdded]);
  // Another element selected before the details came: nothing is typed in.
  useEffect(() => {
    if (typeAfter.current !== null && selected !== typeAfter.current.id) typeAfter.current = null;
  }, [selected]);
  useEffect(() => {
    const wanted = typeAfter.current;
    if (wanted === null || details?.type !== 'element' || details.element.id !== wanted.id) return;
    typeAfter.current = null;
    // Ready to type in Element Properties, which is turned on if it is off
    // and shown if its dock is closed.
    showPanelRef.current('elementProperties');
    typeIntoSoon(wanted.field);
  }, [details]);
  // Enter on the canvas (#1293): the first field of the active node's
  // details takes the focus, once they are the node's. Element Properties is
  // turned on if it is off and shown if its dock is closed.
  const detailsFocus = useRef<string | null>(null);
  // Counts the asks, so that an ask once the details are already the
  // node's, which changes nothing else, still moves the focus.
  const [detailsAsked, setDetailsAsked] = useState(0);
  // Whether Element Properties shows what is open when nothing is
  // selected (#1358), and the frame that waits to focus its description.
  const packageShownRef = useRef(false);
  const packageFocusFrame = useRef(0);
  const focusDetails = useCallback(() => {
    if (!selected) {
      // Nothing selected (#1358): the description of what is open, once
      // the panel shows it. Where nothing is shown (a pattern file, a
      // pattern's copy), a hidden panel stays hidden.
      if (!packageShownRef.current) return;
      showPanelRef.current('elementProperties');
      cancelAnimationFrame(packageFocusFrame.current);
      let frames = 10;
      const attempt = () => {
        if (!focusDetailsField() && --frames > 0) packageFocusFrame.current = requestAnimationFrame(attempt);
      };
      packageFocusFrame.current = requestAnimationFrame(attempt);
      return;
    }
    detailsFocus.current = selected;
    setKeysMoving(false);
    setDetailsAsked((asked) => asked + 1);
    showPanelRef.current('elementProperties');
  }, [selected]);
  useEffect(() => {
    if (detailsFocus.current !== null && selected !== detailsFocus.current) detailsFocus.current = null;
  }, [selected]);
  // A selection made while the description waits: the focus is not put there.
  useEffect(() => () => cancelAnimationFrame(packageFocusFrame.current), [selected]);
  useEffect(() => {
    const wanted = detailsFocus.current;
    if (wanted === null || !details) return;
    const of = details.type === 'element' ? details.element.id : edgeKey({ relationship: details.relationship.id, from: details.edge.from, to: details.edge.to });
    if (of !== wanted) return;
    // Tried at the next frames, until the panel shows them.
    let frames = 10;
    let frame = 0;
    const attempt = () => {
      if (detailsFocus.current !== wanted) return;
      if (focusDetailsField() || frames <= 0) {
        detailsFocus.current = null;
        return;
      }
      frames -= 1;
      frame = requestAnimationFrame(attempt);
    };
    frame = requestAnimationFrame(attempt);
    return () => cancelAnimationFrame(frame);
  }, [details, detailsAsked]);
  // Use pattern… (W80, W81): a pattern file chosen, by the desktop's open
  // dialog or the browser's file input, read by the core, and its dialog
  // opened for the Goal `goal`, or for a new top-level Goal.
  const [useAsk, setUseAsk] = useState<UsePatternAsk | null>(null);
  const patternInput = useRef<HTMLInputElement>(null);
  const patternGoal = useRef<string | null>(null);
  useEffect(() => setUseAsk(null), [opened]);
  /** Why Use pattern… cannot be used on `goal` (null: the empty canvas), or null when it can. */
  const patternRefusal = (goal: string | null): string | null => {
    if (goal === null) return null;
    const node = diagram?.diagram.nodes.find((each) => each.id === goal);
    if (!node || node.kind !== 'goal') return t('usePatternOnlyGoal');
    if (diagram?.diagram.edges.some((edge) => edge.from === goal && edge.kind === 'supportedBy')) return t('menuReasonSupportedBelow');
    return null;
  };
  /** The Goal Use pattern… was asked on, as its dialog names it, or null for a new top-level Goal. */
  const patternGoalAsked = (): UsePatternAsk['goal'] => {
    const goal = patternGoal.current;
    const row = goal ? outline.find((each) => each.id === goal && !each.reference) : undefined;
    return goal ? { id: goal, identifier: row?.identifier ?? goal, statement: row?.statement ?? null, statementLanguage: row?.statementLanguage } : null;
  };
  const readPattern = async (file: string, text: string) => {
    if (!core || !diagram) return;
    const goal = patternGoalAsked();
    const revision = diagram.revision;
    let result;
    try {
      result = await core.patternForm(text);
    } catch {
      return;
    }
    setUseAsk({
      file,
      text,
      result,
      revision,
      goal,
    });
  };
  /** A file chosen that could not be read: refused as a file that is not a pattern is, and another can be chosen. */
  const patternUnreadable = (file: string) => {
    if (!diagram) return;
    setUseAsk({ file, text: '', result: { kind: 'refused', code: PATTERN_UNREADABLE }, revision: diagram.revision, goal: patternGoalAsked() });
  };
  const startUsePattern = (goal: string | null) => {
    if (!core) return;
    patternGoal.current = goal;
    if (core.pickPatternFile) {
      void core.pickPatternFile().then(
        (picked) => {
          if (picked) void readPattern(picked.name, picked.text);
        },
        // The desktop names no file it could not read.
        () => patternUnreadable(''),
      );
    } else patternInput.current?.click();
  };
  // Instantiate… (T10; TP17): the core reads the branch drawn with pattern
  // notation as the pattern it would be once moved into a pattern package,
  // and the dialog opens on the Goal it hangs from.
  const startInstantiate = async (node: string) => {
    if (!core || !diagram) return;
    const revision = diagram.revision;
    let read: Awaited<ReturnType<typeof core.instantiateForm>>;
    try {
      read = await core.instantiateForm(node);
    } catch {
      // Not silent: the dialog says the branch was not read.
      read = { kind: 'refused', code: INSTANTIATE_UNREAD };
    }
    const goal = read.kind === 'form' ? read.goal : node;
    const row = outline.find((each) => each.id === goal && !each.reference);
    setUseAsk({
      file: '',
      text: '',
      result: read.kind === 'form' ? { kind: 'form', form: read.form } : { kind: 'refused', code: read.code },
      revision,
      goal: { id: goal, identifier: row?.identifier ?? goal, statement: row?.statement ?? null, statementLanguage: row?.statementLanguage },
      instantiate: true,
    });
  };
  const previewPattern = useCallback(
    (text: string, ask: PatternUseAsk) => (core ? core.patternPreview(text, ask) : Promise.reject(new Error('no core'))),
    [core],
  );
  const { applyPattern } = doc;
  // A file open read-only (GF-1) and a pattern's copy (TP14) are read, not
  // changed: a node's menu opens what its text holds (#1038, CS5), and in a
  // read-only file asks an agent to review or challenge it, where one can
  // be reached, and offers Select Line, which changes nothing (#1291). It
  // opens on nothing else, and not at all with nothing to offer.
  const openReviewMenu = (parent: string | null, at: { x: number; y: number }, source: ContextMenuSource, rowLine: string | null = null) => {
    const node = parent ? diagram?.diagram.nodes.find((each) => each.id === parent) : undefined;
    if (!parent || !node || !diagram || proposalOpen) {
      elementNothing(null);
      return;
    }
    const askable = agentsReach && fileReadOnly !== null && shownCopy === null && node.kind !== 'neutral' && node.kind !== 'choice';
    const opens = openItems(node, evidence?.rows.find((row) => row.id === parent), hrefOf, t);
    if (!askable && rowLine === null && opens.items.length === 0 && opens.none === null) {
      elementNothing(null);
      return;
    }
    menuRequest.current += 1;
    setSelected(parent);
    setMenuSelected(parent);
    setAddMenu({ revision: diagram.revision, parent, about: node.kind, at, source, choices: [], reviewOnly: true, askable, rowLine });
  };
  const patternOffered = () => hasFile && !isPattern && !readOnlyView && proposalOpen === null;
  // Edit ▸ Use pattern… builds under the Goal selected, or a new Goal on the
  // canvas when nothing is: where the menus would offer it, a Goal added
  // there (W81). The core's add choices say so, as for the menus.
  const editPatternGoal = selected && diagram?.diagram.nodes.some((node) => node.id === selected) ? selected : null;
  const editPatternKey = `${diagram?.revision ?? ''}|${shownPackage ?? ''}|${selected ?? ''}`;
  const [editPatternChecked, setEditPatternChecked] = useState<{ key: string; reason: string | null } | null>(null);
  useEffect(() => {
    if (!diagram || isPattern || readOnlyView) return;
    const key = editPatternKey;
    const goal = editPatternGoal;
    // A line or an ACP selected: nothing is built on it.
    if (selected !== null && goal === null) {
      setEditPatternChecked({ key, reason: t('usePatternOnlyGoal') });
      return;
    }
    let live = true;
    void addChoices(goal).then(
      (answer) => {
        if (!live || !answer) return;
        let reason: string | null;
        if (goal !== null) {
          const first = answer.choices.find((choice) => choice.refusal !== null)?.refusal ?? null;
          reason = addItems(answer.choices, t).length > 0 ? null : first ? reasonPhrase(first, 'goal', t) : t('usePatternOnlyGoal');
        } else {
          const offered = answer.choices.find((choice) => choice.kind === 'goal');
          reason = shownContract
            ? reasonPhrase('AF-EDIT-080', null, t)
            : !offered
              ? t('usePatternOnlyGoal')
              : offered.refusal !== null
                ? reasonPhrase(offered.refusal, null, t)
                : null;
        }
        setEditPatternChecked({ key, reason });
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
    // The key names the revision, the module shown and the selection.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [editPatternKey, isPattern, readOnlyView, shownContract, addChoices, t]);
  /** Why Edit ▸ Use pattern… is unavailable, or null when it is not; undefined while the core is asked. */
  const editPatternReason = (): string | null | undefined => {
    const refused = patternRefusal(editPatternGoal);
    if (refused !== null) return refused;
    return editPatternChecked?.key === editPatternKey ? editPatternChecked.reason : undefined;
  };

  /**
   * Why the Patterns panel's Use pattern… cannot use `entry` now (TP9): as
   * Edit ▸ Use pattern…, on the Goal selected or a new top-level Goal, and
   * not with a pattern Use pattern… would refuse. Undefined while the core
   * is asked.
   */
  const whyNotUse = (entry: LibraryEntry): string | null | undefined => {
    if (!hasFile) return t('patternsNoCase');
    if (isPattern) return t('patternsWithinPattern');
    if (proposalOpen !== null) return t('patternsProposalOpen');
    if (readOnlyView) return editReadOnly ?? t('patternsReadOnly');
    if (entry.summary.unusable) return reasonPhrase(entry.summary.unusable, null, t);
    return editPatternReason();
  };
  const useFromLibrary = (entry: LibraryEntry) => {
    if (whyNotUse(entry) !== null) return;
    patternGoal.current = editPatternGoal;
    // The file as it is now: a file of a folder may have changed since it was listed.
    void library.text(entry).then((text) => {
      if (text !== null) {
        void readPattern(entry.file.name, text);
        return;
      }
      patternUnreadable(entry.file.name);
      void refreshLibrary();
    });
  };
  const openFromLibrary = (entry: LibraryEntry) =>
    guard(() => {
      if (entry.kind !== 'shipped') return doc.openLibrary(entry.file.id, entry.file.name);
      void library.text(entry).then((text) => {
        if (text !== null) doc.openShipped(entry.file.name, text);
      });
    });

  /** A choice of the menu: a kind to add, Remove, or a step of a move. */
  const chooseMenu = (id: string) => {
    const menu = addMenu;
    setAddMenu(null);
    if (!menu) return;
    const point = menu.at ? { x: menu.at.x, y: menu.at.y, width: 0, height: 0 } : null;
    // Opened inside the choice, as a click opens a link (CS5).
    if (id.startsWith(OPEN_ADDRESS)) {
      opener.open(id.slice(OPEN_ADDRESS.length));
      return;
    }
    // New Module… on the empty canvas (#1453): beside the module shown, or
    // inside it where it holds modules (MX21 a), as on its Case Explorer row.
    if (id === NEW_MODULE) {
      if (fileReadOnly !== null) return;
      const shown = packages.find((item) => item.id === shownPackage && item.kind === 'ArgumentPackage' && !item.pattern) ?? null;
      const fresh = freshModuleName(t('newModuleName'), packages);
      if (shown?.holdsModules && shown.insideRefusal === null)
        setModuleAsk({ mode: 'add', beside: null, inside: { id: shown.id, name: shown.name?.trim() || null, language: shown.nameLanguage }, name: fresh });
      else setModuleAsk({ mode: 'add', beside: shown?.id ?? null, name: fresh });
      return;
    }
    if (id === REMOVE) {
      if (menu.parent) askRemove(menu.parent, point);
      return;
    }
    if (id === MOVE) {
      if (menu.parent) void startMove(menu.parent, false);
      return;
    }
    if (id === MOVE_TO_MODULE) {
      const targets = menu.moduleMove;
      if (menu.parent && targets && targets !== 'checking' && targets !== 'failed' && targets.refusal === null) {
        const identifierOf = (id: string) => outline.find((row) => row.id === id && !row.reference)?.identifier ?? null;
        const identifier = identifierOf(menu.parent) ?? menu.parent;
        // What moves, by identifier, where the outline has each.
        const names = targets.nodes.map(identifierOf).filter((name): name is string => name !== null);
        moduleMade.current = false;
        setMoveModuleAsk({ targets, identifier, names, about: menu.about });
      }
      return;
    }
    if (id === CONNECT) {
      const mode = menu.parent ? connectable(menu.parent) : null;
      if (menu.parent && mode) void startConnect(menu.parent, mode);
      return;
    }
    if (id === CONNECT_CHILD) {
      if (menu.parent) void startConnect(menu.parent, 'child');
      return;
    }
    if (id === CITE_EVIDENCE) {
      if (menu.parent) void openCite(menu.parent);
      return;
    }
    // The line that places the node's row, as Alt+↑ selects it (#1291).
    if (id === SELECT_LINE) {
      if (menu.rowLine) setSelected(menu.rowLine);
      return;
    }
    if (id === ASK_REVIEW) {
      if (menu.parent) startAskReview(menu.parent);
      return;
    }
    if (id === ASK_CHALLENGE) {
      if (menu.parent) startAskReview(menu.parent, 'challenge');
      return;
    }
    if (id === USE_PATTERN) {
      if (patternRefusal(menu.parent) === null) startUsePattern(menu.parent);
      return;
    }
    if (id === INSTANTIATE) {
      if (menu.parent) void startInstantiate(menu.parent);
      return;
    }
    if (id === MOVE_HERE) {
      if (menu.line) moveToLine(menu.line);
      else moveTo(menu.parent, moving, menu.source);
      return;
    }
    if (id === MOVE_CANCEL) {
      setMoving(null);
      return;
    }
    if (id.startsWith(ACP) && menu.line && menu.acps) {
      const kind = id.slice(ACP.length) as AcpKind;
      const { relationship, ...ends } = menu.line;
      addAcpWith(relationship, ends, kind, t('confidencePackage', { identifier: menu.acps.identifier }), menu.revision, acpAdded(kind));
      return;
    }
    if (id.startsWith(LINK_ACP) && menu.line && menu.acps) {
      const claim = id.slice(LINK_ACP.length);
      const goal = menu.acps.goals.find((each) => each.claim === claim);
      const { relationship, ...ends } = menu.line;
      if (goal) linkAcpWith(relationship, ends, claim, goal.label, menu.revision, followEdit);
      return;
    }
    if (id === REMOVE_LINE) {
      if (menu.line) void askRemoveLine(menu.line, point);
      return;
    }
    if (id.startsWith(MULTIPLICITY_CHOICE)) {
      const chosen = id.slice(MULTIPLICITY_CHOICE.length);
      const offered = menu.multiplicity;
      if (!menu.line || !offered) return;
      const kind = chosen === 'none' ? null : (chosen as MultiplicityKind);
      const choice = offered.choices.find((each) => each.kind === kind);
      // The ball drawn may still need its mark, or a tag the view does not
      // draw removed: the core says whether anything changes.
      if (!choice) return;
      if (choice.refusal) {
        moveRefused(choice.refusal, null);
        return;
      }
      const { relationship, ...ends } = menu.line;
      void setMultiplicityWith(relationship, ends, kind, offered, followEdit);
      return;
    }
    if (id.startsWith(REMOVE_ACP_ARGUMENT)) {
      if (menu.line) askRemoveAcp(menu.line.relationship, id.slice(REMOVE_ACP_ARGUMENT.length), menu.line.from, true, menu.revision);
      return;
    }
    if (id.startsWith(REMOVE_ACP)) {
      if (menu.line) askRemoveAcp(menu.line.relationship, id.slice(REMOVE_ACP.length), menu.line.from, false, menu.revision);
      return;
    }
    if (id === ACP_NODE) {
      if (menu.parent && core) void core.acpNodeRefusal(menu.parent).then((code) => code && moveRefused(code, null));
      return;
    }
    if (id === MODULE_REFERENCE) {
      if (menu.parent && menu.away) {
        const parentIdentifier = outline.find((row) => row.id === menu.parent)?.identifier ?? menu.parent;
        setReferenceAsk({ parent: menu.parent, parentIdentifier, about: menu.about, revision: menu.revision, choices: menu.away });
      }
      return;
    }
    if (id.startsWith(AWAY)) {
      const kind = id.slice(AWAY.length) as ElementKind;
      const choice = menu.away?.kinds.find((each) => each.kind === kind);
      const awayParent = menu.awayParent ?? menu.parent;
      if (awayParent && menu.away && choice) {
        const contract = menu.parent ? null : packages.find((item) => item.id === awayParent);
        const parentIdentifier = contract
          ? contract.name?.trim() || contract.id
          : (outline.find((row) => row.id === awayParent)?.identifier ?? awayParent);
        setAwayAsk({ parent: awayParent, parentIdentifier, about: menu.about, kind, revision: menu.revision, choice, choices: menu.away });
      }
      return;
    }
    if (id.startsWith(CHALLENGE)) {
      const kind = id.slice(CHALLENGE.length) as ElementKind;
      if (menu.line) challengeWith(menu.line.relationship, menu.line, kind, menu.revision, null, challenged);
      else if (menu.parent) challengeWith(menu.parent, null, kind, menu.revision, menu.about, challenged);
      return;
    }
    if (id === DEFEAT) {
      // Sent at the menu's revision: the core refuses a change of another
      // (AF-EDIT-009) and says why it cannot make one (AF-EDIT-117 to 119).
      const defeat = menu.defeat;
      if (!defeat || defeat.refusal !== null) return;
      const identifier = (id: string) => outline.find((row) => row.id === id)?.identifier ?? id;
      if (menu.line) {
        const line = { from: identifier(menu.line.from), to: identifier(menu.line.to) };
        void setDefeatedWith(menu.line.relationship, menu.line, !defeat.defeated, menu.revision, null, { identifier: line.from, line }, followEdit);
      } else if (menu.parent) {
        void setDefeatedWith(menu.parent, null, !defeat.defeated, menu.revision, menu.about, { identifier: identifier(menu.parent) }, followEdit);
      }
      return;
    }
    if (id === UNDEVELOPED) {
      if (menu.parent && menu.undeveloped)
        setUndeveloped(menu.parent, !menu.undeveloped.marked, menu.revision, menu.undeveloped.identifier, !menu.undeveloped.marked && menu.undeveloped.contract);
      return;
    }
    if (id === CONTRACT) {
      // Sent at the menu's revision: the core refuses a change of another
      // (AF-EDIT-009) and says why it cannot make one (AF-EDIT-077, 078).
      const mark = menu.contract;
      if (menu.parent && mark) setSupportedByContract(menu.parent, !mark.marked, menu.revision, mark.identifier, !mark.marked && mark.undeveloped);
      return;
    }
    if (id === ADD_CHOICE) {
      // Sent at the menu's revision: the core refuses a change of another
      // (AF-EDIT-009) and says why it cannot make one (AF-EDIT-110 to 112).
      const offer = menu.choice;
      if (menu.parent && offer && offer.refusal === null) void addChoiceWith(menu.parent, menu.revision, offer.identifier, followEdit);
      return;
    }
    if (id === REMOVE_CHOICE) {
      const offer = menu.choiceRemoval;
      if (menu.parent && offer && offer.refusal === null) void removeChoiceWith(menu.parent, menu.revision, followEdit);
      return;
    }
    if (id === UNINSTANTIATED) {
      // Sent at the menu's revision, whatever the details read after it
      // said: the core refuses a change of another revision (AF-EDIT-009)
      // and says why it cannot make one (AF-EDIT-050 to 052).
      const mark = menu.uninstantiated;
      if (menu.parent && mark) setUninstantiated(menu.parent, !mark.marked, menu.revision, mark.identifier, menu.about);
      return;
    }
    if (id === PUBLIC) {
      // Sent at the menu's revision: the core refuses a change of another
      // (AF-EDIT-009) and says why it cannot make one (AF-EDIT-070 to 072).
      // MX16 (decided 6 December 2026): the first public mark of a module
      // with no interface narrows it, and clearing the last mark of the
      // interface the editor made shares it again. Made at once (R4), and
      // said in the status line and in a popup at the node, naming the away
      // elements then reported (UT3).
      const mark = menu.public;
      const node = menu.parent;
      if (!node || !mark || mark.refusal !== null) return;
      const module = (mark.isPublic ? mark.widening : mark.narrowing?.module) ?? undefined;
      const cited = !mark.isPublic && mark.narrowing ? citerNames(mark.narrowing.affected, t) : '';
      // Said over the module it was made in only.
      const shownIn = diagram?.package ?? null;
      void setPublic(node, !mark.isPublic, menu.revision, mark.identifier, menu.about, module, cited || undefined).then(({ outcome, revision }) => {
        if (module !== undefined && outcome === 'applied' && revision !== null) setCanvasSaid({ made: revision, node, at: point, package: shownIn });
      });
      return;
    }
    // A Goal under a Strategy joins its inference, whose description it keeps (#944).
    const described = menu.choices.find((choice) => choice.kind === id)?.described ?? [];
    add(menu.parent, id as ElementKind, menu.revision, menu.about, followAdded(), described);
  };

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  // The diagram's text follows DATUM's type tokens, so the user's text size.
  // A view that is still the fit made for the earlier sizes is made again:
  // the canvas, which says them, mounts only once the first file is drawn.
  const { setTextStyle } = doc;
  const onTextStyle = useCallback(
    (style: TextStyle) => {
      void setTextStyle(style).then((laidOut) => {
        if (laidOut) refitIfFitted();
      });
    },
    [setTextStyle, refitIfFitted],
  );

  const onDrop = (event: DragEvent) => {
    event.preventDefault();
    // A file dropped on the Linked files dialog is for its rows, never the case.
    if (linkedShown) return;
    const file = event.dataTransfer.files[0];
    if (file) guard(() => doc.openFile(file));
  };

  const copy: WorkspaceCopy = useMemo(
    () => ({
      hide: (name) => t('hide', { name }),
      show: (name) => t('show', { name }),
      resize: (name) => t('resize', { name }),
      splitterHint: t('splitterHint'),
      splitterValue: (rem) => t('splitterValue', { rem }),
      sideDock: t('sideDock'),
      sideDockInText: t('sideDockInText'),
    }),
    [t],
  );

  const empty = (key: MessageKey) => <p className="datum-meta af-dock-empty">{t(key)}</p>;

  // The Argument Navigator: the tree the diagram is laid out from. It and the
  // canvas share one selection, so the tree is the canvas's parallel structure.
  // Its rows say each node's errors and warnings, as the diagram marks them:
  // those the Problems panel's filters show, of the revision drawn (#1294).
  // While an edit's problems are on their way the rows keep the last
  // revision's, so a row's name changes once, not twice (gone and back);
  // another file's are never kept.
  const drawnRevision = diagram?.revision ?? null;
  const currentProblems = doc.problems && doc.problems.revision === drawnRevision ? doc.problems : null;
  const [keptProblems, setKeptProblems] = useState<{ opened: number; problems: NonNullable<typeof doc.problems> } | null>(null);
  if (currentProblems && (keptProblems?.problems !== currentProblems || keptProblems.opened !== opened)) {
    setKeptProblems({ opened, problems: currentProblems });
  }
  const countedProblems = currentProblems ?? (keptProblems?.opened === opened ? keptProblems.problems : null);
  const rowProblems = useMemo(() => {
    const counts = new Map<string, ProblemCount>();
    if (!countedProblems) return counts;
    for (const problem of countedProblems.problems) {
      if (problem.severity === 'info' || !shown(problem, problemFilters)) continue;
      for (const id of new Set(problem.elements.map((element) => element.id))) {
        const count = counts.get(id) ?? { errors: 0, warnings: 0 };
        if (problem.severity === 'error') count.errors += 1;
        else count.warnings += 1;
        counts.set(id, count);
      }
    }
    return counts;
  }, [countedProblems, problemFilters]);
  const argument = useMemo(() => outlineTree(outline, t, rowProblems), [outline, t, rowProblems]);
  // The canvas's items say what the Navigator's rows say (#1293).
  const nameOfRow = useCallback((row: OutlineRow) => rowName(row, t, rowProblems?.get(row.id)), [t, rowProblems]);
  const nameOfNode = useCallback((node: DiagramNode) => drawnName(node, t), [t]);
  // And a line, by its ends' kinds and identifiers (#1291).
  const ownRows = useMemo(() => new Map(outline.filter((row) => !row.reference).map((row) => [row.id, row])), [outline]);
  const nameOfLine = useCallback(
    (edge: DiagramEdge, row: OutlineRow | null) =>
      lineName(
        edge,
        (id): LineEnd | null => {
          const end = ownRows.get(id);
          return end ? { kind: end.kind, identifier: end.identifier } : null;
        },
        (relationship) => diagram?.diagram.edges.find((each) => each.relationship === relationship) ?? null,
        row?.lineDefeated ?? false,
        t,
      ),
    [ownRows, diagram, t],
  );
  const [expanded, setExpanded] = useState<Set<string>>(new Set());
  // A new file's tree starts open, as the C++ application's does. The same
  // file in another language, or at a new revision, keeps the branches the
  // user closed.
  const expandedFor = useRef<number | null>(null);
  // The branches of the tree shown before: a row that was a leaf and has
  // children now, such as a parent a node was just connected to, opens.
  const branchesBefore = useRef<Set<string>>(new Set());
  useEffect(() => {
    const before = branchesBefore.current;
    branchesBefore.current = new Set(argument.branches);
    if (opened === expandedFor.current) {
      const grown = argument.branches.filter((id) => !before.has(id));
      if (grown.length > 0) setExpanded((open) => new Set([...open, ...grown]));
      return;
    }
    expandedFor.current = opened;
    setExpanded(new Set(argument.branches));
  }, [opened, argument]);
  // A node selected on the canvas shows in the tree: its ancestors open.
  useEffect(() => {
    if (!selected) return;
    const closed = ancestors(argument.parents, selected);
    setExpanded((open) => (closed.every((id) => open.has(id)) ? open : new Set([...open, ...closed])));
  }, [selected, argument]);

  // The Case Explorer: the file, and its packages under it, the pattern
  // packages under Patterns (TP14).
  const explorerWords = useMemo(() => ({ patterns: t('casePatterns'), version: (version: string) => t('usePatternVersion', { version }) }), [t]);
  const explorer = useMemo(() => {
    const kind = (item: Package) => packageKind(item.kind, t, item.opens, item.holdsModules, item.confidence);
    const built = explorerTree(packages, kind, explorerWords);
    return fileName === null ? [] : [{ value: FILE_ROW, label: <span title={fileName}>{fileName}</span>, textValue: fileName, children: built.nodes }];
  }, [packages, fileName, t, explorerWords]);
  const explorerOpen = useMemo(() => new Set([FILE_ROW, ...explorerTree(packages, () => '', explorerWords).branches]), [packages, explorerWords]);
  const [explorerExpanded, setExplorerExpanded] = useState<Set<string>>(new Set());
  useEffect(() => setExplorerExpanded(explorerOpen), [explorerOpen]);
  const [explorerSelected, setExplorerSelected] = useState<string | null>(FILE_ROW);
  // The case's row chosen last, which keeps the selection while the whole
  // case's architecture view is shown; none after the file's row, or a file
  // opened, which shows it too (#1304).
  const chosenCase = useRef<string | null>(null);
  // The argument interface whose row is chosen (#1309): its module is
  // shown, its public elements in full and the rest faint, while that module
  // is shown and nothing on the canvas is selected.
  const [chosenInterface, setChosenInterface] = useState<string | null>(null);
  useEffect(() => {
    chosenCase.current = null;
    setChosenInterface(null);
    setExplorerSelected(FILE_ROW);
  }, [fileName]);
  const interfaceRow = packages.find((item) => item.id === chosenInterface && item.implements !== null) ?? null;
  const interfaceShown = interfaceRow !== null && interfaceRow.implements === shownPackage && !shownArchitecture;
  // Something selected on the canvas, or another diagram shown, ends it:
  // the canvas shows what the selection names.
  useEffect(() => {
    if (selected !== null) setChosenInterface(null);
  }, [selected]);
  useEffect(() => {
    setChosenInterface((chosen) => {
      const row = packages.find((item) => item.id === chosen);
      return row && row.implements === shownPackage && !shownArchitecture ? chosen : null;
    });
  }, [packages, shownPackage, shownArchitecture]);
  // Only what the module's view draws: an element a module of modules
  // promotes from one it holds is not drawn there, and with none drawn
  // nothing is drawn faint.
  const interfaceMarks = useMemo(() => {
    if (!interfaceShown || !interfaceRow || selected !== null || !diagram) return null;
    const drawn = new Set(diagram.diagram.nodes.map((node) => node.id));
    const marked = interfaceRow.publishes.filter((id) => drawn.has(id));
    return marked.length > 0 ? new Set(marked) : null;
  }, [interfaceShown, interfaceRow, selected, diagram]);
  // The diagram is of the whole case, or of one argument package (A5 of the
  // ACP plan): the Case Explorer's row for it is the selected one, whatever
  // showed it; an interface's row while its module is shown with it marked.
  // The whole case's architecture view is the file's row's, or the case's
  // row's when that was chosen; of several, the one chosen keeps it.
  const caseRow = packages.find((item) => item.id === chosenCase.current && item.kind === 'AssuranceCasePackage')?.id ?? null;
  // An interface's row chosen keeps the selection while its module is on
  // its way, as when it is shown.
  useEffect(
    () => setExplorerSelected(chosenInterface ?? shownPackage ?? (shownArchitecture ? (caseRow ?? FILE_ROW) : FILE_ROW)),
    [shownPackage, shownArchitecture, caseRow, chosenInterface],
  );
  /**
   * The file's row shows the modules, the whole case's architecture view, in
   * a case of more than one module, and else the whole case (#1304); an
   * argument package's or a contract module's row that diagram (R30); the
   * case's row the whole case's architecture view, and a module of modules'
   * with no argument its own (MX21 a, CA9); an argument interface's row its
   * module, its public elements marked (#1309); another row is only
   * selected.
   */
  const chooseExplorerRow = (row: string | null) => {
    setExplorerSelected(row);
    const item = packages.find((each) => each.id === row);
    // Another row than an interface's ends that one's marks, even where it shows the module shown.
    if (!item?.implements) setChosenInterface(null);
    if (row === FILE_ROW) {
      chosenCase.current = null;
      void (opensOnModules(packages) ? showArchitecture(null) : showPackage(null));
    } else if (item?.implements) {
      setSelected(null);
      setChosenInterface(item.id);
      void showPackage(item.implements);
    } else if (item?.opens) void showPackage(item.id);
    else if (item?.architecture) {
      if (item.kind === 'AssuranceCasePackage') chosenCase.current = item.id;
      void showArchitecture(item.id);
    }
  };
  // The Case Explorer's menu (W57 to W59, W93): a new module beside the row's
  // argument package, or the one shown; an argument package's row renamed
  // or removed, and the case's renamed. The row it opened on is not chosen: the diagram stays.
  const [explorerMenuRow, setExplorerMenuRow] = useState<string>(FILE_ROW);
  const explorerMenu = useContextMenu({
    onOpen: (request) => {
      const row = request.target.closest('[role="treeitem"]')?.getAttribute('data-value');
      setExplorerMenuRow(row ?? FILE_ROW);
      return true;
    },
  });
  // A contract module the view draws is renamed and removed as a module is (W73).
  // A pattern's copy and what it holds are read only (TP14): no module of the
  // case, so their rows offer what the file's row offers.
  const menuModule =
    packages.find(
      (item) => item.id === explorerMenuRow && !item.pattern && (item.kind === 'ArgumentPackage' || (item.kind === 'ArgumentPackageBinding' && item.opens)),
    ) ?? null;
  const menuContract = menuModule?.kind === 'ArgumentPackageBinding';
  /** The case's own row, whose name is the case's (W93). A pattern's is set in Pattern Properties (W77). */
  const menuCase =
    packages.find((item) => item.id === explorerMenuRow && item.theCase) ?? null;
  /** A pattern's copy itself (TP14), removed whole while no instance names it (W82). */
  const menuCopy = packages.find((item) => item.id === explorerMenuRow && item.pattern && item.kind === 'AssuranceCasePackage' && item.opens) ?? null;
  /** New Module… on the row adds inside it: a module of modules that takes one (MX21 a). */
  const menuInside = !menuContract && menuModule?.holdsModules === true && menuModule.insideRefusal === null;
  const menuRow = packages.find((item) => item.id === explorerMenuRow) ?? null;
  const [moduleAsk, setModuleAsk] = useState<ModuleAsk | null>(null);
  // Asked of the file that was open: another's package may have the same id,
  // and the revision is read as the answer is given.
  useEffect(() => setModuleAsk(null), [opened]);
  // File ▸ Second language… (#1322): the case's languages it opened on, and
  // the choice last made, said at its field with Undo until dismissed.
  const [secondAsk, setSecondAsk] = useState<EditLanguages | null>(null);
  const [secondChosen, setSecondChosen] = useState<{ language: string; at: number; before: EditLanguages } | null>(null);
  useEffect(() => {
    setSecondAsk(null);
    setSecondChosen(null);
  }, [opened]);
  // Said at the field of the node it was chosen at, until the next edit: once
  // a text is written in it, the file holds it and Undo could not take it back.
  useEffect(() => setSecondChosen(null), [selected, shownRevision]);
  // Chosen, the focus goes to the new language's field (#1322), after the
  // dialog has given it back to what opened it, which a menu's item has
  // handed on to the menu bar.
  useEffect(() => {
    if (!secondChosen) return;
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => secondField()?.focus());
    });
    return () => cancelAnimationFrame(frame);
  }, [secondChosen]);
  const startSecond = () => {
    if (editLanguages) setSecondAsk(editLanguages);
  };
  const secondDone = async (asked: string | null): Promise<SecondRefusal | null> => {
    // Not asked, nothing is chosen: the dialog stays, and may try again.
    if (!core || !secondAsk) throw new Error('second language: no case open');
    const before = secondAsk;
    const answer = await core.chooseSecondLanguage(asked);
    const refused = secondRefusal(answer);
    if (refused !== null || answer.result !== 'chosen') return refused;
    // The new language's field is drawn before the dialog closes, so the
    // focus goes straight to it rather than by what opened the dialog.
    flushSync(() => takeEditLanguages(answer.languages));
    setSecondAsk(null);
    // A language new to the case is said by the popup at its field, and the
    // status bar shows it, silent. English alone, the one it had, or one with
    // no field seen (nothing selected, the panel or its section closed, an
    // element read only) the status bar says: the menu alone would seem to
    // have done nothing (#1482).
    const second = answer.languages.second;
    const atField = second !== null && second !== before.second && secondField() !== null;
    setSecondChosen(atField ? { language: second, at: Date.now(), before } : null);
    doc.sayNews({ kind: 'secondLanguage', language: second, atField });
    return null;
  };
  const secondUndo = async () => {
    const chosen = secondChosen;
    setSecondChosen(null);
    if (!core || !chosen) return;
    const undo = secondUndoOf(chosen.before);
    const answer = undo === 'clear' ? await core.clearSecondLanguage() : await core.chooseSecondLanguage(undo.choose);
    if (answer.result !== 'chosen') return;
    flushSync(() => takeEditLanguages(answer.languages));
    doc.sayNews({ kind: 'secondLanguage', language: answer.languages.second, atField: false });
    // The field the popup gave the focus back to has gone with the choice:
    // it goes to the second language there was before, or the first's field.
    requestAnimationFrame(() => (secondField() ?? document.querySelector<HTMLElement>(`[data-testid="${FIRST_FIELD}"]`))?.focus());
  };
  // The repair of AF-LANG-001 (#1307): the case's texts with no language
  // tagged with the language the person chooses (#1195, W92), in the dialog
  // Edit ▸ Set language of untagged texts… had. Opened on the count asked as
  // it opens, which it shows; nothing is tagged until a language is chosen.
  const [untaggedAsk, setUntaggedAsk] = useState<UntaggedAsk | null>(null);
  // Whether a proposal is shown now, read after the count is awaited.
  const proposalShown = useRef(false);
  proposalShown.current = proposalOpen !== null;
  const startUntagged = async (): Promise<void> => {
    // Not while a proposal is shown, whose repair says so (#1195).
    if (!core || !editLanguages || proposalShown.current) return;
    const languages = editLanguages;
    const untagged = await core.untaggedTexts(null);
    // Nor when one was opened while the texts were counted.
    if (proposalShown.current) return;
    // Opened even on none left (a list older than the case): the dialog then says there is nothing to tag, never a button that does nothing.
    if (untagged) setUntaggedAsk({ languages, untagged });
  };
  const untaggedCount = useCallback(async (asked: string) => (core ? core.untaggedTexts(asked) : null), [core]);
  const untaggedDone = async (asked: string, revision: number, count: number): Promise<string | null> => {
    const code = await doc.tagUntagged(asked, revision, count, (before, next) => followEdit(before, next, null, null));
    if (code === null) {
      setUntaggedAsk(null);
      return null;
    }
    if (code === UNTAGGED_UNCHANGED) return t('untaggedUnchanged');
    return code ? refusalText(code, null, t) : t('editRefused', { reason: '' });
  };
  // Asked of the file that was open: another's texts are counted again.
  useEffect(() => setUntaggedAsk(null), [opened]);
  // Nor while a proposal is shown: one opened closes the dialog.
  useEffect(() => {
    if (proposalOpen !== null) setUntaggedAsk(null);
  }, [proposalOpen]);
  const chooseExplorerMenu = (id: string) => {
    if (id === ARCHITECTURE_VIEW) {
      if (menuRow?.architecture) void showArchitecture(menuRow.id);
      return;
    }
    // The whole case drawn on one canvas, on request (#1304): the file's
    // row shows the modules.
    if (id === WHOLE_CASE || id === CASE_MODULES) {
      chosenCase.current = null;
      void (id === WHOLE_CASE ? showPackage(null) : showArchitecture(null));
      return;
    }
    const shownModule = packages.find((item) => item.id === shownPackage && item.kind === 'ArgumentPackage' && !item.pattern)?.id ?? null;
    const beside = menuContract ? null : (menuModule?.id ?? null);
    const fresh = freshModuleName(t('newModuleName'), packages);
    // MX21 (a): New Module… on a module of modules' row adds one inside it;
    // New Module Inside… does so on an argument package that holds none.
    const inside = (into: Package) => setModuleAsk({ mode: 'add', beside: null, inside: { id: into.id, name: into.name?.trim() || null, language: into.nameLanguage }, name: fresh });
    // A file open read-only (GF-1): no module is added, renamed or removed.
    if (fileReadOnly !== null) return;
    if (id === NEW_MODULE && menuModule && menuInside) inside(menuModule);
    else if (id === NEW_MODULE) setModuleAsk({ mode: 'add', beside: beside ?? shownModule, name: fresh });
    else if (id === NEW_MODULE_INSIDE && menuModule && !menuContract && menuModule.insideRefusal === null) inside(menuModule);
    else if (id === NEW_CONTRACT_MODULE && contractReason === null) {
      // An answer that comes after another file was opened is of that one.
      const request = contractRequest.current;
      void contractParticipants().then((answer) => {
        if (answer && request === contractRequest.current)
          setContractAsk({ name: freshModuleName(t('newContractModuleName'), packages), modules: answer.modules });
      });
    }
    else if (id === RENAME_MODULE && menuModule)
      setModuleAsk({ mode: 'rename', id: menuModule.id, name: menuModule.name ?? '', contract: menuContract });
    else if (id === RENAME_CASE && menuCase) setModuleAsk({ mode: 'case', id: menuCase.id, name: menuCase.name ?? '', language: menuCase.nameLanguage });
    else if (id === REMOVE_MODULE && menuModule && menuModule.removalRefusal === null)
      void removeModuleWith(menuModule.id, menuModule.name?.trim() || menuModule.id, (before, next) => followEdit(before, next, null, null), menuContract);
    else if (id === REMOVE_PATTERN && menuCopy && menuCopy.removalRefusal === null) {
      const named = packageNamed(menuCopy);
      void removePatternWith(menuCopy.id, named.name, (before, next) => followEdit(before, next, null, null), named.language);
    }
  };
  // A new contract module being named and given its modules (W71).
  const [contractAsk, setContractAsk] = useState<ContractModuleAsk | null>(null);
  const contractRequest = useRef(0);
  useEffect(() => {
    contractRequest.current += 1;
    setContractAsk(null);
  }, [opened]);
  /** The contract module dialog's answer: the contract module made is shown; a refusal is said in the dialog. */
  const contractDone = async (name: string, chosen: string[]): Promise<string | null> => {
    const modules = chosenNames(contractAsk?.modules ?? [], chosen);
    const answer = await addContractModuleWith(name, chosen, modules, (before, next) => followEdit(before, next, null, null));
    if (answer.outcome === 'refused' && answer.code) return refusalText(answer.code, null, t);
    setContractAsk(null);
    if (answer.element) void showPackage(answer.element);
    return null;
  };
  /** The module dialog's answer: a new module is shown; a refusal is said on the field. */
  const moduleDone = async (ask: ModuleAsk, name: string, language: string): Promise<string | null> => {
    const shownAfter: EditShown = (before, next) => followEdit(before, next, null, null);
    const answer =
      ask.mode === 'rename'
        ? await renameModuleWith(ask.id, name, shownAfter, ask.contract ?? false)
        : ask.mode === 'case'
          ? await setCaseNameWith(ask.id, name, language, { written: nameWrittenIn(ask.language, language), retagged: name.trim() === ask.name }, shownAfter)
          : ask.inside
            ? await addModuleInsideWith(ask.inside.id, ask.inside.name ?? ask.inside.id, name, shownAfter)
            : await addModuleWith(ask.beside, name, shownAfter);
    if (answer.outcome === 'refused' && answer.code) return refusalText(answer.code, null, t);
    setModuleAsk(null);
    if (ask.mode === 'add' && answer.element) void showPackage(answer.element);
    return null;
  };
  // Element Properties with nothing selected (#1358): the module, contract
  // module or case whose diagram is open, the case in the whole case's
  // views; none in a pattern file, whose description is Pattern
  // Properties' (W77), nor for a pattern's copy or an interface, which
  // have none to set.
  const openRow = doc.pattern
    ? null
    : shownPackage !== null
      ? (packages.find((item) => item.id === shownPackage) ?? null)
      : (packages.find((item) => item.theCase && (caseRow === null || item.id === caseRow)) ?? null);
  const openShown: PackageShown | null =
    openRow && openRow.description
      ? {
          package: openRow,
          revision: history?.revision ?? null,
          readOnly: fileReadOnly !== null,
          onDescription: (text, language) => doc.setPackageDescription(openRow.id, text, language, followEdit),
          onRename: () =>
            setModuleAsk(
              openRow.theCase
                ? { mode: 'case', id: openRow.id, name: openRow.name ?? '', language: openRow.nameLanguage }
                : { mode: 'rename', id: openRow.id, name: openRow.name ?? '', contract: openRow.kind === 'ArgumentPackageBinding' },
            ),
        }
      : null;
  packageShownRef.current = openShown !== null;
  // An element asked for in another diagram than the one shown: that
  // diagram is shown, and the element selected there, its name or text
  // ready to type when asked.
  // `after`, when given, is done in place of selecting `id` once the package is shown.
  const wanted = useRef<{ id: string; package: string | null; field?: TypedField; after?: () => void } | null>(null);
  /** Answers whether the package is shown: false at once when it is shown already, as no new diagram will come. */
  const showIn = (id: string, pkg: string | null, field?: TypedField, after?: () => void): Promise<boolean> => {
    // The package is shown already: no new diagram will come. Its
    // architecture view draws none of its elements: its argument is shown.
    if (pkg === shownPackage && !shownArchitecture) {
      if (after) after();
      else selectAndShow(id);
      if (field) typeAfter.current = { id, field };
      return Promise.resolve(false);
    }
    wanted.current = { id, package: pkg, field, after };
    return showPackage(pkg).then((done) => {
      if (!done && wanted.current?.id === id) wanted.current = null;
      return done;
    });
  };
  showInRef.current = showIn;
  // A row of the contract table that shows its element in this package's
  // diagram goes with the table: the canvas takes the focus once uncovered.
  // So does an element of the overview (#1488).
  const rowLeft = useRef(false);
  useEffect(() => {
    if (!canvasCovered && rowLeft.current) focusCanvas();
    rowLeft.current = false;
  }, [canvasCovered]);
  // A link of Element Properties that shows a package goes with the panel's
  // re-render, which left the focus on the page (#877, WCAG 2.4.3): the
  // canvas takes it, where the element shown is selected. Once the package's
  // diagram is shown, not before, when keys would act on the one it
  // replaces; at once when it was shown already; not when it is not shown,
  // nor while the contract table covers the canvas. `showing` is started
  // first, so its own request to show does not take this one back.
  const focusWhenShown = (pkg: string | null, showing: Promise<boolean>) => {
    const asked = { package: pkg };
    const already = pkg === shownPackage && !shownArchitecture;
    focusOnShow.current = already ? null : asked;
    if (already && !canvasCovered) focusCanvas();
    // The overview leaves with this choice: the canvas takes the focus once uncovered.
    else if (already && !tableShown) rowLeft.current = true;
    void showing.then((done) => {
      if (!done && focusOnShow.current === asked) focusOnShow.current = null;
    });
  };
  useEffect(() => {
    const asked = focusOnShow.current;
    if (asked === null || shownPackage !== asked.package) return;
    focusOnShow.current = null;
    if (!canvasCovered) focusCanvas();
    // Only once the diagram asked for is the one shown.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [diagram]);
  /**
   * Enter on a row of the Evidence tab (EV10): the row's Solution, which
   * choosing the row selected, has its location ready to type in Element
   * Properties, which is shown if it was hidden.
   */
  const editLocation = (id: string) => {
    showPanel('elementProperties');
    // Shown in another diagram: its location once that diagram is shown.
    if (wanted.current?.id === id) {
      wanted.current.field = 'location';
      return;
    }
    // Its details are shown already: no new ones will come.
    if (details?.type === 'element' && details.element.id === id) {
      typeIntoSoon('location');
      return;
    }
    typeAfter.current = { id, field: 'location' };
  };
  /** A symbol of the architecture view: its module's argument view, or a module of modules' architecture view (CA13). */
  const openSymbol = (node: DiagramNode) => {
    if (node.opensModule === null) return;
    if (node.opensArchitecture) void showArchitecture(node.opensModule);
    else void showPackage(node.opensModule);
  };
  /** A node asked for: in the diagram shown, or else in the whole case, if it draws it. */
  const showNode = (id: string) => {
    const drawn = diagram ? boundsOf(diagram.diagram, id) !== null : false;
    // An ACP's Claim is shown by its ACP, not as a node: selected here.
    const acpClaim = diagram?.diagram.edges.some((edge) => edge.acps.some((acp) => acp.claim === id)) ?? false;
    if (drawn || (shownPackage === null && !shownArchitecture) || acpClaim) {
      selectAndShow(id);
      return;
    }
    void showIn(id, null);
  };
  // The latest, for what is answered after the render that asked.
  const showNodeLatest = useRef(showNode);
  showNodeLatest.current = showNode;
  /**
   * A citer chosen in "Shared with" (#1380): selected where it is drawn, and
   * the canvas takes the focus, which the panel's re-render would leave on
   * the page (WCAG 2.4.3), as a link that shows a package does.
   */
  const showCiter = (id: string) => {
    const drawn = diagram ? boundsOf(diagram.diagram, id) !== null : false;
    if (drawn || (shownPackage === null && !shownArchitecture)) {
      selectAndShow(id);
      // After the frame: a popover the citer was chosen in gives the focus back to its trigger as it closes.
      if (!tableShown) requestAnimationFrame(focusCanvas);
      return;
    }
    focusWhenShown(null, showIn(id, null));
  };
  /** An element chosen in the overview (#1488): shown in the diagram, which takes the focus. */
  const showFromOverview = (id: string) => {
    showOverview(false);
    setContractForm('diagram');
    const drawn = diagram ? boundsOf(diagram.diagram, id) !== null : false;
    if (drawn || (shownPackage === null && !shownArchitecture)) {
      rowLeft.current = true;
      selectAndShow(id);
    } else focusWhenShown(null, showIn(id, null));
  };
  const showModuleFromOverview = (id: string) => {
    showOverview(false);
    setContractForm('diagram');
    if (id === shownPackage && !shownArchitecture) rowLeft.current = true;
    else focusWhenShown(id, showPackage(id));
  };
  const showCiterLatest = useRef(showCiter);
  showCiterLatest.current = showCiter;
  useEffect(() => {
    const asked = wanted.current;
    if (asked === null || shownPackage !== asked.package) return;
    wanted.current = null;
    // The package asked for showed its architecture view, which draws none
    // of its elements: nothing is selected, then or later.
    if (shownArchitecture) return;
    if (asked.after) asked.after();
    else selectAndShow(asked.id);
    if (asked.field) typeAfter.current = { id: asked.id, field: asked.field };
    // Only once the diagram asked for is the one shown.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [diagram]);
  /**
   * After an ACP is added: a description's text is ready to type; a goal in
   * this module is selected where it is drawn, with its name ready to type,
   * as a node added is; a confidence argument's package is shown, with its
   * goal selected and its name ready to type.
   */
  const acpAdded = (kind: AcpKind): EditShown => (before, next, anchor, added) => {
    if (kind === 'localGoal') {
      challenged(before, next, anchor, added);
      return;
    }
    followEdit(before, next, anchor, null);
    if (!added) return;
    if (kind === 'description') {
      setSelected(added);
      typeAfter.current = { id: added, field: 'statement' };
      return;
    }
    void core?.element(added).then((made) => made?.package && showInRef.current(added, made.package, 'name'));
  };
  /** A click on an ACP: its confidence argument, in its package, or its description, in Element Properties. */
  const openAcp = (acp: Pick<AcpMark, 'claim' | 'package'>) => {
    if (acp.package) void showIn(acp.claim, acp.package);
    else if (diagram?.diagram.nodes.some((node) => node.id === acp.claim)) selectAndShow(acp.claim);
    else {
      // A description is shown in Element Properties; a goal the diagram
      // does not draw, in its own package.
      void core?.element(acp.claim).then((claim) => {
        if (!claim) return;
        if (claim.acpDescription) {
          setSelected(acp.claim);
          // Shown where it is read: turned on first if it is off.
          showPanelRef.current('elementProperties');
        } else showInRef.current(acp.claim, claim.package ?? null);
      });
    }
  };
  // The latest, for an ACP opened once the module it is in is shown.
  const openAcpLatest = useRef(openAcp);
  openAcpLatest.current = openAcp;

  // The View menu's panels: each on or off for the user. A panel that is on
  // is one of the workspace's views, in its dock whether or not its tab is
  // chosen; a panel that is off is not given to the workspace at all.
  const workspace = useRef<WorkspaceHandle>(null);
  // The pattern editor's panels only while a pattern file is open (TP19).
  const panelsListed = listedPanels(isPattern);
  const panelNames = panelsListed.map((id) => ({ id, name: t(PANEL_WORDS[id][0]) }));
  const panelsOn = panelsListed.filter((id) => panelOn(panelChoices, id));
  // The choices now, for a panel shown from a handler made before the last change.
  const panelChoicesNow = useRef(panelChoices);
  panelChoicesNow.current = panelChoices;
  // Panels turned on, shown once the workspace has them: in their dock, which
  // opens, with their tab chosen. Only the last: each of DATUM's showView
  // makes its layout change from the layout of this render, so a second
  // would undo the dock the first opened.
  const panelsToShow = useRef<PanelId[]>([]);
  const changePanels = (choices: PanelChoices, turnedOn: PanelId[]) => {
    panelsToShow.current = [...panelsToShow.current, ...turnedOn];
    panelChoicesNow.current = choices;
    // Kept only when the user changes it: a choice not made is not written.
    savePanels(choices);
    setPanelChoices(choices);
  };
  useEffect(() => {
    const shown = panelsToShow.current.at(-1);
    panelsToShow.current = [];
    if (shown) workspace.current?.showView(shown);
  }, [panelChoices]);
  /**
   * Shows a panel for something the user opened in it (a term, a finding, a
   * problem): turned on first if it is off, as View ▸ Panels would.
   */
  const showPanel = (id: PanelId) => {
    const choices = panelChoicesNow.current;
    if (panelOn(choices, id)) workspace.current?.showView(id);
    else changePanels({ ...choices, [id]: true }, [id]);
  };
  showPanelRef.current = showPanel;
  const setPanels = (checked: string[]) => {
    const { choices, turnedOn } = choosePanels(panelChoicesNow.current, checked, panelsListed);
    if (choices !== panelChoicesNow.current) changePanels(choices, turnedOn);
  };
  /**
   * A dock with only the panels that are on, named for them; none when none
   * is: DATUM's workspace leaves out a dock it is not given.
   */
  const dockOf = (dock: Omit<WorkspaceDock, 'name' | 'nameInText'>): WorkspaceDock | undefined => {
    const views = dock.views.filter((view) => !isPanel(view.id) || panelsOn.includes(view.id));
    if (views.length === 0) return undefined;
    // A view that is not a panel, if a dock ever holds one, by its own words.
    const words = (at: 0 | 1) =>
      views.map((view) => (isPanel(view.id) ? t(PANEL_WORDS[view.id][at]) : ((at === 1 ? view.nameInText : undefined) ?? (typeof view.label === 'string' ? view.label : ''))));
    // Each named where it is drawn, for the focus a dialog gives back (design/returnFocus.ts).
    const named = views.map((view) => ({
      ...view,
      content: (
        <div key={view.id} className="af-panel" {...{ [PANEL_OF]: view.id }}>
          {view.content}
        </div>
      ),
    }));
    return { ...dock, views: named, name: nameList(language, words(0)), nameInText: nameList(language, words(1)) };
  };
  // The dock's tab and rail carry the count (P7).
  // The tab counts what needs fixing, as the status bar does: errors and
  // warnings. Information, guideline candidates among it, is counted in the panel.
  const problemCount = doc.problems ? doc.problems.counts.errors + doc.problems.counts.warnings : 0;
  const problemsTitle = problemCount > 0 ? t('problemsCount', { count: problemCount }) : t('problems');
  // A term opened (L5, L6): shown in the Glossary tab, which opens if it is
  // hidden. From the canvas its node is selected too and the focus stays
  // there; from Element Properties the focus goes to the term.
  const openTerm = (term: string, from: { node?: string; focus: boolean }) => {
    if (from.node) setSelected(from.node);
    setGlossaryMode('terms');
    setGlossarySelected(term);
    setGlossaryReveal({ term, focus: from.focus });
    showPanel('glossary');
  };
  // The nodes the diagram draws with an error or a warning the panel's
  // filters show, each with its worst: the first in the list, which is in
  // order of severity (PL4). A kind turned off takes its marks away.
  const listed = doc.problems;
  const problemMarks = useMemo(() => {
    const marks = new Map<string, ProblemMarkSeverity>();
    if (!listed || !diagram || listed.revision !== diagram.revision) return marks;
    const drawn = new Set(diagram.diagram.nodes.map((node) => node.id));
    for (const problem of listed.problems) {
      if (problem.severity === 'info' || !shown(problem, problemFilters)) continue;
      for (const element of problem.elements) {
        if (drawn.has(element.id) && !marks.has(element.id)) marks.set(element.id, problem.severity);
      }
    }
    return marks;
  }, [listed, diagram, problemFilters]);
  /**
   * The errors and warnings the filters hide that would mark a node of the
   * diagram shown, of the revision the marks are of: how many, and whether
   * an error is among them.
   */
  const hiddenMarks = useMemo(() => {
    if (!listed || !diagram || listed.revision !== diagram.revision) return { count: 0, error: false };
    const drawn = new Set(diagram.diagram.nodes.map((node) => node.id));
    const hidden = listed.problems.filter(
      (problem) => problem.severity !== 'info' && !shown(problem, problemFilters) && problem.elements.some((element) => drawn.has(element.id)),
    );
    return { count: hidden.length, error: hidden.some((problem) => problem.severity === 'error') };
  }, [listed, diagram, problemFilters]);
  /** The errors and warnings the filters show that name `node`, in list order, each with its place in the list. */
  const problemsOf = (node: string) =>
    (listed?.problems ?? [])
      .map((problem, row) => ({ problem, row }))
      .filter(
        ({ problem }) => problem.severity !== 'info' && shown(problem, problemFilters) && problem.elements.some((element) => element.id === node),
      );
  const pointedProblems = problemPointed ? problemsOf(problemPointed.node) : [];
  // A mark clicked (PL5): its node's worst problem the filters show chosen
  // in the Problems panel, which opens.
  const clickProblemMark = (node: string) => {
    const worst = problemsOf(node)[0];
    if (!listed || !worst) return;
    setProblemPointed(null);
    setSelected(node);
    setProblemReveal({ revision: listed.revision, row: worst.row });
    showPanel('problems');
  };
  // A problem chosen (PL13): one about a term, a Resource or an Artifact
  // names nothing the diagram draws, so nothing is selected (a term's is
  // opened from the panel); any other is shown on the diagram (P7).
  const showProblem = (id: string, problem: Problem) => {
    if (!['AF-GLOS-001', 'AF-GLOS-002', 'AF-GSN-028', 'AF-REG-003', 'AF-REG-005'].includes(problem.code)) showNode(id);
  };
  const termKey = (pointed: TermPointed) => `${pointed.node}:${pointed.occurrence}`;
  const pointTerm = (pointed: TermPointed | null) => {
    if (pointed && termClicked.current === termKey(pointed)) return;
    termClicked.current = null;
    setTermPointed(pointed);
  };
  const clickTerm = (pointed: TermPointed) => {
    termClicked.current = termKey(pointed);
    setTermPointed(null);
    openTerm(pointed.term, { node: pointed.node, focus: false });
  };
  const pointedTerm = termPointed ? glossary?.packages.flatMap((entry) => entry.terms).find((each) => each.id === termPointed.term) : undefined;
  const selectedTerms = {
    terms: hasTerms(glossary) && details?.type === 'element' ? statementTerms(termUses, glossary, details.element.id) : null,
    onOpen: (term: string) => openTerm(term, { focus: true }),
    // The node stays selected, so the next term can be added; the Context
    // is brought into view.
    onAdd: (term: string): Promise<TextOutcome> =>
      details?.type === 'element'
        ? doc.addTermContext(details.element.id, term, details.revision, details.element.kind, (before, next, anchor, added) =>
            followEdit(before, next, anchor, added, true),
          )
        : Promise.resolve('refused'),
    onShowContext: (id: string) => selectAndShow(id),
  };

  // With no file there is no canvas to say what is drawn: nothing is.
  const noFile = diagram === null;
  useEffect(() => {
    if (noFile) report({ revision: null, drawn: { nodes: 0, edges: 0 }, diagram: null, viewport: null, selected: null, hovered: null });
  }, [noFile, state]);

  // The window's title names the file, marked while changes are not saved,
  // and says when it is a pattern (W64).
  const pattern = doc.pattern;
  useEffect(() => {
    document.title = fileName
      ? `${modified ? '● ' : ''}${fileName}${pattern ? ` – ${t('patternTitle')}` : ''} – Assurance Forge`
      : 'Assurance Forge';
  }, [fileName, modified, pattern, t]);

  // DATUM's Workspace owns the layout: which docks are open, their sizes, and
  // which stacked views are hidden. The page keeps it between visits.
  useEffect(() => saveLayout(layout), [layout]);

  // Changes that are not saved are asked about before anything loses them
  // (plan decision S8): `guard` runs `then` at once, or once the user has
  // saved or chosen not to.
  const modifiedNow = useRef(modified);
  modifiedNow.current = modified;
  const [unsaved, setUnsaved] = useState<(() => void) | null>(null);
  useEffect(() => {
    if (!modified) setUnsaved(null);
  }, [modified]);
  // Review findings and proposals are not saved with the case (FI11,
  // PP11): closing the file, opening another or quitting with any asks
  // first, before the question about changes not saved. A proposal started
  // and unchanged is not counted: closed, it is dropped.
  const findingsHeld = review?.findings.length ?? 0;
  const marksHeld = review?.marks.length ?? 0;
  const decisionsHeld = review?.decisions?.length ?? 0;
  const proposalsHeld =
    review?.proposals.filter((each) => !(each.id === review.open && each.status.status === 'open' && each.changes.length === 0)).length ?? 0;
  // Asked only while the review has changes not saved to a report (RR8):
  // one saved there, or holding nothing, loses nothing.
  const reviewModified = diagram !== null && (history?.reviewModified ?? false);
  // Whether File ▸ Save keeps the review here (the browser cannot for a new
  // case, or while it keeps nothing): asked again as the history moves.
  // Not known to keep it until the core says so: a private window may not.
  const [saveKeepsReview, setSaveKeepsReview] = useState(false);
  useEffect(() => {
    if (!reviewModified || !core?.handedOver) {
      setSaveKeepsReview(true);
      return;
    }
    let current = true;
    // Not said to keep it while the answer is pending, nor when none comes.
    setSaveKeepsReview(false);
    void core.handedOver
      .keeps()
      .then((keeps) => current && setSaveKeepsReview(keeps))
      .catch(() => current && setSaveKeepsReview(false));
    return () => {
      current = false;
    };
  }, [reviewModified, history, core]);
  const findingsNow = useRef(reviewModified);
  findingsNow.current = reviewModified;
  const [losing, setLosing] = useState<(() => void) | null>(null);
  useEffect(() => {
    if (!reviewModified) setLosing(null);
  }, [reviewModified]);
  /** Asks about the review and then the case, as `reviewModified` and `modified` say, before `then`. */
  const ask = useCallback((modified: boolean, reviewModified: boolean, then: () => void) => {
    const unsavedThen = () => {
      if (modified) setUnsaved(() => then);
      else then();
    };
    if (reviewModified) setLosing(() => unsavedThen);
    else unsavedThen();
  }, []);
  const guard = useCallback((then: () => void) => ask(modifiedNow.current, findingsNow.current, then), [ask]);
  // `guard`, once the edits on their way are answered: a text field left by
  // the click that asked has sent its text, and is asked about.
  const { settledHistory } = doc;
  const guardSettled = useCallback(
    (then: () => void) =>
      void settledHistory().then(
        (past) => (past ? ask(past.modified, past.reviewModified, then) : guard(then)),
        () => guard(then),
      ),
    [ask, guard, settledHistory],
  );
  const { save: saveWith } = doc;
  // SF8: the browser knows no folders, so a save rewrites no reference: once
  // each opening, before the first save, it names the files the case cites
  // by a path from its folder, which must stay where those name them, and
  // the user confirms. The desktop rewrites them on a save elsewhere.
  const [linkedSave, setLinkedSave] = useState<{ files: string[]; then: () => void } | null>(null);
  const linkedSaveAsked = useRef<number | null>(null);
  const linkedNow = useRef(linked);
  linkedNow.current = linked;
  const askingWeb = core !== null && core.saveAs === null;
  const linkedGate = useCallback(
    (then: () => void) => {
      const files = linkedNow.current.filter((file) => file.code !== 'AF-LINKED-004').map((file) => file.document);
      if (!askingWeb || files.length === 0 || linkedSaveAsked.current === opened) then();
      else setLinkedSave({ files, then });
    },
    [askingWeb, opened],
  );
  // A file open read-only (GF-1) is refused at once: the files it cites are
  // not named first, since nothing is saved (#1027). Before its history has
  // loaded, the core's says.
  const historyLoaded = history !== null;
  const gatedSave = useCallback(
    (as: boolean) => {
      const asked = () => linkedGate(() => void saveWith(as));
      if (fileReadOnly !== null) void saveWith(as);
      else if (historyLoaded) asked();
      else void settledHistory().then((past) => (past?.readOnly ? void saveWith(as) : asked()), asked);
    },
    [fileReadOnly, historyLoaded, linkedGate, saveWith, settledHistory],
  );
  const save = useCallback(() => gatedSave(false), [gatedSave]);
  const saveAs = useCallback(() => gatedSave(true), [gatedSave]);

  // File ▸ Import GSN Metamodel File… (GF-2, GM5): the review held on the
  // file read-only is asked about first, as an open asks, since the case
  // opens in its place. Nothing is decided: the dialog lists what refuses
  // the file, or its choices and away contexts as each is carried, and is
  // skipped when it has nothing to list. In the browser, the files the
  // file cites are named before the download, as before a first save (SF8).
  const [importAsk, setImportAsk] = useState<ImportAsk | null>(null);
  const importing = useRef(false);
  // The focus goes to the diagram, where the case imported or the element
  // shown now is (WCAG 2.4.3); closed otherwise, the dialog gives it back as
  // every one does (design/returnFocus.ts).
  const importFocusDiagram = useCallback(() => {
    // Moved here once the dialog, if one was needed, has closed and the case
    // is drawn, unless another dialog has it by then.
    requestAnimationFrame(() =>
      setTimeout(() => {
        if (!document.activeElement?.closest('[role="dialog"], [role="alertdialog"]')) document.querySelector<HTMLElement>('.af-canvas-host')?.focus();
      }, 0),
    );
  }, []);
  const { importGsnMetamodel: importWith } = doc;
  const runImport = useCallback(
    (source: string, listed: ImportAsk['listed']) =>
      linkedGate(() => {
        if (importing.current) return;
        importing.current = true;
        setImportAsk((ask) => (ask ? { ...ask, busy: true } : ask));
        importWith(source, importName(source))
          .then(
            (outcome) => {
              if (outcome === 'imported') {
                importFocusDiagram();
                setImportAsk(null);
              }
              else if (outcome === 'cancelled') setImportAsk((ask) => (ask ? { ...ask, busy: false } : ask));
              // What the file itself refuses (AF-IMPORT-001 to 008) refuses it
              // again at every press: Close alone is offered. What the place
              // chosen refuses (AF-IMPORT-009, 010, a save's code) can be
              // chosen otherwise: Import stays.
              else if (outcome.every((refusal) => /^AF-IMPORT-00[1-8]$/.test(refusal.code))) setImportAsk({ source, listed, refused: outcome, after: null, busy: false });
              else setImportAsk({ source, listed, refused: [], after: outcome, busy: false });
            },
            // The shell failed: the case written, if it was, did not open.
            () => setImportAsk({ source, listed, refused: [], after: [{ code: 'AF-SAVE-007', element: '', detail: null }], busy: false }),
          )
          .finally(() => {
            importing.current = false;
          });
      }),
    [importFocusDiagram, importWith, linkedGate],
  );
  const startImport = useCallback(() => {
    if (!core || fileName === null) return;
    const source = fileName;
    guard(() => {
      core.importQuestions().then(
        (asked) => {
          if (asked.result === 'refused') setImportAsk({ source, listed: [], refused: [{ code: asked.code, element: '', detail: null }], after: null, busy: false });
          else if (asked.refused.length === 0 && asked.listed.length === 0) runImport(source, []);
          else setImportAsk({ source, listed: asked.listed, refused: asked.refused, after: null, busy: false });
        },
        () => setImportAsk({ source, listed: [], refused: [{ code: 'AF-SAVE-007', element: '', detail: null }], after: null, busy: false }),
      );
    });
  }, [core, fileName, guard, runImport]);

  // The desktop window's close, which the shell holds for the page (P4): asked
  // from the history read after the calls on their way, so an edit queued or
  // running, or an agent's filing, is asked about and a quit is not sent ahead
  // of it; with nothing to lose, the window closes at once.
  useEffect(() => {
    const closing = core?.closeGuard;
    if (!closing) return;
    let stop: (() => void) | null = null;
    let wanted = true;
    void closing
      .listen(() => guardSettled(() => void closing.quit()))
      .then((unlisten) => {
        if (wanted) stop = unlisten;
        else unlisten();
      });
    return () => {
      wanted = false;
      stop?.();
    };
  }, [core, guardSettled]);
  // The browser asks itself, in words of its own, before the page goes.
  useEffect(() => {
    if ((!modified && !reviewModified) || core?.closeGuard) return;
    const onLeave = (event: BeforeUnloadEvent) => {
      event.preventDefault();
      event.returnValue = '';
    };
    window.addEventListener('beforeunload', onLeave);
    return () => window.removeEventListener('beforeunload', onLeave);
  }, [modified, reviewModified, core]);

  // File ▸ Save Review, Save Review As… and Open Review… (RR6, RR7). A
  // review with changes not saved is asked about before another replaces it.
  const { saveReview: saveReviewWith, openReview: openReviewWith, saveReviewMarkdown, saveFindings, saveClaimsEvidence } = doc;
  // The Claims and evidence tab (CA-4, #1330): what a row names is shown in
  // the module that draws its claim, never the whole case; a case with one
  // module shows it where it is shown.
  const cseShow = (id: string, claim: CseClaim) => {
    if (!cse?.modular) {
      showNode(id);
      return;
    }
    // Never the whole case (CA-4): a row with no module of its own shows its
    // evidence's, and with none, selects only what the diagram draws.
    const module = rowModule(claim);
    if (module !== null) void showIn(id, module);
    else if (diagram && (boundsOf(diagram.diagram, id) !== null || diagram.diagram.edges.some((edge) => edgeKey(edge) === id))) selectAndShow(id);
  };
  const cseActions: CseActions = {
    claim: (claim) => cseShow(claimTarget(claim), claim),
    piece: (claim, piece) => cseShow(edgeKey(piece.line), claim),
    justification: (claim, each) => cseShow(each.node.id, claim),
    // In a case with modules, the row's module first (CA-4), then the ACP in it.
    acp: (claim, acp) => {
      const module = cse?.modular ? acpModule(claim, acp) : null;
      if (module === null || (module === shownPackage && !shownArchitecture)) openAcp(acp);
      else void showIn(acp.claim, module, undefined, () => openAcpLatest.current(acp));
    },
  };
  // Export as CSV… (CA-5): the register as the tab shows it.
  const exportCse = (rows: readonly CseClaim[]) => void saveClaimsEvidence(cseCsv(rows, t));
  const [replacing, setReplacing] = useState<(() => void) | null>(null);
  const openReview = useCallback(() => {
    const go = () => {
      const dialog = core?.openReviewDialog;
      if (dialog) void openReviewWith(() => dialog(Date.now()), followEdit);
      else reviewInput.current?.click();
    };
    if (findingsNow.current) setReplacing(() => go);
    else go();
  }, [core, openReviewWith, followEdit]);
  const reviewInput = useRef<HTMLInputElement>(null);
  // Review ▸ Open Change File… (#1489): held, never written to the file, and
  // shown by the overview. It replaces only another change file.
  const { openChanges: openChangesWith, closeChanges } = doc;
  const changesInput = useRef<HTMLInputElement>(null);
  const showChanges = async (read: Parameters<typeof openChangesWith>[0]) => {
    if (!(await openChangesWith(read))) return;
    setChanges((held) => ({ of: opened, at: (held?.at ?? 0) + 1, shown: 'change', opened: new Set(), drafts: new Map() }));
    changeFocus.current = true;
    showOverview(true);
  };
  const openChanges = () => {
    const dialog = core?.openChangesDialog;
    if (dialog) void showChanges(() => dialog());
    else changesInput.current?.click();
  };
  // The report beside a case the desktop opens (RR9): offered once the
  // recovery question is answered, while the review holds nothing.
  const [beside, setBeside] = useState<string | null>(null);
  const besideAsked = useRef<number | null>(null);
  // One found and not opened, which the overview says (#1488): of the file it is beside.
  const [besideLeft, setBesideLeft] = useState<{ name: string; of: typeof opened } | null>(null);
  useEffect(() => {
    const look = core?.reviewBeside;
    if (!core || !look || diagram === null || doc.recovery !== null || besideAsked.current === opened || fileName === null) return;
    besideAsked.current = opened;
    const name = reviewName(fileName, 'json');
    void Promise.all([core.review(), look.exists()]).then(([now, exists]) => {
      const empty = now !== null && now.findings.length === 0 && now.marks.length === 0 && now.proposals.length === 0 && !now.decisions?.length;
      if (!exists || !empty || besideAsked.current !== opened) return;
      // Its answer returns focus to where it was as it opened: the diagram, not the page (#1060).
      if (document.activeElement === null || document.activeElement === document.body) focusCanvas();
      setBeside(name);
    });
  }, [core, diagram, doc.recovery, opened, fileName]);
  // Said no longer once a review is opened, by whichever way; still when one is refused.
  useEffect(() => {
    if (state.kind === 'reviewOpened') setBesideLeft(null);
  }, [state]);
  const openBeside = () => {
    setBeside(null);
    const look = core?.reviewBeside;
    if (!look) return;
    const go = () => void openReviewWith(() => look.open(Date.now()), followEdit);
    // A review restored meanwhile is asked about, as Open Review… asks.
    if (findingsNow.current) setReplacing(() => go);
    else go();
  };
  // Made at the moment it is asked for, from the review as shown.
  const exportReview = () => {
    if (!review || fileName === null) return;
    const order = outline.filter((row) => !row.reference).map((row) => row.id);
    const catalogue = guidelines && guidelines !== 'unavailable' ? guidelines : null;
    const text = reviewMarkdown({
      caseName: fileName,
      review,
      order,
      nodeText: (id) => {
        const row = outline.find((each) => each.id === id && !each.reference);
        return row ? saidBeside(row.identifier, row.name, row.statement) || null : null;
      },
      guidelineTitle: (id) => catalogue?.guidelines.find((each) => each.id === id)?.title ?? null,
      passName: (profile, pass) => passName(profile, pass),
      termName,
      identifierOf: (id) => outline.find((each) => each.id === id && !each.reference)?.identifier ?? id,
      time: (at) => new Date(at).toLocaleString(language, { timeZoneName: 'short' }),
      t,
    });
    void saveReviewMarkdown(text);
  };
  // Export Findings… (CR9 of the challenge round): what the Review tab lists, made as it is asked for.
  reviewActions.exportFindings =
    fileName === null
      ? undefined
      : (findings, shown, format) => {
          const catalogue = guidelines && guidelines !== 'unavailable' ? guidelines : null;
          const input = {
            caseName: fileName,
            findings,
            shown,
            // The element's statement, as the finding's detail gives it: not its name.
            nodeText: (id: string) => outline.find((each) => each.id === id && !each.reference)?.statement || null,
            guidelineTitle: (id: string) => catalogue?.guidelines.find((each) => each.id === id)?.title ?? null,
            identifierOf: (id: string) => outline.find((each) => each.id === id && !each.reference)?.identifier ?? null,
            time: (at: number) => new Date(at).toLocaleString(language, { timeZoneName: 'short' }),
            t,
          };
          void saveFindings(format === 'md' ? findingsMarkdown(input) : findingsCsv(input), format);
        };

  // File ▸ Export ▸ Diagram as SVG… (X1): the dialog, then the core's file
  // with the words it holds in the interface's language. The dialog opens
  // with what the core offers to split the diagram shown at (X2), so the
  // cuts kept are checked against it.
  const [exportingSvg, setExportingSvg] = useState<ExportSplitOffer | null>(null);
  const openExportSvg = () => {
    if (!core || fileName === null) return;
    const none: ExportSplitOffer = { stem: '', cuts: [] };
    void core.exportSplitOffer(fileName).then(
      (offer) => setExportingSvg(offer ?? none),
      () => setExportingSvg(none),
    );
  };
  const { exportSvg: exportSvgWith } = doc;
  // The split of the diagram shown (X2) is kept per user and case, in this
  // browser's storage, never in the file (DX8): the case by its file's name
  // and its assurance case package, the diagram by the package shown.
  const casePackage = packages.find((item) => item.level === 1 && item.kind === 'AssuranceCasePackage')?.id ?? null;
  const splitKey = fileName === null ? null : caseKey(fileName, casePackage);
  // The words an exported file holds, in the interface's language: the core sends none.
  const exportWords = () => exportWordsOf(t);
  const exportSvg = (scope: ExportScope, look: ExportTheme, split: KeptSplit) => {
    setExportingSvg(null);
    // An architecture view is not split (CA9): the argument view's split is kept.
    if (splitKey !== null && !shownArchitecture) saveSplit(splitKey, viewKey(diagram?.package ?? null), split);
    void exportSvgWith({
      scope,
      theme: look,
      words: exportWords(),
      split: scope === 'shown' ? splitRequest(split, (n) => t('exportSplitFragment', { n })) : null,
    });
  };

  // File ▸ Export ▸ Interactive Diagram… (X3): what readers can see, then
  // the page the core makes with the viewer, which is built apart and loaded
  // only now (vite.config.ts, `viewer()`). File ▸ Export ▸ Diagram for a
  // Website… (X5) asks the same, and makes the website kit with the viewer
  // as a module and the README in the interface's words.
  const [exportingPage, setExportingPage] = useState<'page' | 'kit' | null>(null);
  const { exportPage: exportPageWith } = doc;
  const exportPage = (reading: PageReading, kit: boolean) => {
    setExportingPage(null);
    // What readers can see is kept as chosen (X4), and asked of the core as the case allows.
    saveReading(reading);
    void exportPageWith({ words: exportWords(), reading: readingAsked(reading, argumentPackages), kit: kit ? { readme: kitReadme(language), unopened: kitUnopened(t) } : null }, async () => {
      const { script, style } = kit ? await import('virtual:af-viewer-kit') : await import('virtual:af-viewer');
      return { script, style };
    });
  };

  // The desktop's own open dialog, which knows the file's path; in the browser,
  // the file input.
  const { chooseFile: chooseWith, editsPending } = doc;
  const chooseFile = useCallback(() => guard(() => chooseWith(() => input.current?.click())), [chooseWith, guard]);
  const openRecent = (id: string) => guard(() => doc.openRecent(id));
  // Help ▸ Explore an example takes the place of the case open, so it asks first as they do (#1480).
  const openExample = () => guardSettled(doc.openExample);
  // File ▸ New Case and the welcome page's New case (W51): asked about
  // first as opening another file is, once the edits on their way are
  // answered. The file's and the packages' names
  // are the interface's words, in its language.
  const { newCase: newCaseWith } = doc;
  // A new case opens ready to type (#1449): once it is drawn, its one Goal
  // is selected and its statement takes the focus. Asked with the count of
  // files opened then: the next file opened is the new case, if it is the
  // one of that name; else (refused, or another opened first) nothing is done.
  const freshCase = useRef<{ opened: number; name: string } | null>(null);
  const newCase = useCallback(
    () =>
      guardSettled(() => {
        freshCase.current = { opened, name: t('newCaseFile') };
        newCaseWith(t('newCaseFile'), t('newCaseName'), t('newCaseArgument'));
      }),
    [guardSettled, newCaseWith, t, opened],
  );
  const [statementWanted, setStatementWanted] = useState<string | null>(null);
  useEffect(() => {
    const asked = freshCase.current;
    if (!asked || opened === asked.opened) return;
    freshCase.current = null;
    if (!diagram || fileName !== asked.name) return;
    const goals = diagram.diagram.nodes.filter((node) => node.kind === 'goal');
    if (diagram.diagram.nodes.length !== 1 || goals.length !== 1) return;
    setSelected(goals[0].id);
    setStatementWanted(goals[0].id);
    showPanelRef.current('elementProperties');
    // Only when a file opens: not at each change of the diagram.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [opened]);
  // The statement field, once Element Properties shows the Goal: tried at the next frames, as Enter's focus is.
  useEffect(() => {
    if (statementWanted === null) return;
    if (selected !== statementWanted) {
      setStatementWanted(null);
      return;
    }
    // Not before the details are the Goal's: a field of an element shown before would take it.
    if (details?.type !== 'element' || details.element.id !== statementWanted) return;
    let frames = 10;
    let frame = 0;
    const attempt = () => {
      const field = document.querySelector<HTMLElement>('[data-testid="element-properties"]:not([inert]) [data-testid="element-statement"]');
      if (field) {
        field.focus();
        setStatementWanted(null);
        return;
      }
      if (--frames > 0) frame = requestAnimationFrame(attempt);
      else setStatementWanted(null);
    };
    frame = requestAnimationFrame(attempt);
    return () => cancelAnimationFrame(frame);
  }, [statementWanted, selected, details]);
  // File ▸ New pattern… and the welcome page's New pattern (W64): its name,
  // identifier and version asked for first, then made as a new case is.
  const [patternAsk, setPatternAsk] = useState<PatternAsked | null>(null);
  // The case open is asked about before the dialog, so what is typed in it
  // is never lost to a cancelled question.
  const newPattern = useCallback(
    () =>
      guardSettled(() => {
        const name = t('newPatternName');
        setPatternAsk({ name, identifier: patternIdentifier(name), version: t('newPatternVersion') });
      }),
    [guardSettled, t],
  );
  const { newPattern: newPatternWith } = doc;
  const patternDone = useCallback(
    (asked: PatternAsked) => {
      setPatternAsk(null);
      newPatternWith(patternFileName(asked.name, t('newPatternFile')), asked.name, t('newCaseArgument'), asked.identifier, asked.version);
    },
    [newPatternWith, t],
  );
  const closeFile = () => guard(doc.closeFile);

  // Ctrl+O (⌘O on macOS) opens a file, as File ▸ Open… says.
  // What had focus when F10 took it to the menu bar (#1453), for Escape to give it back.
  const beforeMenuBar = useRef<Element | null>(null);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target instanceof Element ? event.target : null;
      // Ctrl+S and Ctrl+Shift+S (⌘S and ⇧⌘S), as File ▸ Save and Save As…
      // say: never the browser's own Save Page. Not under an open menu or
      // dialog; from a field, once the field has applied what it holds.
      const saving = saveShortcutOf(event);
      if (saving) {
        // A held key's repeats are kept from the browser too, and save once.
        event.preventDefault();
        if (event.repeat) return;
        if (target?.closest('[role="menu"], [role="dialog"], [role="alertdialog"]')) return;
        if (target instanceof HTMLElement && target.closest('input, textarea')) target.blur();
        if (diagram !== null) {
          if (saving === 'save') save();
          else saveAs();
        }
        return;
      }
      // Not when something else has the key: a component that handled it, an
      // open menu or dialog, or a field being typed in.
      // F10 takes the keyboard to the menu bar (#1453), from anywhere but a
      // dialog, as a desktop application's does; Shift+F10 stays the context menu's.
      if (event.key === 'F10' && !event.shiftKey && !event.ctrlKey && !event.altKey && !event.metaKey && !target?.closest('[role="dialog"], [role="alertdialog"]')) {
        const title = document.querySelector<HTMLElement>('.af-menubar .datum-menubar-item[tabindex="0"]');
        if (title) {
          event.preventDefault();
          if (!target?.closest('.af-menubar') && target !== document.body) beforeMenuBar.current = target;
          title.focus();
        }
        return;
      }
      // Escape on a menu bar's title goes back to where F10 came from.
      if (event.key === 'Escape' && target?.matches('.af-menubar .datum-menubar-item') && beforeMenuBar.current?.isConnected) {
        event.preventDefault();
        (beforeMenuBar.current as HTMLElement).focus();
        beforeMenuBar.current = null;
        return;
      }
      const busy = target?.closest('input, textarea, select, [contenteditable="true"], [role="menu"], [role="dialog"], [role="alertdialog"]');
      if (event.defaultPrevented || busy) return;
      // Ctrl+Z and Ctrl+Y (⌘Z and ⇧⌘Z), as Edit ▸ Undo and Redo say.
      const command = editShortcut(event);
      if (command) {
        event.preventDefault();
        if (event.repeat && editsPending()) return;
        if (command === 'undo' && history?.canUndo) undo();
        if (command === 'redo' && history?.canRedo) redo();
        return;
      }
      // Ctrl+N (⌘N), as File ▸ New Case says, where the window hands it to the page.
      if (core?.newCaseShortcut && isNewCaseShortcut(event)) {
        event.preventDefault();
        newCase();
        return;
      }
      if (!isOpenShortcut(event)) return;
      event.preventDefault();
      // As the File menu: nothing to open into until the core has started.
      if (core) chooseFile();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [chooseFile, newCase, core, history, undo, redo, editsPending, diagram, save, saveAs]);

  // The glossary's edits, each as every edit: the canvas keeps its view.
  const glossaryActions: GlossaryActions = {
    addTerm: (packageId, name, text, newGlossary) => doc.addTerm(packageId, t('glossary'), name, text, newGlossary, followEdit),
    setTermText: (id, field, text, language, onMade) => doc.setTermText(id, field, text, followEdit, language, onMade),
    setTermCategories: (id, categories) => doc.setTermCategories(id, categories, followEdit),
    removeTerm: (id, name, language) => doc.removeTerm(id, name, followEdit, language),
    addCategory: (packageId, name) => doc.addCategory(packageId, t('glossary'), name, followEdit),
    setCategoryName: (id, name, language, onMade) => doc.setCategoryName(id, name, followEdit, language, onMade),
    removeCategory: (id, name, language) => doc.removeCategory(id, name, followEdit, language),
    uses: doc.glossaryUses,
    showNode,
  };

  /** Add term's answer: the term made is shown in the Glossary tab, its definition ready to type in; why it was not, in words, or null. */
  const addTerm = async (packageId: string | null, name: string, text: string): Promise<string | null> => {
    const opening = termOpenings.current;
    // With no glossary in the file, one is made: said after (DG3).
    const answer = await glossaryActions.addTerm(packageId, name, text, !(glossary?.packages ?? []).some((held) => held.addable));
    if (answer.element) {
      if (opening !== termOpenings.current) return null;
      setAddingTerm(false);
      setGlossarySelected(answer.element);
      setTermMade(answer.element);
      showPanelRef.current('glossary');
      return null;
    }
    if (answer.outcome !== 'refused') return null;
    return answer.code ? refusalText(answer.code, null, t) : t('glossaryNotAdded');
  };
  // A pattern's parameters (T3), edits of its glossary as the Glossary's are.
  const parameterActions: ParameterActions = {
    declare: (token) => doc.declareParameter(token, '', t('glossary'), followEdit),
    define: (term, text, language) => doc.setTermText(term, 'definition', text, followEdit, language),
    remove: (term, token) => doc.removeParameter(term, token, followEdit),
    // A node by its identifier; an ACP's description (R17), which is no node, by its ACP's label.
    nodes: (ids) =>
      ids
        .map((id) => outline.find((row) => row.id === id)?.identifier ?? diagram?.diagram.edges.flatMap((edge) => edge.acps).find((acp) => acp.claim === id)?.label.text ?? id)
        .join(t('listSeparator')),
  };

  const statusUndo = undoable(state, history);
  const status = message(state, t, language);
  // An agent's news after the user's edit is shown before that edit's words,
  // whose Undo stays beside them (#1075); alone once the edit is not the last.
  // The live region says the news; the edit's words, said when it was made,
  // are the Undo's description.
  const besideNews =
    state.edit !== undefined && statusUndo !== null && !status.tone
      ? { news: statusShown({ ...status, text: status.text.replace(/[.。]$/, '') }), edit: statusShown(message(state.edit, t, language)) }
      : null;
  const statusEditId = useId();
  // The canvas's popup, while its edit is the last: at the node while it is
  // drawn, else where it was, while the package it was made in is shown.
  const canvasSaidAnchor = canvasSaid
    ? ((canvasSaid.node !== null ? drawnAt(canvasSaid.node) : null) ?? (canvasSaid.package === (diagram?.package ?? null) ? canvasSaid.at : null))
    : null;
  const canvasSaidShown = canvasSaid !== null && statusUndo === canvasSaid.made && canvasSaidAnchor !== null;
  // One voice per event (#990): a message a popup says is not said again by
  // the status line, from the frame both show it in.
  // Element Properties says it only while it still shows the element marked.
  const propertiesSays = propertiesSaid !== null && state.made === propertiesSaid.made && selectedElement?.id === propertiesSaid.id;
  // News beside an edit is the agent's, said by no popup.
  if ((canvasSaidShown || propertiesSays) && state.edit === undefined) saidAtControl.add(state);
  // A text refused is said at its field, which keeps it (#1300), when the
  // field took it as it came, while the element is still shown.
  if (state.kind === 'editRefused' && state.atField !== undefined && selectedElement?.id === state.atField) saidAtControl.add(state);
  // A Copy's result in Agents (MCP) is said beside the Copy, in the dialog
  // (#1133), as a withdrawal of Always is (#1280): the status line is quiet
  // about it while the dialog is open, and
  // holds it for assistive technology again once it is closed.
  const agentsSays = agentsShown && (state.kind === 'pairingCopied' || state.kind === 'setupCopied' || state.kind === 'agentAlwaysStopped');
  // The second language chosen, said by the popup at its field (#1482).
  if (state.kind === 'secondLanguage' && state.atField) saidAtControl.add(state);
  const statusQuiet = saidAtControl.has(state) || agentsSays;
  // Its text, hidden from assistive technology while quiet, still describes its Undo.
  const statusTextId = useId();
  const openingShown = useOpeningShown(doc.opening);
  // What a screen reader is told of an open: "Opening safety-case.sacm…"
  // once it is shown, and how it ended, once it has (P7).
  const [openAnnounced, setOpenAnnounced] = useState('');
  const announcing = useRef(false);
  const openingSaid = openingShown.progress && doc.opening ? openingLabel(doc.opening, t) : null;
  const opening = doc.opening !== null;
  useEffect(() => {
    if (openingSaid !== null) {
      announcing.current = true;
      setOpenAnnounced(openingSaid);
    } else if (!opening && announcing.current) {
      // How it ended is the status line's to say, a polite region itself.
      announcing.current = false;
      setOpenAnnounced('');
    }
  }, [openingSaid, opening]);
  const connected = connectedAgent(agents, now);
  // The add menu is named after what it adds to: "Goal G3", or "Add" on the empty canvas.
  const menuNode = addMenu?.parent ? diagram?.diagram.nodes.find((node) => node.id === addMenu.parent) : undefined;
  // Cite existing evidence… on a Solution of this case's menu (W101, #1380).
  const citeOffered = !!addMenu?.parent && !moving && !addMenu.reviewOnly && menuNode?.kind === 'solution' && menuNode.away === null;
  const menuOutline = addMenu?.parent ? outline.find((row) => row.id === addMenu.parent) : undefined;
  // What the node's menu opens, first and apart from the edits (#1038, CS5).
  const menuOpen = addMenu?.parent && !moving && menuNode ? openItems(menuNode, evidence?.rows.find((row) => row.id === addMenu.parent), hrefOf, t) : null;
  const addMenuLabel = addMenu?.line
    ? t('lineMenu')
    : menuNode && menuOutline
      ? `${kindName(menuNode.kind, t)} ${menuOutline.identifier}`
      : t('addMenu');
  const hasFile = diagram !== null;
  // A node's menu, grouped (#1450); the empty canvas's and a line's are not.
  const nodeGrouped = Boolean(addMenu?.parent) && !addMenu?.line && !moving;
  // Use pattern…: where a Goal can be added on the empty canvas, or anything under the Goal: a use builds there (W81).
  const usePatternShown =
    !!addMenu &&
    !addMenu.line &&
    !moving &&
    patternOffered() &&
    (addMenu.parent === null ? addItems(addMenu.choices, t).some((item) => item.kind === 'goal') : menuNode?.kind === 'goal' && addItems(addMenu.choices, t).length > 0);
  const instantiateShown = !!addMenu?.parent && !addMenu.line && !moving && patternOffered() && !!diagram && instantiateOffered(diagram.diagram, addMenu.parent);
  const addMoreOffered =
    !!addMenu &&
    (moreAddItems(addMenu.choices, t).length > 0 || awayItems(addMenu.away?.kinds ?? [], t).length > 0 || referenceOffered(addMenu.away) || usePatternShown || instantiateShown);
  // The menu bar's Element menu (#1453, MB2), opened or closed: it asks the
  // core for the selection's menu as its context menu does, with the
  // selection's place for what a choice opens beside it.
  const elementMenu = (open: boolean) => {
    elementOpenRef.current = open;
    setElementOpen(open);
    if (!open) {
      // Its own request alone: a context menu asked for meanwhile stays.
      if (elementRequest.current === menuRequest.current) {
        menuRequest.current += 1;
        setAddMenu(null);
      }
      elementRequest.current = null;
      return;
    }
    menuRequest.current += 1;
    setAddMenu(null);
    if (!diagram) {
      elementNothing(null);
      return;
    }
    const line = selected ? findEdge(diagram.diagram, selected) : null;
    const node = selected && diagram.diagram.nodes.some((item) => item.id === selected) ? selected : null;
    const box = selected ? drawnAt(selected) : null;
    const at = box ? { x: box.x, y: box.y + box.height + 4 } : { x: window.innerWidth / 2, y: window.innerHeight / 2 };
    // An ACP selected has no menu of its own.
    if (selected && !line && !node) {
      elementNothing(null);
      return;
    }
    if (line) {
      if (readOnlyView) elementNothing(null);
      else openLineMenu(line, at, 'keyboard');
      elementRequest.current = menuRequest.current;
      return;
    }
    // As the canvas: the read-only menu of a file open read only (GF-1) or a pattern's copy (TP14).
    if ((fileReadOnly !== null || shownCopy !== null) && !shownArchitecture) openReviewMenu(node, at, 'keyboard');
    // With the line that places its row, as the canvas gives it (#1291): the first row of a shared leaf's.
    else if (!readOnlyView) openAddMenu(node, at, 'keyboard', node ? rowLine(canvasRows(outline, diagram.diagram), node, null) : null);
    else elementNothing(null);
    elementRequest.current = menuRequest.current;
  };
  // A file closed or another opened while Element is open: it closes, so the
  // canvas's own menu opens again.
  if (elementOpen && !diagram) {
    elementOpenRef.current = false;
    setElementOpen(false);
    // Nor does an answer asked for it arrive, nor what it said stay.
    menuRequest.current += 1;
    elementRequest.current = null;
    setAddMenu(null);
  }
  // The core's answer replaces Checking…: focus, on it while the menu was
  // checking, goes to the first item rather than to the menu itself.
  useEffect(() => {
    if (!elementOpen || addMenu === null) return;
    requestAnimationFrame(() => {
      const list = document.querySelector<HTMLElement>('.datum-popover[data-kind="menu"] [role="menu"]');
      if (list && document.activeElement === list) list.querySelector<HTMLElement>('[role^="menuitem"]')?.focus();
    });
  }, [elementOpen, addMenu]);
  // A choice of Element: once the menu bar has put focus back on its title,
  // the canvas takes it where nothing else did (a dialog, a field), as after
  // a context menu, so its keys go on working (a move, a node added).
  const chooseElement = (id: string) => {
    chooseMenu(id);
    window.setTimeout(() => {
      const active = document.activeElement;
      if (active === null || active === document.body || active.closest('.af-menubar')) document.querySelector<HTMLElement>('.af-canvas-host')?.focus();
    }, 50);
  };
  // The selection's menu: on a right-click, Shift+F10 or the menu key, and
  // as the menu bar's Element menu (#1453, MB2). One list, two ways in.
  const selectionMenuItems = (
    <>
      {menuOpen?.items.map((item) => (
        <MenuItem key={`open-${item.href}`} id={`${OPEN_ADDRESS}${item.href}`} textValue={item.label} note={item.href} noteMono>
          {item.label}
        </MenuItem>
      ))}
      {menuOpen?.none && (
        <MenuItem id={OPEN_NONE} unavailable reason={menuOpen.none}>
          {menuOpen.noneLabel}
        </MenuItem>
      )}
      {/* With what it opens, what a Solution of this case cites from the file (W101, #1380); an away one's evidence is the cited one's. */}
      {citeOffered && <MenuItem id={CITE_EVIDENCE}>{t('citeEvidence')}</MenuItem>}
      {/* Apart from what follows; a read-only menu that asks nothing has nothing after. */}
      {((menuOpen && (menuOpen.items.length > 0 || menuOpen.none)) || citeOffered) && (!addMenu?.reviewOnly || addMenu.askable) && <MenuSeparator />}
      {/* A node's menu groups (#1450): the core kinds first, the rarer additions under Add ▸, the
          challenges under Challenge ▸. The empty canvas's and a line's menus stay as they were. */}
      {addMenu &&
        (nodeGrouped ? firstAddItems : addItems)(addMenu.choices, t)
          .filter((item) => !(addMenu.goalHidden && item.kind === 'goal'))
          .map((item) => <MenuItem key={item.kind} id={item.kind}>{item.label}</MenuItem>)}
      {/* #940: a Goal a declared line refuses, offered unavailable with why. */}
      {addMenu &&
        !moving &&
        heldAddItems(addMenu.choices, t).map((item) => (
          <MenuItem key={`held-${item.kind}`} id={`held-${item.kind}`} unavailable reason={item.reason}>
            {item.label}
          </MenuItem>
        ))}
      {nodeGrouped && addMenu && addMoreOffered && (
        <Submenu id={ADD_MORE} label={t('menuAdd')}>
          {moreAddItems(addMenu.choices, t).map((item) => (
            <MenuItem key={item.kind} id={item.kind}>
              {item.label}
            </MenuItem>
          ))}
          {awaySubItems(addMenu.away?.kinds ?? [], t).map((item) => (
            <MenuItem key={`${AWAY}${item.kind}`} id={`${AWAY}${item.kind}`}>
              {item.label}
            </MenuItem>
          ))}
          {referenceOffered(addMenu.away) && (
            <MenuItem key={MODULE_REFERENCE} id={MODULE_REFERENCE}>
              {t('moduleReferenceItem')}
            </MenuItem>
          )}
          {usePatternShown && (
            <MenuItem id={USE_PATTERN} unavailable={patternRefusal(addMenu.parent) !== null} reason={patternRefusal(addMenu.parent) ?? undefined}>
              {t('usePattern')}
            </MenuItem>
          )}
          {instantiateShown && <MenuItem id={INSTANTIATE}>{t('instantiate')}</MenuItem>}
        </Submenu>
      )}
      {!nodeGrouped &&
        (addMenu?.parent || addMenu?.awayParent) &&
        !moving &&
        awayItems(addMenu.away?.kinds ?? [], t).map((item) => (
          <MenuItem key={`${AWAY}${item.kind}`} id={`${AWAY}${item.kind}`}>
            {item.label}
          </MenuItem>
        ))}
      {!nodeGrouped && addMenu?.parent && !moving && referenceOffered(addMenu.away) && (
        <MenuItem key={MODULE_REFERENCE} id={MODULE_REFERENCE}>
          {t('addModuleReference')}
        </MenuItem>
      )}
      {/* Where a Goal can be added on the empty canvas, or anything under the Goal: a use builds there (W81). */}
      {!nodeGrouped && addMenu && usePatternShown && (
        <MenuItem id={USE_PATTERN} unavailable={patternRefusal(addMenu.parent) !== null} reason={patternRefusal(addMenu.parent) ?? undefined}>
          {t('usePattern')}
        </MenuItem>
      )}
      {!nodeGrouped && instantiateShown && <MenuItem id={INSTANTIATE}>{t('instantiate')}</MenuItem>}
      {/* The empty canvas leads to a module, beside Use pattern… (#1453, MB2). */}
      {addMenu && !addMenu.parent && !addMenu.line && addMenu.nothing === undefined && canvasModuleOffered && (
        <MenuItem id={NEW_MODULE} unavailable={fileReadOnly !== null} reason={editReadOnly ?? undefined}>
          {t('newModule')}
        </MenuItem>
      )}
      {addMenu?.parent &&
        !moving &&
        (nodeGrouped
          ? firstAddItems(addMenu.choices, t).length > 0 || addMoreOffered
          : addItems(addMenu.choices, t).length + awayItems(addMenu.away?.kinds ?? [], t).length + (referenceOffered(addMenu.away) ? 1 : 0) > 0) && <MenuSeparator />}
      {nodeGrouped && addMenu && (challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat) && (
        <Submenu id={CHALLENGE_MENU} label={t('menuChallenge')}>
          {challengeSubItems(addMenu.challenges ?? [], t).map((item) => (
            <MenuItem key={`${CHALLENGE}${item.kind}`} id={`${CHALLENGE}${item.kind}`}>
              {item.label}
            </MenuItem>
          ))}
          {addMenu.defeat && (
            <MenuItem
              id={DEFEAT}
              unavailable={addMenu.defeat.refusal !== null}
              reason={addMenu.defeat.refusal ? reasonPhrase(addMenu.defeat.refusal, addMenu.about, t) : undefined}
            >
              {t(addMenu.defeat.defeated ? 'clearDefeat' : 'markDefeated')}
            </MenuItem>
          )}
        </Submenu>
      )}
      {!nodeGrouped &&
        addMenu &&
        !moving &&
        challengeItems(addMenu.challenges ?? [], t).map((item) => (
          <MenuItem key={`${CHALLENGE}${item.kind}`} id={`${CHALLENGE}${item.kind}`}>
            {item.label}
          </MenuItem>
        ))}
      {/* Defeat follows a challenge (DF6): beside the challenges, and
          unavailable with its reason where it cannot be marked. */}
      {!nodeGrouped && addMenu && (addMenu.parent || addMenu.line) && !moving && addMenu.defeat && (
        <MenuItem
          id={DEFEAT}
          unavailable={addMenu.defeat.refusal !== null}
          reason={addMenu.defeat.refusal ? reasonPhrase(addMenu.defeat.refusal, addMenu.about, t) : undefined}
        >
          {t(addMenu.defeat.defeated ? 'clearDefeat' : 'markDefeated')}
        </MenuItem>
      )}
      {addMenu?.line && !moving && (challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat) && acpItems(addMenu.acps?.choices ?? [], t).length > 0 && (
        <MenuSeparator />
      )}
      {addMenu?.line &&
        !moving &&
        acpItems(addMenu.acps?.choices ?? [], t).map((item) => (
          <MenuItem key={`${ACP}${item.kind}`} id={`${ACP}${item.kind}`}>
            {item.label}
          </MenuItem>
        ))}
      {addMenu?.line && !moving && acpGoalItems(addMenu.acps?.goals ?? []).length > 0 && (
        <Submenu id={LINK_ACP} label={t('linkAcp')}>
          {acpGoalItems(addMenu.acps?.goals ?? []).map((goal) => (
            <MenuItem key={`${LINK_ACP}${goal.claim}`} id={`${LINK_ACP}${goal.claim}`}>
              {goal.label}
            </MenuItem>
          ))}
        </Submenu>
      )}
      {addMenu?.line && !moving && addMenu.multiplicity && (
        challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat || acpItems(addMenu.acps?.choices ?? [], t).length > 0 || acpGoalItems(addMenu.acps?.goals ?? []).length > 0
      ) && <MenuSeparator />}
      {addMenu?.line && !moving && addMenu.multiplicity && multiplicityItem(addMenu.multiplicity, t)}
      {addMenu?.line && !moving && (addMenu.acpsOn ?? []).length > 0 && (
        challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat || acpItems(addMenu.acps?.choices ?? [], t).length > 0 || addMenu.multiplicity
      ) && <MenuSeparator />}
      {addMenu?.line &&
        !moving &&
        (addMenu.acpsOn ?? []).flatMap((acp) => [
          <MenuItem key={`${REMOVE_ACP}${acp.claim}`} id={`${REMOVE_ACP}${acp.claim}`} danger>
            {t('removeAcp', { label: acp.label })}
          </MenuItem>,
          ...(acp.argument !== null
            ? [
                <MenuItem key={`${REMOVE_ACP_ARGUMENT}${acp.claim}`} id={`${REMOVE_ACP_ARGUMENT}${acp.claim}`} danger>
                  {t('removeAcpWithArgument', { label: acp.label, count: acp.argument })}
                </MenuItem>,
              ]
            : []),
        ])}
      {addMenu?.line &&
        !moving &&
        addMenu.removable &&
        (addMenu.acpsOn ?? []).length === 0 &&
        (challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat || acpItems(addMenu.acps?.choices ?? [], t).length > 0 || addMenu.multiplicity) && <MenuSeparator />}
      {addMenu?.line && !moving && addMenu.removable && (
        <MenuItem id={REMOVE_LINE} danger shortcut={t('removeKey')}>
          {t('removeLine')}
        </MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.acpNode && <MenuItem id={ACP_NODE}>{t('addAcp')}</MenuItem>}
      {addMenu?.parent && !moving && (challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat || addMenu.acpNode) && <MenuSeparator />}
      {addMenu?.parent && !moving && addMenu.undeveloped && (
        <MenuItem id={UNDEVELOPED}>{t(addMenu.undeveloped.marked ? 'clearUndeveloped' : 'markUndeveloped')}</MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.contract && (
        <MenuItem id={CONTRACT}>{t(addMenu.contract.marked ? 'clearSupportedByContract' : 'markSupportedByContract')}</MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.uninstantiated && (
        <MenuItem id={UNINSTANTIATED}>{t(addMenu.uninstantiated.marked ? 'clearUninstantiated' : 'markUninstantiated')}</MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.public && (
        <MenuItem
          id={PUBLIC}
          unavailable={addMenu.public.refusal !== null}
          reason={addMenu.public.refusal ? reasonPhrase(addMenu.public.refusal, addMenu.about, t, citerNames(addMenu.public.citedBy, t)) : undefined}
        >
          {t(addMenu.public.isPublic ? 'clearPublic' : 'makePublic')}
        </MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.choice && (
        <MenuItem
          id={ADD_CHOICE}
          unavailable={addMenu.choice.refusal !== null}
          reason={addMenu.choice.refusal ? reasonPhrase(addMenu.choice.refusal, addMenu.about, t) : undefined}
        >
          {t('addChoice')}
        </MenuItem>
      )}
      {/* The line that places the node's row, with its key (#1291); a root has none.
          It starts the group of the node's place under its parent, apart from
          the marks before it. */}
      {addMenu?.parent &&
        !moving &&
        Boolean(addMenu.rowLine) &&
        (addMenu.undeveloped || addMenu.contract || addMenu.uninstantiated || addMenu.public || addMenu.choice) && <MenuSeparator />}
      {addMenu?.parent && !moving && Boolean(addMenu.rowLine) && (
        <MenuItem id={SELECT_LINE} shortcut={selectLineShortcut()}>
          {t('selectLine')}
        </MenuItem>
      )}
      {/* A choice is not moved, connected or reviewed: it is the
          reasoning of the lines below its Goal (AF-EDIT-114). */}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && addMenu.about !== 'choice' && <MenuItem id={MOVE}>{t('move')}</MenuItem>}
      {/* W105 (#1359): into another module, in a case of several; why not, where it cannot be. */}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && addMenu.moduleMove && (
        <MenuItem
          id={MOVE_TO_MODULE}
          unavailable={moveMenuReason(addMenu.moduleMove, addMenu.about, t, reasonPhrase) !== null}
          reason={moveMenuReason(addMenu.moduleMove, addMenu.about, t, reasonPhrase) ?? undefined}
          data-testid="move-to-module-item"
        >
          {t('moveToModule')}
        </MenuItem>
      )}
      {/* Offered only where W47 may allow it: not on a Strategy, a
          node of no known kind or a challenger; under none, its first
          parent (#1324). */}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && addMenu.about !== 'choice' && connectable(addMenu.parent) && (
        <MenuItem id={CONNECT}>{t(connectable(addMenu.parent) === 'first' ? 'connectParent' : 'connect')}</MenuItem>
      )}
      {/* From the parent's side (W96; #1324): a Goal or a Strategy of this case. */}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && childConnectable(addMenu.parent) && <MenuItem id={CONNECT_CHILD}>{t('connectChild')}</MenuItem>}
      {/* Offered while an agent can be reached (DL16), as the MCP menu is. */}
      {addMenu?.parent && !moving && (!addMenu.reviewOnly || addMenu.askable) && agentsReach && !proposalOpen && menuNode?.kind !== 'neutral' && menuNode?.kind !== 'choice' && (
        <MenuItem id={ASK_REVIEW} icon={<AgentIcon aria-hidden="true" />} textValue={t('askReview')}>
          {t('askReview')}
        </MenuItem>
      )}
      {/* Ask an agent to challenge…, where Ask an agent to review… is (CR3), on a
          node whose profile has SU.1: a claim, strategy, evidence, assumption,
          justification or context of this case, never a counter goal (CR6, #1024). */}
      {addMenu?.parent && !moving && (!addMenu.reviewOnly || addMenu.askable) && agentsReach && !proposalOpen && menuNode && challengeable(menuNode, diagram?.diagram.edges ?? [], guidelines && guidelines !== 'unavailable' ? guidelines.profiles : null) && (
        <MenuItem id={ASK_CHALLENGE} icon={<AgentIcon aria-hidden="true" />} textValue={t('askChallenge')}>
          {t('askChallenge')}
        </MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.about === 'choice' && addMenu.choiceRemoval && (
        <MenuItem
          id={REMOVE_CHOICE}
          danger
          unavailable={addMenu.choiceRemoval.refusal !== null}
          reason={addMenu.choiceRemoval.refusal ? reasonPhrase(addMenu.choiceRemoval.refusal, 'choice', t) : undefined}
        >
          {t('removeChoice')}
        </MenuItem>
      )}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && addMenu.about !== 'choice' && (
        <MenuItem id={REMOVE} danger shortcut={t('removeKey')}>
          {t('remove')}
        </MenuItem>
      )}
      {addMenu &&
        moving &&
        (addMenu.line
          ? moveMarks?.lines?.has(edgeKey(addMenu.line))
          : addMenu.parent
            ? moveMarks?.allowed.has(addMenu.parent)
            : moving.targets.canvas === null) && (
        <MenuItem id={MOVE_HERE}>
          {t(moving.connect === 'child' ? 'connectChildHere' : moving.connect ? 'connectHere' : addMenu.parent || addMenu.line ? 'moveHere' : 'moveToTop', { identifier: moving.identifier })}
        </MenuItem>
      )}
      {addMenu && moving && <MenuItem id={MOVE_CANCEL}>{t(moving.connect ? 'connectCancel' : 'moveCancel')}</MenuItem>}
      {/* The Element menu for a selection that offers nothing, saying why. */}
      {addMenu?.nothing !== undefined && (
        <MenuItem id={ELEMENT_NOTHING} unavailable reason={addMenu.nothing ?? undefined}>
          {t('elementNothing')}
        </MenuItem>
      )}
    </>
  );
  // The welcome page shows while nothing is open, once the shell has said
  // whether it was started with a file and no file is being read.
  const welcome = !hasFile && !reading && doc.opening === null && (core !== null ? asked : state.kind === 'failed');
  // Focus as a case opens (#1060). Opened from the welcome page, which goes
  // as the case opens, or by a control that went with it, focus is left on
  // the page; so it is when the application starts with a file. A question
  // opened with the case would return it there once answered. So, when focus
  // is on the page, it goes to the diagram if the case replaced the welcome
  // page, if the control that had focus as the open began is gone, or if a
  // question opens with the case; and the case's questions open after that,
  // so each returns focus to the diagram. The report beside the case (RR9),
  // asked about later, does the same as its question opens. An open from a
  // control still there (File ▸ Open…, Ctrl+O on the canvas) leaves focus
  // be, as does a start with no question.
  const focusAtStart = useRef<Element | null>(null);
  useLayoutEffect(() => {
    if (reading) focusAtStart.current = document.activeElement;
  }, [reading]);
  // Whether the welcome page has shown since the last case opened: a click
  // there leaves no focus to go by in WebKit, which does not focus a button
  // clicked, nor does a file dropped on it.
  const fromWelcome = useRef(false);
  useEffect(() => {
    if (welcome) fromWelcome.current = true;
  }, [welcome]);
  const asksOnOpen = doc.recovery !== null || doc.reportWaiting;
  const settledFor = useRef<number | null>(null);
  const [focusedFor, setFocusedFor] = useState<number | null>(null);
  useLayoutEffect(() => {
    if (!caseOpen || settledFor.current === opened) return;
    settledFor.current = opened;
    const at = document.activeElement;
    const started = focusAtStart.current;
    focusAtStart.current = null;
    const gone = started !== null && started !== document.body && !started.isConnected;
    if ((at === null || at === document.body) && (fromWelcome.current || gone || asksOnOpen)) focusCanvas();
    fromWelcome.current = false;
    setFocusedFor(opened);
  }, [caseOpen, opened, asksOnOpen]);
  const questionsMayOpen = caseOpen && focusedFor === opened;
  // The browser's report kept from the case's Save (SG5) is asked about
  // after the recovery copy's question, once the case's focus has settled;
  // with focus on the page as it opens, focus goes to the diagram first, so
  // its answer returns there (#1060), as the report beside the case does.
  // Answered just before, the recovery copy's question is still going: this
  // one waits until it has gone, frame by frame, or it would open with focus
  // on the page, behind that question, and return it there (#1071).
  const reportAsks = questionsMayOpen && doc.reportWaiting && doc.recovery === null;
  const [reportAskedFor, setReportAskedFor] = useState<number | null>(null);
  useLayoutEffect(() => {
    if (!reportAsks || reportAskedFor === opened) return;
    let frame = 0;
    const ask = () => {
      if (document.querySelector('.af-recovery-question') !== null) {
        frame = requestAnimationFrame(ask);
        return;
      }
      if (document.activeElement === null || document.activeElement === document.body) focusCanvas();
      setReportAskedFor(opened);
    };
    ask();
    return () => cancelAnimationFrame(frame);
  }, [reportAsks, reportAskedFor, opened]);
  // An open on its way (RS9): in the middle of the canvas while nothing is
  // shown, else in the status bar; its Cancel wherever it is (RS8).
  const openingInCentre = openingShown.progress && !hasFile;
  const facesShown = useFacesShown(japaneseProgress);
  // An open says it waits for the faces only while its diagram does.
  const diagramWaitsForFaces = useFacesWaiting(facesWait);
  const openWaitsForFaces = facesShown.shown && diagramWaitsForFaces;
  return (
    <DatumRoot app className="af-app" lang={language} theme={theme === 'system' ? undefined : theme}>
      <MenuBar
        t={t}
        canOpen={core !== null}
        starting={state.kind === 'starting'}
        onOpen={chooseFile}
        onNewCase={newCase}
        onNewPattern={newPattern}
        newCaseShortcut={core?.newCaseShortcut ?? false}
        recent={recent}
        onRecent={openRecent}
        importGsn={{ reason: hasFile && fileReadOnly !== null ? null : t('AF-IMPORT-007'), onAction: startImport }}
        canClose={hasFile}
        onClose={closeFile}
        onSave={save}
        onSaveAs={core?.saveAs ? saveAs : null}
        saveReason={fileReadOnly !== null ? t('AF-SAVE-013') : null}
        onSaveReview={() => void saveReviewWith(false)}
        onSaveReviewAs={core?.saveReviewAs ? () => void saveReviewWith(true) : null}
        onOpenReview={openReview}
        changes={{ reason: !hasFile ? t('changesNoFile') : hasOverview ? null : t('changesNotHere'), onOpen: openChanges }}
        onLinkedFiles={hasFile && linked.length > 0 ? () => setLinkedShown(true) : null}
        onExportReview={review ? exportReview : null}
        onExportSvg={openExportSvg}
        onExportPage={() => setExportingPage('page')}
        onExportKit={() => setExportingPage('kit')}
        exportReason={proposalOpen !== null ? t('exportSvgProposalOpen') : null}
        history={hasFile ? history : null}
        onUndo={undo}
        onRedo={redo}
        onReviewerName={() => setNaming(true)}
        onExample={openExample}
        onAbout={() => setAboutShown(true)}
        secondLanguage={hasFile && editLanguages ? { has: editLanguages.second !== null, reason: editReadOnly ?? null, onAction: startSecond } : null}
        panels={hasFile ? { all: panelNames, on: panelsOn, onChange: setPanels } : null}
        theme={theme}
        onThemeChange={setTheme}
        language={language}
        onLanguageChange={setLanguage}
        onAgents={core?.agents ? showAgents : null}
        // The web application is in beta: stamped so, with where to report a problem.
        beta={inDesktop() ? null : { report: productOpener.link(REPORT_PROBLEM) }}
        agentsButton={
          // Always in view (#1464), while the shell is starting too: in place of
          // the status bar's item, which showed only an agent at work.
          core === null || core.agents
            ? (() => {
                const state = agentsButtonState(agents, now, agentsHandOverFailed);
                const values = state.key === 'agentsStatus' && connected !== null ? { client: clientName(connected, t) } : state.values;
                return { label: t(state.key, values), tone: state.tone, unavailable: state.starting ? t('starting') : null, onClick: showAgents };
              })()
            : null
        }
        development={development}
        onDevelopmentChange={setDevelopment}
        sharedOnce={sharedOnce}
        onSharedOnceChange={setSharedOnce}
        overview={hasOverview ? { shown: overviewShown, onChange: showOverview } : null}
        element={
          hasFile
            ? {
                items: elementOpen ? selectionMenuItems : null,
                // Asked of the core while open: unavailable, checking, until it answers.
                checking: elementOpen && addMenu === null,
                unavailable: readOnlyView && !(fileReadOnly !== null || shownCopy !== null) ? t('elementReadOnly') : null,
                onOpenChange: elementMenu,
                onAction: chooseElement,
              }
            : null
        }
        review={
          hasFile
            ? (() => {
                // The element selected, as Element's menu has it (#1453, MB3).
                const node = selected ? diagram?.diagram.nodes.find((item) => item.id === selected) : undefined;
                // A read-only file asks an agent too, but not a pattern's copy (TP14) nor the
                // architecture view (CA13), as their context menus do not.
                const askableHere = !shownArchitecture && (!readOnlyView || (fileReadOnly !== null && shownCopy === null));
                const askReason = !node
                  ? t('reviewSelectElement')
                  : node.kind === 'neutral' || node.kind === 'choice'
                    ? t('reviewOnlyArgument')
                    : proposalOpen
                      ? t('previewingReason')
                      : !askableHere
                        ? (editReadOnly ?? t('patternReadOnly'))
                        : null;
                const challengeReason =
                  askReason ?? (challengeable(node!, diagram?.diagram.edges ?? [], guidelines && guidelines !== 'unavailable' ? guidelines.profiles : null) ? null : t('reviewNotChallengeable'));
                // Filed where Element Properties files, and once its details are of the selection.
                const fileReason = !node
                  ? t('reviewSelectElement')
                  : !askableHere
                    ? (editReadOnly ?? t('patternReadOnly'))
                    : proposalOpen
                      ? t('previewingReason')
                      : !selectedElement || detailsBehind
                        ? t('checking')
                        : !selectedElement.sccg?.profile
                          ? t('reviewNoProfile')
                          : null;
                return {
                  askReview: agentsReach ? { reason: askReason, onAction: () => node && startAskReview(node.id) } : null,
                  askChallenge: agentsReach ? { reason: challengeReason, onAction: () => node && startAskReview(node.id, 'challenge') } : null,
                  newFinding: { reason: fileReason, onAction: () => startFiling([], '') },
                };
              })()
            : null
        }
      />
      <input
        ref={patternInput}
        type="file"
        accept=".sacm,.xmi,.xml"
        hidden
        data-testid="use-pattern-file"
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = '';
          if (!file) return;
          void readCapped(file, PATTERN_BYTES_MAX).then((read) => {
            // Not UTF-8 is not a pattern file, and is not read in part; nor
            // is a file over a pattern's cap read at all (SD14, #910), as
            // the desktop reads it: the core refuses the empty text
            // (AF-EDIT-094).
            let text = '';
            try {
              text = read.kind === 'bytes' ? new TextDecoder('utf-8', { fatal: true }).decode(read.bytes) : '';
            } catch {
              text = '';
            }
            void readPattern(file.name, text);
          }, () => patternUnreadable(file.name));
        }}
      />
      <input
        ref={reviewInput}
        type="file"
        accept=".json"
        hidden
        data-testid="open-review-file"
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = '';
          if (!file) return;
          // A report over its cap is refused by its size, unread, as the
          // core refuses it (AF-REPORT-012; SD14, #910); one that cannot be
          // read is refused as a shell's read is (AF-REPORT-011).
          void openReviewWith(
            (on) =>
              readCapped(file, REPORT_BYTES_MAX).then((read) =>
                read.kind === 'bytes' ? on.openReviewBytes(read.bytes, Date.now()) : reportTooLarge(read.size),
              ),
            followEdit,
          );
        }}
      />
      <input
        ref={changesInput}
        type="file"
        accept=".json"
        hidden
        data-testid="open-changes-file"
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = '';
          if (!file) return;
          // One over its cap is refused by its size, unread (SD14).
          void showChanges((on) => readCapped(file, CHANGES_BYTES_MAX).then((read) => (read.kind === 'bytes' ? on.openChangesBytes(read.bytes) : changesTooLarge())));
        }}
      />
      <input
        ref={input}
        type="file"
        accept=".sacm,.xmi,.xml"
        hidden
        data-testid="open-file"
        onChange={(event) => {
          doc.openFile(event.target.files?.[0]);
          event.target.value = '';
        }}
      />
      {/* The window's main landmark, between the menu bar's banner and the
          status bar: the welcome page or the case, its docks and their
          handles, so nothing is outside a landmark (#1068). */}
      <main className="af-workspace" aria-labelledby={welcome ? 'af-welcome-title' : undefined} onDragOver={(event) => event.preventDefault()} onDrop={onDrop}>
        {openingInCentre && doc.opening && (
          <div className="af-opening-centre">
            <OpeningProgress opening={doc.opening} inline={false} cancel={openingShown.cancel} t={t} onCancel={doc.cancelOpen} fonts={openWaitsForFaces} />
          </div>
        )}
        {welcome && (
          <Welcome
            t={t}
            language={language}
            ready={core !== null}
            onOpen={chooseFile}
            onNewCase={newCase}
            onNewPattern={newPattern}
            newCaseShortcut={core?.newCaseShortcut ?? false}
            onExample={doc.openExample}
            onAgents={core?.agents ? showAgents : null}
            recent={recent}
            recentRead={doc.recentRead}
            onRecent={doc.openRecent}
            onClearRecent={doc.clearRecent}
            keepsCopies={core?.recent.keepsCopies ?? false}
          />
        )}
        {hasFile && (
          <Workspace
            ref={workspace}
            centreLabel={t('diagram')}
            onCentreSize={onCentreSize}
            onMeasure={setMeasure}
            layout={shownLayout(layout, measure?.tier ?? null)}
            onLayoutChange={(next) => setLayout((kept) => keptLayout(next, kept))}
            copy={copy}
            centreHeader={
              // Beside the zoom controls, not over the diagram: a prompt on
              // the canvas would cover the places to choose from.
              <div className="af-centre-header">
                {hasOverview && (
                  <SegmentedControl<'overview' | 'diagram'>
                    legend={t('overviewView')}
                    name="centre-view"
                    options={[
                      { value: 'overview', label: t('overview') },
                      { value: 'diagram', label: t('diagram') },
                    ]}
                    value={overviewShown ? 'overview' : 'diagram'}
                    onChange={(view) => showOverview(view === 'overview')}
                  />
                )}
                {!canvasCovered && <ZoomBar
                    t={t}
                    scale={viewport?.scale ?? null}
                    onZoomBy={zoomBy}
                    onFit={fitAll}
                    step={ZOOM_STEP}
                    legend={{
                      shown: legendShown,
                      // Shown: removed, as View ▸ Panels removes it; else added and shown.
                      onToggle: () => (legendShown ? changePanels({ ...panelChoicesNow.current, legend: false }, []) : showPanel('legend')),
                    }}
                  />}
                {shownContract && !shownArchitecture && !overviewShown && (
                  <span className="af-contract-form" data-testid="contract-form">
                    <SegmentedControl<'diagram' | 'table'>
                      legend={t('contractForm')}
                      name="contract-form"
                      options={[
                        { value: 'diagram', label: t('contractFormDiagram') },
                        { value: 'table', label: t('contractFormTable') },
                      ]}
                      value={contractForm}
                      onChange={setContractForm}
                    />
                    <HelpTip label={t('contractTableAbout')} text={t('contractTableTip')} data-testid="contract-form-tip" />
                  </span>
                )}
                {proposalOpen && (
                  <ProposalBanner
                    id={proposalOpen}
                    client={(() => {
                      const client = review?.proposals.find((each) => each.id === proposalOpen)?.client ?? null;
                      return client === null ? null : clientName(client, t);
                    })()}
                    why={review?.proposals.find((each) => each.id === proposalOpen)?.why ?? null}
                    proposing={proposingShown}
                    marked={
                      proposingShown
                        ? [...proposingShown.added, ...proposingShown.changed].filter((id) => diagram?.diagram.nodes.some((node) => node.id === id))
                        : []
                    }
                    language={language}
                    t={t}
                    onClose={() => closeProposal(proposalOpen)}
                    onShowChanges={() => openProposalDetail(proposalOpen)}
                    onStep={showNode}
                  />
                )}
                {moving && !moving.dragged && (
                  // Said by the region below, which is there before it (WCAG 4.1.3).
                  <div className="af-move-banner">
                    <span className="af-move-prompt">
                      {t(moving.connect ? CONNECT_PROMPTS[moving.connect] : 'movePrompt', { kind: kindName(moving.kind, t), identifier: moving.identifier })}
                    </span>
                    {moving.targets.canvas === null && (
                      <Button onClick={() => moveTo(null)}>{t('moveToTop', { identifier: moving.identifier })}</Button>
                    )}
                    {/* The keyboard's way to what the canvas marks (#1324). */}
                    {moving.connect && (
                      <Button onClick={chooseConnectFromList} data-testid="connect-from-list">
                        {t('connectFromList')}
                      </Button>
                    )}
                    <Button onClick={() => setMoving(null)}>{t(moving.connect ? 'connectCancel' : 'moveCancel')}</Button>
                  </div>
                )}
              </div>
            }
            start={dockOf({
              // Both C++ panels, stacked; the dock's own name, from the panels
              // on, is for its rail.
              min: 14,
              arrangement: 'stacked',
              icons: { hide: <PanelLeftClose />, show: <PanelLeftOpen /> },
              views: [
                {
                  id: 'caseExplorer',
                  label: t('caseExplorer'),
                  nameInText: t('caseExplorerInText'),
                  min: 7,
                  content:
                    packages.length === 0 && fileName === null ? (
                      empty('caseExplorerEmpty')
                    ) : (
                      <>
                        <div className="af-explorer" {...explorerMenu.triggerProps}>
                          <Tree
                            label={t('caseExplorer')}
                            nodes={explorer}
                            selected={explorerSelected}
                            onSelect={chooseExplorerRow}
                            expanded={explorerExpanded}
                            onExpandedChange={setExplorerExpanded}
                          />
                        </div>
                        {/* Beside the tree, not in it: the menu's keys must not reach the tree. */}
                        <ContextMenu
                          label={t('explorerMenu', { name: menuRow ? menuRow.name?.trim() || menuRow.id : (fileName ?? '') })}
                          {...explorerMenu.menuProps}
                          onAction={(id) => chooseExplorerMenu(String(id))}
                        >
                          {/* Where choosing the row shows another view: a module of modules with an argument (#1306). */}
                          {menuRow?.architecture && menuRow.opens && <MenuItem id={ARCHITECTURE_VIEW}>{t('architectureView')}</MenuItem>}
                          {menuRow?.architecture && menuRow.opens && <MenuSeparator />}
                          {/* The file's row of a modular case shows its modules, or on request the whole case (#1304): one of two, the one shown checked. */}
                          {menuRow === null && explorerMenuRow === FILE_ROW && opensOnModules(packages) && (
                            <MenuSection
                              label={t('view')}
                              selection="single"
                              selected={shownPackage !== null ? [] : [shownArchitecture ? CASE_MODULES : WHOLE_CASE]}
                            >
                              <MenuItem id={CASE_MODULES}>{t('architectureView')}</MenuItem>
                              <MenuItem id={WHOLE_CASE}>{t('wholeCaseView')}</MenuItem>
                            </MenuSection>
                          )}
                          {menuRow === null && explorerMenuRow === FILE_ROW && opensOnModules(packages) && <MenuSeparator />}
                          <MenuItem id={NEW_MODULE} unavailable={fileReadOnly !== null} reason={editReadOnly}>
                            {t('newModule')}
                          </MenuItem>
                          {menuModule && !menuContract && !menuInside && (
                            <MenuItem
                              id={NEW_MODULE_INSIDE}
                              unavailable={menuModule.insideRefusal !== null}
                              reason={editReadOnly ?? (menuModule.insideRefusal ? t('moduleHoldsArgument') : undefined)}
                            >
                              {t('newModuleInside')}
                            </MenuItem>
                          )}
                          <MenuItem id={NEW_CONTRACT_MODULE} unavailable={fileReadOnly !== null || contractReason !== null} reason={editReadOnly ?? (contractReason ? t(contractReason) : undefined)}>
                            {t('newContractModule')}
                          </MenuItem>
                          {menuModule && (
                            <MenuItem id={RENAME_MODULE} unavailable={fileReadOnly !== null} reason={editReadOnly}>
                              {t(menuContract ? 'renameContractModule' : 'renameModule')}
                            </MenuItem>
                          )}
                          {menuCase && (
                            <MenuItem id={RENAME_CASE} unavailable={fileReadOnly !== null} reason={editReadOnly}>
                              {t('renameCase')}
                            </MenuItem>
                          )}
                          {menuModule && <MenuSeparator />}
                          {menuModule && (
                            <MenuItem
                              id={REMOVE_MODULE}
                              danger
                              unavailable={menuModule.removalRefusal !== null}
                              reason={menuModule.removalRefusal ? reasonPhrase(menuModule.removalRefusal, null, t) : undefined}
                            >
                              {t(menuContract ? 'removeContractModule' : 'removeModule')}
                            </MenuItem>
                          )}
                          {menuCopy && <MenuSeparator />}
                          {menuCopy && (
                            <MenuItem
                              id={REMOVE_PATTERN}
                              danger
                              unavailable={menuCopy.removalRefusal !== null}
                              reason={menuCopy.removalRefusal ? reasonPhrase(menuCopy.removalRefusal, null, t) : undefined}
                            >
                              {t('removePattern')}
                            </MenuItem>
                          )}
                        </ContextMenu>
                      </>
                    ),
                },
                {
                  id: 'argumentNavigator',
                  label: t('argumentNavigator'),
                  nameInText: t('argumentNavigatorInText'),
                  content:
                    argument.nodes.length === 0 ? (
                      empty('argumentNavigatorEmpty')
                    ) : (
                      <ArgumentNavigator
                        label={t('argumentNavigator')}
                        nodes={argument.nodes}
                        selected={selected}
                        onSelect={(node, row) => {
                          setNavigatorRow({ key: row });
                          showNode(node);
                        }}
                        expanded={expanded}
                        onExpandedChange={setExpanded}
                        hold={addMenu !== null || (menuSelected !== null && menuSelected === selected) || explorerMenu.menuProps.open}
                      />
                    ),
                },
              ],
            })}
            end={dockOf({
              min: 14,
              icons: { hide: <PanelRightClose />, show: <PanelRightOpen /> },
              // A tab's label is a word or two, the full name its panel's title, so a
              // narrow dock's tabs fit on one row (DATUM decision 0039).
              views: [{ id: 'elementProperties', label: t('elementPropertiesTab'), title: t('elementProperties'), nameInText: t('elementPropertiesInText'), content: (
                    <ElementProperties
                      details={details}
                      selected={selected}
                      t={t}
                      onText={setText}
                      marks={selectedMarks}
                      onUndo={undoOf}
                      onOpenAway={(cites, pkg) => focusWhenShown(pkg, showIn(cites, pkg))}
                      onOpenModule={(pkg) => focusWhenShown(pkg, showPackage(pkg))}
                      terms={selectedTerms}
                      evidence={selectedEvidence}
                      onClearDeclaration={(relationship, revision, line, anchor) =>
                        void clearDeclarationWith(relationship, revision, line, anchor, followEdit)
                      }
                      guidelines={{
                        catalogue: guidelines,
                        onOpen: openGuideline,
                        candidates: selectedCandidates,
                        findings: selectedFindings,
                        onFile: startFiling,
                        onPropose: proposalOpen || !selectedElement ? null : () => startProposal(null, selectedElement.id),
                        proposals: selectedElement ? touching(review?.proposals ?? [], review?.findings ?? [], selectedElement.id) : [],
                        onShowProposal: openProposalDetail,
                        termName,
                        marks: selectedElement ? (review?.marks ?? []).filter((mark) => mark.node.id === selectedElement.id) : [],
                        onMark: (pass, on) => (selectedElement ? marking(selectedElement.id, selectedName(), pass, on) : Promise.resolve(null)),
                        onPacket: development ? openPacket : null,
                        // Not while a proposal is open: the element and what is under it are the proposal's, which an agent does not read (DL11).
                        onAskReview: agentsReach && !proposalOpen && selectedElement ? () => startAskReview(selectedElement.id) : null,
                        onAskChallenge: agentsReach && !proposalOpen && selectedElement ? () => startAskReview(selectedElement.id, 'challenge') : null,
                      }}
                      language={language}
                      languages={editLanguages}
                      onStatementLanguage={readOnlyView ? undefined : statementLanguage}
                      furtherDescriptions={readOnlyView ? undefined : furtherDescriptions}
                      shownPackage={openShown}
                      moduleNames={moduleNames}
                      second={
                        readOnlyView
                          ? undefined
                          : {
                              chosen: secondChosen,
                              onUndo: () => void secondUndo(),
                              onDismiss: () => setSecondChosen(null),
                            }
                      }
                    />
                  ),
                },
                // A pattern's description (T2, TP4), beside the element's: the pattern editor's alone.
                ...(doc.pattern
                  ? [
                      {
                        id: 'patternProperties',
                        label: t('patternPropertiesTab'),
                        title: t('patternProperties'),
                        nameInText: t('patternPropertiesInText'),
                        content: (
                          <PatternProperties
                            // Another file's fields are its own, with no draft of the one before.
                            key={opened}
                            pattern={doc.pattern}
                            revision={doc.history?.revision ?? null}
                            t={t}
                            onText={(topic, text, language, onMade) => doc.setPatternText(topic, text, followEdit, language, onMade)}
                            onUndo={undoOf}
                            languages={editLanguages}
                            parameters={parameterActions}
                          />
                        ),
                      },
                    ]
                  : []),
                // GSN's symbols (#1320): off until turned on, a tab beside Element.
                { id: 'legend', label: t('legendTab'), title: t('legend'), nameInText: t('legendInText'), content: <LegendPanel legend={legend} t={t} /> },
              ],
            })}
            bottom={dockOf({
              // Problems, the Glossary, the Evidence, the Guidelines, the Review
              // and Claims and evidence, as tabs, each while the user has it on;
              // the dock's own name, from the panels on, is for its rail, and
              // each tab carries its own (P7: the count).
              min: 7,
              icons: { hide: <ChevronDown />, show: <ChevronUp /> },
              views: [
                {
                  id: 'problems',
                  label: problemsTitle,
                  content: (
                    <ProblemsPanel
                      problems={doc.problems}
                      unread={doc.problemsUnread}
                      language={language}
                      t={t}
                      onShow={showProblem}
                      onOpenTerm={(term) => openTerm(term, { focus: true })}
                      filters={problemFilters}
                      onFilters={filterProblems}
                      reveal={problemReveal}
                      onRevealed={forgetProblemReveal}
                      prechecks={
                        guidelines && guidelines !== 'unavailable'
                          ? {
                              interpretation: (check) => guidelines.prechecks.find((each) => each.id === check)?.interpretation ?? null,
                              onOpen: (id) => {
                                setGuidelineReveal({ id, focus: true });
                                showPanel('guidelines');
                              },
                            }
                          : null
                      }
                      onOpenFinding={openFinding}
                      freshness={problemsFreshness}
                      proposalOpen={proposalOpen !== null}
                      onRepair={(repair, revision, problem) => {
                        // Each repair is an edit made elsewhere too: the same command, and the same questions.
                        // It may end with no edit, refused or with its question
                        // cancelled: the panel hears when it has answered.
                        // AF-LANG-001 (#1307): the dialog that tags the texts with no language, in the language chosen there.
                        if (repair.kind === 'tagUntagged') return startUntagged();
                        if (repair.kind === 'removeLine') return askRemoveLine({ relationship: repair.relationship, from: repair.from, to: repair.to });
                        // AF-GSN-036 (#1324): the away element joined to nothing removed, as Remove does.
                        if (repair.kind === 'removeAway') return askRemove(repair.element);
                        if (repair.kind === 'foldStrategy') {
                          const name = (id: string) => outline.find((row) => row.id === id)?.identifier ?? id;
                          return foldStrategyWith(repair.strategy, revision, { strategy: name(repair.strategy), goal: repair.goalIdentifier ?? name(repair.goal ?? '') }, followEdit);
                        }
                        if (repair.kind === 'renumber') return renumberWith(repair.nodes, revision, repair.given.map((node) => node.identifier), followEdit);
                        if (repair.kind === 'removeResource')
                          return removeResourceWith(repair.resource, revision, problemName(problem), followEdit, problemNameLanguage(problem));
                        if (repair.kind === 'removeArtifact')
                          return removeArtifactWith(repair.artifact, revision, problemName(problem), followEdit, problemNameLanguage(problem));
                        // G5-Q1: a ball on the line into a choice is named by the Goal above it.
                        const choiceAbove = (to: string, from: string) =>
                          outline.some((row) => row.id === to && row.kind === 'choice') ? (outline.find((row) => row.id === from)?.identifier ?? from) : null;
                        if (repair.kind === 'removeLabel') {
                          // W55: the hollow ball set again, which takes no label; the status says the label went.
                          const identifier = outline.find((row) => row.id === repair.to)?.identifier ?? repair.to;
                          const offered: MultiplicityChoices = { revision, element: repair.to, identifier, current: 'optional', choices: [], marks: repair.marks, labelled: true, removable: true, choice: choiceAbove(repair.to, repair.from), unmarks: false };
                          return setMultiplicityWith(repair.relationship, { from: repair.from, to: repair.to }, 'optional', offered, followEdit);
                        }
                        if (repair.kind === 'removeBall') {
                          // W65: in a case the ball goes, with its label; the node's mark stays as it is, but a
                          // choice's, which is its ball's, goes with it where nothing else needs it (W91), and the status says so.
                          const identifier = outline.find((row) => row.id === repair.to)?.identifier ?? repair.to;
                          const offered: MultiplicityChoices = { revision, element: repair.to, identifier, current: null, choices: [], marks: false, labelled: repair.labelled, removable: true, choice: choiceAbove(repair.to, repair.from), unmarks: repair.unmarks };
                          return setMultiplicityWith(repair.relationship, { from: repair.from, to: repair.to }, null, offered, followEdit);
                        }
                        // TP5: a token declared, or a parameter no text uses removed, as Pattern Properties does.
                        // A glossary edit takes no revision: a problem of an earlier one is refused here.
                        if (repair.kind === 'declareParameter' || repair.kind === 'removeParameter') {
                          if (revision !== shownRevision) return moveRefused('AF-EDIT-009', null);
                          if (repair.kind === 'declareParameter') return doc.declareParameter(repair.token, '', t('glossary'), followEdit);
                          return doc.removeParameter(repair.term, repair.token, followEdit);
                        }
                        const element = problem.elements.find((candidate) => candidate.id === repair.element);
                        // A choice by the Goal above it (G5-Q1), as the repair's words name it.
                        const identifier = problemElementName(problem.elements, repair.element, t);
                        if (repair.kind === 'clearUndeveloped') return setUndevelopedWith(repair.element, false, revision, identifier, followEdit);
                        // W65: in a case the label alone goes, as an empty label removes it.
                        if (repair.kind === 'clearLabel') {
                          // A text takes no revision: a problem of an earlier one is refused here, as the core refuses the others.
                          if (revision !== shownRevision) return moveRefused('AF-EDIT-009', element?.kind ?? null);
                          // An empty label removes it whole, in every language (W65): written as English, one of the two.
                          return setTextWith(repair.element, 'multiplicityLabel', '', element?.kind ?? null, followEdit, undefined, editLanguages?.english ?? 'en');
                        }
                        // W95 (#742): an away element's own text cleared; it repeats what it cites.
                        if (repair.kind === 'clearAwayText') return clearAwayTextWith(repair.element, revision, identifier, element?.kind ?? null, followEdit);
                        // PT6: the node below a ball is uninstantiated.
                        if (repair.kind === 'markUninstantiated') return setUninstantiatedWith(repair.element, true, revision, identifier, element?.kind ?? null, followEdit);
                        return repairWith(repair, revision, { kind: element?.kind ?? null, identifier }, followEdit);
                      }}
                    />
                  ),
                },
                {
                  id: 'glossary',
                  label: t('glossary'),
                  nameInText: t('glossaryInText'),
                  content: (
                    <GlossaryPanel
                      glossary={glossary}
                      t={t}
                      mode={glossaryMode}
                      onMode={setGlossaryMode}
                      selected={glossarySelected}
                      onSelect={setGlossarySelected}
                      actions={glossaryActions}
                      reveal={glossaryReveal}
                      onRevealed={forgetReveal}
                      onAddTerm={() => {
                        termOpenings.current += 1;
                        setAddingTerm(true);
                      }}
                      made={termMade}
                      onMade={forgetTermMade}
                      freshness={glossaryFreshness}
                      languages={editLanguages}
                      onUndo={undoOf}
                      readOnly={editReadOnly ?? null}
                    />
                  ),
                },
                {
                  id: 'evidence',
                  label: t('evidence'),
                  nameInText: t('evidenceInText'),
                  content: (
                    <EvidencePanel
                      register={evidence}
                      language={language}
                      t={t}
                      selected={selected}
                      onShow={showNode}
                      // A file never edited offers no location to edit (#972).
                      onEdit={fileReadOnly === null ? editLocation : undefined}
                      // As Element Properties: nothing cited in a read-only file, a pattern's copy or the architecture view.
                      onCite={readOnlyView ? undefined : (id) => void openCite(id)}
                      opener={opener}
                      sort={evidenceSort}
                      onSort={setEvidenceSort}
                      freshness={evidenceFreshness}
                    />
                  ),
                },
                {
                  id: 'guidelines',
                  label: t('sccgGuidelines'),
                  nameInText: t('sccgGuidelinesInText'),
                  content: (
                    <GuidelinesPanel
                      guidelines={guidelines}
                      language={language}
                      t={t}
                      order={guidelinesOrder}
                      onOrder={setGuidelinesOrder}
                      reveal={guidelineReveal}
                      onRevealed={forgetGuidelineReveal}
                      opener={productOpener}
                      fileOn={
                        selectedElement?.sccg?.profile && !proposalOpen
                          ? {
                              name: elementName({ id: selectedElement.id, identifier: selectedElement.identifier, kind: selectedElement.kind }, language),
                              profile: selectedElement.sccg.profile,
                              onFile: (id) => startFiling([id], ''),
                              waiting: detailsBehind,
                            }
                          : null
                      }
                    />
                  ),
                },
                {
                  id: 'review',
                  label: waiting > 0 ? t('reviewCount', { count: waiting }) : t('review'),
                  nameInText: t('reviewInText'),
                  content: (
                    <ReviewPanel
                      // Another file: nothing chosen, nothing half typed.
                      key={opened}
                      review={review}
                      language={language}
                      t={t}
                      nodeOrder={outline?.filter((row) => !row.reference).map((row) => row.id) ?? []}
                      reviewable={outline?.filter((row) => !row.reference && row.reviewable).map((row) => row.id) ?? []}
                      passesOf={profilePasses}
                      passesLoading={guidelines === null}
                      selected={selected}
                      onShow={showNode}
                      reviewer={named}
                      onName={() => setNaming(true)}
                      actions={reviewActions}
                      words={reviewWords}
                      unseen={agentUnseen}
                      onSeen={(key) =>
                        setAgentUnseen((before) => {
                          const next = new Set(before);
                          next.delete(key);
                          return next;
                        })
                      }
                      reveal={reviewReveal}
                      onRevealed={forgetReviewReveal}
                      freshness={reviewFreshness}
                      proposalsChecking={proposalsFreshness === 'checking'}
                      described={proposingShown ? { id: proposingShown.id, identifiers: proposingShown.described } : null}
                      request={
                        reviewAsk && reviewProgress ? (
                          <ReviewRequestStrip
                            key={reviewAsk.id}
                            request={{
                              id: reviewAsk.id,
                              kind: reviewKind,
                              open: reviewProgress.open,
                              what: requestWhat(reviewAsk, nodeName(reviewAsk.nodes[0] ?? ''), t),
                              checked: reviewProgress.checked.size,
                              total: reviewProgress.nodes.length,
                              done: reviewProgress.done,
                              // By its identifier, as the plan's strip says it: "Checking G5".
                              checking: reviewCheckingNode === null ? null : (outline.find((row) => row.id === reviewCheckingNode && !row.reference)?.identifier ?? nodeName(reviewCheckingNode)),
                              reach: agentsReach,
                              marked: !proposalOpen,
                              // The review changes nothing while a proposal is open (PP8),
                              // but a cancel: an agent still files then (AU5, RP4).
                              canDismiss: !proposalOpen,
                              confirmCancel,
                            }}
                            t={t}
                            onCancel={() => void cancelReviewRequest()}
                            onDismiss={() => void dismissReviewRequest()}
                            onCopy={(text) => {
                              // Nothing is sent: the user pastes it in their agent's chat (R9).
                              const written = navigator.clipboard?.writeText(text) ?? Promise.reject(new Error('no clipboard'));
                              written.then(
                                () => doc.say({ kind: 'requestCopied', copied: true }),
                                () => doc.say({ kind: 'requestCopied', copied: false }),
                              );
                            }}
                            // Not before the shell has said whether they are on.
                            onTurnOn={core?.agents && agents ? turnOnAgents : null}
                          />
                        ) : null
                      }
                    />
                  ),
                },
                {
                  id: 'patterns',
                  label: t('patternsPanel'),
                  nameInText: t('patternsPanelInText'),
                  content: (
                    <PatternsPanel
                      groups={library.groups}
                      reading={library.reading}
                      adds={core?.library.addFolder ? 'folders' : 'files'}
                      t={t}
                      language={language}
                      whyNotUse={whyNotUse}
                      onUse={useFromLibrary}
                      onOpen={openFromLibrary}
                      onAddFolder={() => void library.addFolder()}
                      onAddFiles={library.addFiles}
                      onRemove={(id) => void library.remove(id)}
                    />
                  ),
                },
                {
                  id: 'cse',
                  label: t('cse'),
                  nameInText: t('cseInText'),
                  content: (
                    <CsePanel
                      register={cse}
                      language={language}
                      t={t}
                      selected={selected}
                      actions={cseActions}
                      onExport={exportCse}
                      sort={cseSort}
                      onSort={setCseSort}
                      freshness={cseFreshness}
                    />
                  ),
                },
              ],
            })}
          >
            <DiagramCanvas
              diagram={diagram}
              // Under the contract table or the overview it takes no focus, unseen (#1256).
              covered={canvasCovered}
              label={t(shownCopy ? 'canvasCopy' : shownArchitecture ? 'canvasArchitecture' : 'canvas')}
              describedBy={shownCopy ? COPY_NAME_ID : undefined}
              size={centreSize}
              viewport={viewport}
              onViewport={moveView}
              selected={selected}
              chosenRow={navigatorRow}
              // A selection on the canvas, or Escape's, ends an interface's row's marks (#1309).
              onSelect={(id) => {
                setChosenInterface(null);
                setSelected(id);
              }}
              onTextStyle={onTextStyle}
              // The architecture view is read-only (CA13): no menu. A
              // read-only file (GF-1) and a pattern's copy (TP14) have the
              // read-only menu; none of the three removes or drags.
              onContextMenu={(fileReadOnly !== null || shownCopy !== null) && !shownArchitecture ? openReviewMenu : readOnlyView ? noMenu : openAddMenu}
              onLineMenu={readOnlyView ? undefined : openLineMenu}
              onRemove={readOnlyView ? noRemoval : removeSelected}
              move={moveMarks}
              onMoveTo={moveTo}
              onMoveToLine={moveToLine}
              onOpenPackage={(id) => void showPackage(id)}
              // A symbol opens its module, or a module of modules' architecture view (CA13).
              onOpenSymbol={shownArchitecture ? openSymbol : undefined}
              onOpenAway={(cites, pkg) => {
                void showIn(cites, pkg);
              }}
              onAcp={openAcp}
              onMoveCancel={() => setMoving(null)}
              onDragStart={readOnlyView ? undefined : (id) => startMove(id, true)}
              onDragEnd={endDrag}
              onTermHover={pointTerm}
              onTermClick={clickTerm}
              onLinkHover={setLinkPointed}
              onLinkOpen={opener.open}
              problems={problemMarks}
              proposed={proposalOpen ? proposedMarks : null}
              requested={proposalOpen ? null : requestedMarks}
              chosen={interfaceMarks}
              onProblemHover={setProblemPointed}
              onProblemClick={clickProblemMark}
              outline={outline}
              nameOf={nameOfRow}
              nameOfNode={nameOfNode}
              onDetails={focusDetails}
              onKeysMoving={setKeysMoving}
              nameOfLine={nameOfLine}
            />
            {overviewShown && core && (
              <OverviewView
                core={core}
                overview={overview}
                outline={outline}
                packages={packages}
                title={packages.find((item) => item.theCase)?.name ?? fileName ?? ''}
                version={overviewVersion}
                t={t}
                onShow={showFromOverview}
                onModule={showModuleFromOverview}
                onProblems={() => showPanel('problems')}
                // Not while a proposal is shown, when the core refuses a request.
                onAsk={core.agents && !proposalOpen ? (id) => (agentsReach ? startAskReview(id) : showAgents()) : null}
                unopened={besideLeft?.of === opened ? { name: besideLeft.name, onOpen: openBeside } : null}
                change={
                  changesHeld && impact
                    ? {
                        impact,
                        shown: changes.shown,
                        onShown: (shown) => setChanges((now) => now && { ...now, shown }),
                        onClose: () => {
                          setChanges(null);
                          void closeChanges();
                        },
                        opened: changes.opened,
                        onOpen: (id) =>
                          setChanges((now) => {
                            if (!now) return now;
                            const next = new Set(now.opened);
                            if (!next.delete(id)) next.add(id);
                            return { ...now, opened: next };
                          }),
                        deciding: {
                          decide: decideOn,
                          undecide: undecideOn,
                          drafts: changes.drafts,
                          onDraft: (question, reason) =>
                            setChanges((now) => {
                              if (!now) return now;
                              const next = new Map(now.drafts);
                              if (reason === null) next.delete(question);
                              else next.set(question, reason);
                              return { ...now, drafts: next };
                            }),
                          recordedAs,
                          time: (at) => new Date(at).toLocaleString(language),
                        },
                      }
                    : null
                }
              />
            )}
            {tableShown && !overviewShown && (
              <ContractTableView
                table={shownTable?.contract === shownPackage ? shownTable : null}
                t={t}
                onShow={(id, held) => {
                  setContractForm('diagram');
                  rowLeft.current = held === shownPackage;
                  focusWhenShown(held, showIn(id, held));
                }}
              />
            )}
          </Workspace>
        )}
        {hasFile && (
          <AnchoredTooltip anchor={termPointed?.box ?? null} subject={termPointed && pointedTerm ? termKey(termPointed) : null} delay={TERM_DELAY_MS} data-testid="term-definition">
            {pointedTerm ? (definitionOf(pointedTerm) ?? t('termNoDefinition')) : null}
          </AnchoredTooltip>
        )}
        {hasFile && (
          // The address a link drawn in a node opens, after a delay (CS6).
          <AnchoredTooltip
            anchor={linkPointed?.box ?? null}
            subject={linkPointed ? `${linkPointed.node}|${linkPointed.occurrence}` : null}
            delay={LINK_DELAY_MS}
            data-testid="link-address"
          >
            {linkPointed ? (
              <span className="datum-mono" data-break="anywhere">
                {linkPointed.href}
              </span>
            ) : null}
          </AnchoredTooltip>
        )}
        {hasFile && (
          // A problem mark pointed at (PL5): how many, and the worst's words.
          <AnchoredTooltip
            anchor={problemPointed?.box ?? null}
            subject={problemPointed && pointedProblems.length > 0 ? problemPointed.node : null}
            delay={TERM_DELAY_MS}
            data-testid="problem-mark-tip"
          >
            {pointedProblems[0]
              ? pointedProblems.length === 1
                ? problemWords(pointedProblems[0].problem, language)
                : // The first problem's words, each case's text in its language (#1190).
                  (() => {
                    const { text, quoted } = wordProblemQuoting(pointedProblems[0].problem, language);
                    return quoting(t('problemMarkMany', { count: pointedProblems.length, words: text }), quoted);
                  })()
              : null}
          </AnchoredTooltip>
        )}
        {hasFile && (
          // Beside the canvas, not in it: the menu's keys must not reach the canvas.
          <ContextMenu
            label={addMenuLabel}
            open={addMenu !== null && !elementOpen}
            position={addMenu?.at ?? null}
            // Opened on the canvas: only a scroll that moves it closes the menu,
            // not one of a panel beside it, such as the tree bringing a row into view.
            // Its focusable host, so Tab and Shift+Tab in the menu move on from
            // where the canvas's own Tab stop is (lasrod/datum-ui#273).
            anchor={addMenu ? document.querySelector('.af-canvas-host') : null}
            openedBy={addMenu?.source}
            onOpenChange={(open) => {
              if (!open) {
                // A menu still being asked for does not open after this.
                menuRequest.current += 1;
                setAddMenu(null);
              }
            }}
            onAction={(id) => chooseMenu(String(id))}
          >
            {selectionMenuItems}
          </ContextMenu>
        )}
        {hasFile && (
          <UsePatternDialog
            ask={useAsk}
            t={t}
            refusal={(code) =>
              code === PATTERN_UNREADABLE ? t('unreadable') : code === INSTANTIATE_UNREAD ? t('instantiateUnread') : refusalText(code, 'goal', t)
            }
            preview={previewPattern}
            onApply={async (text, asked) => {
              if (!useAsk) return '';
              const form = useAsk.result.kind === 'form' ? useAsk.result.form : null;
              const name = form ? (form.name ?? form.identifier) : useAsk.file;
              // Its name's language; an identifier, as Instantiate pattern… names its, or a file's name is no case text (#1190).
              const language = form && form.name !== null && !useAsk.instantiate ? form.nameLanguage : undefined;
              // The case as it is now: the preview was made of it, as the answers last changed.
              const code = await applyPattern(text, asked, diagram?.revision ?? useAsk.revision, name, followEdit, language);
              if (code === null) setUseAsk(null);
              return code;
            }}
            onChooseAnother={() => {
              const goal = useAsk?.goal?.id ?? null;
              setUseAsk(null);
              startUsePattern(goal);
            }}
            onCancel={() => setUseAsk(null)}
          />
        )}
        {hasFile && (
          <UnsavedDialog
            name={fileName ?? ''}
            open={unsaved !== null}
            t={t}
            onCancel={() => setUnsaved(null)}
            onDiscard={() => {
              const then = unsaved;
              setUnsaved(null);
              then?.();
            }}
            onSave={() => {
              const then = unsaved;
              setUnsaved(null);
              // The case alone: the review was asked about first (RR8).
              linkedGate(
                () =>
                  void saveWith(false, false).then((saved) => {
                    if (saved) then?.();
                  }),
              );
            }}
          />
        )}
        {hasFile && deciding?.how === 'accept' && (
          <AcceptProposalDialog
            key={deciding.id}
            id={deciding.id}
            finding={answeredOpen(deciding.id)}
            pattern={review?.proposals.find((each) => each.id === deciding.id)?.pattern != null}
            open
            t={t}
            recorded={recordedAs}
            checking={reviewFreshness === 'checking'}
            onAccept={(resolve) => acceptProposal(deciding.id, resolve)}
            onCancel={() => setDeciding(null)}
          />
        )}
        {hasFile &&
          deciding?.how === 'acceptChain' &&
          (() => {
            const chain = review?.proposals.find((each) => each.id === deciding.id)?.chain ?? [];
            return (
              <AcceptProposalDialog
                key={`chain-${deciding.id}`}
                id={deciding.id}
                chain={chain}
                finding={chain.map(answeredOpen).find((each) => each !== null) ?? null}
                open
                t={t}
                recorded={recordedAs}
                checking={reviewFreshness === 'checking'}
                onAccept={(resolve) => acceptChain(deciding.id, resolve)}
                onCancel={() => setDeciding(null)}
              />
            );
          })()}
        {hasFile && deciding?.how === 'reject' && (
          <RejectProposalDialog
            key={deciding.id}
            id={deciding.id}
            builtOnIt={review?.proposals.find((each) => each.id === deciding.id)?.builtOnIt ?? []}
            open
            t={t}
            recorded={recordedAs}
            checking={reviewFreshness === 'checking'}
            onReject={(note, those) => void rejectProposal(deciding.id, note, those)}
            onCancel={() => setDeciding(null)}
          />
        )}
        {hasFile && (
          <LosingDialog
            findings={findingsHeld}
            proposals={proposalsHeld}
            marks={marksHeld}
            decisions={decisionsHeld}
            open={losing !== null}
            t={t}
            list={(items) => nameList(language, items)}
            onCancel={() => setLosing(null)}
            onClose={() => {
              const then = losing;
              setLosing(null);
              then?.();
            }}
            onSave={() => {
              const then = losing;
              setLosing(null);
              void saveReviewWith(false).then((saved) => {
                if (saved) then?.();
              });
            }}
          />
        )}
        {hasFile && (
          <ReplaceReviewDialog
            open={replacing !== null}
            t={t}
            onCancel={() => setReplacing(null)}
            onReplace={() => {
              const then = replacing;
              setReplacing(null);
              then?.();
            }}
          />
        )}
        {hasFile && questionsMayOpen && beside !== null && (
          <BesideReviewDialog
            name={beside}
            t={t}
            onNot={() => {
              setBesideLeft({ name: beside, of: opened });
              setBeside(null);
            }}
            onOpen={openBeside}
          />
        )}
        {hasFile && (
          <LinkedFilesDialog
            files={linkedShown ? linked : null}
            t={t}
            reads={core?.readLinkedFile != null}
            onRead={readLinked}
            onPick={pickLinked}
            onClose={() => setLinkedShown(false)}
          />
        )}
        {hasFile && (
          <ImportDialog
            ask={importAsk}
            t={t}
            downloads={core?.saveAs === null}
            onImport={() => {
              if (importAsk) runImport(importAsk.source, importAsk.listed);
            }}
            onShow={(id) => {
              importFocusDiagram();
              setImportAsk(null);
              showNode(id);
            }}
            onCancel={() => setImportAsk(null)}
          />
        )}
        {hasFile && (
          <LinkedSaveDialog
            files={linkedSave?.files ?? null}
            t={t}
            onCancel={() => setLinkedSave(null)}
            onSave={() => {
              const then = linkedSave?.then;
              linkedSaveAsked.current = opened;
              setLinkedSave(null);
              then?.();
            }}
          />
        )}
        {hasFile && (
          <RecoveryDialog
            offered={questionsMayOpen ? doc.recovery : null}
            time={doc.recovery ? new Date(doc.recovery.writtenAt).toLocaleString(language) : ''}
            asksWhere={core?.saveAs != null}
            t={t}
            list={(items) => nameList(language, items)}
            onRestore={() => doc.restoreRecovery(followEdit)}
            onDiscard={doc.discardRecovery}
          />
        )}
        {hasFile && (
          // The browser's report kept from the case's Save (SG5), after the recovery copy's question.
          <ReportWaitingDialog
            name={reportAsks && reportAskedFor === opened ? (doc.fileName ?? '') : null}
            t={t}
            onOpen={() => doc.openWaitingReport(followEdit)}
            onDiscard={doc.discardWaitingReport}
          />
        )}
        <PatternDialog ask={patternAsk} t={t} onCancel={() => setPatternAsk(null)} onDone={patternDone} />
        {hasFile && (
          <SecondLanguageDialog
            ask={secondAsk}
            t={t}
            locale={language}
            onCancel={() => setSecondAsk(null)}
            onDone={secondDone}
            focusAfter={secondField}
          />
        )}
        {hasFile && <ModuleDialog ask={moduleAsk} t={t} languages={editLanguages} onCancel={() => setModuleAsk(null)} onDone={moduleDone} />}
        {hasFile && <UntaggedDialog ask={untaggedAsk} t={t} locale={language} count={untaggedCount} onCancel={() => setUntaggedAsk(null)} onDone={untaggedDone} />}
        {hasFile && (
          <AddTermDialog
            open={addingTerm}
            t={t}
            {...termPlace(glossary, glossarySelected)}
            checking={glossaryFreshness === 'checking'}
            onCancel={endAddTerm}
            onAdd={addTerm}
          />
        )}
        {hasFile && <ContractModuleDialog ask={contractAsk} t={t} onCancel={() => setContractAsk(null)} onDone={contractDone} />}
        {hasFile && (
          <AwayDialog
            ask={awayAsk}
            t={t}
            onCancel={() => setAwayAsk(null)}
            onDone={async (ask, cites, asContext) => {
              // An away goal by support under a Strategy joins its inference (#944).
              const answer = await addAwayWith(ask.parent, ask.kind, cites, asContext, ask.revision, ask.about, followAdded(), asContext ? [] : ask.choice.described);
              if (answer.outcome === 'refused') return answer.code ? refusalText(answer.code, ask.about, t) : t('editRefused', { reason: '' });
              setAwayAsk(null);
              return null;
            }}
          />
        )}
        {hasFile && (
          <CiteEvidenceDialog
            ask={citeAsk}
            t={t}
            onCancel={() => setCiteAsk(null)}
            onDone={async (ask, row) => {
              const named = citableName(row);
              const answer = await doc.citeEvidence(ask.evidence, row.id, followEdit, {
                kind: 'evidenceCited',
                identifier: ask.identifier,
                resource: row.class === 'Resource',
                name: named.text,
                language: named.language,
                shared: row.citedBy.map((node) => node.identifier),
              });
              if (answer.outcome === 'refused') return answer.code ? refusalText(answer.code, 'solution', t) : t('editRefused', { reason: '' });
              setCiteAsk(null);
              return null;
            }}
          />
        )}
        {hasFile && (
          <AddCoveredDialog
            ask={coverShown}
            t={t}
            languages={editLanguages ?? ENGLISH_ONLY}
            onCancel={() => setCoverAsk(null)}
            onDone={async (ask, choice) => {
              if (!coverAsk) return null;
              const answer = await doc.setCovers(coverAsk.evidence, ask.artifact, choice, followEdit, {
                kind: 'coversChanged',
                change: 'added',
                report: ask.report.text,
                reportLanguage: ask.report.language,
                name: choice.said.text,
                language: choice.said.language,
                version: choice.version,
              });
              if (answer.outcome === 'refused') {
                const { code } = answer;
                const field = code === 'AF-EVID-020' || code === 'AF-EVID-022' ? 'key' : code === 'AF-EVID-021' || code === 'AF-EVID-010' ? 'name' : null;
                return { field: choice.name === null ? null : field, text: code ? refusalText(code, 'solution', t) : t('editRefused', { reason: '' }) };
              }
              setCoverAsk(null);
              // Said once the dialog has given the focus back to the button that opened it.
              if (answer.publish) requestAnimationFrame(() => requestAnimationFrame(answer.publish!));
              return null;
            }}
          />
        )}
        {hasFile && (
          <MoveToModuleDialog
            ask={moveModuleAsk}
            t={t}
            onCancel={() => setMoveModuleAsk(null)}
            focusAfter={() => (moduleMade.current ? document.querySelector<HTMLElement>('.af-canvas-host') : null)}
            onDone={async (ask, module) => {
              const answer = await doc.moveToModule(ask.targets, module.package, { kind: ask.about ?? 'goal', identifier: ask.identifier }, module.identifier, followEdit);
              if (answer.outcome === 'refused') return answer.code ? refusalText(answer.code, ask.about, t) : t('editRefused', { reason: '' });
              moduleMade.current = true;
              setMoveModuleAsk(null);
              return null;
            }}
          />
        )}
        {hasFile && (
          <ConnectDialog
            ask={connectAsk}
            t={t}
            onCancel={() => setConnectAsk(null)}
            focusAfter={() => (connectMade.current ? document.querySelector<HTMLElement>('.af-canvas-host') : null)}
            onDone={async (ask, to, asContext) => {
              if (!moving?.connect || moving.targets.revision !== ask.revision) return refusalText('AF-EDIT-009', ask.about, t);
              connectMade.current = true;
              finishConnect(moving, to, asContext);
              return null;
            }}
          />
        )}
        {hasFile && (
          // Either line allowed: which, asked at the element chosen (#1324).
          <ContextMenu
            label={
              joinAsk
                ? joinAsk.current.connect === 'child'
                  ? t('connectJoinMenu', { identifier: outline.find((row) => row.id === joinAsk.to)?.identifier ?? joinAsk.to, to: joinAsk.current.identifier })
                  : t('connectJoinMenu', { identifier: joinAsk.current.identifier, to: outline.find((row) => row.id === joinAsk.to)?.identifier ?? joinAsk.to })
                : ''
            }
            open={joinAsk !== null}
            position={joinAsk?.at ?? null}
            anchor={joinAsk ? document.querySelector('.af-canvas-host') : null}
            openedBy={joinAsk?.source}
            onOpenChange={(open) => {
              if (open) return;
              setJoinAsk(null);
              canvasIfLost();
            }}
            onAction={(id) => {
              if (joinAsk) finishConnect(joinAsk.current, joinAsk.to, id === JOIN_CONTEXT);
              canvasIfLost();
            }}
          >
            {/* The question, seen as well as heard. */}
            <MenuSection title={t('referenceJoin')} label={t('referenceJoin')}>
              <MenuItem id={JOIN_SUPPORT}>{t('referenceInSupport')}</MenuItem>
              <MenuItem id={JOIN_CONTEXT}>{t('referenceAsContext')}</MenuItem>
            </MenuSection>
          </ContextMenu>
        )}
        {hasFile && (
          <ReferenceDialog
            ask={referenceAsk}
            t={t}
            onCancel={() => setReferenceAsk(null)}
            onDone={async (ask, module, asContext) => {
              const answer = await addReferenceWith(ask.parent, module, asContext, ask.revision, ask.about, followAdded());
              if (answer.outcome === 'refused') return answer.code ? refusalText(answer.code, ask.about, t) : t('editRefused', { reason: '' });
              setReferenceAsk(null);
              return null;
            }}
          />
        )}
        {hasFile && (
          // What an edit from the canvas changed besides what was chosen
          // (UT3): the status line's sentence, with its Undo, at the node.
          <Consequence
            open={canvasSaidShown}
            anchor={canvasSaidAnchor}
            action={canvasSaid ? { label: t('undo'), onClick: () => void undoOf(canvasSaid.made) } : undefined}
            onDismiss={() => setCanvasSaid(null)}
          >
            {/* The edit's own words, also beside an agent's news after it (#1075). */}
            {canvasSaidShown ? statusShown(state.edit !== undefined ? message(state.edit, t, language) : status) : null}
          </Consequence>
        )}
        {hasFile && development && packetFor && (
          <PacketDialog
            key={packetFor.node}
            packetFor={packetFor}
            // Built again when the case, the review or the language changes.
            version={`${doc.problems?.revision ?? 0}|${doc.problems?.reviewRevision ?? 0}|${language}`}
            t={t}
            fetch={fetchPacket}
            openFindings={(review?.findings ?? []).filter((finding) => finding.node.id === packetFor.node && findingOpen(finding))}
            marks={(review?.marks ?? []).filter((mark) => mark.node.id === packetFor.node)}
            canMark={!proposalOpen}
            onMark={(pass) => marking(packetFor.node, packetFor.name, pass, true)}
            onUnmark={(pass) => marking(packetFor.node, packetFor.name, pass, false)}
            onClose={() => setPacketFor(null)}
            identifierOf={(id) => outline?.find((row) => row.id === id)?.identifier ?? id}
          />
        )}
        {hasFile && exportingPage !== null && (
          <ExportPageDialog
            t={t}
            kit={exportingPage === 'kit'}
            modules={argumentPackages}
            kept={loadReading()}
            onExport={(reading) => exportPage(reading, exportingPage === 'kit')}
            onClose={() => setExportingPage(null)}
          />
        )}
        {hasFile && exportingSvg !== null && (
          <ExportSvgDialog
            shown={shownPackage === null ? null : (packages.find((item) => item.id === shownPackage)?.name?.trim() || t('exportSvgUnnamedModule'))}
            shownLanguage={shownPackage === null ? undefined : shownModuleLanguage(packages.find((item) => item.id === shownPackage))}
            modules={argumentPackages}
            files={moduleFiles(packages)}
            diagram={diagram?.diagram ?? null}
            outline={outline}
            kept={splitKey === null || shownArchitecture ? NO_SPLIT : loadSplit(splitKey, viewKey(diagram?.package ?? null))}
            offer={exportingSvg}
            t={t}
            onExport={exportSvg}
            onClose={() => setExportingSvg(null)}
          />
        )}
        {hasFile && askingReview && (
          <AskReviewDialog
            key={`${askingKind}:${askingReview.node}`}
            about={askingReview}
            kind={askingKind}
            replacing={reviewAsk?.id ?? null}
            t={t}
            onAsk={(scope) => void askReview(scope)}
            onClose={() => setAskingReview(null)}
          />
        )}
        {naming && (
          // Over the dialog its Change link was in, if one was: opened last.
          <ReviewerNameDialog
            name={reviewer}
            t={t}
            onSave={(name) => {
              setReviewer(name);
              setNaming(false);
            }}
            onCancel={() => setNaming(false)}
          />
        )}
        {hasFile && guidelines && guidelines !== 'unavailable' && (
          <FindingDialog
            // A new filing is a new form: its first frame holds none of the last one's choices.
            key={filing ? `${filing.node}|${filing.guidelines.join(',')}|${filing.problem}` : 'none'}
            filing={filing}
            catalogue={guidelines}
            t={t}
            recorded={recordedAs}
            onCancel={() => endFiling(false)}
            onFile={fileFinding}
          />
        )}
      </main>
      <StatusBar>
        {openingShown.progress && doc.opening && (
          <OpeningProgress opening={doc.opening} inline cancel={openingShown.cancel && !openingInCentre} t={t} onCancel={doc.cancelOpen} fonts={openWaitsForFaces} />
        )}
        {/* The Japanese faces on their way with no open waiting for them, as after the interface turned to Japanese (#1124). */}
        {facesShown.shown && !(openingShown.progress && doc.opening) && <FacesProgress value={facesShown.value} t={t} />}
        {/* The bar's flexible middle: the message, and Undo while it is the
            last edit's (UT3). Kept mounted, as its live region must be in the
            page before its text; empty while a file opens. */}
        <StatusBarMessage
          // Each message is news, even in the same words ("Name changed." twice, a save refused twice).
          messageKey={messageKey(state)}
          action={
            !(openingShown.progress && doc.opening) && statusUndo !== null
              ? // A test id is a button's attribute, which the action's type leaves unnamed.
                {
                    label: t('undo'),
                    onClick: () => void undoOf(statusUndo),
                    'aria-describedby': statusQuiet ? statusTextId : besideNews ? statusEditId : undefined,
                    ...{ 'data-testid': 'status-undo' },
                  }
              : undefined
          }
        >
          {(openingShown.progress && doc.opening) || !status.text ? null : status.tone ? (
            // An error says so by its sign as well as its words; a message
            // that is only news is plain text, unlike the standing states.
            <Status tone={status.tone} id={statusTextId} aria-hidden={statusQuiet || undefined} data-testid="status">
              {statusShown(status)}
            </Status>
          ) : (
            // Shown, and said by the popup alone where one says it (#990).
            <span id={statusTextId} aria-hidden={statusQuiet || undefined} data-testid="status">
              {besideNews ? (
                <>
                  {besideNews.news}
                  {/* A mark between, not words: the same in each language. */}
                  <span aria-hidden="true" data-testid="status-edit">
                    {' · '}
                    <span id={statusEditId}>{besideNews.edit}</span>
                  </span>
                </>
              ) : (
                statusShown(status)
              )}
            </span>
          )}
        </StatusBarMessage>
        {/* The open's start and its end, said politely (P7). */}
        {/* What a move or a connection asks, said as it starts: the banner itself comes with its text (#1324). */}
        <span className="af-visually-hidden" aria-live="polite" data-testid="move-announced">
          {moving && !moving.dragged ? t(moving.connect ? CONNECT_PROMPTS[moving.connect] : 'movePrompt', { kind: kindName(moving.kind, t), identifier: moving.identifier }) : ''}
        </span>
        <span className="af-visually-hidden" aria-live="polite" data-testid="open-announced">
          {openAnnounced}
        </span>
        {/* The pattern's copy opened (TP14): said, as the canvas's name and the chip are not; whole, though only its name changed. */}
        <span className="af-visually-hidden" aria-live="polite" aria-atomic="true" data-testid="pattern-copy-announced">
          {shownCopySaid}
        </span>
        <span className="af-visually-hidden" aria-live="polite" data-testid="review-announced">
          {reviewAnnounced}
        </span>
        {hasFile && linkedUnread > 0 && (
          // The files the case cites, not read until the user chooses (SF2).
          <StatusBarButton onClick={() => setLinkedShown(true)} data-testid="linked-status">
            {t('linkedStatus', { count: linkedUnread })}
          </StatusBarButton>
        )}
        {hasFile && shownCopy && (
          // A pattern's copy shown (TP14): its diagram is read only.
          <Status data-testid="pattern-copy-shown">{shownCopyChip}</Status>
        )}
        {hasFile && pattern && (
          // A pattern file (W64): the pattern editor's commands are offered.
          <Status>
            <span data-testid="pattern-mode">
              {pattern.identifier
                ? t('patternModeNamed', { identifier: pattern.identifier, version: pattern.version ?? '' }).trim()
                : t('patternMode')}
            </span>
            <HelpTip label={t('aboutPatternMode')} text={t('patternModeTip')} data-testid="pattern-mode-tip" />
          </Status>
        )}
        {hasFile && (doc.problems || problemsFreshness === 'checking' || doc.problemsUnread) && (
          // The counts open the Problems panel (P8). After an open they come
          // with the problem list, after the diagram (RS7); a list that
          // could not be read is said to be.
          <StatusBarButton
            tone={
              problemsFreshness === 'checking'
                ? undefined
                : !doc.problems
                  ? 'error'
                  : doc.problems.counts.errors > 0
                    ? 'error'
                    : doc.problems.counts.warnings > 0
                      ? 'warning'
                      : undefined
            }
            title={problemsFreshness === 'checking' ? t('checkingTip') : t('problemsShow')}
            onClick={() => showPanel('problems')}
            data-testid="problem-counts"
          >
            {/* The list being made again: its counts wait for it (RS10). */}
            {problemsFreshness === 'checking'
              ? t('checking')
              : !doc.problems
                ? t('problemsUnread')
                : t('findings', { errors: t('countErrors', { count: doc.problems.counts.errors }), warnings: t('countWarnings', { count: doc.problems.counts.warnings }) })}
          </StatusBarButton>
        )}
        {hasFile && hiddenMarks.count > 0 && (
          // The filters hide errors or warnings that would mark the diagram
          // (PL4): said, since the filters are kept from one session to the next.
          <StatusBarButton tone={hiddenMarks.error ? 'error' : 'warning'} title={t('problemsHiddenTip')} onClick={() => showPanel('problems')} data-testid="problems-hidden">
            {t('problemsHidden', { count: hiddenMarks.count })}
          </StatusBarButton>
        )}
        {hasFile && fileReadOnly !== null && (
          // A label that opens what it means, and the import that makes an
          // editable case of it (GF-2), beside it (no sentence in the frame).
          <Popover
            label={t('aboutReadOnlyFile')}
            placement="top"
            trigger={<StatusBarButton data-testid="read-only">{t('readOnlyFile')}</StatusBarButton>}
          >
            {(close) => (
              <div className="af-read-only-popup" data-testid="read-only-popup">
                <p>{t(fileReadOnly)}</p>
                <Button
                  onClick={() => {
                    close();
                    startImport();
                  }}
                  data-testid="read-only-import"
                >
                  {t('importGsnMenu')}
                </Button>
              </div>
            )}
          </Popover>
        )}
        {/* Each that is unsaved, named apart, so neither hides the other (SG5 of the agent save plan). */}
        {modified && (
          <Status data-testid="modified">
            {t('modified')}
          </Status>
        )}
        {reviewModified && (
          // A file open read-only (GF-1) refuses Save (#1027): its review is kept by Save Review.
          <Status title={t(reviewModifiedTip(fileReadOnly !== null, saveKeepsReview))} data-testid="review-modified">
            {t('reviewModified')}
          </Status>
        )}
        {hasFile && reviewAsk && reviewProgress && reviewState && (
          // The request's state, whatever panel is open (RP1): opens the
          // Review tab at the request.
          <ReviewStatus
            shown={{ id: reviewAsk.id, kind: reviewKind, state: reviewState, checked: reviewProgress.checked.size, total: reviewProgress.nodes.length }}
            t={t}
            onOpen={() => showPanel('review')}
          />
        )}
        {viewport && diagram && <Status data-testid="zoom">{t('zoom', { percent: Math.round(viewport.scale * 100) })}</Status>}
      </StatusBar>
      {agentsShown && agents && (
        <AgentsDialog
          agents={agents}
          t={t}
          time={(at) => new Date(at).toLocaleTimeString(language)}
          onSet={setAgentsOn}
          challenges={agentChallenges}
          onChallenges={setAgentChallenges}
          findingsCap={findingsCap}
          onFindingsCap={setFindingsCap}
          saveOnAccept={saveOnAccept}
          onSaveOnAccept={savesOnAccept ? setSaveOnAccept : undefined}
          onCopy={(code) => {
            // Said either way: a copy that fails leaves an older code to paste (#1121).
            // The dialog says it beside the Copy too (#1133).
            // Whether it was copied is settled first, so the status line cannot change it.
            const copied = (navigator.clipboard ? navigator.clipboard.writeText(code) : Promise.reject(new Error('no clipboard'))).then(
              () => true,
              () => false,
            );
            void copied.then((done) => {
              doc.say({ kind: 'pairingCopied', copied: done });
              // Given to the agent from now: the wait for it to answer starts again (#1465).
              if (done) core?.agents?.codeCopied?.();
            });
            return copied;
          }}
          server={agentServer}
          web={core?.agents?.web ?? true}
          onCopySetup={(text, client) => {
            // What the user pastes next is what was copied, or they are told it was not.
            const copied = (navigator.clipboard ? navigator.clipboard.writeText(text) : Promise.reject(new Error('no clipboard'))).then(
              () => true,
              () => false,
            );
            void copied.then((done) => doc.say({ kind: 'setupCopied', client, copied: done }));
            return copied;
          }}
          onOpenFile={
            core?.agents?.openFile
              ? (which) => {
                  // The shell opens it; the status line says whether it could.
                  core.agents?.openFile?.(which).then(
                    () => doc.say({ kind: 'agentFileOpened', which, opened: true }),
                    () => doc.say({ kind: 'agentFileOpened', which, opened: false }),
                  );
                }
              : undefined
          }
          onFollowInstall={(link, which) => {
            // The system hands the link to the client, which asks the user (#1321). Through a new browsing context,
            // never this page's: a navigation of the page would ask to leave it while the case has unsaved changes,
            // and in a browser with no program for the link could take the page, and the case, to an error page.
            window.open(link, '_blank', 'noopener,noreferrer');
            doc.say({ kind: 'agentInstallAsked', which });
          }}
          // Through a new browsing context, as an install link: the page, and the case, stay whatever the browser does.
          onDownload={(link) => void window.open(link, '_blank', 'noopener,noreferrer')}
          // The build's own release, but for the browser tests, whose build is stamped with none.
          release={import.meta.env.MODE === 'e2e' ? (new URLSearchParams(location.search).get('agentsRelease') ?? undefined) : undefined}
          releaseLink={(href) => productOpener.link(href)}
          onWithdrawLibrary={(client) => {
            const link = core?.agents;
            if (!link) return;
            link.withdrawLibrary(client).then(setAgents, () => {
              link.state().then(setAgents, () => undefined);
            });
          }}
          onWithdrawAlways={(client) => {
            const link = core?.agents;
            if (!link) return Promise.resolve(false);
            const shown = clientName(agents.clients.find((each) => each.name === client)?.title ?? client, t);
            // Kept per user as the shell has it once withdrawn, as Always was kept (DL7, #1280): the page's storage
            // follows the shell, so a withdrawal is never undone by the setting handed over again.
            const kept = (state: Agents) => {
              setAgents(state);
              const withdrawn = !state.always.includes(client);
              if (withdrawn) saveAgents({ on: state.on, always: state.always });
              doc.say({ kind: 'agentAlwaysStopped', client: shown, stopped: withdrawn });
              return withdrawn;
            };
            // In turn with the setting handed over, which would give it back.
            return agentsInTurn(() => link.withdrawAlways(client))
              .then(kept, () =>
                // Not answered: the shell is read again; a core started in place of one that stopped has it as the
                // page last gave it, without the client (#1280).
                link.state().then(kept, () => {
                  doc.say({ kind: 'agentAlwaysStopped', client: shown, stopped: false });
                  return false;
                }),
              );
          }}
          onClose={() => setAgentsShown(false)}
        />
      )}
      {/* Mounted from the start, so its live region is in the page before
          its text (DATUM decision 0033); F6 reaches its actions. */}
      <Notice
        open={reviewFinished !== null || shownNews.length > 0}
        label={t('agentNoticeLabel')}
        onDismiss={dismissAgentNews}
        actions={[
          { label: t('agentNoticeLater'), onClick: dismissAgentNews },
          { label: t('agentNoticeView'), onClick: viewAgentNews, primary: true },
        ]}
      >
        {/* A request finished: one Notice in place of what each filing would say (RP11). */}
        {reviewFinished ? t(reviewFinished.kind === 'challenge' ? 'challengeStatusFinished' : 'reviewStatusFinished', reviewFinished) : noticeText(shownNews, t, newsNames)}
      </Notice>
      <AboutDialog open={aboutShown} t={t} desktop={inDesktop()} openSource={productOpener.link(SOURCE)} onClose={() => setAboutShown(false)} />
      <AgentAskDialog ask={agents?.asks[0] ?? null} caseName={fileName ?? ''} t={t} onAnswer={answerAgent} />
      {/* Over the window until the core is ready and the shell has said whether it opens a file (#1110). */}
      {progress &&
        createPortal(
          <StartupSplash
            progress={progress}
            ready={core !== null && asked}
            failure={state.kind === 'failed' ? { code: state.code, detail: state.detail } : null}
            t={t}
            language={language}
            theme={theme === 'system' ? undefined : theme}
            page={document.getElementById('root')}
          />,
          document.body,
        )}
    </DatumRoot>
  );
}
