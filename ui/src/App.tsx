import { composing } from './shared/composing';
import { createRef, useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type DragEvent } from 'react';
import { createPortal } from 'react-dom';
import { AgentAskDialog } from './agents/AgentAskDialog';
import { AboutDialog, SOURCE } from './shell/AboutDialog';
import { PanelSizesDialog } from './shell/PanelSizesDialog';
import { ShortcutsDialog } from './shell/ShortcutsDialog';
import { WhatsNewDialog } from './shell/WhatsNewDialog';
import { changelogWhenIdle } from './shell/whatsNew';
import { inDesktop } from './core/tauriCore';
import { ArgumentNavigator } from './diagram/ArgumentNavigator';
import { StartupSplash } from './shell/StartupSplash';
import type { StartProgress } from './core/startProgress';
import { AskReviewDialog } from './review/AskReviewDialog';
import { challengeable, findingOpen } from './review/challenges';
import { AgentsDialog } from './agents/AgentsDialog';
import { useAgents } from './agents/useAgents';
import { clientName } from './agents/agentNames';
import { noticeTarget, noticeText, waitingNews } from './agents/agentNotice';
import { agentsButtonState } from './agents/agentsButton';
import { connectedAgent, sessionsAsking } from './agents/agents';
import type { ContractTable } from './core/Core';
import { ExportPageDialog } from './export/ExportPageDialog';
import { loadReading } from './export/exportReading';
import { ExportSvgDialog, moduleFiles, shownModuleLanguage } from './export/ExportSvgDialog';
import { NO_SPLIT, loadSplit, viewKey } from './export/exportSplit';
import { useExports } from './export/useExports';
import { DiagramCanvas, useKept, ZOOM_STEP, type LinkPointed, type ProblemPointed, type TermPointed } from './canvas/DiagramCanvas';
import { useViewport } from './canvas/useViewport';
import type { TextOutcome } from './properties/textDraft';
import type { AcpKind, AcpMark, CseClaim, Core, DiagramEdge, DiagramNode, ElementKind, LineEnds, ModuleTargets, MultiplicityChoices, MultiplicityKind, NodeKind, OutlineRow, Problem, TextField, TextStyle } from './core/Core';
import { addItems, awayItems, moreAddItems, citerNames, contractOffered, reasonPhrase, publicOffered, refusalText } from './diagram/addMenu';
import { AwayDialog, type AwayAsk } from './modules/AwayDialog';
import { ConnectDialog, type ConnectMode } from './diagram/ConnectDialog';
import { AddCoveredDialog, type CoverAsk } from './panels/AddCoveredDialog';
import { coveredRows } from './properties/Covers';
import { CiteEvidenceDialog, citableName, type CiteAsk } from './panels/CiteEvidenceDialog';
import { promotionOf, promotionSaid } from './modules/moduleSharing';
import { MoveToModuleDialog } from './modules/MoveToModuleDialog';
import { ReferenceDialog, referenceOffered, type ReferenceAsk } from './panels/ReferenceDialog';
import { canvasRows, rowLine } from './canvas/rows';
import { boundsOf, copyToShow, describedAcps, edgeKey, findEdge, inRoom, isDrawn, type ProblemMarkSeverity } from './canvas/draw';
import { behindSelection, citedName, ElementProperties, type EvidenceShown, type MarkOutcome, type MarksShown, type PublicInto } from './properties/ElementProperties';
import type { FurtherDescriptionEdits } from './properties/FurtherDescriptions';
import { PatternProperties, type ParameterActions } from './patterns/PatternProperties';
import { ContractModuleDialog, contractMenuReason } from './modules/ContractModuleDialog';
import { ENGLISH_ONLY, nameWrittenIn, type LanguageAction, type LanguageSource } from './languages/languages';
import { ModuleDialog, freshModuleName } from './modules/ModuleDialog';
import { UntaggedDialog } from './languages/UntaggedDialog';
import { SecondLanguageDialog } from './languages/SecondLanguageDialog';
import { sideOf, switched, type LanguageSide } from './languages/languageView';
import { useCaseLanguages } from './languages/useCaseLanguages';
import { useLanguageKey } from './languages/useLanguageKey';
import { PATTERN_UNREAD, PATTERN_UNREADABLE } from './patterns/patternUse';
import { PatternDialog, patternFileName, patternIdentifier, type PatternAsked } from './patterns/PatternDialog';
import { ProblemsPanel, problemElementName, problemName, problemNameLanguage, shown } from './panels/ProblemsPanel';
import { focusDetailsField } from './properties/detailsField';
import { RefusalWordsContext } from './properties/TextProperty';
import { samePlace, textsOnWay, unappliedTexts, type FieldPlace } from './properties/keptDraft';
import { textGone } from './properties/textGone';
import { focusCanvas, returnToField, secondField, typedField, typeIntoSoon, type TypedField } from './properties/fieldFocus';
import { wordProblemQuoting } from './i18n/problems';
import { problemWords } from './panels/problemWords';
import { CsePanel, acpModule, claimTarget, rowModule, type CseActions } from './panels/CsePanel';
import { cseCsv } from './panels/cseExport';
import { LegendPanel, useLegend } from './diagram/LegendPanel';
import { EvidencePanel } from './panels/EvidencePanel';
import { LinkedFilesDialog, LinkedSaveDialog } from './modules/LinkedFilesDialog';
import { useLinkedFiles } from './modules/useLinkedFiles';
import { useCaseExplorer, FILE_ROW } from './modules/useCaseExplorer';
import { useTurns } from './shell/useTurns';
import { useSaveGuard } from './shell/useSaveGuard';
import { NewVersion, RELOAD_CLOSE_MS, ReloadDialog } from './shell/NewVersion';
import { useSiteUpdate } from './shell/useSiteUpdate';
import { ImportDialog } from './modules/ImportDialog';
import { RecoveryDialog, UnreadCopyDialog } from './shell/RecoveryDialog';
import { keptTimes } from './review/keptTimes';
import { ReportWaitingDialog } from './review/ReportWaitingDialog';
import { BesideReviewDialog, LosingDialog, UnappliedTextDialog, ReplaceReviewDialog, UnsavedDialog } from './shell/UnsavedDialog';
import { reviewMarkdown } from './review/reviewMarkdown';
import { findingsCsv, findingsMarkdown } from './review/findingsExport';
import { reviewName } from './core/reviewFile';
import { acceptNeededWords, AcceptProposalDialog, ProposalBanner, RejectProposalDialog } from './review/ProposalBanner';
import { undoable } from './shell/statusUndo';
import { messageKey, nameWords, packageNamed, saidAtControl, statusShown, statusWords } from './shell/statusWords';
import {
  AnchoredTooltip,
  type AnchorRect,
  Button,
  Consequence,
  ContextMenu,
  DatumRoot,
  HelpTip,
  MenuItem,
  MenuSection,
  MenuSeparator,
  PanelBottomClose,
  PanelBottomOpen,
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
  Tree,
  Workspace,
  type ContextMenuSource,
  type WorkspaceCopy,
  type TableSort,
  type WorkspaceDock,
  type WorkspaceHandle,
  type WorkspaceLayout,
  type WorkspaceMeasure,
} from './design';
import { initialTheme, nameList, translate, translateWith, type Language, type MessageKey, type ThemeChoice } from './i18n/messages';
import { applyTyped } from './shared/applyTyped';
import { quoting, slot } from './shared/caseText';
import type { CentreView, CentreViewActions, ViewWork } from './shared/centreView';
import {
  choosePanels,
  isPanel,
  listedPanels,
  keptLayout,
  loadDevelopment,
  loadHideRecent,
  loadSharedOnce,
  loadLayout,
  panelsSizable,
  loadPanels,
  loadProblemFilters,
  loadTheme,
  panelOn,
  saveDevelopment,
  saveHideRecent,
  saveLanguage,
  saveSharedOnce,
  saveLayout,
  savePanels,
  saveProblemFilters,
  saveTheme,
  shownLayout,
  viewShown,
  type PanelChoices,
  type PanelId,
  type ProblemFilters,
} from './shell/layout';
import { holdsNotices, requestWhat, withDescriptions } from './review/reviewRequest';
import { ReviewStatus } from './review/ReviewStatus';
import { ReviewRequestStrip } from './review/ReviewRequestStrip';
import { useReviewRequest } from './review/useReviewRequest';
import { useProposals } from './review/useProposals';
import { useFindings } from './review/useFindings';
import { useDiagramHistory } from './shell/useDiagramHistory';
import { useFilterSteps } from './shell/useFilterSteps';
import { editShortcut, findShortcutOf, isNewCaseShortcut, isOpenShortcut, saveShortcutOf } from './shell/shortcuts';
import { MenuBar, REPORT_PROBLEM } from './shell/MenuBar';
import { ancestors, lineByNodes, lineName, opensOnModules, outlineTree, rowName, type LineEnd, type ProblemCount } from './diagram/outline';
import { UsePatternDialog } from './patterns/UsePatternDialog';
import { INSTANTIATE_UNREAD, instantiateOffered } from './patterns/instantiate';
import { PatternsPanel } from './patterns/PatternsPanel';
import { usePatternLibrary } from './patterns/patternLibrary';
import type { FurtherPatterns } from './patterns/shipped';
import type { PackageShown } from './properties/PackageProperties';
import { report, reportReads } from './testHook';
import { FindPanel } from './find/FindPanel';
import { packageOf, panelOf, selectedBy } from './find/results';
import { useFind } from './find/useFind';
import { useFreshness } from './shell/checking';
import { ballsOffered, choiceOffered, choiceRemovalOffered, markOffered } from './patterns/patternEditor';
import { usePatternUse } from './patterns/usePatternUse';
import { useCse, useDetails, useEditLanguages, useEvidence, useGlossary, useGuidelines, useProposing, useReview, useTermUses } from './document/reads';
import { useDocument } from './document/useDocument';
import type { DocumentState, EditShown } from './document/documentState';
import { addressOpener } from './shared/openAddress';
import { openItems } from './shell/openItems';
import { hrefOf } from './shared/addresses';
import { drawnName, kindName, saidBeside } from './shared/nodeNames';
import { FindingDialog } from './review/FindingDialog';
import { PacketDialog } from './review/PacketDialog';
import { reviewersOf } from './review/reviewer';
import { useReviewer } from './review/useReviewer';
import { reviewModifiedTip } from './shell/saveWords';
import { proposalSummary } from './review/proposalWords';
import { ConfirmAllDialog } from './review/ConfirmAllDialog';
import { acceptedWith, findingWaits, toConfirm } from './review/reviewQueue';
import { itemKey, ReviewPanel, type ReviewActions, type ReviewReveal } from './review/ReviewPanel';
import { RecordedAs, ReviewerNameDialog } from './review/ReviewerDialog';
import { acceptedOn, touching, type TermName } from './review/proposalWords';
import { elementName } from './i18n/problems';
import { GuidelinesPanel, type GuidelineReveal, type GuidelinesOrder } from './panels/GuidelinesPanel';
import { AddTermDialog } from './panels/AddTermDialog';
import { GlossaryPanel, termLabel, termLabelLanguage, termPlace, type GlossaryActions, type GlossaryReveal, type TermMade } from './panels/GlossaryPanel';
import { definitionOf, hasTerms, statementTerms } from './panels/terms';
import { Welcome, type WelcomeChoice } from './shell/Welcome';
import { ContractTableView } from './modules/ContractTableView';
import { useImport } from './modules/useImport';
import { ZoomBar } from './diagram/ZoomBar';
import { useMoving } from './diagram/useMoving';
import {
  REMOVE, OPEN_ADDRESS, SHOW_ACP, REMOVE_ACP, REMOVE_ACP_ARGUMENT, REMOVE_LINE, LINK_ACP, MOVE, MOVE_HERE, MOVE_CANCEL, CONNECT, CONNECT_CHILD, CITE_EVIDENCE,
  MOVE_TO_MODULE, JOIN_SUPPORT, JOIN_CONTEXT, SELECT_LINE, UNDEVELOPED, NEW_MODULE, NEW_MODULE_INSIDE, ARCHITECTURE_VIEW, WHOLE_CASE, CASE_MODULES,
  RENAME_MODULE, RENAME_CASE, NEW_GLOSSARY, RENAME_GLOSSARY, REMOVE_MODULE, REMOVE_PATTERN, NEW_CONTRACT_MODULE, UNINSTANTIATED, ADD_CHOICE, REMOVE_CHOICE, PUBLIC, CONTRACT,
  MULTIPLICITY_CHOICE, CHALLENGE, DEFEAT, AWAY, MODULE_REFERENCE, ACP, ACP_NODE, ASK_REVIEW, ASK_CHALLENGE, USE_PATTERN, INSTANTIATE, type AddMenu,
} from './diagram/menuItems';
import { selectionMenuItems } from './diagram/selectionMenuItems';
import { OpeningProgress, openingLabel, useOpeningShown } from './shell/OpeningProgress';
import { FacesProgress, useFacesShown, useFacesWaiting } from './shell/FacesProgress';
import type { FacesWait } from './core/facesOnDemand';
import { PATTERN_BYTES_MAX, REPORT_BYTES_MAX, readCapped, reportTooLarge } from './shell/fileCaps';

// The page: the workspace and what is in it. What it shows comes from two
// places: the open document's answers from the core (useDocument.ts), and the
// view of the canvas and its selection (canvas/useViewport.ts).

/** The architecture view's canvas opens no menu and removes nothing (CA13). */
const noMenu = () => undefined;
const noRemoval = () => undefined;
// How long the pointer rests on a use of a term before its definition shows
// (L5): chosen in the spike over DATUM's 600 ms, since the definition is what
// pointing at a term is for.
const TERM_DELAY_MS = 300;
/** How long the pointer rests on a web address drawn in a node before the address shows (#1038, CS6). */
const LINK_DELAY_MS = 600;
/** Each panel's name, in View ▸ Panels and its dock's name, and inside a sentence. */
const PANEL_WORDS: Record<PanelId, [MessageKey, MessageKey]> = {
  find: ['findPanel', 'findInText'],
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
/** What the banner says while a connection is chosen, by its side. */
const CONNECT_PROMPTS: Record<ConnectMode, MessageKey> = { other: 'connectPrompt', first: 'connectFirstPrompt', child: 'connectChildPrompt' };

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The diagram among the views of the centre: what every one returns to. */
const DIAGRAM = 'diagram';

/** The id of the name, in the status bar's chip, of the pattern's copy shown. */
const COPY_NAME_ID = 'af-pattern-copy-name';

/**
 * The application. `progress`, the start's (#1110), shows the startup
 * splash over it until the core is ready; without it, as in the tests that
 * render the application, there is none.
 */
export function App({
  start,
  initialLanguage,
  views,
  patterns,
  progress,
  japaneseProgress,
  facesWait,
}: {
  start: (language: Language) => Promise<Core>;
  initialLanguage: Language;
  /** The views of the centre (views.ts), the same while the application runs. */
  views: readonly CentreView[];
  /** Further patterns that ship with the application, the same while it runs. */
  patterns?: FurtherPatterns;
  progress?: StartProgress;
  /** The Japanese faces fetched after the start (#1124). */
  japaneseProgress?: StartProgress;
  /** Whether the diagram waits for them, which an open then says (#1124). */
  facesWait?: FacesWait;
}) {
  const [language, setLanguage] = useState<Language>(initialLanguage);
  const [layout, setLayout] = useState<WorkspaceLayout>(loadLayout);
  const [theme, setTheme] = useState<ThemeChoice>(() => initialTheme(location.search, loadTheme()));
  const input = useRef<HTMLInputElement>(null);

  // View ▸ Hide recent files (#1899). Where the choice could not be kept, it
  // is said until one is.
  const [hideRecent, setHideRecent] = useState(loadHideRecent);
  const [recentChoiceUnsaved, setRecentChoiceUnsaved] = useState(false);
  const changeHideRecent = (on: boolean) => {
    setHideRecent(on);
    setRecentChoiceUnsaved(!saveHideRecent(on));
  };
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
  const { core, state, diagram, outline, descriptions, packages, fileName, recent, reading, asked, history, opened } = doc;
  const visibleRecent = hideRecent ? [] : recent;
  // A link of Element Properties asks that the canvas take the focus once the
  // package it shows is shown (`focusWhenShown`, #877). Any other diagram
  // asked for since, or another file, takes that back: the diagram arriving
  // later must not take the focus from where the user went (#883 review).
  const focusOnShow = useRef<{ package: string | null } | null>(null);
  // The view in place of the diagram (views.ts), such as the overview (#1488).
  // Held with the file it was chosen for, so another file opens in its
  // diagram. An element or a package shown from elsewhere is shown in the
  // diagram, which comes back for it, also when it was the one shown or
  // selected already.
  const [centre, setCentre] = useState<{ view: string; of: typeof opened } | null>(null);
  // What each view does when an entry of its in a menu is chosen (IV6).
  const [viewActions] = useState(() => new Map(views.map((each) => [each.id, createRef<CentreViewActions>()])));
  // What each view holds that is not saved, by its id: of the file it was
  // said for alone, as another starts every view anew.
  const hasDiagram = diagram !== null;
  const [viewWorks, setViewWorks] = useState<{ of: typeof opened; works: ReadonlyMap<string, ViewWork> } | null>(null);
  const works = useMemo(() => (hasDiagram && viewWorks?.of === opened ? [...viewWorks.works.values()] : []), [hasDiagram, viewWorks, opened]);
  // The same for a view as long as the file is open, so that it may be what an effect of the view's depends on.
  const viewHolds = useMemo(
    () =>
      new Map(
        views.map(({ id }) => [
          id,
          (work: ViewWork | null) =>
            setViewWorks((now) => {
              const held = now?.of === opened ? now.works : new Map<string, ViewWork>();
              if ((held.get(id) ?? null) === work) return now;
              const works = new Map(held);
              if (work) works.set(id, work);
              else works.delete(id);
              return { of: opened, works };
            }),
        ]),
      ),
    [views, opened],
  );
  const showPackage = (id: string | null) => {
    setCentre(null);
    focusOnShow.current = null;
    return doc.showPackage(id);
  };
  const showArchitecture = (id: string | null) => {
    setCentre(null);
    focusOnShow.current = null;
    return doc.showArchitecture(id);
  };
  useEffect(() => {
    focusOnShow.current = null;
  }, [opened]);
  const view = useViewport(diagram, opened);
  const { viewport, selected, setSelected, centreSize, moveView, onCentreSize, fitAll, zoomBy, selectAndShow: selectInView, refitIfFitted, keepPlace, followEdit } =
    view;
  const selectAndShow = (id: string) => {
    setCentre(null);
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
  const [editLanguages, takeEditLanguages, languagesOf] = useEditLanguages(core, diagram, opened);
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
  const { value: review, checking: reviewChecking, at: reviewAt, reviews } = useReview(core, diagram, doc.problems?.reviewRevision ?? null, opened, doc.rebased, doc.reviewsNow);
  // Help ▸ About (MB7).
  const [aboutShown, setAboutShown] = useState(false);
  const [whatsNewShown, setWhatsNewShown] = useState(false);
  // Read once the start is over (#1577).
  const started = core !== null;
  useEffect(() => (started ? changelogWhenIdle() : undefined), [started]);
  const [shortcutsShown, setShortcutsShown] = useState(false);
  const [panelSizesShown, setPanelSizesShown] = useState(false);
  const [sizable, setSizable] = useState(false);
  // A profile's passes, as the catalogue gives them: the Review tab's Checked
  // counts a node once each has filed, as the request strip does (RP2).
  const profilePasses = useCallback(
    (profile: string) => {
      const catalogue = guidelines && guidelines !== 'unavailable' ? guidelines : null;
      return catalogue?.profiles.find((each) => each.id === profile)?.passes.map((pass) => pass.id) ?? null;
    },
    [guidelines],
  );
  // Agents over MCP (milestone 5): the setting, the questions, what an agent filed (DL5 to DL10).
  // What the ACPs' descriptions, which have no row, are called (R17).
  const described = useMemo(() => new Map(descriptions.map((each) => [each.id, each.identifier])), [descriptions]);
  const agentLink = useAgents(core, { opened, state, review, outline, described, passesOf: profilePasses, language, t, doc });
  const { agents, news: agentNews, now } = agentLink;
  const selectedElement = details?.type === 'element' ? details.element : null;
  // The details shown are of a node no longer selected, while the selected
  // one's are read (#737): nothing is filed on it, nor its packet opened.
  const detailsBehind = details !== null && behindSelection(details, selected);
  const selectedFindings =
    selectedElement && review ? review.findings.filter((finding) => finding.node.id === selectedElement.id && findingOpen(finding)) : [];
  // The user's name for reviews (FI5, RT10): shown and set at the top of the
  // Review tab, and asked for before anything is recorded with none (#1925).
  const reviewer = useReviewer();
  // The files the case cites by `href` (SF2 of docs/roadmap/modular-files.md).
  const linkedFiles = useLinkedFiles(core, { opened, diagram, fileName, doc });
  const recordedAs = <RecordedAs name={reviewer.name} t={t} onChange={reviewer.startNaming} />;
  // View ▸ Development mode (DL18): the review packet is shown only while it
  // is on, and turning it off closes the packet's dialog.
  const [development, setDevelopmentOn] = useState(loadDevelopment);
  const setDevelopment = (on: boolean) => {
    setDevelopmentOn(on);
    saveDevelopment(on);
    if (!on) findings.closePacket();
  };
  const nodeName = (id: string) => {
    const row = outline.find((candidate) => candidate.id === id && !candidate.reference);
    return row ? elementName({ id: row.id, identifier: row.identifier, kind: row.kind }, language) : (described.get(id) ?? id);
  };
  // A pass of a profile in words: its name, or the whole profile (PK7).
  const passName = (profile: string | null | undefined, pass: string | null) => {
    if (pass === null) return t('packetOnePass');
    const catalogue = guidelines && guidelines !== 'unavailable' ? guidelines : null;
    return catalogue?.profiles.find((each) => each.id === profile)?.passes.find((each) => each.id === pass)?.displayName ?? pass;
  };
  // Filing and answering findings, and marking a pass (FI8, FI9, PK7).
  const findings = useFindings({ core, opened, diagram, review, reviews, history, onTakenBack: (id) => setReviewReveal({ kind: 'finding', id, inPlace: true }), onConfirmedAll: (id) => setReviewReveal({ kind: 'finding', id, inPlace: true, only: true }), selectedElement, detailsBehind, recording: reviewer.recording, passName, nodeName, guidelines, openGuideline, followEdit, language, t, doc });
  const { startFiling, marking, selectedName, filing, packetFor } = findings;
  // False once File ▸ Close is chosen, which leaves `opened` as it was.
  const caseOpen = diagram !== null;
  // The review asked of the user's agents (DL16): asking, how far it has come, and its end.
  const reviewRequest = useReviewRequest(core, {
    opened,
    caseOpen,
    review,
    outline,
    diagram,
    selected,
    descriptions,
    fileName,
    agents,
    now,
    recording: reviewer.recording,
    nodeName,
    t,
    doc,
    onAsked: () => showPanel('review'),
  });
  const { reach: agentsReach, request: reviewAsk, kind: reviewKind, progress: reviewProgress, state: reviewState, start: startAskReview, asking } = reviewRequest;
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
  // A term, a category or a glossary named in a change, from the glossary shown (PP10);
  // a module, from the Case Explorer (W57 to W59).
  const termName: TermName = (id) => {
    for (const held of glossary?.packages ?? []) {
      if (held.id === id) return held.name === null ? null : { name: held.name, language: held.nameLanguage };
      const term = held.terms.find((each) => each.id === id);
      // As the Glossary lists it (#1586).
      if (term) return { name: termLabel(term), language: termLabelLanguage(term) ?? null };
      const category = held.categories.find((each) => each.id === id);
      if (category) return category.name === null ? null : { name: category.name, language: category.nameLanguage };
    }
    return null;
  };
  // The item chosen in the Review tab, by its key.
  const [reviewChosen, setReviewChosen] = useState<string | null>(null);
  // The proposals: the one open, what it changes, and deciding on it (PP3 to PP10, RT9).
  const { value: proposing } = useProposing(core, diagram);
  const { proposalOpen, proposingShown, proposedMarks, deciding, setDeciding, startProposal, closeProposal, saveOnAccept, setSaveOnAccept, savesOnAccept, acceptChain, rejectProposal, answeredOpen, leftOpen, undoDecision, undoCase, proposalActions } = useProposals({ core, opened, diagram, history, review, reviews, recording: reviewer.recording, termName, setSelected, showNode: (id) => showNodeLatest.current(id), guardSettled: (then, accepts) => guardSettled(then, undefined, false, accepts), followEdit, t, proposing, sayAt: (made, node) => setCanvasSaid({ made, node, at: null, package: null }), onReopened: (id) => setReviewReveal({ kind: 'proposal', id, inPlace: true, only: true }), chosen: review?.proposals.find((each) => itemKey('proposal', each.id) === reviewChosen)?.id ?? null, doc });
  const reviewActions: ReviewActions = {
    ...findings.findingActions,
    propose: proposalOpen ? null : (finding) => startProposal(finding?.id ?? null, finding?.node.id ?? null),
    proposals: proposalActions,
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
  const openFindings = review?.findings.filter((finding) => findingWaits(finding)).length ?? 0;
  // Those an agent said no longer apply, for the user to confirm (#1929), named apart in the tab.
  const confirming = review?.findings.filter(toConfirm).length ?? 0;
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
    packages: guidelines && guidelines !== 'unavailable' ? guidelines.packages : [],
    guidelineTitle: (id: string) => (guidelines && guidelines !== 'unavailable' ? (guidelines.guidelines.find((each) => each.id === id)?.title ?? null) : null),
    guidelineRule: (id: string) => (guidelines && guidelines !== 'unavailable' ? guidelines.guidelines.find((each) => each.id === id)?.shortRule || null : null),
    statement: (id: string) => outline?.find((row) => row.id === id && !row.reference)?.statement ?? null,
    statementLanguage: (id: string) => outline?.find((row) => row.id === id && !row.reference)?.statementLanguage,
    termName,
    nodeName: (id: string) => (outline?.some((row) => row.id === id && !row.reference) || described.has(id) ? nodeName(id) : null),
    identifiers: reviewIdentifiers,
  };
  const viewAgentNews = () => {
    const target = noticeTarget(shownNews);
    const wasFinished = reviewRequest.finished !== null;
    agentLink.forgetNews();
    reviewRequest.forgetFinished();
    if (target) setReviewReveal(target);
    if (target || wasFinished) showPanel('review');
  };
  const dismissAgentNews = () => {
    agentLink.forgetNews();
    reviewRequest.forgetFinished();
  };
  const newsNames = {
    client: (client: string) => clientName(client, t),
    node: (id: string) => {
      const row = outline.find((candidate) => candidate.id === id);
      if (row) return elementName({ id: row.id, identifier: row.identifier, kind: row.kind }, language);
      // An agent files against the case (AU5): while a proposal that
      // removes the node is shown, it is named as it was filed against.
      return described.get(id) ?? review?.findings.find((finding) => finding.node.id === id)?.filedAgainst.identifier ?? id;
    },
  };
  const [glossarySelected, setGlossarySelected] = useState<string | null>(null);
  const [glossaryReveal, setGlossaryReveal] = useState<GlossaryReveal | null>(null);
  const forgetReveal = useCallback(() => setGlossaryReveal(null), []);
  // Add term's dialog, drawn here and not in the Glossary tab, which is made
  // anew where a narrower or wider window puts it in another dock, and would
  // take the dialog and what is typed in it along (#1243); and the term it
  // added, whose definition the tab leaves ready to type in.
  const [addingTerm, setAddingTerm] = useState(false);
  const [termMade, setTermMade] = useState<TermMade | null>(null);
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
  const library = usePatternLibrary(core, viewShown(measure, 'patterns'), language, patterns);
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
    onLocation: (id, resource, text, shared, language, onMade) => doc.setLocation(id, resource, t('evidence'), text, followEdit, shared, language, onMade),
    onArtifact: (id, artifact, field, text, shared, language, onMade) => doc.setArtifact(id, artifact, t('evidence'), field, text, followEdit, shared, language, onMade),
    onCite: (id) => void openCite(id),
    onShowEvidence: (id) => showCiterLatest.current(id),
    onStopCiting: (id, element, said) => doc.stopCiting(id, element, followEdit, said),
    onCovers: (id, artifact, key, version, said, onMade) => doc.setCovers(id, artifact, { key, name: null, language: null, version }, followEdit, said, onMade),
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
  const keepProblemFilters = useCallback((filters: ProblemFilters) => {
    saveProblemFilters(filters);
    setProblemFilters(filters);
  }, []);
  // A kind hidden, or shown again, is taken back by Undo where it was the last thing done (#2023).
  const filterSteps = useFilterSteps({ filters: problemFilters, apply: keepProblemFilters, history, settled: doc.settledHistory, done: doc.done, opened });
  const { change: filterProblems, undo: undoFilter, redo: redoFilter, made: filtersMade, any: anyFiltered } = filterSteps;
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
  // What is chosen in each, for Find: whether what a result opened still is.
  const [problemChosen, setProblemChosen] = useState<number | null>(null);
  const [problemReveal, setProblemReveal] = useState<{ revision: number; row: number } | null>(null);
  const forgetProblemReveal = useCallback(() => setProblemReveal(null), []);
  const termClicked = useRef<string | null>(null);
  // The case has changes that are not saved: the title and the status bar say so.
  const modified = diagram !== null && (history?.modified ?? false);

  // Edit ▸ Undo and Redo, with the view following each.
  const { redo: redoWith, addChoices, add, removal, remove: removeWith, setText: setTextWith } = doc;
  const { awayChoices, addAway: addAwayWith, addModuleReference: addReferenceWith } = doc;
  const { moveRefused, setUndeveloped: setUndevelopedWith, setUninstantiated: setUninstantiatedWith, setPublic: setPublicWith, clearAwayText: clearAwayTextWith, repair: repairWith, renumber: renumberWith } = doc;
  const { setSupportedByContract: setSupportedByContractWith } = doc;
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
  const { contractTable: contractTableOf } = doc;
  const { challengeChoices, challenge: challengeWith } = doc;
  const { defeatChoice, setDefeated: setDefeatedWith, clearDeclaration: clearDeclarationWith } = doc;
  // The last mark Element Properties says at its control as well as in the
  // status line (UT3): the revision it made, on the element `id`; set with
  // the status line's message.
  const [propertiesSaid, setPropertiesSaid] = useState<{ made: number; id: string } | null>(null);
  useEffect(() => {
    setPropertiesSaid(null);
  }, [opened]);
  /**
   * The undeveloped mark of a Goal or a Strategy set or cleared; the view keeps it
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
   * the away elements a narrowing reports, and `references`, the module
   * references it gives other goals, named; `atControl`, a popup at
   * the control says what it changed.
   */
  const setPublic = useCallback(
    async (id: string, isPublic: boolean, revision: number, identifier: string, about: NodeKind | null, module?: string, cited?: string, atControl = false, into?: PublicInto, references?: string): Promise<MarkOutcome> => {
      let made: number | null = null;
      const outcome = await setPublicWith(id, isPublic, revision, identifier, about, followEdit, module, cited, (at) => {
        made = at;
        if (atControl) setPropertiesSaid({ made: at, id });
      }, into, references);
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
    (id: string, field: TextField, text: string, about: NodeKind | null, marks?: string, language?: string, onMade?: (revision: number) => void, onRefused?: (code: string | null) => boolean) =>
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
  // A node's further descriptions (#1364): each edit and removal one
  // edit and one undo step, said in the status line with its Undo.
  const { furtherDescription: furtherDescriptionWith } = doc;
  const furtherDescriptions = useMemo<FurtherDescriptionEdits>(
    () => ({
      set: (id, about, key, place, text, language, onMade) => furtherDescriptionWith(id, { kind: 'set', key, place, text, language }, about, followEdit, onMade),
      remove: (id, about, key, place) => furtherDescriptionWith(id, { kind: 'remove', key, place }, about, followEdit),
    }),
    [furtherDescriptionWith, followEdit],
  );
  // The case's last change; an accept's proposals are undecided again with it (#1949).
  const undoCaseLatest = useRef(undoCase);
  undoCaseLatest.current = undoCase;
  const undo = useCallback((asked: number) => undoCaseLatest.current(asked), []);
  // Edit ▸ Undo and Ctrl+Z: straight after Accept, or Reject, and open next,
  // the decision rather than a change of the proposal it opened (RT9).
  const undoDecisionLatest = useRef(undoDecision);
  undoDecisionLatest.current = undoDecision;
  // Or the last decision on a finding (#1929), where the case was not edited
  // since. Each press waits for the one before: which change is the last is
  // known once that is answered, and a redo pressed after goes after.
  const takeBackLatest = useRef(findings.takeBack);
  takeBackLatest.current = findings.takeBack;
  const decisionOnItsWay = findings.onItsWay;
  const { say, editsDrawn, underWay, done, crossedSince, settledRevision } = doc;
  const { settledHistory: settledForUndo } = doc;
  const { inTurn, busy: undoesInTurn } = useTurns(() => say({ kind: 'editRefused', code: 'AF-REVIEW-011', about: null }));
  // What was done after the press is never what it takes back: where it is
  // the last, nothing is undone, and that is said. What it is pressed for is
  // known at the press: the decision on its way then, and the case or the
  // proposal shown then, never the other (#1997).
  // Whether each Undo waiting took something back, the last one last: a Redo
  // pressed after one that did not is of it, and makes nothing again (#1997).
  const undosMade = useRef<boolean[]>([]);
  const undoAsAsked = useCallback(() => {
    if (!undoesInTurn()) undosMade.current = [];
    const pressed = done();
    const filtered = filtersMade();
    const going = decisionOnItsWay();
    const crossed = crossedSince();
    inTurn(async () => {
      // Until it has: refused, not answered or stopped, it took nothing back.
      const mine = undosMade.current.push(false) - 1;
      const made = () => void (undosMade.current[mine] = true);
      const at = done() === pressed ? await settledRevision() : null;
      if (done() !== pressed) return editsDrawn().then(() => say({ kind: 'notUndone' }));
      // Shown another since, a decision made on that is not what it was
      // pressed for; the one the proposal was opened after still is.
      const now = crossed();
      const filter = now === null && anyFiltered() ? undoFilter(await settledForUndo(), filtered) : null;
      if (filter === 'later') return editsDrawn().then(() => say({ kind: 'notUndone' }));
      if (filter !== null) {
        made();
        // After what a command before it says, drawn late.
        await editsDrawn();
        return say({ kind: 'problemFilter', ...filter, redone: false });
      }
      const taken = now === null && (await takeBackLatest.current(undefined, () => done() === pressed && crossed() === null, going));
      const undone = taken || (await undoDecisionLatest.current(() => done() === pressed));
      if (undone === true) made();
      if (undone) return;
      if (at === null) say({ kind: 'editRefused', code: 'AF-REVIEW-011', about: null });
      else if (now !== null) {
        await editsDrawn();
        // Opened by the Undo before, which has said so.
        if (now === 'user') say({ kind: 'notUndone', crossed: true });
      }
      else if (await undo(at)) made();
    });
  }, [inTurn, undoesInTurn, undo, undoFilter, filtersMade, anyFiltered, settledForUndo, done, crossedSince, decisionOnItsWay, say, editsDrawn, settledRevision]);
  const canUndo = filterSteps.canUndo || findings.takesBack !== null || history?.canUndo === true;
  const canRedo = filterSteps.canRedo || history?.canRedo === true;
  // Undo of the edit that made `revision`, from the status line or a popup
  // at the control (UT3): only while it is still the last edit, once the
  // edits on their way are answered (a field left by the click, an Undo
  // pressed twice), so it never takes back another.
  const undoAsked = useRef(false);
  const undoOf = useCallback(
    async (revision: number) => {
      if (undoAsked.current) return;
      undoAsked.current = true;
      try {
        const past = await settledForUndo();
        if (past?.canUndo && past.revision === revision) await undo(revision);
      } finally {
        undoAsked.current = false;
      }
    },
    [settledForUndo, undo],
  );
  const redo = useCallback(() => {
    /** The kind of problem hidden, or shown again, made again where it is next; else the edit. */
    const again = async () => {
      const filter = redoFilter(await settledForUndo());
      if (filter === null) return redoWith(followEdit);
      await editsDrawn();
      say({ kind: 'problemFilter', ...filter, redone: true });
    };
    if (!undoesInTurn()) return filterSteps.canRedo ? again() : redoWith(followEdit);
    const crossed = crossedSince();
    inTurn(async () => {
      if (undosMade.current.pop() === false) return;
      // Once what is on its way is answered, a proposal opened among it.
      await settledRevision();
      if (crossed() === null) return again();
      await editsDrawn();
      say({ kind: 'notRedone' });
    });
  }, [inTurn, undoesInTurn, crossedSince, settledRevision, settledForUndo, editsDrawn, say, redoFilter, filterSteps.canRedo, redoWith, followEdit]);

  // The add menu while it is open: for a node or the empty canvas, at a point
  // in client coordinates, with the revision its choices are of. Another file
  // being read, or none open, closes it: its choices are of the file before.
  const [addMenu, setAddMenu] = useState<AddMenu | null>(null);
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
  // Each request for a menu: an answer to an earlier one is dropped.
  const menuRequest = useRef(0);
  // The Argument Navigator, while the menu is of one of its rows (#1299).
  const menuTree = useRef<Element | null>(null);
  // Moving a node, and connecting one: the places offered, and the change (W21, W47 to W50, W96).
  const { moving, setMoving, dragged, shownRevision, joinAsk, setJoinAsk, connectAsk, setConnectAsk, moveModuleAsk, setMoveModuleAsk, moduleMade, connectMade, connectable, childConnectable, canvasIfLost, finishConnect, moveMarks, moveTo, moveToLine, startMove, startConnect, chooseConnectFromList, endDrag } = useMoving({ diagram, outline, menuAt: addMenu?.at ?? null, setSelected, followEdit, drawnAt, menuRequest, t, doc });
  /**
   * Opens the menu of a node, or of the empty canvas, at a client point: the
   * node is selected first. It lists what can be added there and, for a
   * node, Remove; with nothing to list, it does not open.
   */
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
  }, [tableShown, shownPackage, contractTableOf, diagram?.revision, language, editLanguages?.reads]);
  // Also of a view a copy hides: agents read the file that is open, not the copy.
  const agentsRead = views
    .filter((each) => each.offered({ pattern: isPattern, copy: false }))
    .reduce((read, each) => (each.agentsRead ? translateWith(each.agentsRead, language, 'agentsRead', { case: read }) : read), fileName ?? '');
  const viewsOffered = diagram === null ? [] : views.filter((each) => each.offered({ pattern: isPattern, copy: shownCopy !== null }));
  const centreShown = (centre?.of === opened && viewsOffered.find((each) => each.id === centre.view)?.id) || null;
  /** A view by its id, or the diagram. */
  const showView = (id: string) => setCentre(id === DIAGRAM ? null : { view: id, of: opened });
  // The element a view selects while it stays: until it is the one selected,
  // no change on the way there leaves the view. Another choice made
  // meanwhile, or another file, ends the wait for it.
  const viewSelects = useRef<{ id: string | null; of: typeof opened } | null>(null);
  useEffect(() => {
    const asked = viewSelects.current;
    const coming = asked !== null && wanted.current?.view === true && wanted.current.id === asked.id;
    if (!coming) viewSelects.current = null;
    if (asked?.of === opened && (coming || asked.id === selected)) return;
    setCentre(null);
  }, [selected, navigatorRow, shownPackage, shownArchitecture, proposalOpen, opened]);
  // A place or an element to connect is chosen on the canvas, which nothing
  // may cover then: neither a view nor the contract table.
  useEffect(() => {
    if (moving === null) return;
    setCentre(null);
    setTableOf(null);
  }, [moving]);
  const viewVersion = `${diagram?.revision ?? 0}|${doc.problems?.revision ?? 0}|${doc.problems?.reviewRevision ?? 0}|${language}|${editLanguages?.reads ?? ''}`;
  // What covers the canvas, which stays as it was beneath it.
  const canvasCovered = tableShown || centreShown !== null;
  // The module shown has its top goal: a Goal that no support line reaches (#1453, MB2).
  // Another module's Goal drawn here is not its own (#1624).
  const hasTopGoal = useMemo(() => {
    if (!diagram) return false;
    const supported = new Set(diagram.diagram.edges.filter((edge) => edge.kind === 'supportedBy').map((edge) => edge.to));
    const challengers = new Set(diagram.diagram.edges.filter((edge) => edge.kind === 'challenge').map((edge) => edge.from));
    return diagram.diagram.nodes.some((node) => node.kind === 'goal' && node.away === null && node.package === null && !supported.has(node.id) && !challengers.has(node.id));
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
        // A Goal's or a Strategy's menu also sets or clears its undeveloped mark, where it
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
                details && (about === 'goal' || about === 'strategy') && details.undevelopedRefusal === null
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
    [addChoices, challengeChoices, awayChoices, defeatChoice, diagram, setSelected, moving, dragged, moveRefused, core, argumentPackages, shownContract, shownPackage, t, canvasModuleOffered, hasTopGoal, elementNothing],
  );
  /**
   * Opens the menu of a line at a client point: the line is selected first.
   * It lists what may challenge it; with nothing to list, it does not open.
   */
  const openLineMenu = useCallback(
    (edge: DiagramEdge, at: { x: number; y: number }, source: ContextMenuSource) => {
      const request = ++menuRequest.current;
      // In a read-only view a line can still show its ACPs. Never ask
      // for, or offer, an edit of that line.
      if (readOnlyView) {
        if (!diagram || !edge.acps.length) {
          if (elementOpenRef.current) elementNothing(null);
          return;
        }
        setSelected(edgeKey(edge));
        setAddMenu({
          revision: diagram.revision, parent: null, about: null, at, source, choices: [], reviewOnly: true,
          line: { relationship: edge.relationship, from: edge.from, to: edge.to },
          acpsOn: edge.acps.map((acp) => ({ claim: acp.claim, label: acp.label.text, argument: null })),
        });
        return;
      }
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
          // A tied argument stays: only the ACP is offered, and where a
          // reasoning the diagram does not show ties it, the menu says so.
          const held = argument?.held?.holding === 'reasoning' ? argument.held : null;
          return {
            claim: acp.claim,
            label: acp.label.text,
            argument: argument && argument.refusal === null ? argument.nodes.length : null,
            stays: held,
          };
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
    [challengeChoices, acpChoices, defeatChoice, multiplicityChoices, diagram, readOnlyView, setSelected, moving, moveRefused, isPattern, core, elementNothing],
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
          answer.nodes.length > 1 || answer.acps.length > 0 || answer.publications.length > 0 || answer.sharedAgain.length > 0 || answer.described.length > 0 || answer.references.length > 0;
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
        if (!answer) return;
        const changed = answer.references.length > 0 && !(withArgument && answer.argument !== null);
        removeAcpWith(relationship, claim, answer, withArgument, anchor, followEdit, changed ? (made) => setCanvasSaid({ made, node: anchor, at: null, package: null }) : undefined);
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
          answer.acps.length > 0 || answer.references.length > 0 ? (made) => setCanvasSaid({ made, node: null, at: where, package: shownIn }) : undefined,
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
  // The language switch's choice, which is declared below with the case's languages.
  const chooseLanguageRef = useRef<(side: LanguageSide) => void>(() => undefined);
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
    typeIntoSoon(wanted.field, chooseLanguageRef.current);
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
    if (wanted === null || !details || behindSelection(details, wanted)) return;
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
  // Use pattern… (W80, W81), Instantiate…, and the Patterns panel's (TP9).
  const { useAsk, setUseAsk, patternInput, patternRefusal, patternRequest, readPattern, patternUnreadable, startUsePattern, startInstantiate, previewPattern, patternOffered, whyNotUse, useFromLibrary, openFromLibrary } = usePatternUse({ core, opened, diagram, outline, caseOpen, isPattern, selected, proposalOpen, shownPackage, shownContract, readOnlyView, editReadOnly, library, guard: (then, read) => guardSettled(then, read), t, doc });
  const { applyPattern } = doc;
  // The register can still be showing the previous revision or case
  // language while a new answer is on its way. Its old locations must
  // never be offered as actions in a node's menu (CS5).
  const menuEvidence = evidence && evidence.revision === diagram?.revision && evidence.language === editLanguages?.reads ? evidence : null;

  // A file open read-only (GF-1) and a pattern's copy (TP14) are read, not
  // changed: a node's menu opens what its text holds (#1038, CS5), and in a
  // read-only file asks an agent to review or challenge it, where one can
  // be reached, and offers Select Line, which changes nothing (#1291). It
  // opens on nothing else, and not at all with nothing to offer.
  const openReviewMenu = (parent: string | null, at: { x: number; y: number }, source: ContextMenuSource, rowLine: string | null = null): boolean => {
    const node = parent ? diagram?.diagram.nodes.find((each) => each.id === parent) : undefined;
    if (!parent || !node || !diagram || proposalOpen) {
      elementNothing(null);
      return false;
    }
    const askable = agentsReach && fileReadOnly !== null && shownCopy === null && node.kind !== 'neutral' && node.kind !== 'choice';
    const opens = openItems(node, menuEvidence?.rows.find((row) => row.id === parent), hrefOf, t);
    if (!askable && rowLine === null && opens.items.length === 0 && opens.none === null) {
      elementNothing(null);
      return false;
    }
    menuRequest.current += 1;
    setSelected(parent);
    setMenuSelected(parent);
    setAddMenu({ revision: diagram.revision, parent, about: node.kind, at, source, choices: [], reviewOnly: true, askable, rowLine });
    return true;
  };
  /** A choice of the menu: a kind to add, Remove, or a step of a move. */
  const chooseMenu = (id: string) => {
    const menu = addMenu;
    setAddMenu(null);
    if (!menu) return;
    const point = menu.at ? { x: menu.at.x, y: menu.at.y, width: 0, height: 0 } : null;
    // Opened inside the choice, as a click opens a link (CS5).
    if (id.startsWith(OPEN_ADDRESS)) {
      const href = id.slice(OPEN_ADDRESS.length);
      if (menuOpen?.items.some((item) => item.href === href)) opener.open(href);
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
      if (goal) {
        const { label, references } = goal;
        linkAcpWith(relationship, ends, claim, { label, references }, menu.revision, followEdit, references.length > 0 ? (made) => setCanvasSaid({ made, node: ends.from, at: null, package: null }) : undefined);
      }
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
    if (id.startsWith(SHOW_ACP)) {
      const line = menu.line && diagram && findEdge(diagram.diagram, edgeKey(menu.line));
      const acp = line?.acps.find((item) => item.claim === id.slice(SHOW_ACP.length));
      if (acp) openAcp(acp);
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
      const references = !mark.isPublic && mark.narrowing ? citerNames(mark.narrowing.references, t) : '';
      // Where its module is held in others (W107): set in its own, or
      // cleared from the innermost that publishes it, so in every one.
      const modules = mark.publicIn;
      const at = modules && mark.isPublic ? modules.findIndex((each) => each.public) : 0;
      const into = modules?.[at] ? { module: modules[at].module, promotion: promotionOf(modules, at, !mark.isPublic, t) } : undefined;
      const said = into ? promotionSaid(into.promotion) : module !== undefined;
      // Said over the module it was made in only.
      const shownIn = diagram?.package ?? null;
      void setPublic(node, !mark.isPublic, menu.revision, mark.identifier, menu.about, module, cited || undefined, false, into, references || undefined).then(({ outcome, revision }) => {
        if (said && outcome === 'applied' && revision !== null) setCanvasSaid({ made: revision, node, at: point, package: shownIn });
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
    const file = event.dataTransfer.files[0];
    if (!file) return;
    event.preventDefault();
    // Events from a dialog in a portal bubble to the frame too. Only the
    // Linked files rows take drops there, and they handle them themselves.
    if (linkedFiles.shown || document.querySelector('[role="dialog"], [role="alertdialog"], dialog[open]')) return;
    guardSettled((_asked, wanted) => doc.openFile(file, guardSettled, wanted));
  };

  const onMeasure = useCallback((next: WorkspaceMeasure) => {
    setMeasure(next);
    const now = panelsSizable();
    setSizable(now);
    // Closed for good, not back when the window is wide again.
    if (!now) setPanelSizesShown(false);
  }, []);
  const panelSizesReason = !measure?.docks.some((dock) => dock.open) ? t('panelSizesNone') : sizable ? null : t('panelSizesFixed');
  const changeLayout = (next: WorkspaceLayout) => setLayout((kept) => keptLayout(next, kept));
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

  // File ▸ Second language… (#1322), and the texts with no language (#1307).
  const { languageView, secondAsk, setSecondAsk, secondChosen, setSecondChosen, startSecond, secondDone, secondUndo, untaggedAsk, setUntaggedAsk, startUntagged, untaggedCount, untaggedDone } = useCaseLanguages({ core, opened, selected, shownRevision, proposalOpen, editLanguages, takeEditLanguages, languagesOf, keepPlace, followEdit, t, doc });
  const languageAnnounced = useLanguageKey({ view: languageView, languages: languagesOf === opened ? editLanguages : null, t });
  chooseLanguageRef.current = languageView.choose;
  // A glossary added (#1602): its row in the Glossary tab, focused, where its terms are added.
  const showGlossaryMade = (id: string) => {
    setGlossarySelected(id);
    setTermMade({ term: id, define: null });
    showPanelRef.current('glossary');
  };
  // The Case Explorer: its tree, menu and dialogs.
  const { explorer, explorerExpanded, setExplorerExpanded, explorerSelected, chooseExplorerRow, setChosenInterface, interfaceMarks, caseRow, explorerMenu, explorerMenuRow, menuRow, menuModule, menuContract, menuCase, menuGlossary, menuCopy, menuInside, askGlossary, chooseExplorerMenu, moduleAsk, setModuleAsk, moduleDone, contractAsk, setContractAsk, contractDone } = useCaseExplorer({ opened, packages, fileName, diagram, selected, setSelected, shownPackage, shownArchitecture, showPackage, showArchitecture, fileReadOnly, contractReason, followEdit, onGlossaryMade: showGlossaryMade, onDocuments: () => showPanelRef.current('evidence'), t, doc });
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
          // The packages come with the diagram: the history may be of an edit not drawn yet (#1744).
          revision: diagram?.revision ?? null,
          readOnly: fileReadOnly !== null,
          onDescription: (text, language, onMade) => doc.setPackageDescription(openRow.id, text, language, followEdit, onMade),
          // The case's in a language (W93, LG6); a module's in none (W58, W73).
          onName: async (text, language, onMade) =>
            (openRow.theCase
              ? await doc.setCaseName(openRow.id, text, language, { written: nameWrittenIn(openRow.nameLanguage, language), retagged: text.trim() === openRow.name }, followEdit, onMade)
              : await doc.renameModule(openRow.id, text, followEdit, openRow.kind === 'ArgumentPackageBinding', onMade)
            ).outcome,
          onUndo: undoOf,
        }
      : null;
  packageShownRef.current = openShown !== null;
  // An element asked for in another diagram than the one shown: that
  // diagram is shown, and the element selected there, its name or text
  // ready to type when asked.
  // `after`, when given, is done in place of selecting `id` once the package is shown.
  // `view`: asked by a view that stays, which selects it beneath.
  const wanted = useRef<{ id: string; package: string | null; field?: TypedField; after?: () => void; view?: boolean } | null>(null);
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
  // So does an element of a view, such as the overview (#1488).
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
    // A view leaves with this choice: the canvas takes the focus once uncovered.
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
      typeIntoSoon('location', languageView.choose);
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
    if (drawn || (shownPackage === null && !shownArchitecture)) {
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
  /** An element chosen in a view (#1488): shown in the diagram, which takes the focus. */
  const showFromView = (id: string) => {
    showView(DIAGRAM);
    setContractForm('diagram');
    const drawn = diagram ? boundsOf(diagram.diagram, id) !== null : false;
    if (drawn || (shownPackage === null && !shownArchitecture)) {
      rowLeft.current = true;
      selectAndShow(id);
    } else focusWhenShown(null, showIn(id, null));
  };
  /** An element chosen in a view that stays: selected beneath it, in the whole case where the diagram shown does not draw it. */
  const selectFromView = (id: string) => {
    // The whole case is on its way for another: this one is selected in it.
    if (wanted.current?.view) {
      wanted.current.id = id;
      viewSelects.current = { id, of: opened };
      return;
    }
    if (id !== selected) viewSelects.current = { id, of: opened };
    const drawn = diagram ? boundsOf(diagram.diagram, id) !== null : false;
    if (drawn || (shownPackage === null && !shownArchitecture)) {
      selectInView(id);
      return;
    }
    viewSelects.current = { id, of: opened };
    focusOnShow.current = null;
    const asked = { id, package: null, view: true };
    wanted.current = asked;
    void doc.showPackage(null).then((done) => {
      if (done || wanted.current !== asked) return;
      wanted.current = null;
      viewSelects.current = null;
    });
  };
  const showModuleFromView = (id: string) => {
    showView(DIAGRAM);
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
    else if (asked.view) selectInView(asked.id);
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
  const moduleLanguage = useCallback((id: string) => packages.find((item) => item.id === id)?.nameLanguage ?? null, [packages]);
  // Find (#1918): its panel, its keys and the way back from a result.
  const find = useFind({
    core,
    opened,
    diagram,
    reads: editLanguages?.reads ?? 'en',
    language,
    problems: doc.problems,
    reviewRevision: review?.revision ?? null,
    front: () => {
      const shown = (['problems', 'glossary', 'evidence', 'guidelines', 'review', 'patterns', 'cse'] as const).find((id) => {
        const panel = document.querySelector<HTMLElement>(`[${PANEL_OF}="${id}"]`);
        // The panel's own element has no box.
        return [...(panel?.querySelectorAll('*') ?? [])].some((each) => each.getClientRects().length > 0);
      });
      return shown ?? null;
    },
    here: { centre: centreShown, package: shownPackage, architecture: shownArchitecture, viewport, room: centreSize, selected, dockOpen: layout.open.bottom },
    show: (hit) => {
      const element = selectedBy(hit);
      // An element a problem or a finding names and no diagram draws is not looked for.
      if (element !== undefined) {
        showView(DIAGRAM);
        setContractForm('diagram');
        const pkg = packageOf(hit);
        if (element !== null) void showIn(element, pkg);
        else {
          setSelected(null);
          void showPackage(pkg);
        }
      }
      if (hit.kind === 'term') openTerm(hit.id, { focus: false });
      if (hit.kind === 'finding' || hit.kind === 'proposal') {
        setReviewReveal({ kind: hit.kind, id: hit.id, only: true });
        showPanel('review');
      }
      if (hit.kind === 'problem' && doc.problems) {
        setProblemReveal({ revision: doc.problems.revision, row: Number(hit.id) });
        showPanel('problems');
      }
    },
    showCited: (hit) => {
      // The Evidence tab has the Solutions; what any other element cites is among its properties.
      const panel = hit.kind === 'solution' && hit.pattern === null ? 'evidence' : 'elementProperties';
      showPanel(panel);
      return panel;
    },
    isShown: (hit) => {
      const panel = panelOf(hit.kind);
      // Narrow, a panel lies over this one, in no dock.
      if (panel && measure?.tier !== 'narrow' && !layout.open.bottom) return false;
      if (hit.kind === 'term') return glossarySelected === hit.id;
      if (hit.kind === 'finding' || hit.kind === 'proposal') return reviewChosen === itemKey(hit.kind, hit.id);
      if (hit.kind === 'problem') return problemChosen === Number(hit.id);
      if (hit.kind === 'caseModule' || hit.kind === 'patternPackage') return shownPackage === hit.id;
      return selected === selectedBy(hit);
    },
    focusPanel: (panel) => {
      const isSeen = (each: HTMLElement) => each.getClientRects().length > 0;
      const all = (what: string) => [...document.querySelectorAll<HTMLElement>(`[${PANEL_OF}="${panel}"] ${what}`)];
      // With the list and its detail one at a time, the detail's heading or the way back to the list.
      const to =
        all('[aria-selected="true"]:not([role="tab"])').find(isSeen) ?? all('h3[tabindex="-1"]').find(isSeen) ?? all('.af-glossary-back').find(isSeen) ?? all('button:not(:disabled)').find(isSeen);
      if (!to) return false;
      to.focus();
      return true;
    },
    showDiagram: (pkg, architecture) => {
      wanted.current = null;
      return architecture ? showArchitecture(pkg) : showPackage(pkg);
    },
    restore: (place) => {
      if (place.centre !== null && place.selected !== selected) viewSelects.current = { id: place.selected, of: opened };
      setSelected(place.selected);
      // As it is in the room there is now: a dock closed below gives the rest back as the room grows.
      if (place.viewport) moveView(inRoom(place.viewport, place.room, centreSize));
      showView(place.centre ?? DIAGRAM);
      if (place.dockOpen && place.front !== null) workspace.current?.showView(place.front);
      if (!place.dockOpen) setLayout((now) => (now.open.bottom ? { ...now, open: { ...now.open, bottom: false } } : now));
    },
    isThere: (place) => place.package === null || packages.some((item) => item.id === place.package),
    nameOf: (id) => outline.find((row) => row.id === id)?.identifier ?? null,
    moduleName: (id) => packages.find((item) => item.id === id)?.name ?? null,
    showPanel: () => showPanel('find'),
    focusCanvas,
    t,
  });
  // Back and Forward, between the diagrams shown (#2020).
  // Where Back or Forward came to, said: nothing else tells a screen reader that the diagram is another.
  const [wentTo, setWentTo] = useState<{ name: string; at: number } | null>(null);
  useDiagramHistory({
    opened,
    shown: diagram && { package: shownPackage, architecture: shownArchitecture },
    selected,
    view: { viewport, room: { width: centreSize.width, height: centreSize.height } },
    isThere: (place) => place.package === null || packages.some((item) => item.id === place.package),
    show: (place) => {
      wanted.current = null;
      return place.architecture ? showArchitecture(place.package) : showPackage(place.package);
    },
    restore: ({ selected, view }) => {
      // What was selected may be gone since, by an Undo or a removal.
      setSelected(selected !== null && diagram && isDrawn(diagram.diagram, selected) ? selected : null);
      if (view.viewport) moveView(inRoom(view.viewport, view.room, centreSize));
      const item = packages.find((each) => each.id === shownPackage);
      setWentTo((before) => ({ name: [item ? packageNamed(item).name : (fileName ?? ''), ...(shownArchitecture ? [t('pkgModules')] : [])].join(t('listSeparator')), at: (before?.at ?? 0) + 1 }));
      // A field of what was shown before is gone, and the focus with it.
      if (document.activeElement === null || document.activeElement === document.body) focusCanvas();
    },
    // The desktop's window, as with Ctrl+N: a browser has its own.
    keys: core?.newCaseShortcut === true,
  });
  const findNow = useRef(find);
  findNow.current = find;
  // What was found is marked on the diagram (FN14) while the panel that lists it is
  // seen; in a narrow window, where the diagram takes its place, until the search is emptied.
  const foundMarks = viewShown(measure, 'find') || measure?.tier === 'narrow' ? find.marks : null;
  const saysFound = useCallback(
    (name: string, id: string) => {
      const as = foundMarks?.whole.has(id) ? 'canvasFound' : foundMarks?.part.has(id) ? 'canvasFoundPart' : null;
      return as === null ? name : `${name}${t('outlineSeparator')}${t(as)}`;
    },
    [foundMarks, t],
  );
  const nameOfFoundRow = useCallback((row: OutlineRow) => saysFound(nameOfRow(row), row.id), [saysFound, nameOfRow]);
  const nameOfFoundNode = useCallback((node: DiagramNode) => saysFound(nameOfNode(node), node.id), [saysFound, nameOfNode]);
  const nameOfFoundLine = useCallback(
    (edge: DiagramEdge, row: OutlineRow | null) =>
      // An ACP found by its own description is said by its label: its line was not found.
      edge.acps.reduce((name, acp) => {
        const as = foundMarks?.whole.has(acp.claim) ? 'canvasFoundAcp' : foundMarks?.part.has(acp.claim) ? 'canvasFoundAcpPart' : null;
        return as === null ? name : `${name}${t('outlineSeparator')}${t(as, { label: acp.label.text })}`;
      }, saysFound(nameOfLine(edge, row), edge.relationship)),
    [foundMarks, saysFound, nameOfLine, t],
  );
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
    setGlossarySelected(term);
    setGlossaryReveal({ term, focus: from.focus });
    showPanel('glossary');
  };
  // What a problem marks: the nodes drawn, and the ACPs' descriptions (#1595).
  const markable = useMemo(() => new Set(diagram ? [...diagram.diagram.nodes.map((node) => node.id), ...describedAcps(diagram.diagram).map((acp) => acp.claim)] : []), [diagram]);
  // The nodes the diagram draws with an error or a warning the panel's
  // filters show, each with its worst: the first in the list, which is in
  // order of severity (PL4). A kind turned off takes its marks away.
  const listed = doc.problems;
  const problemMarks = useMemo(() => {
    const marks = new Map<string, ProblemMarkSeverity>();
    if (!listed || !diagram || listed.revision !== diagram.revision) return marks;
    for (const problem of listed.problems) {
      if (problem.severity === 'info' || !shown(problem, problemFilters)) continue;
      for (const element of problem.elements) {
        if (markable.has(element.id) && !marks.has(element.id)) marks.set(element.id, problem.severity);
      }
    }
    return marks;
  }, [listed, diagram, markable, problemFilters]);
  // PL9 counts the same list as the Problems panel, including warnings
  // on a glossary entry or a node outside the diagram shown.
  const hiddenProblems = useMemo(() => {
    if (!listed || !diagram || listed.revision !== diagram.revision) return { count: 0, error: false };
    const hidden = listed.problems.filter((problem) => problem.severity !== 'info' && !shown(problem, problemFilters));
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

  // Each element and line whose texts were shown, and what was selected for it.
  const textsShown = useRef(new Map<string, string>());
  useEffect(() => textsShown.current.clear(), [opened]);
  useEffect(() => {
    if (details?.type === 'element') textsShown.current.set(details.element.id, details.element.id);
    if (details?.type === 'relationship') textsShown.current.set(details.relationship.id, edgeKey({ ...details.edge, relationship: details.relationship.id }));
  }, [details]);
  // The texts not applied that the case has no more, as the core said of it
  // at `revision`; one it does not say so of is there. Of the file opened:
  // a core started anew counts its revisions from the first again.
  const goneAt = useRef<{ opened: number; revision: number; texts: FieldPlace[] } | null>(null);
  const caseRevision = diagram?.revision ?? null;
  const foundGone = useCallback(
    (texts: FieldPlace[], revision: number) => {
      const known = goneAt.current;
      goneAt.current = { opened, revision, texts: known?.opened === opened && known.revision === revision ? [...known.texts, ...texts] : texts };
    },
    [opened],
  );
  useEffect(() => {
    if (!core || caseRevision === null || proposalOpen) return;
    const places = unappliedTexts().flatMap(({ place }) => (place ? [place] : []));
    let current = true;
    void Promise.all(places.map(async (place) => ((await textGone(core, place).catch(() => false)) ? place : null))).then((gone) => {
      if (current) foundGone(gone.filter((place) => place !== null), caseRevision);
    });
    return () => {
      current = false;
    };
  }, [core, foundGone, caseRevision, proposalOpen]);
  /**
   * Whether the text of `place` is known to be gone from the case at the
   * core's `revision`: then there is no text to lose (S11). Not known, as
   * before an Undo is drawn, or in a proposal, it is not gone.
   */
  const gone = (place: FieldPlace, revision: number | null) => {
    const known = goneAt.current;
    if (proposalOpen || revision === null || caseRevision !== revision) return false;
    return known?.opened === opened && known.revision === revision && known.texts.some((each) => samePlace(each, place));
  };
  const unappliedKept = (revision: number | null) => (diagram === null ? [] : unappliedTexts().filter((each) => each.field !== null || each.place === null || !gone(each.place, revision)));
  /** Shows what the fields of `place` are of, where it is now. */
  const showFieldsOf = ({ whose, id }: FieldPlace) => {
    if (id.startsWith('pattern-')) return showPanel('patternProperties');
    if (id.startsWith('glossary-')) return openTerm(whose, { focus: false });
    showPanel('elementProperties');
    const pkg = packages.find((each) => each.id === whose);
    if (pkg) {
      setSelected(null);
      if (openRow?.id !== whose) void showPackage(pkg.theCase ? null : whose);
      return;
    }
    const at = textsShown.current.get(whose) ?? whose;
    const drawn = diagram !== null && !shownArchitecture && (boundsOf(diagram.diagram, at) !== null || findEdge(diagram.diagram, at) !== null);
    if (drawn) {
      if (selected !== at) selectAndShow(at);
      return;
    }
    // In its module's diagram, else the whole case's.
    const here = doc.sameFile();
    void (core ? core.element(whose).catch(() => null) : Promise.resolve(null)).then(async (element) => {
      const module = element?.package && moduleNames?.has(element.package) ? element.package : null;
      if (await here()) void showInRef.current(at, module);
    });
  };
  const backToUnapplied = () => {
    const text = unappliedKept(diagram?.revision ?? null)[0];
    if (!text) return;
    const { place } = text;
    if (place) showFieldsOf(place);
    // Its own language, where the field said which it writes; else the other one is tried where it is not in the one shown.
    const two = editLanguages !== null && switched(editLanguages);
    const side = two && place?.language !== undefined ? sideOf(place.language, editLanguages) : null;
    if (side !== null && side !== languageView.on) languageView.choose(side);
    const other = languageView.on === 'english' ? 'second' : 'english';
    returnToField(text, two && side === null ? () => languageView.choose(other) : null, () => {
      if (!place) {
        text.pass?.();
        doc.say({ kind: 'unappliedGone' });
        return;
      }
      // Not found in time is not gone: the case says which, unless it too is slow to.
      const here = doc.sameFile();
      const late = new Promise<false>((resolve) => setTimeout(() => resolve(false), 1000));
      void Promise.race([core && !proposalOpen ? textGone(core, place).catch(() => false) : false, late]).then(async (isGone) => {
        if (!(await here())) return;
        if (isGone && caseRevision !== null) foundGone([place], caseRevision);
        doc.say({ kind: isGone ? 'unappliedGone' : 'unappliedNotShown' });
      });
    });
  };
  const refusalWords = useMemo(() => ({ reason: (code: string, about: NodeKind | null) => refusalText(code, about, t), error: t('severityError'), notApplied: t('textNotApplied'), notAnswered: t('textNotAnswered') }), [t]);
  // What asks before changes not saved are lost (S8), and File ▸ Save.
  const { guardSettled, guardClosing, saveWith, linkedGate, save, saveAs, reviewModified, findingsNow, unsaved, setUnsaved, unapplied, setUnapplied, unsavedView, setUnsavedView, findingsHeld, proposalsHeld, marksHeld, decisionsHeld, suggestionsHeld, losing, setLosing, answerLosing, linkedSave, setLinkedSave, linkedSaveAsked, saveKeepsReview } = useSaveGuard({ core, opened, diagram, history, review, modified, linked: linkedFiles.files, fileReadOnly, works, unappliedTexts: (revision) => unappliedKept(revision).length, textsOnWay, doc });
  // A new build on the site (#1568): Reload asks as Close does, and closes
  // the case first, so the browser asks nothing more and no copy to recover
  // is left of what the user chose not to save. A save in the browser is a
  // download, which it may still be asking about or refuse: after one, the
  // user says when the file is there, and nothing is closed before.
  const siteUpdated = useSiteUpdate();
  const [reloadAsk, setReloadAsk] = useState(false);
  // Closed, and going once the page holds nothing unsaved either: until it
  // is drawn so, the browser's own question is still set.
  const [reloading, setReloading] = useState(false);
  useEffect(() => {
    if (reloading && !modified && !reviewModified && works.length === 0) location.reload();
  }, [reloading, modified, reviewModified, works]);
  const worksLeft = useRef(works);
  worksLeft.current = works;
  const reloadPage = () =>
    guardClosing((asked) => {
      const go = () => {
        const late = new Promise((resolve) => setTimeout(resolve, RELOAD_CLOSE_MS));
        void Promise.race([doc.closeFile().catch(() => undefined), late]).then(() => setReloading(true));
      };
      if (!asked.modified && !asked.reviewModified && !asked.viewsHeld) go();
      else
        void doc.settledHistory().then((now) => {
          const saved = (asked.modified && !now?.modified) || (asked.reviewModified && !now?.reviewModified) || (asked.viewsHeld && worksLeft.current.length === 0);
          if (saved) setReloadAsk(true);
          else go();
        }, () => setReloadAsk(true));
    });
  // File ▸ Import GSN Metamodel File… (GF-2, GM5).
  const { importAsk, setImportAsk, importFocusDiagram, runImport, startImport } = useImport({ core, fileName, guard: guardSettled, linkedGate, doc });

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
      .listen(() => guardClosing(() => void closing.quit()))
      .then((unlisten) => {
        if (wanted) stop = unlisten;
        else unlisten();
      });
    return () => {
      wanted = false;
      stop?.();
    };
  }, [core, guardClosing]);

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
  }, [core, openReviewWith, followEdit, findingsNow]);
  const reviewInput = useRef<HTMLInputElement>(null);
  // The report beside a case the desktop opens (RR9): offered once the
  // recovery question is answered, while the review holds nothing.
  const [beside, setBeside] = useState<string | null>(null);
  const besideAsked = useRef<number | null>(null);
  // One found and not opened, which the overview says (#1488): of the file it is beside.
  const [besideLeft, setBesideLeft] = useState<{ name: string; of: typeof opened } | null>(null);
  useEffect(() => {
    const look = core?.reviewBeside;
    if (!core || !look || diagram === null || doc.recovery !== null || doc.unreadCopy !== null || doc.copiesSought || besideAsked.current === opened || fileName === null) return;
    besideAsked.current = opened;
    const name = reviewName(fileName, 'json');
    void Promise.all([core.review(), look.exists()]).then(([now, exists]) => {
      const empty = now !== null && now.findings.length === 0 && now.marks.length === 0 && !now.assessments?.length && now.proposals.length === 0 && !now.decisions?.length && !now.suggestions;
      if (!exists || !empty || besideAsked.current !== opened) return;
      // Its answer returns focus to where it was as it opened: the diagram, not the page (#1060).
      if (document.activeElement === null || document.activeElement === document.body) focusCanvas();
      setBeside(name);
    });
  }, [core, diagram, doc.recovery, doc.unreadCopy, doc.copiesSought, opened, fileName]);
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
      packages: guidelines && guidelines !== 'unavailable' ? guidelines.packages : [],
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

  // File ▸ Export: the diagram as SVG, as a page and for a website (X1 to X5).
  const { exportingSvg, setExportingSvg, openExportSvg, splitKey, exportSvg, exportingPage, setExportingPage, exportPage } = useExports({ core, fileName, packages, diagram, argumentPackages, shownArchitecture, language, t, doc });

  // The desktop's own open dialog, which knows the file's path; in the browser,
  // the file input.
  const { chooseFile: chooseWith, editsPending } = doc;
  // The browser opens a file input only in the click or key itself, or shortly
  // after: what is not saved is asked about once a file is chosen (#1744).
  const chooseFile = useCallback(() => {
    if (core?.openDialog) guardSettled(() => chooseWith(() => undefined));
    else input.current?.click();
  }, [chooseWith, core, guardSettled]);
  const openRecent = (id: string) => guardSettled(() => doc.openRecent(id));
  // Help ▸ Explore an example takes the place of the case open, so it asks first as they do (#1480).
  const openExample = () => guardSettled((_asked, wanted) => doc.openExample(guardSettled, wanted));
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
    // Nor before the case's languages are known, which decide the one it is typed in (#1454).
    if (languagesOf !== opened) return;
    let frames = 10;
    let frame = 0;
    const attempt = () => {
      const panel = document.querySelector<HTMLElement>('[data-testid="element-properties"]:not([inert])');
      const field = panel && typedField('statement', panel);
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
  }, [statementWanted, selected, details, languagesOf, opened]);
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
  const closeFile = () => guardClosing(() => void doc.closeFile());

  // Ctrl+O (⌘O on macOS) opens a file, as File ▸ Open… says.
  // What had focus when F10 took it to the menu bar (#1453), for Escape to give it back.
  const beforeMenuBar = useRef<Element | null>(null);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (composing(event)) return;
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
        // The field has the focus back before the save: a dialog the save opens returns it there (#1958).
        if (target) applyTyped(target);
        if (diagram !== null) {
          if (saving === 'save') save();
          else saveAs();
        }
        return;
      }
      // Ctrl+F (⌘F), and F3 and Shift+F3 (⌘G and ⇧⌘G), as Edit ▸ Find… and
      // its results say. Left to the browser in Find's own field, with no
      // case open, and where a menu or a dialog has the keys; from another
      // field, once it has applied what it holds.
      const finding = findShortcutOf(event);
      if (finding) {
        if (event.defaultPrevented || diagram === null || document.querySelector('[role="dialog"], [role="alertdialog"], [role="menu"]')) return;
        const inFind = target?.closest('[data-testid="find"]') != null;
        if (finding === 'find' && inFind && target?.matches('input')) return;
        event.preventDefault();
        if (finding === 'find' && event.repeat) return;
        if (!inFind && target instanceof HTMLElement && target.closest('input, textarea')) target.blur();
        findNow.current.command(finding, target instanceof HTMLElement ? target : null);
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
      // Ctrl+Z and Ctrl+Y (⌘Z and ⇧⌘Z), as Edit ▸ Undo and Redo say. A radio
      // or a checkbox has no text of its own to undo: focus goes to one of the
      // Review tab's when what had it is decided (#1949).
      const command = editShortcut(event);
      const choice = busy?.matches('input[type="radio"], input[type="checkbox"]') && !busy.closest('[role="menu"], [role="dialog"], [role="alertdialog"]');
      if (event.defaultPrevented || (busy && !(command && choice))) return;
      if (command) {
        event.preventDefault();
        if (event.repeat && (editsPending() || undoesInTurn())) return;
        // What is on its way may be what is asked to be undone, or give what to redo: taken in turn.
        const settling = undoesInTurn() || editsPending() || underWay();
        if (command === 'undo' && (canUndo || settling)) undoAsAsked();
        if (command === 'redo' && (canRedo || settling)) redo();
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
  }, [chooseFile, newCase, core, canUndo, canRedo, undoAsAsked, redo, editsPending, undoesInTurn, underWay, diagram, save, saveAs]);

  // The glossary's edits, each as every edit: the canvas keeps its view.
  const glossaryActions: GlossaryActions = {
    addTerm: (packageId, text, definition, language, categories, newGlossary) => doc.addTerm(packageId, t('glossary'), text, definition, language, categories, newGlossary, followEdit),
    setTermText: (id, field, text, language, onMade) => doc.setTermText(id, field, text, followEdit, language, onMade),
    setTermCategories: (id, categories) => doc.setTermCategories(id, categories, followEdit),
    removeTerm: (id, name, language) => doc.removeTerm(id, name, followEdit, language),
    addCategory: (packageId, name, language) => doc.addCategory(packageId, t('glossary'), name, language, followEdit),
    setCategoryName: (id, name, language, onMade) => doc.setCategoryName(id, name, followEdit, language, onMade),
    removeCategory: (id, name, language) => doc.removeCategory(id, name, followEdit, language),
    setGlossaryName: async (pkg, name, language, onMade) =>
      (await doc.setGlossaryName(pkg.id, name, language, { written: nameWrittenIn(pkg.nameLanguage, language), retagged: name.trim() === pkg.name }, followEdit, onMade)).outcome,
    uses: doc.glossaryUses,
    showNode,
  };

  /** Add term's answer: the term made is shown in the Glossary tab, focused, or its definition ready to type in when it was given none; why it was not, in words, or null. */
  const addTerm = async (packageId: string | null, text: string, definition: string, definedIn: string): Promise<string | null> => {
    const opening = termOpenings.current;
    // With a category selected, of the glossary it goes in: in that category, in the one step (#1657).
    const category = glossary?.packages.find((held) => held.id === packageId)?.categories.find((each) => each.id === glossarySelected);
    // With no glossary in the file, one is made: said after (DG3).
    const answer = await glossaryActions.addTerm(packageId, text, definition, definedIn, category ? [category.id] : [], !(glossary?.packages ?? []).some((held) => held.addable));
    if (answer.element) {
      if (opening !== termOpenings.current) return null;
      setAddingTerm(false);
      setGlossarySelected(answer.element);
      setTermMade({ term: answer.element, define: definition.trim() ? null : sideOf(definedIn, editLanguages ?? ENGLISH_ONLY) });
      showPanelRef.current('glossary');
      return null;
    }
    if (answer.outcome !== 'refused') return null;
    return answer.code ? refusalText(answer.code, null, t) : t('glossaryNotAdded');
  };
  // A pattern's parameters (T3), edits of its glossary as the Glossary's are.
  const parameterActions: ParameterActions = {
    declare: (token) => doc.declareParameter(token, '', t('glossary'), followEdit),
    define: (term, text, language, onMade) => doc.setTermText(term, 'definition', text, followEdit, language, onMade),
    remove: (term, token) => doc.removeParameter(term, token, followEdit),
    // A node by its identifier; an ACP's description (R17), which is no node, by its ACP's label; a line, by the nodes it joins (#1770).
    nodes: (ids) => {
      const edges = diagram?.diagram.edges ?? [];
      const node = (id: string) => outline.find((row) => row.id === id)?.identifier;
      const line = (id: string) => lineByNodes(edges, id, node, t('listSeparator'));
      return ids.map((id) => node(id) ?? edges.flatMap((edge) => edge.acps).find((acp) => acp.claim === id)?.label.text ?? line(id) ?? id).join(t('listSeparator'));
    },
  };

  const statusUndo = undoable(state, history);
  // Of a decision on a finding, which is no edit of the case (#1929).
  const statusTakesBack = (state.kind === 'findingResolved' || state.kind === 'findingConfirmed') && state.id === findings.takesBack;
  // With each mark an edit took, a challenge open again (PK7, #1854).
  const saidWords = (said: DocumentState) => {
    const words = statusWords(said, t, language);
    if (!said.marksTaken) return words;
    const marks = said.marksTaken.map((taken) => {
      const profile = review?.findings.find((finding) => finding.node.id === taken.node)?.profile;
      if (taken.challenge) return t('challengeMarkTakenStatus', { node: nodeName(taken.node) });
      return t('markTakenStatus', { node: nodeName(taken.node), pass: passName(profile, taken.pass) });
    });
    return { ...words, text: [words.text, ...marks].join(t('sentenceJoin')) };
  };
  const status = saidWords(state);
  // An agent's news after the user's edit is shown before that edit's words,
  // whose Undo stays beside them (#1075); alone once the edit is not the last.
  // The live region says the news; the edit's words, said when it was made,
  // are the Undo's description.
  const besideNews =
    state.edit !== undefined && statusUndo !== null && !status.tone
      ? { news: statusShown({ ...status, text: status.text.replace(/[.。]$/, '') }), edit: statusShown(saidWords(state.edit)) }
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
  // (#1133), as a withdrawal of Always is (#1280), and that agents were kept off (#1922): the status line is quiet
  // about it while the dialog is open, and
  // holds it for assistive technology again once it is closed.
  const agentsSays = agentLink.shown && (state.kind === 'pairingCopied' || state.kind === 'setupCopied' || state.kind === 'agentAlwaysStopped' || state.kind === 'agentsKeptOff');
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
  const menuOpen = addMenu?.parent && !moving && menuNode ? openItems(menuNode, menuEvidence?.rows.find((row) => row.id === addMenu.parent), hrefOf, t) : null;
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
      openLineMenu(line, at, 'keyboard');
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
  const menuItems = selectionMenuItems({
    addMenu,
    menuNode,
    menuOpen,
    citeOffered,
    nodeGrouped,
    addMoreOffered,
    usePatternShown,
    instantiateShown,
    canvasModuleOffered,
    moving,
    moveMarks,
    connectable,
    childConnectable,
    patternRefusal,
    fileReadOnly,
    editReadOnly,
    agentsReach,
    proposalOpen,
    diagram,
    guidelines,
    t,
  });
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
  // What was chosen there, for the page to focus again when it did not open (#1571).
  // One opened without it, by Ctrl+O, the File menu or a drop, is Open's.
  const welcomeChosen = useRef<WelcomeChoice | null>(null);
  useLayoutEffect(() => {
    if ((reading || doc.opening !== null) && fromWelcome.current && !hasFile) welcomeChosen.current ??= { start: 'open' };
  }, [reading, doc.opening, hasFile]);
  const asksOnOpen = doc.recovery !== null || doc.unreadCopy !== null || doc.reportsWaiting.length > 0;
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
    welcomeChosen.current = null;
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
  const reportAsks = questionsMayOpen && doc.reportsWaiting.length > 0 && doc.recovery === null && doc.unreadCopy === null && !doc.copiesSought;
  const reportTimes = keptTimes(
    doc.reportsWaiting.map((each) => each.savedAt),
    language,
  );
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
    <DatumRoot
      app
      className="af-app"
      lang={language}
      theme={theme === 'system' ? undefined : theme}
      onDragOver={(event: DragEvent) => {
        if (event.dataTransfer.types.includes('Files')) event.preventDefault();
      }}
      onDrop={onDrop}
    >
      <MenuBar
        t={t}
        canOpen={core !== null}
        starting={state.kind === 'starting'}
        onOpen={chooseFile}
        onNewCase={newCase}
        onNewPattern={newPattern}
        newCaseShortcut={core?.newCaseShortcut ?? false}
        recent={visibleRecent}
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
        viewEntries={views.flatMap((each) =>
          (each.entries ?? []).map(({ menu, action, words }) => ({
            menu,
            id: `${each.id}-${action}`,
            name: words[language].name,
            letter: words.en.name,
            reason: !hasFile ? t('viewEntryNoFile') : viewsOffered.includes(each) ? null : words[language].notOffered,
            onAction: () => viewActions.get(each.id)?.current?.[action]?.(),
          })),
        )}
        onLinkedFiles={hasFile && linkedFiles.files.length > 0 ? linkedFiles.show : null}
        onExportReview={review ? exportReview : null}
        onExportSvg={openExportSvg}
        onExportPage={() => setExportingPage('page')}
        onExportKit={() => setExportingPage('kit')}
        exportReason={proposalOpen !== null ? t('exportSvgProposalOpen') : null}
        history={hasFile && history ? { canUndo, canRedo } : null}
        onUndo={undoAsAsked}
        onRedo={redo}
        find={hasFile ? { hasResults: find.hasResults, hasPlace: find.hasPlace, onCommand: (command) => find.command(command, null), onBack: find.back } : null}
        onReviewerName={reviewer.startNaming}
        onExample={openExample}
        onShortcuts={() => setShortcutsShown(true)}
        onWhatsNew={() => setWhatsNewShown(true)}
        onAbout={() => setAboutShown(true)}
        secondLanguage={hasFile && editLanguages ? { has: editLanguages.second !== null, reason: editReadOnly ?? null, onAction: startSecond } : null}
        panels={hasFile ? { all: panelNames, on: panelsOn, onChange: setPanels, sizesReason: panelSizesReason, onSizes: () => setPanelSizesShown(true) } : null}
        theme={theme}
        onThemeChange={(next) => {
          setTheme(next);
          saveTheme(next);
        }}
        language={language}
        onLanguageChange={(next) => {
          setLanguage(next);
          saveLanguage(next);
        }}
        onAgents={core?.agents ? agentLink.show : null}
        // The web application is in beta: stamped so, with where to report a problem.
        beta={inDesktop() ? null : { report: productOpener.link(REPORT_PROBLEM) }}
        agentsButton={
          // Always in view (#1464), while the shell is starting too: in place of
          // the status bar's item, which showed only an agent at work.
          core === null || core.agents
            ? (() => {
                const state = agentsButtonState(agents, now, agentLink.handOverFailed, agentLink.capFailed);
                const values = state.key === 'agentsStatus' && connected !== null ? { client: clientName(connected, t) } : state.values;
                return { label: t(state.key, values), tone: state.tone, unavailable: state.starting ? t('starting') : null, onClick: agentLink.show };
              })()
            : null
        }
        development={development}
        onDevelopmentChange={setDevelopment}
        hideRecent={hideRecent}
        onHideRecentChange={changeHideRecent}
        sharedOnce={sharedOnce}
        onSharedOnceChange={setSharedOnce}
        centre={{
          views: views.map((each) => ({ id: each.id, name: each.words[language].viewName, letter: each.words.en.viewName, offered: viewsOffered.includes(each) })),
          shown: centreShown ?? DIAGRAM,
          onChange: showView,
        }}
        element={
          hasFile
            ? {
                items: elementOpen ? menuItems : null,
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
                // An ACP's description, drawn as no node, is reviewed as a justification (V14).
                const node =
                  (selected ? diagram?.diagram.nodes.find((item) => item.id === selected) : undefined) ??
                  (selectedElement?.acpDescription && selectedElement.id === selected ? { ...selectedElement, kind: 'justification' as const } : undefined);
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
          const asked = patternRequest();
          void readCapped(file, PATTERN_BYTES_MAX).then((read) => {
            // Not UTF-8 is not a pattern file, and is not read in part; nor
            // is a file over a pattern's cap read at all (SD14, #910), as
            // the desktop reads it: the core refuses the empty text
            // (AF-EDIT-094).
            let text: string;
            try {
              text = read.kind === 'bytes' ? new TextDecoder('utf-8', { fatal: true }).decode(read.bytes) : '';
            } catch {
              text = '';
            }
            void readPattern(file.name, text, asked);
          }, () => patternUnreadable(file.name, asked));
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
        ref={input}
        type="file"
        accept=".sacm,.xmi,.xml"
        hidden
        data-testid="open-file"
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = '';
          if (file) guardSettled((_asked, wanted) => doc.openFile(file, guardSettled, wanted));
        }}
      />
      {/* The window's main landmark, between the menu bar's banner and the
          status bar: the welcome page or the case, its docks and their
          handles, so nothing is outside a landmark (#1068). */}
      <main className="af-workspace" aria-labelledby={welcome ? 'af-welcome-title' : undefined}>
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
            onExample={() => doc.openExample()}
            onAgents={core?.agents ? agentLink.show : null}
            recent={visibleRecent}
            recentRead={doc.recentRead}
            onRecent={doc.openRecent}
            onClearRecent={doc.clearRecent}
            keepsCopies={core?.recent.keepsCopies ?? false}
            chosen={welcomeChosen}
            cancelled={state.kind === 'openCancelled'}
          />
        )}
        {hasFile && (
          <RefusalWordsContext.Provider value={refusalWords}>
          <Workspace
            ref={workspace}
            centreLabel={t('diagram')}
            onCentreSize={onCentreSize}
            onMeasure={onMeasure}
            layout={shownLayout(layout, measure?.tier ?? null)}
            onLayoutChange={changeLayout}
            copy={copy}
            centreHeader={
              // Beside the zoom controls, not over the diagram: a prompt on
              // the canvas would cover the places to choose from.
              <div className="af-centre-header">
                {viewsOffered.length > 0 && (
                  <SegmentedControl
                    legend={t('overviewView')}
                    name="centre-view"
                    options={[
                      ...viewsOffered.map((each) => ({ value: each.id, label: each.words[language].viewName })),
                      { value: DIAGRAM, label: t('diagram') },
                    ]}
                    value={centreShown ?? DIAGRAM}
                    onChange={showView}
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
                {shownContract && !shownArchitecture && centreShown === null && (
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
                        ? [...proposingShown.added, ...proposingShown.changed].filter((id) => diagram?.diagram.nodes.some((node) => node.id === id) || (described.has(id) && diagram?.diagram.edges.some((edge) => edge.acps.some((acp) => acp.claim === id))))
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
                    {!moving.connect && <HelpTip label={t('moveKeysAbout')} text={t('moveKeysTip', { identifier: moving.identifier })} data-testid="move-keys-tip" />}
                    {moving.targets.canvas === null && (
                      <Button onClick={() => { moveTo(null); canvasIfLost(); }}>{t('moveToTop', { identifier: moving.identifier })}</Button>
                    )}
                    {/* The keyboard's way to what the canvas marks (#1324). */}
                    {moving.connect && (
                      <Button onClick={chooseConnectFromList} data-testid="connect-from-list">
                        {t('connectFromList')}
                      </Button>
                    )}
                    <Button onClick={() => { setMoving(null); canvasIfLost(); }}>{t(moving.connect ? 'connectCancel' : 'moveCancel')}</Button>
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
                  id: 'find',
                  label: t('findPanel'),
                  nameInText: t('findInText'),
                  min: 9,
                  content: <FindPanel {...find.panel} moduleLanguage={moduleLanguage} t={t} language={language} reads={editLanguages?.reads ?? 'en'} open={hasFile} />,
                },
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
                          <MenuItem id={NEW_GLOSSARY} unavailable={fileReadOnly !== null} reason={editReadOnly}>
                            {t('newGlossary')}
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
                          {menuGlossary && (
                            <MenuItem id={RENAME_GLOSSARY} unavailable={fileReadOnly !== null} reason={editReadOnly}>
                              {t('renameGlossary')}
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
                        onEscape={moving ? () => setMoving(null) : null}
                        hold={addMenu !== null || (menuSelected !== null && menuSelected === selected) || explorerMenu.menuProps.open}
                        // As on the canvas (#1299): a row's node has the menu it has there.
                        onMenu={(node, row, at, source, tree) => {
                          // One the view does not draw, as in the module view: shown, as the row chosen shows it.
                          if (shownArchitecture || !diagram?.diagram.nodes.some((each) => each.id === node)) {
                            setNavigatorRow({ key: row });
                            showNode(node);
                            return true;
                          }
                          menuTree.current = tree;
                          setNavigatorRow({ key: row });
                          const line = rowLine(canvasRows(outline, diagram.diagram), node, row);
                          if (fileReadOnly === null && shownCopy === null) openAddMenu(node, at, source, line);
                          else if (!openReviewMenu(node, at, source, line)) {
                            // Nothing to offer: the status says why, where there is a why.
                            menuTree.current = null;
                            if (fileReadOnly !== null) moveRefused(fileReadOnly, null);
                          }
                          return true;
                        }}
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
                        accepted: selectedElement ? acceptedOn(review?.proposals ?? [], selectedElement.id) : [],
                        onShowProposal: openProposalDetail,
                        termName,
                        marks: selectedElement ? (review?.marks ?? []).filter((mark) => mark.node.id === selectedElement.id) : [],
                        assessments: selectedElement ? (review?.assessments ?? []).filter((each) => each.node.id === selectedElement.id) : [],
                        onUnassess: (guideline) => (selectedElement ? findings.unassess(selectedElement.id, selectedName(), guideline) : Promise.resolve(null)),
                        onMark: (pass, on) => (selectedElement ? marking(selectedElement.id, selectedName(), pass, on) : Promise.resolve(null)),
                        onPacket: development ? findings.openPacket : null,
                        // Not while a proposal is open: the element and what is under it are the proposal's, which an agent does not read (DL11).
                        onAskReview: agentsReach && !proposalOpen && selectedElement ? () => startAskReview(selectedElement.id) : null,
                        onAskChallenge: agentsReach && !proposalOpen && selectedElement ? () => startAskReview(selectedElement.id, 'challenge') : null,
                      }}
                      language={language}
                      languages={editLanguages}
                      languageView={languageView}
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
                            languageView={languageView}
                            holds={String(opened)}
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
              icons: { hide: <PanelBottomClose />, show: <PanelBottomOpen /> },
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
                      onChosen={setProblemChosen}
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
                      selected={glossarySelected}
                      onSelect={setGlossarySelected}
                      actions={glossaryActions}
                      context={
                        selectedElement && !detailsBehind && !readOnlyView && !proposalOpen &&
                        !selectedElement.acpDescription && !selectedElement.editRefusal && selectedElement.termContextRefusal === null
                          ? {
                              target: selectedElement,
                              current: details?.type === 'element' && details.revision === diagram?.revision && glossary?.revision === diagram.revision,
                              add: selectedTerms.onAdd,
                            }
                          : null
                      }
                      reveal={glossaryReveal}
                      onRevealed={forgetReveal}
                      onAddTerm={() => {
                        termOpenings.current += 1;
                        setAddingTerm(true);
                      }}
                      onAddGlossary={askGlossary}
                      made={termMade}
                      onMade={forgetTermMade}
                      freshness={glossaryFreshness}
                      languages={editLanguages}
                      languageView={languageView}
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
                              name: elementName({ id: selectedElement.id, identifier: selectedElement.identifier, kind: selectedElement.acpDescription ? null : selectedElement.kind }, language),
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
                  label: confirming > 0 ? t('reviewCountConfirm', { count: waiting - confirming, confirm: confirming }) : waiting > 0 ? t('reviewCount', { count: waiting }) : t('review'),
                  nameInText: t('reviewInText'),
                  content: (
                    <ReviewPanel
                      // Another file: nothing chosen, nothing half typed.
                      key={opened}
                      review={review}
                      language={language}
                      t={t}
                      nodeOrder={withDescriptions(outline?.filter((row) => !row.reference).map((row) => row.id) ?? [], descriptions)}
                      reviewable={[...(outline?.filter((row) => !row.reference && row.reviewable).map((row) => row.id) ?? []), ...described.keys()]}
                      passesOf={profilePasses}
                      passesLoading={guidelines === null}
                      selected={selected}
                      onShow={showNode}
                      reviewer={reviewer.name}
                      recording={reviewer.recording}
                      onName={reviewer.startNaming}
                      actions={reviewActions}
                      words={reviewWords}
                      unseen={agentLink.unseen}
                      onSeen={agentLink.seen}
                      reveal={reviewReveal}
                      onChosen={setReviewChosen}
                      onRevealed={forgetReviewReveal}
                      freshness={reviewFreshness}
                      proposalsChecking={proposalsFreshness === 'checking'}
                      caseRevision={diagram?.revision ?? null}
                      reviews={reviews}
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
                              notJudged: reviewProgress.notJudged,
                              // By its identifier, as the plan's strip says it: "Checking G5".
                              checking: reviewRequest.checking,
                              reach: agentsReach,
                              marked: !proposalOpen,
                              // The review changes nothing while a proposal is open (PP8),
                              // but a cancel: an agent still files then (AU5, RP4).
                              canDismiss: !proposalOpen,
                              confirmCancel: reviewRequest.confirmCancel,
                            }}
                            t={t}
                            onCancel={() => void reviewRequest.cancel()}
                            onDismiss={() => void reviewRequest.dismiss()}
                            onCopy={(text) => {
                              // Nothing is sent: the user pastes it in their agent's chat (R9).
                              const written = navigator.clipboard?.writeText(text) ?? Promise.reject(new Error('no clipboard'));
                              written.then(
                                () => doc.say({ kind: 'requestCopied', copied: true }),
                                () => doc.say({ kind: 'requestCopied', copied: false }),
                              );
                            }}
                            // Not before the shell has said whether they are on.
                            onTurnOn={core?.agents && agents ? agentLink.turnOn : null}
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
                      onRemove={library.remove}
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
              // Under the contract table or a view it takes no focus, unseen (#1256).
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
              onContextMenu={(id, at, source, line) => {
                menuTree.current = null;
                ((fileReadOnly !== null || shownCopy !== null) && !shownArchitecture ? openReviewMenu : readOnlyView ? noMenu : openAddMenu)(id, at, source, line);
              }}
              onLineMenu={(edge, at, source) => {
                menuTree.current = null;
                openLineMenu(edge, at, source);
              }}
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
              requested={proposalOpen ? null : reviewRequest.marks}
              chosen={interfaceMarks}
              found={foundMarks}
              onProblemHover={setProblemPointed}
              onProblemClick={clickProblemMark}
              outline={outline}
              nameOf={nameOfFoundRow}
              nameOfNode={nameOfFoundNode}
              onDetails={focusDetails}
              onKeysMoving={setKeysMoving}
              nameOfLine={nameOfFoundLine}
            />
            {core &&
              views.map(({ id, Component }) => (
                <Component
                  // Another file starts it anew.
                  key={`${id}|${opened}`}
                  core={core}
                  shown={centreShown === id}
                  actions={viewActions.get(id)!}
                  show={() => showView(id)}
                  version={viewVersion}
                  language={language}
                  selected={selected}
                  title={packages.find((item) => item.theCase)?.name ?? fileName ?? ''}
                  outline={outline}
                  descriptions={descriptions}
                  packages={packages}
                  select={selectFromView}
                  holds={viewHolds.get(id)!}
                  showElement={showFromView}
                  showModule={showModuleFromView}
                  openPanel={showPanel}
                  review={{
                    suggestions: review?.suggestions,
                    decide: findings.decideOn,
                    undecide: findings.undecideOn,
                    accept: findings.acceptOn,
                    dismiss: findings.dismissOn,
                    recordedAs,
                    recordedName: reviewer.name,
                    // Not while a proposal is shown, when the core refuses a request.
                    ask: core.agents && !proposalOpen ? (node) => (agentsReach ? startAskReview(node) : agentLink.show()) : null,
                    unopened: besideLeft?.of === opened ? { name: besideLeft.name, onOpen: openBeside } : null,
                  }}
                  changeFile={{ open: doc.openChanges, close: doc.closeChanges }}
                />
              ))}
            {tableShown && centreShown === null && (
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
          </RefusalWordsContext.Provider>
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
            anchor={addMenu ? (menuTree.current ?? document.querySelector('.af-canvas-host')) : null}
            openedBy={addMenu?.source}
            onOpenChange={(open) => {
              if (!open) {
                menuTree.current = null;
                // A menu still being asked for does not open after this.
                menuRequest.current += 1;
                setAddMenu(null);
              }
            }}
            onAction={(id) => chooseMenu(String(id))}
          >
            {menuItems}
          </ContextMenu>
        )}
        {hasFile && (
          <UsePatternDialog
            ask={useAsk}
            t={t}
            refusal={(code) =>
              code === PATTERN_UNREADABLE ? t('unreadable') : code === PATTERN_UNREAD ? t('patternUnread') : code === INSTANTIATE_UNREAD ? t('instantiateUnread') : refusalText(code, 'goal', t)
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
          // Before the review and the case (S8): what a view holds of its own.
          <UnsavedDialog
            name={unsavedView?.work.name ?? ''}
            open={unsavedView !== null}
            t={t}
            onCancel={() => setUnsavedView(null)}
            onDiscard={() => {
              const then = unsavedView?.then;
              setUnsavedView(null);
              then?.();
            }}
            onSave={() => {
              const asked = unsavedView;
              setUnsavedView(null);
              void asked?.work.save().then((saved) => {
                if (saved) asked.then();
              });
            }}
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
        {hasFile && (
          <UnappliedTextDialog
            name={fileName ?? ''}
            asked={unapplied}
            t={t}
            onBack={() => {
              setUnapplied(null);
              backToUnapplied();
            }}
            onWithout={() => {
              const then = unapplied?.then;
              setUnapplied(null);
              then?.();
            }}
          />
        )}
        {hasFile &&
          (deciding?.how === 'acceptChain' || deciding?.how === 'acceptNeeded') &&
          (() => {
            const needed = deciding.how === 'acceptNeeded' ? acceptedWith(deciding.id, review?.proposals ?? [], review?.open ?? null) : null;
            // No longer to be accepted so, the review read again since: nothing to ask.
            if (deciding.how === 'acceptNeeded' && needed === null) return null;
            const chain = needed ?? review?.proposals.find((each) => each.id === deciding.id)?.chain ?? [];
            return (
              <AcceptProposalDialog
                key={`chain-${deciding.id}`}
                id={deciding.id}
                chain={chain}
                title={needed ? acceptNeededWords(needed, t) : undefined}
                summaryOf={(id) => {
                  const each = review?.proposals.find((proposal) => proposal.id === id);
                  return each ? proposalSummary(each, t, reviewWords.termName) : '';
                }}
                findings={answeredOpen(chain)}
                leaving={leftOpen(chain)}
                open
                t={t}
                recorded={recordedAs}
                checking={reviewFreshness === 'checking'}
                onAccept={(leave) => void acceptChain(chain, leave)}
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
            suggestions={suggestionsHeld}
            open={losing !== null}
            t={t}
            list={(items) => nameList(language, items)}
            onCancel={() => setLosing(null)}
            onClose={() => void answerLosing(null)}
            onSave={() => void answerLosing((written) => saveReviewWith(false, written))}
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
            files={linkedFiles.shown ? linkedFiles.files : null}
            t={t}
            reads={core?.readLinkedFile != null}
            onRead={linkedFiles.read}
            onPick={linkedFiles.pick}
            onClose={linkedFiles.close}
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
          <UnreadCopyDialog
            name={doc.fileName ?? ''}
            asked={questionsMayOpen ? doc.unreadCopy : null}
            t={t}
            onKeep={doc.keepUnreadCopy}
            onDiscard={doc.discardRecovery}
          />
        )}
        {hasFile && (
          // The browser's report kept from the case's Save (SG5), after the recovery copy's question.
          <ReportWaitingDialog
            name={reportAsks && reportAskedFor === opened ? (doc.fileName ?? '') : null}
            t={t}
            kept={reportTimes.map((time, n) => ({ id: doc.reportsWaiting[n]!.id, time }))}
            failed={doc.reportDiscardsFailed}
            onOpen={(id) => doc.openWaitingReport(id, followEdit)}
            onDiscard={doc.discardWaitingReport}
            onLater={doc.leaveWaitingReports}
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
            category={glossary?.packages.flatMap((held) => held.categories.map((each) => ({ ...each, packageId: held.id }))).find((each) => each.id === glossarySelected) ?? null}
            checking={glossaryFreshness === 'checking'}
            languages={editLanguages ?? ENGLISH_ONLY}
            side={languageView.on}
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
            onDone={async (ask, cites, asContext, module) => {
              // An away goal by support under a Strategy joins its inference (#944).
              const answer = await addAwayWith(ask.parent, ask.kind, cites, asContext, ask.revision, ask.about, followAdded(), asContext ? [] : ask.choice.described, module);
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
            {canvasSaidShown ? statusShown(state.edit !== undefined ? saidWords(state.edit) : status) : null}
          </Consequence>
        )}
        {hasFile && development && packetFor && (
          <PacketDialog
            key={packetFor.node}
            packetFor={packetFor}
            // Built again when the case, the review or the language changes.
            version={`${doc.problems?.revision ?? 0}|${doc.problems?.reviewRevision ?? 0}|${language}`}
            t={t}
            fetch={findings.fetchPacket}
            openFindings={(review?.findings ?? []).filter((finding) => finding.node.id === packetFor.node && findingOpen(finding))}
            marks={(review?.marks ?? []).filter((mark) => mark.node.id === packetFor.node)}
            assessments={(review?.assessments ?? []).filter((each) => each.node.id === packetFor.node)}
            packages={guidelines && guidelines !== 'unavailable' ? guidelines.packages : []}
            canMark={!proposalOpen}
            onMark={(pass) => marking(packetFor.node, packetFor.name, pass, true)}
            onUnmark={(pass) => marking(packetFor.node, packetFor.name, pass, false)}
            onUnassess={(guideline) => findings.unassess(packetFor.node, packetFor.name, guideline)}
            onClose={() => findings.closePacket()}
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
        {hasFile && asking && (
          <AskReviewDialog
            key={`${asking.kind}:${asking.about.node}`}
            about={asking.about}
            kind={asking.kind}
            replacing={reviewAsk?.id ?? null}
            t={t}
            onAsk={(scope) => void reviewRequest.ask(scope)}
            onClose={() => reviewRequest.stopAsking()}
          />
        )}
        {hasFile && findings.confirmingAll && (
          <ConfirmAllDialog
            findings={findings.confirmingAll.findings}
            left={findings.confirmingAll.left}
            onLeave={findings.leaveOut}
            busy={findings.confirmingAll.busy}
            refusal={findings.confirmingAll.refusal}
            language={language}
            t={t}
            recorded={recordedAs}
            checking={reviewFreshness === 'checking'}
            onConfirm={(chosen) => void findings.confirmAll(chosen)}
            onCancel={findings.closeConfirmAll}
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
            onCancel={() => findings.endFiling(false)}
            onFile={findings.fileFinding}
          />
        )}
        {reviewer.naming && (
          // Over the dialog that asks for the name, or its Change link was in, if one was: opened last.
          <ReviewerNameDialog name={reviewer.name} used={review ? reviewersOf(review) : []} t={t} onSave={reviewer.save} onCancel={reviewer.cancel} />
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
            !(openingShown.progress && doc.opening) && (statusUndo !== null || statusTakesBack)
              ? // A test id is a button's attribute, which the action's type leaves unnamed.
                {
                    label: t('undo'),
                    onClick: () => void (statusUndo !== null ? undoOf(statusUndo) : findings.takeBack(state.kind === 'findingResolved' || state.kind === 'findingConfirmed' ? state.id : undefined)),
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
        <span className="af-visually-hidden" aria-live="polite" data-testid="find-said">
          {find.said}
        </span>
        {/* The open's start and its end, said politely (P7). */}
        {/* What a move or a connection asks, said as it starts: the banner itself comes with its text (#1324). */}
        <span className="af-visually-hidden" aria-live="polite" data-testid="move-announced">
          {moving && !moving.dragged ? t(moving.connect ? CONNECT_PROMPTS[moving.connect] : 'movePrompt', { kind: kindName(moving.kind, t), identifier: moving.identifier }) : ''}
          {/* The keyboard's way too, which the banner has behind its (?). */}
          {moving && !moving.dragged && !moving.connect ? ` ${t('moveKeysTip', { identifier: moving.identifier })}` : ''}
        </span>
        <span className="af-visually-hidden" aria-live="polite" data-testid="open-announced">
          {openAnnounced}
        </span>
        {/* The pattern's copy opened (TP14): said, as the canvas's name and the chip are not; whole, though only its name changed. */}
        <span className="af-visually-hidden" aria-live="polite" aria-atomic="true" data-testid="pattern-copy-announced">
          {shownCopySaid}
        </span>
        {/* The language F8 chose (#1690): said again for each press, though the words may be the same. */}
        <span className="af-visually-hidden" aria-live="polite" data-testid="language-announced">
          {languageAnnounced && <span key={languageAnnounced.at}>{languageAnnounced.text}</span>}
        </span>
        {/* The diagram Back or Forward came to (#2020), said again for each. */}
        <span className="af-visually-hidden" aria-live="polite" data-testid="diagram-announced">
          {wentTo && <span key={wentTo.at}>{t('diagramAnnounced', { name: wentTo.name })}</span>}
        </span>
        <span className="af-visually-hidden" aria-live="polite" data-testid="review-announced">
          {reviewRequest.announced}
        </span>
        {recentChoiceUnsaved && <Status tone="warning" data-testid="recent-choice-unsaved"><span role="alert">{t('recentChoiceUnsaved')}</span></Status>}
        {hasFile && linkedFiles.unread > 0 && (
          // The files the case cites, not read until the user chooses (SF2).
          <StatusBarButton onClick={linkedFiles.show} data-testid="linked-status">
            {t('linkedStatus', { count: linkedFiles.unread })}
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
        {hasFile && hiddenProblems.count > 0 && (
          <StatusBarButton tone={hiddenProblems.error ? 'error' : 'warning'} title={t('problemsHiddenTip')} onClick={() => showPanel('problems')} data-testid="problems-hidden">
            {t('problemsHidden', { count: hiddenProblems.count })}
          </StatusBarButton>
        )}
        {hasFile && fileReadOnly !== null && (
          // A label that opens what it means, and the import that makes an
          // editable case of it (GF-2), beside it (no sentence in the frame).
          <Popover
            label={t('aboutReadOnlyFile')}
            description={t(fileReadOnly)}
            placement="top"
            trigger={<StatusBarButton data-testid="read-only">{t('readOnlyFile')}</StatusBarButton>}
          >
            {(close) => (
              <Button
                onClick={() => {
                  close();
                  startImport();
                }}
                data-testid="read-only-import"
              >
                {t('importGsnMenu')}
              </Button>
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
        {hasFile && reviewRequest.shown && (
          // The request's state, whatever panel is open (RP1): opens the
          // Review tab at the request.
          <ReviewStatus
            shown={reviewRequest.shown}
            language={language}
            t={t}
            onOpen={() => showPanel('review')}
          />
        )}
        <NewVersion available={siteUpdated} open={hasFile} t={t} onReload={reloadPage} />
        {viewport && diagram && <Status data-testid="zoom">{t('zoom', { percent: Math.round(viewport.scale * 100) })}</Status>}
      </StatusBar>
      {agentLink.shown && agents && (
        <AgentsDialog
          agents={agents}
          t={t}
          time={(at) => new Date(at).toLocaleTimeString(language)}
          onSet={agentLink.setOn}
          findingsCap={agentLink.findingsCap}
          capFailed={agentLink.capFailed}
          onFindingsCap={agentLink.setFindingsCap}
          saveOnAccept={saveOnAccept}
          onSaveOnAccept={savesOnAccept ? setSaveOnAccept : undefined}
          onCopy={agentLink.copy}
          server={agentLink.server}
          web={core?.agents?.web ?? true}
          onCopySetup={agentLink.copy}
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
          tools={core?.agents?.tools}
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
          onWithdrawLibrary={agentLink.withdrawLibrary}
          onWithdrawAlways={agentLink.withdrawAlways}
          onClose={agentLink.close}
        />
      )}
      {/* Mounted from the start, so its live region is in the page before
          its text (DATUM decision 0033); F6 reaches its actions. */}
      <Notice
        open={reviewRequest.finished !== null || shownNews.length > 0}
        label={t('agentNoticeLabel')}
        onDismiss={dismissAgentNews}
        actions={[
          { label: t('agentNoticeLater'), onClick: dismissAgentNews },
          { label: t('agentNoticeView'), onClick: viewAgentNews, primary: true },
        ]}
      >
        {/* A request finished: one Notice in place of what each filing would say (RP11). */}
        {reviewRequest.finished ? t(reviewRequest.finished.kind === 'challenge' ? 'challengeStatusFinished' : 'reviewStatusFinished', reviewRequest.finished) : noticeText(shownNews, t, newsNames)}
      </Notice>
      <ReloadDialog
        open={reloadAsk}
        t={t}
        onCancel={() => setReloadAsk(false)}
        onReload={() => {
          setReloadAsk(false);
          reloadPage();
        }}
      />
      <PanelSizesDialog
        open={panelSizesShown && hasFile && panelSizesReason === null}
        t={t}
        measure={measure}
        layout={shownLayout(layout, measure?.tier ?? null)}
        onLayoutChange={changeLayout}
        onClose={() => setPanelSizesShown(false)}
      />
      <ShortcutsDialog open={shortcutsShown} t={t} desktop={inDesktop()} savesAs={!!core?.saveAs} onClose={() => setShortcutsShown(false)} />
      <WhatsNewDialog open={whatsNewShown} t={t} link={(href) => productOpener.link(href)} onClose={() => setWhatsNewShown(false)} />
      <AboutDialog open={aboutShown} t={t} desktop={inDesktop()} openSource={productOpener.link(SOURCE)} onClose={() => setAboutShown(false)} />
      <AgentAskDialog ask={agents?.asks[0] ?? null} sessions={sessionsAsking(agents?.asks ?? [])} caseName={fileName ?? ''} read={agentsRead} t={t} onAnswer={agentLink.answer} />
      {/* Over the window until the core is ready and the shell has said whether it opens a file (#1110). */}
      {progress &&
        createPortal(
          <StartupSplash
            progress={progress}
            ready={core !== null && asked}
            failure={state.kind === 'failed' ? { code: state.code, detail: state.detail, cause: state.cause } : null}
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
