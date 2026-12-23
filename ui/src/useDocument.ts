// The open document as the page sees it: starting the core, opening files in
// order, and asking the core for the views the page shows, each checked
// against what is on screen before it is shown (freshness.ts). The document
// itself is in the core; this keeps only the answers.
//
// It also asks the shell to keep a recovery copy about a second after each
// change, while the case has changes that are not saved, and offers a copy
// found when a file opens before anything else (plan decisions R2 and R5).

import type { CoversAnswer, CoversSaid } from './properties/Covers';
import { useCallback, useEffect, useRef, useState } from 'react';
import { findEdge } from './canvas/draw';
import { opensOnModules } from './diagram/outline';
import type {
  AcpChoices,
  ArtifactField,
  PatternUseAsk,
  BallGone,
  ReviewOpened,
  ChangesOpened,
  ChangeVerdict,
  SaveResult,
  SvgExport,
  PageExport,
  ExportViewer,
  AcpRemoval,
  AcpKind,
  AddChoice,
  DefeatChoice,
  Declaration,
  HeldLine,
  Core,
  DiagramAt,
  EditLanguages,
  UntaggedTexts,
  EditResult,
  ElementKind,
  History,
  LineEnds,
  LineRemoval,
  NodeKind,
  ImportRefusal,
  OpenedFile,
  OpenPhase,
  OpenResult,
  OutlineRow,
  Package,
  Problems,
  RecentFile,
  ModuleTargets,
  MoveTargets,
  ConnectTarget,
  ConnectTargets,
  MultiplicityChoices,
  AwayChoices,
  ContractParticipants,
  ContractTable,
  MultiplicityKind,
  Removal,
  RemovalCiter,
  TextField,
  WhenHeld,
  PatternTopic,
  CseRegister,
  EvidenceRegister,
  CaseInputs,
  CitableEvidence,
  Glossary,
  Guidelines,
  TermUses,
  GlossaryUses,
  TermField,
  TextStyle,
  Proposing,
  Review,
  ReviewResult,
  Relinked,
} from './core/Core';
import { OPEN_CANCELLED } from './core/Core';
import { StartError } from './core/start';
import { openOf, unknownOf } from './overview/change';
import { DROPPED, withLanes, type Derived as DerivedName, type DerivedAnswer, type Laned } from './core/lanes';
import { reportSent } from './testHook';
import type { Details } from './properties/ElementProperties';
import type { HeldChange } from './diagram/addMenu';
import { fileShown } from './properties/keptDraft';
import type { OfferedRecovery } from './shell/RecoveryDialog';
import { keepSaid, nextOffer, offeredOf } from './shell/recoveryOffers';
import { newerDiagram } from './review/freshness';
import { saveNeedsSaying } from './shell/saveWords';
import { besideEdit } from './shell/statusUndo';
import { CASE_BYTES_MAX, caseTooLarge, readCapped } from './shell/fileCaps';
import type { Language } from './i18n/messages';
import type { TextOutcome } from './properties/textDraft';
import exampleUrl from '../../testdata/sacm/assurance-forge-braking-example.sacm.xmi?url';

/** How long the welcome page waits for the recent files, in milliseconds, before it shows without them: long, as a list that comes later moves the page's actions. */
const RECENT_WAIT = 3000;

/**
 * The example the welcome page opens: its name, as a file would have one.
 * The web shell keeps recent files and recovery copies by name, so it is one
 * no file of the user's is likely to have.
 */
const EXAMPLE_NAME = 'assurance-forge-braking-example.sacm.xmi';

/** The language a name first written is tagged with (W16), as the core's `af_terms::text::DEFAULT_LANGUAGE`. */
const ENGLISH = 'en';

/** How long after the last change a recovery copy is kept, in milliseconds (R2). */
/** The frontend's own code: a review call the shell or the core did not answer. */
export const REVIEW_NOT_ANSWERED = 'AF-REVIEW-011';

export const RECOVERY_DELAY = 1000;

/**
 * What the status line says, of the document and of what was last done to
 * it. A state an edit gave carries `made`, the revision the edit made, which
 * the status line's Undo takes back while it is the last (UT3).
 */
/**
 * `made`: the revision of the edit whose Undo the status line offers;
 * `edit`: that edit's own message, when this one is an agent's news said
 * beside it (#1075).
 */
export type DocumentState = Said & { made?: number; edit?: Said & { made?: number } };

/**
 * A module whose sharing a public mark changed (MX16): narrowed, it shares
 * only its public elements, and `cited` names the away elements that are
 * reported for it; or it shares all its elements again.
 */
export interface ModuleSharing {
  module: string;
  narrowed: boolean;
  cited?: string;
}

type Said =
  | { kind: 'starting' }
  | { kind: 'recentGone' }
  | { kind: 'libraryGone' }
  | { kind: 'failed'; code: string; detail: string }
  | { kind: 'empty' }
  /** The recent files cleared from the welcome page: said, as the list going is not (#1065). */
  | { kind: 'recentCleared' }
  | { kind: 'unreadable' }
  /** A case read, but the Japanese faces its text needs could not be fetched (#1124): nothing is open. */
  | { kind: 'fontsMissing' }
  /** `open`: a diagram was to be drawn, which is said; else only that the fonts were not loaded (#1124). */
  | { kind: 'fontsFailed'; open: boolean }
  | { kind: 'relayoutFailed' }
  | { kind: 'result'; result: OpenResult }
  /** The user cancelled the open of `name` (RS8): nothing is open. */
  | { kind: 'openCancelled'; name: string }
  /**
   * A node added; for an away element, the module its compartment names
   * (MX5); the relationship it joined as a premise that keeps its description,
   * by the identifier of what it is to (W3, #944).
   */
  | { kind: 'added'; added: NodeKind; identifier: string; module?: string; described?: string[] }
  /** A counter goal or counter evidence added: a challenge. */
  | { kind: 'challenged'; added: NodeKind; identifier: string }
  /** An assurance claim point added: its identifier. */
  | { kind: 'acpAdded'; identifier: string }
  /** An assurance claim point removed: its label, and whether its confidence argument went too. */
  | { kind: 'acpRemoved'; label: string; withArgument: boolean }
  /**
   * A line removed: the identifiers of its ends, the labels of the ACPs
   * that went with it, and the ball on it, which went too (W37, W55).
   */
  | { kind: 'lineRemoved'; from: string; to: string; acps: string[]; ball: BallGone | null }
  /** A goal that exists named as an assurance claim point: the ACP's label. */
  | { kind: 'acpLinked'; label: string }
  | { kind: 'textChanged'; field: TextField }
  /**
   * A statement's text said to be in another language, or removed (#1307):
   * what was done, the languages by tag (null for none), and the language
   * the diagram shows the statement in now, where that changed ('' for no
   * text at all, LG5).
   */
  | { kind: 'statementLanguage'; action: 'move' | 'swap' | 'replace' | 'remove'; from: string | null; to: string | null; shownNow?: string }
  /** A further description added, changed or removed (#1364): the number its label shows, 2 for the second description. */
  | { kind: 'furtherDescription'; action: 'added' | 'changed' | 'removed'; place: number }
  /** A topic of the pattern's description set in Pattern Properties (W77). */
  | { kind: 'patternTextChanged'; topic: PatternTopic }
  /** The description of the module, contract module or case shown set in Element Properties (W102). */
  | { kind: 'packageDescriptionChanged' }
  /** A solid ball's label set on a node it marked uninstantiated too (PT6): its identifier. */
  | { kind: 'labelMarked'; identifier: string }
  /**
   * A node removed, with `more` elements under it, the labels of the ACPs
   * that went with it, and the modules whose interface went too, which share
   * all their elements again (MX16).
   */
  | { kind: 'removed'; removed: NodeKind; identifier: string; more: number; acps: string[]; publications: string[]; sharedAgain: string[]; described: string[] }
  /** A node moved; to the top level (`to` null), the ball on its line went with the line (W21, W55). */
  | { kind: 'moved'; moved: NodeKind; identifier: string; to: string | null; ball: BallGone | null; described: string[] }
  /** A node moved into another module (W105, #1359), with `more` nodes under it only through it: the module's identifier. */
  | { kind: 'movedToModule'; moved: NodeKind; identifier: string; module: string; more: number }
  /** A node given another parent, or its first (`first`, #1324): the identifiers of both. */
  | { kind: 'connected'; connected: NodeKind; identifier: string; to: string; described: string[]; first?: boolean }
  /** A counter goal or counter evidence moved: what it challenges now. */
  | { kind: 'challengeMoved'; identifier: string; to: string }
  /**
   * A Goal's undeveloped mark set or cleared: its identifier, and whether
   * the mark replaced its to-be-supported-by-contract mark (MX18).
   */
  | { kind: 'undevelopedSet'; undeveloped: boolean; identifier: string; wasContract?: boolean }
  /** A node's uninstantiated mark set or cleared (W54): its identifier. */
  | { kind: 'uninstantiatedSet'; uninstantiated: boolean; identifier: string }
  /** An away element's own text cleared (W95, #742): the identifier it repeats. */
  | { kind: 'awayTextCleared'; identifier: string }
  /**
   * A node's public mark set or cleared (W67): with `module`, the module that
   * now shares only its public elements, or everything again (MX16); with
   * `cited`, the away elements that first mark reports, named.
   */
  | { kind: 'publicSet'; isPublic: boolean; identifier: string; module?: string; cited?: string }
  /**
   * A Goal's to-be-supported-by-contract mark set or cleared (W70, MX18):
   * its identifier, and whether it was undeveloped, which the mark replaced.
   */
  | { kind: 'contractSet'; supportedByContract: boolean; identifier: string; wasUndeveloped: boolean }
  /**
   * A node or a line marked defeated, or its defeat cleared (W87, W88): a
   * node's identifier, or for a line the identifiers of its two ends.
   */
  | { kind: 'defeatSet'; defeated: boolean; identifier: string; line?: { from: string; to: string } }
  /**
   * A line's ball set or removed (W55): the node at its lower end, whether
   * that marked it uninstantiated, and whether its label went with it.
   */
  | { kind: 'multiplicitySet'; multiplicity: MultiplicityKind | null; identifier: string; choice: string | null; marked: boolean; unmarked: boolean; unlabelled: boolean }
  /** A join repaired (W27); the relationship it left that keeps its description (#944). */
  | { kind: 'repaired'; repaired: NodeKind | null; identifier: string; described: string[] }
  /** Nodes that shared an identifier renumbered: the identifiers they were given. */
  | { kind: 'renumbered'; identifiers: string[] }
  /** A Strategy at an end made the reasoning under its Goal: their identifiers. */
  | { kind: 'strategyFolded'; strategy: string; goal: string }
  | { kind: 'choiceAdded'; goal: string }
  | { kind: 'choiceRemoved' }
  /**
   * A term or a category added or removed: its name, or a term's text when
   * it has none; `language`, the name's (#1190): null for a text in none,
   * undefined for an id, which is no case text. So for each name below.
   */
  | { kind: 'termAdded'; name: string; language?: string | null; newGlossary: boolean }
  | { kind: 'termRemoved'; name: string; language?: string | null }
  /** A token declared a parameter of the pattern (W79). */
  | { kind: 'parameterDeclared'; token: string }
  /** A parameter no text uses removed (W43). */
  | { kind: 'parameterRemoved'; token: string }
  /** A pattern used in the case (W80, W81): its name. */
  | { kind: 'patternUsed'; name: string; language?: string | null }
  | { kind: 'categoryAdded'; name: string; language?: string | null }
  | { kind: 'categoryRemoved'; name: string; language?: string | null }
  /** A term's text or categories, or a category's name, changed. */
  | { kind: 'glossaryChanged' }
  /** An evidence's location changed: with `shared`, every evidence whose location it is, its own first (EV8). */
  | { kind: 'locationChanged'; shared?: string[] }
  /** An evidence's version or date changed (W53): with `shared`, every evidence whose artifact it is, its own first. */
  | { kind: 'artifactChanged'; field: ArtifactField; shared?: string[] }
  /**
   * An Artifact or Resource the file holds cited by the evidence `identifier`
   * (W101, #1380): its kind, and what names it, its name in its language,
   * else a Resource's location, else its id (`language` undefined); with
   * `shared`, the other evidence citing it, which an edit of it changes too (EV8).
   */
  | { kind: 'evidenceCited'; identifier: string; resource: boolean; name: string; language?: string | null; shared: readonly string[] }
  /**
   * The evidence `identifier` no longer cites an Artifact or Resource (W104,
   * #1380), which stays in the file: named as `evidenceCited` names it; with
   * `still`, the other evidence citing it, none when no Solution does.
   */
  | { kind: 'evidenceUncited'; identifier: string; resource: boolean; name: string; language?: string | null; still: readonly string[] }
  /** What a report covers changed (W106, #1489): see `CoversSaid`. */
  | CoversSaid
  /** A Resource nothing cited removed: its name, or null when it has none. */
  | { kind: 'resourceRemoved'; name: string | null; language?: string | null }
  /** An Artifact nothing cited removed (W103): its name, or null when it has none. */
  | { kind: 'artifactRemoved'; name: string | null; language?: string | null }
  /**
   * A module added, renamed or removed (W57 to W59): its name, the new one
   * for a rename. It says which module, as its identifier does (MX5), so it
   * takes no language (the maintainer's decision on #1190).
   */
  | { kind: 'moduleAdded'; name: string }
  | { kind: 'moduleAddedInside'; name: string; inside: string }
  /** A contract module made (W71), between the modules `modules` names. */
  | { kind: 'contractModuleAdded'; name: string; modules: readonly string[] }
  | { kind: 'moduleRenamed'; name: string; contract?: boolean }
  | { kind: 'moduleRemoved'; name: string; contract?: boolean }
  /** The case itself renamed (W93): its new name, the case's text, in its language. */
  | { kind: 'caseRenamed'; name: string; language: string | null; retagged: boolean }
  /** A pattern's copy removed from the case (W82): the pattern's name. */
  | { kind: 'patternRemoved'; name: string; language?: string | null }
  | { kind: 'undone' }
  | { kind: 'redone' }
  /**
   * A refusal; `citedBy`, the away elements that refuse a removal
   * (AF-EDIT-068); `held`, the line a change is refused for and what it
   * holds, with the change (AF-EDIT-015, #940); `atField`, the element
   * whose field says it too, in Element Properties (#1300).
   */
  | { kind: 'editRefused'; code: string; about: NodeKind | null; citedBy?: RemovalCiter[]; held?: { line: HeldLine; change: HeldChange }; atField?: string }
  /** A line's declaration cleared (W89, #940): the line by its ends, and what it was declared. */
  | { kind: 'declarationCleared'; from: string; to: string[]; declaration: Declaration }
  /** The case's texts with no language tagged (#1195, W92): how many, and with what language tag. */
  | { kind: 'untaggedTagged'; count: number; language: string }
  /** The case's second language chosen, or taken back (null) (#1322); `atField`: the popup at its field says it (#1482). */
  | { kind: 'secondLanguage'; language: string | null; atField: boolean }
  /**
   * The case saved, and with it the review when it had something to save
   * (SG5 of the agent save plan): `review` is how its report fared.
   */
  | { kind: 'saved'; name: string; downloaded: boolean; relinked?: Relinked[]; review?: SaveResult }
  /** The GSN Metamodel file `source` imported (GF-2), as the case `name`, opened in its place. */
  | { kind: 'imported'; source: string; name: string; downloaded: boolean }
  | { kind: 'saveRefused'; code: string; document?: string }
  /** The review saved to a report (RR7), or its Markdown written (RR10). */
  | { kind: 'reviewSaved'; name: string; downloaded: boolean; markdown: boolean }
  | { kind: 'findingsExported'; name: string; downloaded: boolean }
  | { kind: 'findingsExportRefused'; code: string }
  | { kind: 'cseExported'; name: string; downloaded: boolean }
  | { kind: 'cseExportRefused'; code: string }
  | { kind: 'reviewSaveRefused'; code: string }
  /** The diagram exported as SVG (X1 of the diagram export plan), as the interactive page (X3) or as the website kit (X5), `as` says: the file's name. */
  | { kind: 'svgExported'; name: string; downloaded: boolean; as: 'picture' | 'page' | 'kit' }
  | { kind: 'svgExportRefused'; code: string }
  /** A review report opened in place of the review (RR6), with what came back. */
  | { kind: 'reviewOpened'; findings: number; marks: number; proposals: number; stale: number; orphaned: number }
  | { kind: 'reviewOpenRefused'; code: string; arguments: string[] }
  /** A change file held beside the file open (#1489): its reports to look at again, and those not known. */
  | { kind: 'changesOpened'; name: string; again: number; unknown: { reports: number; others: number } }
  | { kind: 'changesRefused'; code: string; arguments: string[] }
  | { kind: 'changesClosed' }
  | { kind: 'restored' }
  | { kind: 'findingsRestored' }
  /** A proposal started, closed, accepted or rejected (milestone 4, step 2). */
  | { kind: 'proposalShown'; id: string }
  | { kind: 'proposalClosed'; id: string }
  /**
   * Proposals accepted; `modules`, how the public marks they set changed
   * what modules share (MX16, #753); `saved`, how the save that followed
   * went, with Save when I accept a proposal on (SG9 of the agent save plan).
   */
  | { kind: 'proposalAccepted'; ids: readonly string[]; modules?: ModuleSharing[]; saved?: SaveResult }
  | { kind: 'proposalRejected'; ids: readonly string[] }
  | { kind: 'proposalRemoved'; id: string }
  | { kind: 'proposalRemade'; id: string }
  | { kind: 'markSet'; node: string; pass: string }
  | { kind: 'markRemoved'; node: string; pass: string }
  /** A report a change affects decided on, or its decision taken back with null (#1489). */
  | { kind: 'changeDecided'; name: string | null; verdict: ChangeVerdict | null }
  | { kind: 'markTaken'; node: string; pass: string }
  /** A linked file read, or not, by the user's choice (SF2 of docs/roadmap/modular-files.md). */
  | { kind: 'linkedRead'; document: string }
  | { kind: 'linkedNotRead'; document: string; code: string; cause: string | null }
  | { kind: 'linkedWrongName'; document: string; chosen: string }
  /** What an agent filed in the review (milestone 5, step 2, DL8). */
  | { kind: 'agentFiled'; client: string; what: string; id: string; node: string }
  | { kind: 'agentSaved'; client: string; case: string | null; review: string | null }
  /** A review request recorded for the user's own agent (DL16). */
  | { kind: 'reviewAsked'; id: string }
  /** A challenge request recorded (CR3 of the challenge round). */
  | { kind: 'challengeAsked'; id: string }
  /** A challenge recorded in the case as the counter goal `identifier` (CR7), one undo step. */
  | { kind: 'challengeRecorded'; finding: string; identifier: string; refuted?: boolean; counteredBy?: string }
  /** The web page's pairing code copied, for the user's agent (WL11), or not (#1121). */
  | { kind: 'pairingCopied'; copied: boolean }
  | { kind: 'setupCopied'; client: string; copied: boolean }
  /** The bundle or the plugin's folder the desktop package carries, or a client's install link, opened by the shell or not (DI11, #1321). */
  | { kind: 'agentFileOpened'; which: 'bundle' | 'plugin' | 'vscode' | 'cursor'; opened: boolean }
  /** A client's install link followed in the browser, which hands it to the system (#1321): whether it opened is not known. */
  | { kind: 'agentInstallAsked'; which: 'vscode' | 'cursor' }
  /** A web address being opened (#1038, CS10): in the system's browser (the desktop) or a new tab. */
  | { kind: 'addressOpening'; address: string; inBrowser: boolean }
  /** A web address the desktop did not open: its code, `address-unopened` or a refusal. */
  | { kind: 'addressFailed'; address: string; code: string }
  /** The review request's words copied for the user's agent, or not (R9 of the UI text plan). */
  | { kind: 'requestCopied'; copied: boolean }
  /** Agents (MCP) turned on from the review request (R10). */
  | { kind: 'agentsTurnedOn' }
  | { kind: 'agentChallengesNotSet' }
  /** The cap on an agent's findings not taken by the shell's link (#1151). */
  | { kind: 'agentFindingsCapNotSet' }
  /** Always for this client withdrawn from a client in the Agents dialog, or not (#1280): by the name it is shown by. */
  | { kind: 'agentAlwaysStopped'; client: string; stopped: boolean }
  /** A stale finding said to still apply (RV5). */
  | { kind: 'findingConfirmed'; id: string }
  /** A finding removed in the Review tab: said, as focus goes on to another row (#1054). */
  | { kind: 'findingRemoved'; id: string }
  /** Why a proposal is proposed, saved (AU8): said, as the heading focus goes to says nothing new (#1054). */
  | { kind: 'proposalWhySaved'; id: string; cleared: boolean }
  /** The review request cancelled in the Review tab (DL16, RP4), with the findings filed for it, kept (RP9). */
  | { kind: 'reviewCancelled'; id: string; findings: number; challenge?: boolean }
  /** Asking, withdrawing or dismissing a review request refused (DL16): why, in words. */
  | { kind: 'reviewRequestRefused'; text: string }
  | { kind: 'recoveryDiscarded' }
  | { kind: 'reportDiscarded' }
  /** Copies found that cannot be read (R7), each code in the order met: every one said (#1106). */
  | { kind: 'recoverySetAside'; codes: string[] }
  | { kind: 'recoveryNotKept'; code: string }
  /** The desktop set aside an earlier session's copy beside the file before keeping this one (#1062, #1088). */
  | { kind: 'recoveryEarlierSetAside' };

/**
 * What an accepted edit gave, for the view to follow before it is painted:
 * the diagram on screen before, the new one, the node to keep in place first,
 * and the element to select: the one added, or the node a removed one was
 * under (null for undo and redo).
 */
/**
 * Where a connection may be made (W47 to W50, W96; #1324): a move's places,
 * each node with the lines it may take there. `id` is the node connected,
 * or, from the parent's side, the parent.
 */
export type Connecting = Omit<MoveTargets, 'nodes'> & { nodes: ConnectTarget[] };

export type EditShown = (before: DiagramAt | null, next: DiagramAt, anchor: string | null, added: string | null) => void;

/**
 * A diagram that could not be laid out again: for want of the Japanese
 * faces, which could not be fetched or read, said so (#1124); with no case
 * `open`, only that the fonts could not be loaded.
 */
export function relayoutFailed(error: unknown, open = true): DocumentState {
  return error instanceof StartError ? { kind: 'fontsFailed', open } : { kind: 'relayoutFailed' };
}

/**
 * Another package or view shown in place of `before`, the diagram on the
 * page, as `to` asks the core: its diagram (`next`), or nothing if the core
 * would not show it. One whose diagram could not be laid out (the Japanese
 * faces not fetched, #1124) is not shown, and the core is put back to
 * `before`, so the two agree on what is shown: the failure is said.
 */
export async function showInstead(
  core: Core,
  to: (on: Core) => Promise<boolean>,
  before: DiagramAt | null,
): Promise<{ shown: boolean; next?: DiagramAt | null; failed?: DocumentState }> {
  try {
    if (!(await to(core))) return { shown: false };
  } catch {
    return { shown: false };
  }
  try {
    return { shown: true, next: await core.diagram() };
  } catch (error) {
    const failed = relayoutFailed(error);
    if (!before) return { shown: false, failed };
    try {
      const back = await (before.architecture ? core.showArchitecture(before.package) : core.showPackage(before.package));
      return back ? { shown: false, next: await core.diagram(), failed } : { shown: false, failed };
    } catch {
      return { shown: false, failed };
    }
  }
}

/**
 * An open on its way (RS9): the file's name, and the phase the core last
 * said it started, null before the first. `id` is the open's own, the same
 * across its phases.
 */
export interface Opening {
  id: number;
  name: string | null;
  phase: OpenPhase | null;
}

/** Among the opens on their way, the open dialog's, which has no request until a file is chosen. */
const DIALOG = -1;

export function useDocument(start: (language: Language) => Promise<Core>, initialLanguage: Language, language: Language, sharedOnce = false) {
  // The core behind the two lanes (core/lanes.ts, RS5): the user's commands
  // and their answers first, the answers derived from a revision after.
  const [core, setCore] = useState<Laned | null>(null);
  const [state, setState] = useState<DocumentState>({ kind: 'starting' });
  const [diagram, setDiagram] = useState<DiagramAt | null>(null);
  // What the left panels show: the argument's tree and the file's packages.
  const [outline, setOutline] = useState<OutlineRow[]>([]);
  const [packages, setPackages] = useState<Package[]>([]);
  // The problem list of the revision on screen; null while nothing is open.
  const [problems, setProblems] = useState<Problems | null>(null);
  // The problem list is being made again (RS10): asked and not yet answered.
  // Counted, so only the answer to the last asked ends it.
  const [problemsChecking, setProblemsChecking] = useState(false);
  // The problem list of the case shown could not be read: an open's comes
  // after its diagram (RS7), so the case is shown without one.
  const [problemsUnread, setProblemsUnread] = useState(false);
  const problemsAsked = useRef(0);
  // The review changed and the problem list, which carries its revision and
  // so asks for it again, is not yet read: the review shown is an older one.
  const [reviewStale, setReviewStale] = useState(false);
  const [fileName, setFileName] = useState<string | null>(null);
  const [recent, setRecent] = useState<RecentFile[]>([]);
  // Whether the list has been read once: until then an empty one says nothing.
  const [recentRead, setRecentRead] = useState(false);
  // A file is being read, or the shell has not yet said whether it was started
  // with one: the welcome page waits, so it does not flash before a diagram.
  const [reading, setReading] = useState(false);
  const [asked, setAsked] = useState(false);
  // The open on its way, which the page shows with its phase after 300 ms,
  // and offers to cancel after 2 s (RS8, RS9); null when none is.
  const [opening, setOpening] = useState<Opening | null>(null);
  const openings = useRef(0);
  // The request whose open the page last sent the core (the shell's open
  // dialog included): a phase the core tells is of that open, and shown
  // only while that request is the page's latest (RS9).
  const sentFor = useRef<number | null>(null);
  // The requests whose open the core may have made and the page not yet
  // shown (DIALOG for the open dialog's): the core holds the next document
  // while the page still shows the one before, so an edit of the one shown
  // is not made: it goes with its file, not into the other (#1251).
  const coreAhead = useRef(new Set<number>());
  // What Edit ▸ Undo and Redo can do; null while nothing is open.
  const [history, setHistory] = useState<History | null>(null);
  // What the document on screen says of itself when it is a pattern (R24,
  // TP2): it is edited in the pattern editor (TP19). Read with the history
  // at every revision, so an open, a restore, an undo and a redo are all
  // followed. Null for a case, or nothing open.
  const pattern = history?.pattern ?? null;
  // Counts the files opened: what resets for a new file (the view, the
  // selection, the tree's branches) does not reset for a new revision of it.
  const [opened, setOpened] = useState(0);
  // A recovery copy found when the file opened, offered until it is
  // restored or discarded (R5).
  const [recovery, setRecovery] = useState<OfferedRecovery | null>(null);
  // The browser's report kept from the case's Save (SG5 of the agent save
  // plan), found when the file opened: offered until opened or discarded,
  // after the recovery copy, and not once that is restored.
  const [reportWaiting, setReportWaiting] = useState(false);

  // A file given before the core is ready waits for it.
  // A file read, or one refused by its size (`bytes` null), before the core started.
  const [pending, setPending] = useState<{ name: string; bytes: Uint8Array | null; size: number; request: number } | null>(null);
  // Each open is numbered, so a slower earlier read cannot replace the file
  // chosen last.
  const latest = useRef(0);
  // The revision on screen, or null. A relayout (language, text size) shows a
  // diagram only of that revision, and only a newer layout of it.
  const shown = useRef<number | null>(null);
  /**
   * The edits applied lately: the revision on screen when each was sent, and
   * the one it made. A command asked at a revision these alone have moved on
   * from was asked on the same screen as they were, by the click that sent
   * them (a text field left by it), and follows them ({@link followingEdits}),
   * for as long as a click takes: a second after, it is refused again.
   */
  const followed = useRef<{ from: number; made: number; at: number }[]>([]);
  // A relayout answered for a revision newer than the one on screen: an edit
  // is on its way, and reads its picture again once shown, so a language or
  // text size chosen meanwhile is not lost.
  const missed = useRef(false);
  const showRelayout = useCallback((next: DiagramAt | null) => {
    if (next && shown.current !== null && next.revision > shown.current) missed.current = true;
    setDiagram((current) => newerDiagram(current, next, shown.current));
  }, []);
  const coreRef = useRef<Laned | null>(null);
  coreRef.current = core;
  // The diagram on screen, for an edit to say what it replaced.
  const diagramRef = useRef(diagram);
  diagramRef.current = diagram;
  const outlineRef = useRef(outline);
  outlineRef.current = outline;
  /** Nothing is open on the page: the welcome page shows. */
  const clear = useCallback(() => {
    shown.current = null;
    coreAhead.current.clear();
    followed.current = [];
    setDiagram(null);
    setOutline([]);
    setPackages([]);
    setProblems(null);
    problemsAsked.current += 1;
    setProblemsChecking(false);
    setProblemsUnread(false);
    setReviewStale(false);
    setFileName(null);
    setReading(false);
    setOpening(null);
    setHistory(null);
    setRecovery(null);
    setReportWaiting(false);
  }, []);
  /** A read that failed, unless a later request has started: nothing is open, in the core too. */
  const unreadable = useCallback(
    (request: number, error?: unknown) => {
      if (request !== latest.current) return;
      clear();
      setState({ kind: error instanceof StartError ? 'fontsMissing' : 'unreadable' });
      void coreRef.current?.close();
    },
    [clear],
  );
  /**
   * Reads the problem list on its own, so that a failure to read the rest
   * of an edit's answers does not leave it at an older revision; shown only
   * if it is of the revision on screen.
   */
  const readProblems = useCallback((on: Laned, request: number) => {
    const revision = shown.current;
    if (revision === null) return;
    problemsAsked.current += 1;
    const asked = problemsAsked.current;
    setProblemsChecking(true);
    // Dropped unsent once another revision is on screen, another file is
    // opened or the list is asked again: each of those asks for its own.
    on.derived('problems', revision, () => request === latest.current && asked === problemsAsked.current).then(
      (listed) => {
        // Dropped with nothing asked since (another open begun that came to
        // nothing): the list shown is checked by its revision alone.
        if (listed !== DROPPED && request === latest.current && listed && listed.revision === shown.current) {
          setProblems(listed);
          setProblemsUnread(false);
        }
        if (asked === problemsAsked.current) {
          setProblemsChecking(false);
          setReviewStale(false);
        }
      },
      () => {
        if (asked === problemsAsked.current) {
          setProblemsChecking(false);
          setReviewStale(false);
          // A list held before stays, marked as before; with none, the
          // page says the case's problems could not be read.
          setProblemsUnread(true);
        }
      },
    );
  }, []);
  /**
   * A linked file read, or not (SF3 of docs/roadmap/modular-files.md): the
   * away elements that cite it are drawn again, as for another language,
   * at the same revision; the tree and the problem list are read again.
   */
  const relinked = useCallback(async () => {
    if (!core) return;
    const request = latest.current;
    let next, rows;
    try {
      [next, rows] = await Promise.all([core.diagram(), core.outline()]);
    } catch (error) {
      if (request === latest.current) setState(relayoutFailed(error));
      return;
    }
    if (request !== latest.current) return;
    showRelayout(next);
    if (rows && rows.revision === shown.current) setOutline(rows.rows);
    readProblems(core, request);
  }, [core, showRelayout, readProblems]);
  /**
   * Offers the desktop's next copy set aside beside the file (#1088), once
   * the one before it is answered or there was none, unless a later request
   * has started. One that cannot be read is said, as the file's own is (R7),
   * with the file's own when that could not be read either (`said`): every
   * one, not the last alone (#1106).
   */
  const offerNext = useCallback((on: Core, request: number, said: readonly string[] = []) => {
    nextOffer(on.recovery).then(
      ({ offered, unreadable }) => {
        if (request !== latest.current) return;
        if (unreadable.length > 0) setState({ kind: 'recoverySetAside', codes: [...said, ...unreadable] });
        if (offered) setRecovery(offered);
      },
      () => undefined,
    );
  }, []);
  const refreshRecent = useCallback((on: Core) => {
    // A list that is slow, or never comes, does not keep the welcome page's
    // actions from the user: they show, and the list when it does (#1486).
    const waited = setTimeout(() => setRecentRead(true), RECENT_WAIT);
    const read = (files: RecentFile[]) => {
      clearTimeout(waited);
      setRecent(files);
      setRecentRead(true);
    };
    on.recent.list().then(read, () => read([]));
  }, []);
  /**
   * Shows what an open gave, unless a later request has started: the diagram
   * of a file that opened, or its refusal. The core may have read the bytes
   * itself (a file named at start, or chosen in the desktop's open dialog).
   */
  const show = useCallback(
    async (on: Laned, opening: () => Promise<OpenedFile>, request: number) => {
      coreAhead.current.add(request);
      try {
        const { name, result } = await opening();
        const isOpen = result.result === 'opened';
        // A case of more than one module opens on its modules, the whole
        // case's architecture view (#1304), before its diagram is drawn.
        const listed = isOpen ? await on.packages() : [];
        // Not once a later open has started: the view asked for would be that file's.
        if (request === latest.current && opensOnModules(listed)) await on.showArchitecture(null);
        // The diagram first; the problem list after, as a background
        // answer, the status bar's counts with it (RS7 (b)).
        const [next, rows, held, past, found, waiting] = isOpen
          ? await Promise.all([
              on.diagram(),
              on.outline(),
              listed,
              on.history(),
              // A copy that cannot be found is no copy: the file opens all the same.
              on.recovery.found(name).catch(() => null),
              on.handedOver ? on.handedOver.waiting(name).catch(() => null) : null,
            ])
          : [null, null, [], null, null, null];
        if (request !== latest.current) return;
        clear();
        shown.current = isOpen ? result.revision : null;
        if (isOpen) {
          fileShown();
          setOpened((count) => count + 1);
        }
        setState(result.result === 'refused' && result.code === OPEN_CANCELLED ? { kind: 'openCancelled', name } : { kind: 'result', result });
        setDiagram(next);
        setOutline(rows?.rows ?? []);
        setPackages(held);
        setHistory(past);
        setReviewStale(false);
        if (isOpen) readProblems(on, request);
        setFileName(isOpen ? name : null);
        if (found?.result === 'found') {
          setRecovery(offeredOf(found, false));
        } else if (found?.result === 'unreadable') {
          setState({ kind: 'recoverySetAside', codes: [found.code] });
        }
        setReportWaiting(waiting !== null);
        refreshRecent(on);
        // With none of its own to offer, the desktop's copies set aside
        // beside the file come next (#1088).
        if (isOpen && found?.result !== 'found') offerNext(on, request, found?.result === 'unreadable' ? [found.code] : []);
      } catch (error) {
        // The Japanese faces a case needs, not fetched, are said as such (#1124).
        unreadable(request, error);
      }
    },
    [clear, readProblems, refreshRecent, unreadable, offerNext],
  );
  const open = useCallback(
    async (name: string, bytes: Uint8Array, request: number) => {
      // A later request has started: this one must not reach the core, which
      // holds one document, nor wait for it.
      if (request !== latest.current) return;
      if (!core) {
        setPending({ name, bytes, size: bytes.length, request });
        return;
      }
      await show(
        core,
        async () => {
          // The name goes too: an agent's answers name the case by it (DL13).
          sentFor.current = request;
          const result = await core.open(bytes, name);
          // A file the page read itself: the shell keeps it as a recent file
          // if it can. The diagram does not wait for the copy to be written.
          void core.recent.remember(name, bytes, result);
          return { name, result };
        },
        request,
      );
    },
    [core, show],
  );
  /**
   * Starts a request: the bytes it reads open only if no later one started.
   * With the `name` of a file still to be opened, the page shows the open
   * on its way (RS9); a file the shell has opened already has none.
   */
  const begin = (name?: string | null) => {
    latest.current += 1;
    setReading(true);
    if (name !== undefined) {
      openings.current += 1;
      setOpening({ id: openings.current, name, phase: null });
    }
    return latest.current;
  };
  /**
   * A file larger than a case is read (SD14): refused by its size, unread,
   * with SACM-SEC-003 as the core refuses it, and nothing open after it, in
   * the core too (#910). Before the core has started, it waits for it, as a
   * file read does.
   */
  const tooLarge = useCallback(
    (name: string, size: number, request: number) => {
      if (request !== latest.current) return;
      if (!core) {
        setPending({ name, bytes: null, size, request });
        return;
      }
      void show(
        core,
        async () => {
          sentFor.current = request;
          // Nothing open after it; a close that fails does not hide why.
          await core.close().catch(() => undefined);
          return { name, result: caseTooLarge(size) };
        },
        request,
      );
    },
    [core, show],
  );
  useEffect(() => {
    if (core && pending) {
      setPending(null);
      if (pending.bytes) void open(pending.name, pending.bytes, pending.request);
      else tooLarge(pending.name, pending.size, pending.request);
    }
  }, [core, pending, open, tooLarge]);

  // The core starts once, in the language the page opened in. A start that
  // is no longer wanted (StrictMode runs effects twice in development) frees
  // its core.
  const [startLanguage] = useState(initialLanguage);
  useEffect(() => {
    let wanted = true;
    let started: Core | null = null;
    start(startLanguage).then(
      (core) => {
        if (!wanted) {
          core.dispose();
          return;
        }
        started = core;
        setCore(withLanes(core, () => shown.current, reportSent));
        setState({ kind: 'empty' });
      },
      (error: unknown) => {
        if (!wanted) return;
        const known = error instanceof StartError;
        setState({ kind: 'failed', code: known ? error.code : 'core', detail: known ? error.detail : '' });
      },
    );
    return () => {
      wanted = false;
      started?.dispose();
    };
  }, [start, startLanguage]);

  // The node text follows the interface language.
  useEffect(() => {
    if (!core) return;
    let current = true;
    core
      .setLanguage(language)
      .then(() => Promise.all([core.diagram(), core.outline(), core.history()]))
      .then(
        ([next, rows, past]) => {
          if (!current) return;
          showRelayout(next);
          // The tree's names follow the language, as the nodes' do.
          if (rows && rows.revision === shown.current) setOutline(rows.rows);
          // So does a pattern's description, read with the history (R33):
          // only over the history of the same revision, so an edit's newer
          // history, set while this was read, is never put back.
          if (past.revision === shown.current) setHistory((now) => (now === null || now.revision === past.revision ? past : now));
        },
        (error: unknown) => {
          if (current) setState(relayoutFailed(error));
        },
      );
    // With nothing open no diagram wants the Japanese faces the switch
    // fetches (#1124): a fetch that failed is said on its own.
    if (language === 'ja' && shown.current === null) {
      core.japaneseFaces?.().catch((error: unknown) => {
        if (current && shown.current === null) setState(relayoutFailed(error, false));
      });
    }
    return () => {
      current = false;
    };
  }, [core, language, showRelayout]);

  // View ▸ Draw shared elements once (#996): given to the core before a
  // file named at start opens, as the language is, and the diagram laid out
  // again when it changes. Nothing of the case changes: the same revision.
  useEffect(() => {
    if (!core) return;
    let current = true;
    core
      .setSharedLeaves(sharedOnce)
      .then((changed) => (changed && current ? core.diagram() : undefined))
      .then(
        (next) => {
          if (next !== undefined && current) showRelayout(next);
        },
        (error: unknown) => {
          if (current) setState(relayoutFailed(error));
        },
      );
    return () => {
      current = false;
    };
  }, [core, sharedOnce, showRelayout]);

  // The desktop application opens a file named on its command line.
  useEffect(() => {
    if (!core) return;
    let wanted = true;
    core.initialFile().then(
      (file) => {
        if (!wanted) return;
        setAsked(true);
        if (!file) return;
        const request = begin();
        void show(core, async () => file, request);
      },
      () => {
        if (wanted) setAsked(true);
      },
    );
    refreshRecent(core);
    return () => {
      wanted = false;
    };
  }, [core, show, refreshRecent]);

  // Each phase of an open on its way, as the core starts it (RS9), shown
  // only while the open the page last sent is of its latest request: not
  // an older open's while the page still reads the next file, nor one given
  // up by File ▸ Close or Cancel. A file the desktop's open dialog chose is
  // first heard of here, with its name.
  useEffect(
    () =>
      core?.onOpenPhase(({ phase, name }) => {
        if (sentFor.current !== latest.current) return;
        setOpening((now) => {
          if (now) return { ...now, phase, name: now.name ?? name };
          openings.current += 1;
          return { id: openings.current, name, phase };
        });
      }),
    [core],
  );

  /**
   * Cancels the open on its way (RS8): nothing is open after it, as the
   * plan has it, and the status bar says so. The core stops the open where
   * it is in one (the worker stopped, or refused at its next phase); the
   * page drops whatever of it is still to come, the file it is reading or
   * the answers it is reading, and the core closes what it may have opened.
   */
  const cancelOpen = useCallback(() => {
    if (!core) return;
    core.cancelOpen().catch(() => undefined);
    latest.current += 1;
    clear();
    setState({ kind: 'openCancelled', name: opening?.name ?? '' });
    void core.close();
  }, [core, clear, opening]);

  // In development and the browser tests, `?sample=<file>` opens a sample
  // case; a production build has no samples, and no such switch (GP15).
  useEffect(() => {
    if (!import.meta.env.DEV && import.meta.env.MODE !== 'e2e') return;
    const sample = new URLSearchParams(location.search).get('sample');
    if (!core || !sample) return;
    const request = begin(sample);
    fetch(`/samples/${encodeURIComponent(sample)}`)
      .then((response) => (response.ok ? response.arrayBuffer() : Promise.reject(new Error(String(response.status)))))
      .then((buffer) => open(sample, new Uint8Array(buffer), request))
      .catch(() => unreadable(request));
  }, [core, open, unreadable]);

  const openFile = (file: File | undefined) => {
    if (!file) return;
    const request = begin(file.name);
    // Its size first: a file over the cap is never read whole (#910).
    readCapped(file, CASE_BYTES_MAX).then(
      (read) => (read.kind === 'bytes' ? void open(file.name, read.bytes, request) : tooLarge(file.name, read.size, request)),
      () => unreadable(request),
    );
  };

  /** The example the welcome page offers: a file built into the application. */
  const openExample = () => {
    const request = begin(EXAMPLE_NAME);
    fetch(exampleUrl)
      .then((response) => (response.ok ? response.arrayBuffer() : Promise.reject(new Error(String(response.status)))))
      .then((buffer) => open(EXAMPLE_NAME, new Uint8Array(buffer), request))
      .catch(() => unreadable(request));
  };

  /**
   * File ▸ New Case and the welcome page's New case (W51): a case with no
   * file, `name` until it is saved, its packages named `caseName` and
   * `packageName` in the interface's words. Not a recent file: there is no
   * file to open again.
   */
  const newCase = useCallback(
    (name: string, caseName: string, packageName: string) => {
      if (!core) return;
      const request = begin(name);
      sentFor.current = request;
      void show(core, async () => ({ name, result: await core.newCase(name, caseName, packageName) }), request);
    },
    [core, show],
  );

  /**
   * File ▸ New pattern… (W64): a pattern with no file, `name` until it is
   * saved, named `patternName` with `identifier` and `version`, its
   * argument package `packageName`. Not a recent file, as a new case is not.
   */
  const newPattern = useCallback(
    (name: string, patternName: string, packageName: string, identifier: string, version: string) => {
      if (!core) return;
      const request = begin(name);
      sentFor.current = request;
      void show(core, async () => ({ name, result: await core.newPattern(name, patternName, packageName, identifier, version) }), request);
    },
    [core, show],
  );

  /**
   * Opens the new pattern an agent proposed as `id`, once accepted (TP18 b;
   * pattern templates plan, T8), as a new pattern opens: with no file,
   * named `name`, its changes not saved.
   */
  const openProposedPattern = useCallback(
    (name: string, id: string) => {
      if (!core) return;
      const request = begin(name);
      sentFor.current = request;
      void show(core, async () => ({ name, result: await core.openProposedPattern(name, id) }), request);
    },
    [core, show],
  );

  /**
   * Opens a file the shell keeps (`reading`, given whether this request is
   * still the latest), named `name` while it is on its way: a recent file,
   * or a file of the pattern library. One no longer there opens nothing, the
   * file open stays, and `gone` is said.
   */
  const openKept = (name: string | null, reading: (wanted: () => boolean) => Promise<OpenedFile | null>, gone: 'recentGone' | 'libraryGone') => {
    if (!core) return;
    const request = begin(name);
    sentFor.current = request;
    // The shell reads the file and opens it in one call, and answers the
    // calls in order: an edit sent from here on would be made after it.
    coreAhead.current.add(request);
    reading(() => request === latest.current).then(
      (file) => {
        if (!file) coreAhead.current.delete(request);
        if (file) {
          void show(core, async () => file, request);
          return;
        }
        if (request !== latest.current) return;
        // An open given up for this one had reached the core: what was open is gone there.
        if (coreAhead.current.size > 0) {
          clear();
          void core.close();
          setState({ kind: gone });
          refreshRecent(core);
          return;
        }
        // No longer there: off the list, and said so. The core was not
        // touched, so what was open stays open, and its problem list, which
        // this request dropped if it was on its way, is read again, and its
        // history, so the proposals still to be made again are asked for
        // again (RS6): what was asked for the earlier request is dropped.
        refreshRecent(core);
        readProblems(core, request);
        core.history().then(
          (past) => {
            if (request === latest.current) setHistory(past);
          },
          () => undefined,
        );
        setReading(false);
        setOpening(null);
        setState({ kind: gone });
      },
      () => unreadable(request),
    );
  };

  const openRecent = (id: string) => {
    if (!core) return;
    openKept(recent.find((file) => file.id === id)?.name ?? null, (wanted) => core.recent.open(id, wanted), 'recentGone');
  };

  /** A file of the pattern library (TP9), a folder's or a copy picked, opened as a recent file is. */
  const openLibrary = (id: string, name: string) => {
    if (!core) return;
    openKept(name, (wanted) => core.library.open(id, wanted), 'libraryGone');
  };

  /** A pattern shipped with the application (TP9): a file of the build, opened as the example is. */
  const openShipped = (name: string, text: string) => {
    const request = begin(name);
    void open(name, new TextEncoder().encode(text), request);
  };

  const clearRecent = () => {
    if (!core) return;
    // A file chosen while the list clears says its own news, not this; and
    // news already on the line, such as why an open was refused, stays.
    const request = latest.current;
    core.recent.clear().then(
      () => {
        refreshRecent(core);
        if (latest.current !== request) return;
        setState((now) => (now.kind === 'empty' || now.kind === 'starting' ? { kind: 'recentCleared' } : now));
      },
      () => refreshRecent(core),
    );
  };

  /** File ▸ Close: nothing is open after, in the core too, and the welcome page shows. */
  const closeFile = () => {
    begin();
    clear();
    setState({ kind: 'empty' });
    void core?.close();
  };

  /**
   * The desktop's own open dialog, which knows the file's path; in the
   * browser, `fallback` (the file input).
   */
  const chooseFile = useCallback(
    (fallback: () => void) => {
      const dialog = core?.openDialog;
      if (!core || !dialog) {
        fallback();
        return;
      }
      // Numbered once a file is chosen: a cancelled dialog leaves an open in
      // progress alone. The core has read the file by then. An open the user
      // cancelled meanwhile, or gave up for another, is not shown.
      const asked = latest.current;
      sentFor.current = asked;
      const done = () => latest.current === asked;
      // As in openKept: the dialog's answer comes once the core has the file.
      coreAhead.current.add(DIALOG);
      dialog().then(
        (file) => {
          if (!file) coreAhead.current.delete(DIALOG);
          if (done() && file) void show(core, async () => file, begin());
        },
        () => {
          if (done()) unreadable(begin());
        },
      );
    },
    [core, show, unreadable],
  );

  /**
   * File ▸ Import GSN Metamodel File… (GF-2): the file open read-only
   * imported as a SACM 2.3 case, written to a new file (downloaded in the
   * browser) as `name` or where the user chooses, and shown in its place,
   * as an open is. Answers the refusals, nothing written and the file still
   * open; or whether it was imported, or the save dialog cancelled. Thrown,
   * the shell failed: the file written, if any, did not open. `source` is
   * the name of the file imported, which the status line says.
   */
  const importGsnMetamodel = useCallback(
    async (source: string, name: string): Promise<ImportRefusal[] | 'imported' | 'cancelled'> => {
      if (!core) return 'cancelled';
      // Numbered once the file is written, as the open dialog's open is: a
      // cancelled dialog leaves the file read-only shown as it is.
      const asked = latest.current;
      sentFor.current = asked;
      const imported = await core.importGsnMetamodel(name);
      if (imported.result === 'refused') return imported.refusals;
      if (imported.result === 'cancelled') return 'cancelled';
      if (latest.current !== asked) return 'imported';
      const request = begin();
      await show(core, async () => imported.file, request);
      // Said as an import, from the file it was made of, once it is shown.
      if (request === latest.current && imported.file.result.result === 'opened') {
        setState({ kind: 'imported', source, name: imported.file.name, downloaded: core.saveAs === null });
      }
      return 'imported';
    },
    [core, show],
  );

  /**
   * Runs a command and shows what it gave: the new revision's diagram, trees
   * and history, with `onShown` told in the same update so the view follows
   * before it is painted. A refusal changes nothing and says why. `about` is
   * the kind of node an add was asked for, which a refusal names. Answers
   * what the core made of it.
   */
  const inflight = useRef(new Set<Promise<TextOutcome>>());
  const runEdit = useCallback(
    async (
      run: (on: Core) => Promise<EditResult>,
      what: 'add' | 'challenge' | 'acp' | 'undo' | 'redo' | 'remove' | 'move' | 'mark' | 'restore' | 'glossary' | 'location' | 'proposal' | TextField,
      anchor: string | null,
      about: NodeKind | null,
      onShown: EditShown,
      said?: DocumentState,
      /** An add's: the relationship it joins as a premise that keeps its description (#944). */
      described: string[] = [],
      /** Asked as a refusal comes: the element whose field says it too, or null (#1300). The status line's is marked so. */
      refusedAtField: () => string | null = () => null,
    ): Promise<TextOutcome> => {
      const on = coreRef.current;
      if (!on || shown.current === null) return 'refused';
      // Not refused, which would mark the field: its file is on its way out.
      if (coreAhead.current.size > 0) return 'unchanged';
      const request = latest.current;
      const from = shown.current;
      // Undo, redo and a proposal change the argument other than the click
      // that sent them: a command decided before they are shown is refused.
      const followable = what !== 'undo' && what !== 'redo' && what !== 'proposal' && what !== 'restore';
      let result: EditResult;
      try {
        result = await run(on);
      } catch {
        if (request === latest.current) setState({ kind: 'relayoutFailed' });
        return 'refused';
      }
      // A save on accept (SG9) wrote a file: the recent files follow, as
      // after File ▸ Save. One that wrote less than asked is said below
      // even where the accept's own status is not shown.
      if (said?.kind === 'proposalAccepted' && said.saved?.result === 'saved') refreshRecent(on);
      const sayTheSave = () => {
        if (saveNeedsSaying(said) && said) setState(said);
      };
      // A text set to what it was: nothing to show.
      if (result.result === 'unchanged') return 'unchanged';
      // A recovery copy of the same document restored its findings alone
      // (FI12): the problem list has them; the diagram is as it was.
      // Not "Changes restored": there is nothing for Undo to take back.
      if (result.result === 'reviewed') {
        if (request === latest.current) {
          readProblems(on, request);
          if (what === 'restore') setState({ kind: 'findingsRestored' });
        }
        return 'applied';
      }
      const history = what === 'undo' || what === 'redo';
      if (result.result === 'refused') {
        // Edit ▸ Undo and Redo are greyed when there is nothing to do, so
        // AF-EDIT-008 comes only from keys sent before an answer: the undos
        // the user wanted were made, and the status says so already.
        const raced = history && result.code === 'AF-EDIT-008';
        const at = refusedAtField();
        if (request === latest.current && !raced) setState({ kind: 'editRefused', code: result.code, about, ...(at !== null ? { atField: at } : {}) });
        return 'refused';
      }
      // A proposal opened or closed (PP3) shows another case: read again as
      // after an edit, with nothing added to select.
      const added = result.result === 'applied' ? result.element : null;
      let answers;
      try {
        answers = await Promise.all([
          on.diagram(),
          on.outline(),
          on.packages(),
          on.history(),
          added ? on.element(added) : Promise.resolve(null),
        ]);
      } catch (error) {
        // The core made the change but its new picture could not be read. The
        // revision on screen follows the core all the same, so the next menu
        // and relayout are taken as current and bring the picture back.
        if (request === latest.current) {
          shown.current = result.revision;
          if (followable) followed.current = [...followed.current.slice(-15), { from, made: result.revision, at: performance.now() }];
          setState(relayoutFailed(error));
          readProblems(on, request);
        }
        sayTheSave();
        return 'applied';
      }
      const [next, rows, held, past, details] = answers;
      // Another file was opened meanwhile, or a later command is on its way.
      if (request !== latest.current || !next || next.revision !== result.revision) {
        sayTheSave();
        return 'applied';
      }
      shown.current = result.revision;
      if (followable) followed.current = [...followed.current.slice(-15), { from, made: result.revision, at: performance.now() }];
      readProblems(on, request);
      onShown(diagramRef.current, next, anchor, added);
      // As every answer: shown only if no older a layout than the one shown.
      setDiagram((current) => newerDiagram(current, next, shown.current));
      if (rows && rows.revision === shown.current) setOutline(rows.rows);
      setPackages(held);
      setHistory(past);
      if (missed.current) {
        missed.current = false;
        void Promise.all([on.diagram(), on.outline()]).then(
          ([again, outlineAgain]) => {
            if (request !== latest.current) return;
            showRelayout(again);
            if (outlineAgain && outlineAgain.revision === shown.current) setOutline(outlineAgain.rows);
          },
          () => undefined,
        );
      }
      // What an edit of the user's did is said with the revision it made,
      // for the status line's Undo (UT3), a proposal accepted included: one
      // undo step. An undo, a redo, a proposal shown or closed and a
      // recovery restored are not edits Undo takes back alone.
      const undoable = followable || said?.kind === 'proposalAccepted';
      const say = (next: DocumentState) => setState(undoable ? { ...next, made: result.revision } : next);
      // A challenge recorded names the counter goal it made, read with it.
      if (said?.kind === 'challengeRecorded') say({ ...said, identifier: details?.identifier ?? said.identifier });
      else if (said) say(said);
      else if (what === 'proposal') {
        if (result.result === 'shown' && result.proposal) say({ kind: 'proposalShown', id: result.proposal });
      } else if (what === 'add') {
        if (details) say({ kind: 'added', added: details.kind, identifier: details.identifier, module: details.away?.module, described });
      } else if (what === 'challenge') {
        if (details) say({ kind: 'challenged', added: details.kind, identifier: details.identifier });
      } else if (what === 'acp') {
        if (details) say({ kind: 'acpAdded', identifier: details.identifier });
      } else if (history) say({ kind: what === 'undo' ? 'undone' : 'redone' });
      else if (what === 'glossary') say({ kind: 'glossaryChanged' });
      else if (what === 'location') say({ kind: 'locationChanged' });
      else if (what !== 'remove' && what !== 'move' && what !== 'mark' && what !== 'restore') say({ kind: 'textChanged', field: what });
      return 'applied';
    },
    [showRelayout, readProblems, refreshRecent],
  );
  /**
   * `runEdit`, kept among the edits in flight until it is answered: a save
   * waits for them, so a text applied just before it (a field left by
   * Ctrl+S) is in what is saved.
   */
  const edit = useCallback(
    (...args: Parameters<typeof runEdit>): Promise<TextOutcome> => {
      const running = runEdit(...args);
      inflight.current.add(running);
      void running.finally(() => inflight.current.delete(running));
      return running;
    },
    [runEdit],
  );
  /**
   * The revision a command asked at `revision` is sent with. Asked at the
   * revision on screen while edits are on their way, it follows them: they
   * are the user's own, made just before (a text field left by the click
   * that asked), and the command is of the argument they make. So it does
   * when those edits were sent from the same screen and are applied, not yet
   * shown. Asked at another revision, it stays out of date and the core
   * refuses it.
   */
  const followingEdits = useCallback(async (revision: number): Promise<number> => {
    // Applied already, before the screen showed them: WebKit leaves a field
    // on the press, and its text can be applied before the click is.
    const sameScreen = () => {
      const now = shown.current;
      if (now === null || now <= revision) return false;
      const lately = performance.now() - 1000;
      return followed.current.filter((edit) => edit.from === revision && edit.made > revision && edit.made <= now && edit.at >= lately).length === now - revision;
    };
    if (revision !== shown.current && !sameScreen()) return revision;
    if (inflight.current.size > 0) await Promise.allSettled([...inflight.current]);
    return shown.current ?? revision;
  }, []);
  /**
   * The history once the edits on their way are answered: whether the case
   * and its review have changes not saved, as a question before replacing
   * the case must know it. The last answer shown can be older: a field left
   * by the click that asked sends its text just before. Null when nothing is
   * open or the core did not answer.
   */
  const settledHistory = useCallback(async (): Promise<History | null> => {
    await Promise.allSettled([...inflight.current]);
    const on = coreRef.current;
    if (!on || shown.current === null) return null;
    try {
      return await on.history();
    } catch {
      return null;
    }
  }, []);
  // Undos and redos on their way: a key held down sends no more until they
  // are answered, since Edit ▸ Undo's state is of the revision before them.
  const editing = useRef(0);
  const track = useCallback((running: Promise<unknown>) => {
    editing.current += 1;
    void running.finally(() => {
      editing.current -= 1;
    });
  }, []);
  const undo = useCallback((onShown: EditShown) => track(edit((on) => on.undo(), 'undo', null, null, onShown)), [edit, track]);
  const redo = useCallback((onShown: EditShown) => track(edit((on) => on.redo(), 'redo', null, null, onShown)), [edit, track]);
  /** Whether undos or redos are still on their way. */
  const editsPending = useCallback(() => editing.current > 0, []);
  /**
   * A proposal started, opened, closed, accepted or removed (milestone 4,
   * step 2): another case is shown, or the case changed, and everything is
   * read again as after an edit (PP3). `said` is the status it leaves.
   */
  const proposal = useCallback(
    (run: (on: Core) => Promise<EditResult>, said: DocumentState | undefined, onShown: EditShown) =>
      edit(run, 'proposal', null, null, onShown, said),
    [edit],
  );
  /**
   * Adds an element of `kind` under `parent` (null: at the top level), from
   * the add menu of `revision`; the core refuses it if that is not current.
   * `described`: the menu's, the relationship it joins that keeps its
   * description (#944), which the status says.
   */
  const add = useCallback(
    (parent: string | null, kind: ElementKind, revision: number, about: NodeKind | null, onShown: EditShown, described: string[] = []) =>
      void edit((on) => on.add(parent, kind, revision), 'add', parent, about, onShown, undefined, described),
    [edit],
  );
  /**
   * The away elements the add menu may offer under the node `parent` (W60,
   * W61), with the revision they are of; null if the document changed
   * before they came.
   */
  const awayChoices = useCallback(async (parent: string): Promise<AwayChoices | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.awayChoices(parent);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, []);
  /**
   * Adds an away element of `kind` under the node `parent`, of kind
   * `about`, citing `cites` (W60 to W62), as chosen from the menu of
   * `revision`; the status names it and its module. Answers what the core
   * made of it.
   */
  const addAway = useCallback(
    async (
      parent: string,
      kind: ElementKind,
      cites: string,
      asContext: boolean,
      revision: number,
      about: NodeKind | null,
      onShown: EditShown,
      /** The relationship an away goal joins by support that keeps its description (#944). */
      described: string[] = [],
    ): Promise<{ outcome: TextOutcome; code: string | null }> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.addAway(parent, kind, cites, asContext, revision);
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'add',
        parent,
        about,
        onShown,
        undefined,
        described,
      );
      return { outcome, code };
    },
    [edit],
  );
  /**
   * Adds a module reference under the node `parent`, of kind `about`,
   * naming the argument package `module` (W68), as chosen from the menu of
   * `revision`. Answers what the core made of it.
   */
  const addModuleReference = useCallback(
    async (
      parent: string,
      module: string,
      asContext: boolean,
      revision: number,
      about: NodeKind | null,
      onShown: EditShown,
    ): Promise<{ outcome: TextOutcome; code: string | null }> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.addModuleReference(parent, module, asContext, revision);
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'add',
        parent,
        about,
        onShown,
      );
      return { outcome, code };
    },
    [edit],
  );
  /**
   * Adds the term `term` as context of the node `node`, of kind `about`
   * (W44), as asked at `revision`; the status names the context added.
   * Answers what the core made of it.
   */
  const addTermContext = useCallback(
    (node: string, term: string, revision: number, about: NodeKind, onShown: EditShown) =>
      edit(async (on) => on.addTermContext(node, term, await followingEdits(revision)), 'add', node, about, onShown),
    [edit, followingEdits],
  );
  /** The balls a line's menu may offer (W55), with the revision they are of; null if the document changed before they came. */
  const multiplicityChoices = useCallback(async (relationship: string, line: LineEnds): Promise<MultiplicityChoices | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.multiplicityChoices(relationship, line);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, []);
  /**
   * Sets the ball of the line `line` of `relationship`, or removes it (W55),
   * from the menu of `revision`; the view keeps the line's upper end in
   * place. `offered` is what the menu said, for the status.
   */
  const setMultiplicity = useCallback(
    (relationship: string, line: LineEnds, kind: MultiplicityKind | null, offered: MultiplicityChoices, onShown: EditShown) =>
      edit(
        async (on) => on.setMultiplicity(relationship, line, kind, await followingEdits(offered.revision)),
        'mark',
        line.from,
        null,
        onShown,
        {
          kind: 'multiplicitySet',
          multiplicity: kind,
          // G5-Q1: a choice is named by its Goal, and its mark is not drawn.
          identifier: offered.identifier,
          choice: offered.choice,
          marked: kind !== null && offered.marks && offered.choice === null,
          // W91: None on the line into a choice clears its mark too, where nothing else needs it.
          unmarked: kind === null && offered.unmarks,
          unlabelled: kind !== 'many' && offered.labelled,
        },
      ),
    [edit, followingEdits],
  );
  /** The ACPs a line's menu may offer, with the revision they are of; null if the document changed before they came. */
  const acpChoices = useCallback(async (relationship: string, line: LineEnds): Promise<AcpChoices | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.acpChoices(relationship, line);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, []);
  /**
   * Adds an ACP of `kind` to the line `line` of `relationship`, from the
   * menu of `revision`; the view keeps the line's upper end in place.
   */
  const addAcp = useCallback(
    (relationship: string, line: LineEnds, kind: AcpKind, packageName: string, revision: number, onShown: EditShown) =>
      void edit((on) => on.addAcp(relationship, line, kind, packageName, revision), 'acp', line.from, null, onShown),
    [edit],
  );
  /**
   * Names the goal `claim` as an ACP of the line `line` of `relationship`,
   * from the menu of `revision`; the status says `label`. The view keeps the
   * line's upper end in place.
   */
  const linkAcp = useCallback(
    (relationship: string, line: LineEnds, claim: string, label: string, revision: number, onShown: EditShown) =>
      void edit((on) => on.linkAcp(relationship, line, claim, revision), 'acp', line.from, null, onShown, {
        kind: 'acpLinked',
        label,
      }),
    [edit],
  );
  /**
   * Marks the node or line `at` defeated, or clears its defeat (W87, W88),
   * as asked at `revision`; the view keeps the node, or the line's upper
   * end, in place. `said` names them for the status.
   */
  const setDefeated = useCallback(
    (
      at: string,
      line: LineEnds | null,
      defeated: boolean,
      revision: number,
      about: NodeKind | null,
      said: { identifier: string; line?: { from: string; to: string } },
      onShown: EditShown,
    ) =>
      edit(
        async (on) => on.setDefeated(at, line, defeated, await followingEdits(revision)),
        'mark',
        line ? line.from : at,
        about,
        onShown,
        { kind: 'defeatSet', defeated, ...said },
      ),
    [edit, followingEdits],
  );
  /**
   * Sets the declaration of the relationship `relationship` back to
   * asserted (W89, #940), from the properties of `revision`. `line` names
   * it in the status, by its ends, with what it was declared; the view
   * keeps `from`, the node its lines leave, in place.
   */
  const clearDeclaration = useCallback(
    (relationship: string, revision: number, line: { from: string; to: string[]; declaration: Declaration }, anchor: string | null, onShown: EditShown) =>
      edit(
        async (on) => on.clearDeclaration(relationship, await followingEdits(revision)),
        'mark',
        anchor,
        null,
        onShown,
        { kind: 'declarationCleared', ...line },
      ),
    [edit, followingEdits],
  );
  /**
   * Tags each text of the case that has no language with `language`, the
   * person's choice, as counted at `revision`, `count` of them (#1195,
   * W92): one undo step, said in the status with Undo. Answers the code it
   * was refused with, or null.
   */
  const tagUntagged = useCallback(
    async (language: string, revision: number, count: number, onShown: EditShown): Promise<string | null> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.tagUntagged(language, await followingEdits(revision));
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'mark',
        null,
        null,
        onShown,
        { kind: 'untaggedTagged', count, language },
      );
      // Nothing left to tag by the time it was made: said, as a refusal is.
      if (outcome === 'unchanged') return UNTAGGED_UNCHANGED;
      return outcome === 'refused' ? (code ?? '') : null;
    },
    [edit, followingEdits],
  );
  /**
   * Challenges the node `at`, or with `line` that line of the relationship
   * `at`, with a new element of `kind`, from the menu of `revision`: a
   * counter goal or counter evidence, which the status names.
   */
  const challenge = useCallback(
    (at: string, line: LineEnds | null, kind: ElementKind, revision: number, about: NodeKind | null, onShown: EditShown) =>
      // The view keeps what is challenged in place: the node, or the line's upper end.
      void edit((on) => on.challenge(at, line, kind, revision), 'challenge', line ? line.from : at, about, onShown),
    [edit],
  );
  /**
   * Records the challenge `id` in the case (CR7 of the challenge round): a
   * counter goal on its node `at`, one undo step, from the case of `revision`,
   * by `by` with an optional note. Shown as an edit is, the status naming
   * the counter goal. Answers the refusal, its code and arguments, or null.
   * With `refuted`, it is refuted with `note`, its reason, and recorded so
   * (CR8): the counter goal, a second stating the note that challenges its
   * line, and that line marked defeated, still one undo step.
   */
  const recordChallenge = useCallback(
    async (
      id: string,
      at: string | null,
      by: string | null,
      note: string | null,
      revision: number,
      onShown: EditShown,
      refuted = false,
    ): Promise<{ code: string; arguments: string[] } | null> => {
      let refused: { code: string; arguments: string[] } | null = null;
      // Said once made: a refutation names the counter goal that counters it too (CR8).
      const said: Extract<Said, { kind: 'challengeRecorded' }> = { kind: 'challengeRecorded', finding: id, identifier: '', refuted };
      const outcome = await edit(
        async (on) => {
          const following = await followingEdits(revision);
          const result = refuted ? await on.recordRefutation(id, by, note, Date.now(), following) : await on.recordChallenge(id, by, note, Date.now(), following);
          if (result.result === 'refused') {
            // Said where it was asked, in the Review tab: nothing changed.
            refused = { code: result.code, arguments: result.arguments };
            return { result: 'unchanged' };
          }
          // Read only for the status: the change is made, so a failed read names it by its id.
          if (result.counteredBy) said.counteredBy = (await on.element(result.counteredBy).catch(() => null))?.identifier ?? result.counteredBy;
          return { result: 'applied', revision: result.revision, element: result.counterGoal, created: result.created, changed: result.changed, deleted: result.deleted };
        },
        // The view keeps the challenged node in place, as Add Counter Goal does.
        'challenge',
        at,
        null,
        onShown,
        said,
      );
      if (outcome === 'refused' && refused === null) refused = { code: REVIEW_NOT_ANSWERED, arguments: [] };
      if (outcome === 'applied') setReviewStale(true);
      return refused;
    },
    [edit, followingEdits],
  );
  /**
   * What removing the node `id` would delete, with the revision it is of;
   * null if the document changed before it came, or if it cannot be
   * removed, which the status then says.
   */
  const removal = useCallback(async (id: string): Promise<Removal | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    const request = latest.current;
    try {
      const answer = await on.removal(id);
      if (!answer || request !== latest.current) return null;
      // The diagram on screen is not the one the answer is of: say so,
      // rather than let Delete or Remove do nothing.
      if (answer.revision !== revision || shown.current !== revision) {
        setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
        return null;
      }
      // A node that cannot be removed: the status says why, naming the away
      // elements that cite what it would delete (W63), each in its module.
      if (answer.refusal !== null) {
        const citedBy = answer.citedBy.length > 0 ? answer.citedBy : undefined;
        // #940: the line a declaration refuses it for, by name.
        const identifier = outlineRef.current.find((row) => row.id === id)?.identifier ?? id;
        const held = answer.held ? { line: answer.held, change: { kind: 'remove' as const, identifier } } : undefined;
        setState({ kind: 'editRefused', code: answer.refusal, about: null, citedBy, held });
        return null;
      }
      return answer;
    } catch {
      return null;
    }
  }, []);
  /**
   * Removes what `shown` lists, as the core said at its revision; the core
   * refuses it if that is not current. The status names the node chosen and
   * counts the rest.
   */
  const remove = useCallback(
    (shownRemoval: Removal, onShown: EditShown, onMade?: (revision: number) => void) => {
      const [first] = shownRemoval.nodes;
      if (!first) return;
      void edit(
        async (on) => {
          const result = await on.remove(first.id, shownRemoval.revision);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'remove',
        first.id,
        first.kind,
        onShown,
        {
          kind: 'removed',
          removed: first.kind,
          identifier: first.identifier,
          more: shownRemoval.nodes.length - 1,
          acps: shownRemoval.acps,
          // Its citations in interfaces, which go with it (MX16), as the
          // identifiers of what they published.
          publications: shownRemoval.publications.map((publication) => publication.identifier),
          sharedAgain: shownRemoval.sharedAgain,
          // The lines that lost it as a premise and keep their description
          // (W18, #929), by the node each supports.
          described: shownRemoval.described,
        },
      );
    },
    [edit],
  );
  /**
   * What removing the ACP that `relationship` carries for `claim` would
   * delete, with the revision it is of; null if the document changed before
   * it came, or since `asked`, the revision of the menu that offered it, or
   * if it cannot be removed, which the status then says.
   */
  const acpRemoval = useCallback(async (relationship: string, claim: string, asked: number | null = null): Promise<AcpRemoval | null> => {
    const on = coreRef.current;
    if (!on || shown.current === null) return null;
    // Edits on their way, such as a text left by the click that chose it,
    // are the user's own, made just before the menu's choice: followed.
    const revision = asked === null ? shown.current : await followingEdits(asked);
    const request = latest.current;
    try {
      const answer = await on.acpRemoval(relationship, claim);
      if (!answer || request !== latest.current) return null;
      if (answer.revision !== revision || shown.current !== revision) {
        setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
        return null;
      }
      if (answer.refusal !== null) {
        setState({ kind: 'editRefused', code: answer.refusal, about: null });
        return null;
      }
      return answer;
    } catch {
      return null;
    }
  }, [followingEdits]);
  /**
   * Removes the ACP that `relationship` carries for `claim`, with its
   * confidence argument when `withArgument`, as `shownRemoval` said at its
   * revision. The view keeps `anchor`, the line's upper end, in place.
   */
  const removeAcp = useCallback(
    (relationship: string, claim: string, shownRemoval: AcpRemoval, withArgument: boolean, anchor: string, onShown: EditShown) =>
      void edit((on) => on.removeAcp(relationship, claim, withArgument, shownRemoval.revision), 'remove', anchor, null, onShown, {
        kind: 'acpRemoved',
        label: shownRemoval.label,
        withArgument: withArgument && shownRemoval.argument !== null,
      }),
    [edit],
  );
  /**
   * What removing the line `line` of `relationship` would take with it,
   * with the revision it is of; null if the document changed before it
   * came, or if the line cannot be removed, which the status then says.
   */
  const lineRemoval = useCallback(async (relationship: string, line: LineEnds): Promise<LineRemoval | null> => {
    const on = coreRef.current;
    const asked = shown.current;
    if (!on || asked === null) return null;
    // Edits on their way, such as a text left by the click that asked, are
    // the user's own, made just before: the answer is of the revision after them.
    const revision = await followingEdits(asked);
    const request = latest.current;
    try {
      const answer = await on.lineRemoval(relationship, line);
      if (!answer || request !== latest.current) return null;
      if (answer.revision !== revision || shown.current !== revision) {
        setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
        return null;
      }
      if (answer.refusal !== null) {
        // #940: the line's own declaration, by name.
        const held = answer.held ? { line: answer.held, change: { kind: 'removeLine' as const } } : undefined;
        setState({ kind: 'editRefused', code: answer.refusal, about: null, held });
        return null;
      }
      return answer;
    } catch {
      return null;
    }
  }, [followingEdits]);
  /**
   * Removes the line `line` of `relationship`, as `shownRemoval` said at its
   * revision; `named` holds the identifiers of its ends, for the status.
   * The view keeps the line's upper end in place.
   */
  const removeLine = useCallback(
    (relationship: string, line: LineEnds, shownRemoval: LineRemoval, named: LineEnds, onShown: EditShown, onMade?: (revision: number) => void) =>
      edit(
        async (on) => {
          const result = await on.removeLine(relationship, line, shownRemoval.revision);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'remove',
        line.from,
        null,
        onShown,
        {
          kind: 'lineRemoved',
          from: named.from,
          to: named.to,
          acps: shownRemoval.acps,
          ball: shownRemoval.ball,
        },
      ),
    [edit],
  );
  /**
   * Where the node `id` may be moved, with the revision it is of; null if
   * the document changed before it came, or if the node cannot be moved,
   * which the status then says.
   */
  const moveTargets = useCallback(async (id: string): Promise<MoveTargets | null> => {
    const on = coreRef.current;
    const asked = shown.current;
    if (!on || asked === null) return null;
    const request = latest.current;
    // A text left by the press that began the move is set first.
    const revision = await followingEdits(asked);
    try {
      const answer = await on.moveTargets(id);
      if (!answer || request !== latest.current) return null;
      if (answer.revision !== revision || shown.current !== revision) {
        setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
        return null;
      }
      if (answer.refusal !== null) {
        setState({ kind: 'editRefused', code: answer.refusal, about: null });
        return null;
      }
      return answer;
    } catch {
      return null;
    }
  }, [followingEdits]);
  /**
   * Moves the node `targets` is of under the node `to` (null: to the top
   * level), as the core said at its revision; the core refuses it if that is
   * not current. `moved` and `toIdentifier` are for the status to say.
   */
  const move = useCallback(
    (
      targets: MoveTargets,
      to: string | null,
      moved: { kind: NodeKind; identifier: string },
      toIdentifier: string | null,
      onShown: EditShown,
    ) =>
      // The place it goes to is kept where it is, and the node moved is shown.
      void edit((on) => on.moveNode(targets.id, to, targets.revision), 'move', to ?? targets.id, moved.kind, onShown, {
        kind: 'moved',
        moved: moved.kind,
        identifier: moved.identifier,
        to: toIdentifier,
        ball: to === null ? targets.canvasBall : null,
        // A line that gains or loses it as a premise keeps its description (#937).
        described: to === null ? targets.canvasDescribed : (targets.nodes.find((target) => target.id === to)?.described ?? []),
      }),
    [edit],
  );
  /**
   * Moves the node `targets` is of, with what is under it only through it,
   * into the module `module`, named `moduleName` (W105, #1359), as the core
   * said at its revision; the core refuses it if that is not current. The
   * node moved stays selected. Answers the outcome and a refusal's code.
   */
  const moveToModule = useCallback(
    async (
      targets: ModuleTargets,
      module: string,
      moved: { kind: NodeKind; identifier: string },
      moduleName: string,
      onShown: EditShown,
    ): Promise<{ outcome: TextOutcome; code: string | null }> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.moveToModule(targets.id, module, targets.revision);
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'move',
        targets.id,
        moved.kind,
        onShown,
        { kind: 'movedToModule', moved: moved.kind, identifier: moved.identifier, module: moduleName, more: targets.nodes.length - 1 },
      );
      return { outcome, code };
    },
    [edit],
  );
  /**
   * The core's answer of where a connection may be made (W47 to W50, W96),
   * in the shape of a move's places (no top level, no lines), with the
   * revision it is of; null if the document changed before it came, or if
   * nothing can be connected, which the status then says.
   */
  const connecting = useCallback(
    async (ask: (on: Core) => Promise<ConnectTargets | null>): Promise<Connecting | null> => {
      const on = coreRef.current;
      const asked = shown.current;
      if (!on || asked === null) return null;
      const request = latest.current;
      const revision = await followingEdits(asked);
      try {
        const answer = await ask(on);
        if (!answer || request !== latest.current) return null;
        if (answer.revision !== revision || shown.current !== revision) {
          setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
          return null;
        }
        if (answer.refusal !== null) {
          setState({ kind: 'editRefused', code: answer.refusal, about: null });
          return null;
        }
        // A connection goes under a node: never to the top level.
        return { ...answer, canvas: 'AF-EDIT-011', canvasBall: null, canvasDescribed: [], canvasHeld: null, lines: [] };
      } catch {
        return null;
      }
    },
    [followingEdits],
  );
  /** Where the node `id` may be given another parent, or its first (W47; #1324). */
  const connectTargets = useCallback((id: string) => connecting((on) => on.connectTargets(id)), [connecting]);
  /** What may be connected under the node `parent` (W96; #1324). */
  const connectChildren = useCallback((parent: string) => connecting((on) => on.connectChildren(parent)), [connecting]);
  /**
   * Gives the node `targets` is of another parent, or its first, the node
   * `to`, as the core said at its revision, by the line `asContext` chose
   * where both were allowed. The new parent is kept where it is.
   */
  const connect = useCallback(
    (
      targets: Connecting,
      to: string,
      connected: { kind: NodeKind; identifier: string },
      toIdentifier: string,
      onShown: EditShown,
      asContext: boolean | null = null,
      first = false,
    ) =>
      void edit((on) => on.connectNode(targets.id, to, asContext, targets.revision), 'move', to, connected.kind, onShown, {
        kind: 'connected',
        connected: connected.kind,
        identifier: connected.identifier,
        to: toIdentifier,
        // The line it joins as a premise keeps its description (#937).
        described: asContext ? [] : (targets.nodes.find((target) => target.id === to)?.described ?? []),
        first,
      }),
    [edit],
  );
  /**
   * Connects the node `child` under the node `targets` is of (W96), as the
   * core said at its revision, by the line `asContext` chose where both were
   * allowed. An element of another module is cited by an away element: a
   * new one is said as an away element added; one reused, as connected.
   * The parent is kept where it is.
   */
  const connectChild = useCallback(
    (
      targets: Connecting,
      child: string,
      parent: { kind: NodeKind; identifier: string },
      connected: { kind: NodeKind; identifier: string; first: boolean },
      onShown: EditShown,
      asContext: boolean | null = null,
    ) => {
      const target = targets.nodes.find((node) => node.id === child);
      const run = (on: Core) => on.connectChild(targets.id, child, asContext, targets.revision);
      const described = asContext ? [] : (target?.described ?? []);
      if (target?.cites) {
        void edit(run, 'add', targets.id, parent.kind, onShown, undefined, described);
        return;
      }
      void edit(run, 'move', targets.id, parent.kind, onShown, {
        kind: 'connected',
        connected: connected.kind,
        identifier: connected.identifier,
        to: parent.identifier,
        described,
        first: connected.first,
      });
    },
    [edit],
  );
  /**
   * Moves the challenge `targets` is of to the node `to`, or onto a line;
   * the status says what it challenges now, `toLabel`. The view keeps
   * `anchor` in place: by default the node, or the line's upper end.
   */
  const moveChallenge = useCallback(
    (
      targets: MoveTargets,
      to: string | ({ relationship: string } & LineEnds),
      moved: { kind: NodeKind; identifier: string },
      toLabel: string,
      onShown: EditShown,
      anchor: string = typeof to === 'string' ? to : to.from,
    ) =>
      void edit(
        (on) => (typeof to === 'string' ? on.moveNode(targets.id, to, targets.revision) : on.moveToLine(targets.id, to, targets.revision)),
        'move',
        // The place it goes to is kept where it is.
        anchor,
        moved.kind,
        onShown,
        { kind: 'challengeMoved', identifier: moved.identifier, to: toLabel },
      ),
    [edit],
  );
  /**
   * Marks the Goal `id` undeveloped, or clears the mark, as asked at
   * `revision`; the view keeps the Goal in place. The core refuses it if the
   * revision is not current. `onMade` is told the revision an applied mark
   * made: a text left by the click that asked may be applied before it.
   */
  const setUndeveloped = useCallback(
    (id: string, undeveloped: boolean, revision: number, identifier: string, onShown: EditShown, onMade?: (revision: number) => void, wasContract = false) =>
      edit(
        async (on) => {
          const result = await on.setUndeveloped(id, undeveloped, await followingEdits(revision));
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        'goal',
        onShown,
        { kind: 'undevelopedSet', undeveloped, identifier, wasContract },
      ),
    [edit, followingEdits],
  );
  /**
   * Marks the node `id` uninstantiated, or clears the mark (W54), as asked
   * at `revision`; the view keeps the node in place. The core refuses it if
   * the revision is not current.
   */
  const setUninstantiated = useCallback(
    (id: string, uninstantiated: boolean, revision: number, identifier: string, about: NodeKind | null, onShown: EditShown) =>
      edit(
        async (on) => on.setUninstantiated(id, uninstantiated, await followingEdits(revision)),
        'mark',
        id,
        about,
        onShown,
        { kind: 'uninstantiatedSet', uninstantiated, identifier },
      ),
    [edit, followingEdits],
  );
  /**
   * Clears the away element `id`'s own identifier, name and statement (W95,
   * AF-GSN-015's repair; #742), as asked at `revision`; what the diagram
   * draws, the cited element's text, stays. The core refuses it if the
   * revision is not current.
   */
  const clearAwayText = useCallback(
    (id: string, revision: number, identifier: string, about: NodeKind | null, onShown: EditShown) =>
      edit(async (on) => on.clearAwayText(id, await followingEdits(revision)), 'mark', id, about, onShown, { kind: 'awayTextCleared', identifier }),
    [edit, followingEdits],
  );
  /**
   * Makes the node `id` public, or private (W67, MX16): a citation of it in
   * its module's interface added, or those that publish it removed, as
   * asked at `revision`; the view keeps the node in place.
   */
  const setPublic = useCallback(
    (
      id: string,
      isPublic: boolean,
      revision: number,
      identifier: string,
      about: NodeKind | null,
      onShown: EditShown,
      module?: string,
      cited?: string,
      onMade?: (revision: number) => void,
    ) =>
      edit(
        async (on) => {
          const result = await on.setPublic(id, isPublic, await followingEdits(revision));
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        about,
        onShown,
        { kind: 'publicSet', isPublic, identifier, module, cited },
      ),
    [edit, followingEdits],
  );
  /**
   * Marks the Goal `id` to be supported by contract, or clears the mark
   * (W70; modular plan MX18), as asked at `revision`; the view keeps the
   * Goal in place. Marking an undeveloped Goal replaces its undeveloped
   * mark, the two being exclusive (GSN v3 Table 1:4-1): `wasUndeveloped`
   * says so in the status.
   */
  const setSupportedByContract = useCallback(
    (
      id: string,
      supportedByContract: boolean,
      revision: number,
      identifier: string,
      wasUndeveloped: boolean,
      onShown: EditShown,
      onMade?: (revision: number) => void,
    ) =>
      edit(
        async (on) => {
          const result = await on.setSupportedByContract(id, supportedByContract, await followingEdits(revision));
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        'goal',
        onShown,
        { kind: 'contractSet', supportedByContract, identifier, wasUndeveloped },
      ),
    [edit, followingEdits],
  );
  /**
   * Makes the repair a problem of `revision` offers: the element joined by a
   * support line is joined by context. The core refuses it if the revision
   * is not current.
   */
  const repair = useCallback(
    (
      offered: { element: string; relationship: string; described?: string[] },
      revision: number,
      about: { kind: NodeKind | null; identifier: string },
      onShown: EditShown,
    ) =>
      edit(async (on) => on.repairJoin(offered.element, offered.relationship, await followingEdits(revision)), 'mark', offered.element, about.kind, onShown, {
        kind: 'repaired',
        repaired: about.kind,
        identifier: about.identifier,
        // The relationship it leaves keeps its description (#944).
        described: offered.described ?? [],
      }),
    [edit, followingEdits],
  );
  /**
   * Renumbers the nodes `nodes`, which share one identifier, the first
   * keeping it, as their problem of `revision` offered; `identifiers` are
   * those the others are given, for the status.
   */
  const renumber = useCallback(
    (nodes: string[], revision: number, identifiers: string[], onShown: EditShown) =>
      // At the revision offered, not after edits on their way: the
      // identifiers given would be worked out again, and the status would
      // name others. An edit made meanwhile refuses it (AF-EDIT-009).
      edit((on) => on.renumber(nodes, revision), 'mark', nodes[1] ?? null, null, onShown, {
        kind: 'renumbered',
        identifiers,
      }),
    [edit],
  );
  /**
   * Makes the Strategy `id` the reasoning of the one relationship above it,
   * as its problem of `revision` offered; `named` holds the identifiers of
   * the Strategy and its Goal, for the status.
   */
  const foldStrategy = useCallback(
    (id: string, revision: number, named: { strategy: string; goal: string }, onShown: EditShown) =>
      // At the revision offered, as a renumbering: the status names what it showed.
      edit((on) => on.foldStrategy(id, revision), 'mark', id, 'strategy', onShown, {
        kind: 'strategyFolded',
        ...named,
      }),
    [edit],
  );
  /**
   * Adds a choice below the Goal `id`, of identifier `goal`, over its
   * support lines (W83), as its menu of `revision` offered; the view
   * selects the choice.
   */
  const addChoice = useCallback(
    (id: string, revision: number, goal: string, onShown: EditShown) =>
      edit(async (on) => on.addChoice(id, await followingEdits(revision)), 'add', id, 'goal', onShown, { kind: 'choiceAdded', goal }),
    [edit, followingEdits],
  );
  /** Removes the choice `id` (W85), as its menu of `revision` offered; its alternatives stay under the Goal. */
  const removeChoice = useCallback(
    (id: string, revision: number, onShown: EditShown) =>
      edit(async (on) => on.removeChoice(id, await followingEdits(revision)), 'remove', id, 'choice', onShown, { kind: 'choiceRemoved' }),
    [edit, followingEdits],
  );
  /** Says why a move cannot be made to the place the user chose. */
  const moveRefused = useCallback(
    (code: string, about: NodeKind | null, held?: { line: HeldLine; change: HeldChange }) => setState({ kind: 'editRefused', code, about, held }),
    [],
  );
  /**
   * Sets the identifier, name or statement of the node `id`, of kind `about`,
   * in `language`, one of the case's two (LG2, LG7; a name takes it, LG6).
   * Answers what the core made of it: a refusal is also said in the status.
   * `onMade` hears the revision an applied edit made, for its Undo;
   * `onRefused`, the code of a refusal as it comes, answering whether the
   * field says it, which then marks the status line's as said there (#1300).
   */
  const setText = useCallback(
    (
      id: string,
      field: TextField,
      text: string,
      about: NodeKind | null,
      onShown: EditShown,
      marks?: string,
      language?: string,
      onMade?: (revision: number) => void,
      onRefused?: (code: string) => boolean,
    ) => {
      let taken = false;
      return edit(
        async (on) => {
          const result = await on.setText(id, field, text, language);
          if (result.result === 'applied') onMade?.(result.revision);
          if (result.result === 'refused') taken = onRefused?.(result.code) ?? false;
          return result;
        },
        field,
        id,
        about,
        onShown,
        marks === undefined ? undefined : { kind: 'labelMarked', identifier: marks },
        [],
        () => (taken ? id : null),
      );
    },
    [edit],
  );
  /**
   * Says the text of the node `id`'s statement in `from` is in `to`, or,
   * with `to` null, removes it (#1307): one edit, one undo step, said as
   * `said`. `onMade` hears the revision an applied edit made, for its Undo.
   */
  const setStatementLanguage = useCallback(
    (id: string, from: string, to: string | null, whenHeld: WhenHeld, about: NodeKind | null, said: DocumentState, onShown: EditShown, onMade?: (revision: number) => void) =>
      edit(
        async (on) => {
          const result = to === null ? await on.removeStatementText(id, from) : await on.setStatementLanguage(id, from, to, whenHeld);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        about,
        onShown,
        said,
      ),
    [edit],
  );
  /**
   * A node's further description (#1364): one added holding `text` in
   * `language`, its key (its SACM id) given to `made` once it is; one set
   * in `language`, or removed, named by its key, which names it wherever
   * the edits made meanwhile have moved it; one edit, one undo step, said
   * with the number its label shows (`place`). A set's key may be on its
   * way, an add's answer: the set is sent at once, among the edits a save
   * waits for, and made once the key is known; with none (the add
   * refused), its text is added instead, its key given to `made`.
   */
  const furtherDescription = useCallback(
    (
      id: string,
      change:
        | { kind: 'add'; text: string; language: string; place: number; made?: (key: string) => void }
        | { kind: 'set'; key: string | Promise<string | null>; place: number; text: string; language: string; made?: (key: string) => void }
        | { kind: 'remove'; key: string; place: number },
      about: NodeKind | null,
      onShown: EditShown,
    ) => {
      const said: DocumentState = {
        kind: 'furtherDescription',
        action: change.kind === 'add' ? 'added' : change.kind === 'set' ? 'changed' : 'removed',
        place: change.place,
      };
      const added = async (on: Core, text: string, language: string, made?: (key: string) => void) => {
        const result = await on.addDescription(id, text, language);
        const key = result.result === 'applied' ? result.created[0] : undefined;
        if (key !== undefined) made?.(key);
        return result;
      };
      return edit(
        async (on) => {
          if (change.kind === 'add') return added(on, change.text, change.language, change.made);
          if (change.kind === 'remove') return on.removeDescription(id, change.key);
          const key = await change.key;
          if (key === null) {
            if (said.kind === 'furtherDescription') said.action = 'added';
            return added(on, change.text, change.language, change.made);
          }
          return on.setDescriptionText(id, key, change.text, change.language);
        },
        'mark',
        id,
        about,
        onShown,
        said,
      );
    },
    [edit],
  );
  /**
   * Sets the description of the module, contract module or case `id` in
   * `language` (W102, #1358), from Element Properties with nothing selected:
   * one edit, one undo step. `onMade` hears the revision an applied edit
   * made.
   */
  const setPackageDescription = useCallback(
    (id: string, text: string, language: string, onShown: EditShown, onMade?: (revision: number) => void) =>
      edit(
        async (on) => {
          const result = await on.setPackageDescription(id, text, language);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        null,
        null,
        onShown,
        { kind: 'packageDescriptionChanged' },
      ),
    [edit],
  );
  /**
   * Sets the topic `topic` of the open pattern's description (W77), from
   * Pattern Properties. Answers what the core made of it: a refusal is also
   * said in the status.
   */
  const setPatternText = useCallback(
    (topic: PatternTopic, text: string, onShown: EditShown, language?: string, onMade?: (revision: number) => void) =>
      edit(
        async (on) => {
          const result = await on.setPatternText(topic, text, language);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        null,
        null,
        onShown,
        { kind: 'patternTextChanged', topic },
      ),
    [edit],
  );
  /**
   * A change of the glossary, shown as every edit is, the canvas keeping its
   * view and selection. Answers what the core made of it, with the element
   * an add made or the code of a refusal.
   */
  const glossaryEdit = useCallback(
    async (run: (on: Core) => Promise<EditResult>, onShown: EditShown, said?: DocumentState, onMade?: (revision: number) => void): Promise<GlossaryAnswer> => {
      let element: string | null = null;
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await run(on);
          if (result.result === 'applied') {
            element = result.element;
            onMade?.(result.revision);
          }
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'glossary',
        null,
        null,
        (before, next) => onShown(before, next, null, null),
        said,
      );
      return { outcome, element, code };
    },
    [edit],
  );
  /**
   * Sets the location of the evidence `evidence` (W45, W46): in the Resource
   * `resource` it cites, or with none in a new one, in an artifact package
   * named `newPackageName` when the file has none. The canvas keeps its view
   * and selection.
   */
  const setLocation = useCallback(
    (evidence: string, resource: string | null, newPackageName: string, text: string, onShown: EditShown, shared?: string[], language?: string) =>
      edit((on) => on.setEvidenceLocation(evidence, resource, newPackageName, text, language), 'location', evidence, 'solution', onShown, {
        kind: 'locationChanged',
        shared,
      }),
    [edit],
  );
  /**
   * Sets the name, the version or the date of the Artifact `artifact` the
   * evidence `evidence` cites, or with none of the only one, or of a new one,
   * in an artifact package named `newPackageName` when the file has none
   * (W53): a name in `language` (LG6). `onMade` hears the revision an
   * applied edit made, for its Undo. The canvas keeps its view and selection.
   */
  const setArtifact = useCallback(
    (
      evidence: string,
      artifact: string | null,
      newPackageName: string,
      field: ArtifactField,
      text: string,
      onShown: EditShown,
      shared?: string[],
      language?: string,
      onMade?: (revision: number) => void,
    ) =>
      edit(
        async (on) => {
          const result = await on.setEvidenceArtifact(evidence, artifact, newPackageName, field, text, language);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'location',
        evidence,
        'solution',
        onShown,
        { kind: 'artifactChanged', field, shared },
      ),
    [edit],
  );
  /**
   * What a piece of evidence may cite (W101, #1380), at the revision shown
   * once the edits on their way are answered: a field left by the click
   * that asked sends its text just before. Null when nothing is open or the
   * document changed before it came.
   */
  const citableEvidence = useCallback(async (): Promise<CitableEvidence | null> => {
    await Promise.allSettled([...inflight.current]);
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.citableEvidence();
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, []);
  /**
   * The evidence `evidence` cites the Artifact or Resource `element` the
   * file holds already (W101): one undo step, the canvas keeping its view
   * and selection; `said` what the status says of it.
   */
  const citeEvidence = useCallback(
    async (
      evidence: string,
      element: string,
      onShown: EditShown,
      said: Extract<DocumentState, { kind: 'evidenceCited' }>,
    ): Promise<{ outcome: TextOutcome; code: string | null }> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.citeEvidence(evidence, element);
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'location',
        evidence,
        'solution',
        onShown,
        said,
      );
      return { outcome, code };
    },
    [edit],
  );
  /**
   * The evidence `evidence` stops citing the Artifact or Resource `element`,
   * which stays in the file (W104, #1380): one undo step, the canvas keeping
   * its view and selection. `said`, what the status says of it, is said by
   * `publish`, once the caller has moved the focus (a screen reader cuts
   * short a status said before the focus moves); a refusal is said at once.
   */
  const stopCiting = useCallback(
    async (
      evidence: string,
      element: string,
      onShown: EditShown,
      said: Extract<DocumentState, { kind: 'evidenceUncited' }>,
    ): Promise<{ outcome: TextOutcome; code: string | null; publish: (() => void) | null }> => {
      let code: string | null = null;
      let made: number | null = null;
      // 'mark': an edit that says nothing of itself, its words left to `publish`.
      const outcome = await edit(
        async (on) => {
          const result = await on.stopCiting(evidence, element);
          if (result.result === 'refused') code = result.code;
          if (result.result === 'applied') made = result.revision;
          return result;
        },
        'mark',
        evidence,
        'solution',
        onShown,
      );
      const revision = made;
      // For the status line's Undo (UT3), with the revision it made; not
      // said over a later edit's words.
      const publish =
        outcome === 'applied' && revision !== null
          ? () => {
              if (shown.current === revision) setState({ ...said, made: revision });
            }
          : null;
      return { outcome, code, publish };
    },
    [edit],
  );
  /** What a report may be said to cover (V37, #1489), read as `citableEvidence` is; null when the document changed before it came. */
  const caseInputs = useCallback(async (): Promise<CaseInputs | null> => {
    await Promise.allSettled([...inflight.current]);
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.caseInputs();
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, []);
  /**
   * The report `artifact`, which `evidence` cites, covers `cover.key` at
   * `cover.version`, or with null no longer covers it (W106, #1489): one undo
   * step. `said` is said by `publish`, as `stopCiting`'s is.
   */
  const setCovers = useCallback(
    async (
      evidence: string,
      artifact: string,
      cover: { key: string; name: string | null; language: string | null; version: string | null },
      onShown: EditShown,
      said: CoversSaid,
    ): Promise<CoversAnswer> => {
      let code: string | null = null;
      let made: number | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.setCovers(artifact, cover.key, cover.name, cover.language, cover.version);
          if (result.result === 'refused') code = result.code;
          if (result.result === 'applied') made = result.revision;
          return result;
        },
        'mark',
        evidence,
        'solution',
        onShown,
      );
      const revision = made;
      const publish =
        outcome === 'applied' && revision !== null
          ? () => {
              if (shown.current === revision) setState({ ...said, made: revision });
            }
          : null;
      return { outcome, code, publish };
    },
    [edit],
  );
  /**
   * Removes the Resource `resource`, which nothing cites, with what it holds
   * (W52), as its problem of `revision` offered; `name` is its name, if it
   * has one, for the status, in `language`. The canvas keeps its view and
   * selection.
   */
  const removeResource = useCallback(
    (resource: string, revision: number, name: string | null, onShown: EditShown, language?: string | null) =>
      // At the revision offered, as a renumbering: an edit made meanwhile refuses it (AF-EDIT-009).
      edit((on) => on.removeResource(resource, revision), 'mark', null, null, onShown, { kind: 'resourceRemoved', name, language }),
    [edit],
  );
  /**
   * Removes the Artifact `artifact`, which nothing cites, with what it holds
   * (W103, #1380), as its problem of `revision` offered; `name` is its name,
   * if it has one, for the status, in `language`. The canvas keeps its view
   * and selection.
   */
  const removeArtifact = useCallback(
    (artifact: string, revision: number, name: string | null, onShown: EditShown, language?: string | null) =>
      edit((on) => on.removeArtifact(artifact, revision), 'mark', null, null, onShown, { kind: 'artifactRemoved', name, language }),
    [edit],
  );
  /**
   * Adds a term written `text`, named `name`, to `packageId` or the file's
   * one (W40); `newGlossary` when the file has none, and the status says one
   * was made for it.
   */
  const addTerm = useCallback(
    (packageId: string | null, newPackageName: string, name: string, text: string, newGlossary: boolean, onShown: EditShown) =>
      // A new name is written in English (W16); a term's text is in no language (LG7).
      glossaryEdit((on) => on.addTerm(packageId, newPackageName, name, text), onShown, {
        kind: 'termAdded',
        name: name.trim() || text.trim(),
        language: name.trim() ? ENGLISH : null,
        newGlossary,
      }),
    [glossaryEdit],
  );
  /** Sets a text of the term `id` (W41). */
  const setTermText = useCallback(
    async (id: string, field: TermField, text: string, onShown: EditShown, language?: string, onMade?: (revision: number) => void): Promise<TextOutcome> =>
      (await glossaryEdit((on) => on.setTermText(id, field, text, language), onShown, undefined, onMade)).outcome,
    [glossaryEdit],
  );
  /** Sets the categories of the term `id` (W41). */
  const setTermCategories = useCallback(
    (id: string, categories: string[], onShown: EditShown) => glossaryEdit((on) => on.setTermCategories(id, categories), onShown),
    [glossaryEdit],
  );
  /** Removes the term `id`, named `name` in the status, in `language` (W43). */
  const removeTerm = useCallback(
    (id: string, name: string, onShown: EditShown, language?: string | null) =>
      glossaryEdit((on) => on.removeTerm(id), onShown, { kind: 'termRemoved', name, language }),
    [glossaryEdit],
  );
  /**
   * Declares `token` a parameter of the open pattern (W79), with
   * `definition`, in the file's glossary or a new one named
   * `newPackageName`. Answers the term made, or the refusal's code.
   */
  const declareParameter = useCallback(
    (token: string, definition: string, newPackageName: string, onShown: EditShown) =>
      glossaryEdit((on) => on.declareParameter(token, definition, newPackageName), onShown, { kind: 'parameterDeclared', token: token.trim() }),
    [glossaryEdit],
  );
  /**
   * Uses the pattern whose file text is `text` as `ask` says, as asked at
   * `revision` (W80, W81): one undo step, the Goal that stands for the
   * pattern's top selected. `name` is the pattern's, in `language`, for the
   * status. Null when it is made, else the code it was
   * refused with, which the status line says too: empty when the core gave
   * none (it failed, and the status line says so).
   */
  const applyPattern = useCallback(
    async (text: string, ask: PatternUseAsk, revision: number, name: string, onShown: EditShown, language?: string | null): Promise<string | null> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.usePattern(text, ask, await followingEdits(revision));
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'add',
        ask.goal,
        'goal',
        onShown,
        { kind: 'patternUsed', name, language },
      );
      return outcome === 'applied' ? null : (code ?? '');
    },
    [edit, followingEdits],
  );
  /** Removes the parameter `id`, written `token`, which no text uses (W43). */
  const removeParameter = useCallback(
    (id: string, token: string, onShown: EditShown) => glossaryEdit((on) => on.removeTerm(id), onShown, { kind: 'parameterRemoved', token }),
    [glossaryEdit],
  );
  /** Adds a category named `name`, placed as a term is (W42). */
  const addCategory = useCallback(
    (packageId: string | null, newPackageName: string, name: string, onShown: EditShown) =>
      glossaryEdit((on) => on.addCategory(packageId, newPackageName, name), onShown, { kind: 'categoryAdded', name, language: name.trim() ? ENGLISH : null }),
    [glossaryEdit],
  );
  /** Renames the category `id` (W42). */
  const setCategoryName = useCallback(
    async (id: string, name: string, onShown: EditShown, language?: string, onMade?: (revision: number) => void): Promise<TextOutcome> =>
      (await glossaryEdit((on) => on.setCategoryName(id, name, language), onShown, undefined, onMade)).outcome,
    [glossaryEdit],
  );
  /** Removes the category `id`, named `name` in the status, in `language` (W43). */
  const removeCategory = useCallback(
    (id: string, name: string, onShown: EditShown, language?: string | null) =>
      glossaryEdit((on) => on.removeCategory(id), onShown, { kind: 'categoryRemoved', name, language }),
    [glossaryEdit],
  );
  /**
   * A change of a module from the Case Explorer (W57 to W59), with the
   * package it made and a refusal's code. The canvas keeps its view; the
   * selection stays if it is still drawn.
   */
  const moduleEdit = useCallback(
    async (run: (on: Core) => Promise<EditResult>, onShown: EditShown, said: DocumentState): Promise<GlossaryAnswer> => {
      let element: string | null = null;
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await run(on);
          if (result.result === 'applied') element = result.element;
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'mark',
        null,
        null,
        (before, next) => onShown(before, next, null, null),
        said,
      );
      return { outcome, element, code };
    },
    [edit],
  );
  /**
   * Adds an empty argument package named `name` beside `beside`, or where
   * W57 puts one for null (W57). Answers the package made, which the caller
   * shows.
   */
  const addModule = useCallback(
    (beside: string | null, name: string, onShown: EditShown) =>
      moduleEdit((on) => on.addModule(beside, name), onShown, { kind: 'moduleAdded', name: name.trim() }),
    [moduleEdit],
  );
  /**
   * Adds an empty argument package named `name` inside `inside`, named
   * `holder` in the status (W57, MX21 a). Answers the package made, which
   * the caller shows.
   */
  const addModuleInside = useCallback(
    (inside: string, holder: string, name: string, onShown: EditShown) =>
      moduleEdit((on) => on.addModuleInside(inside, name), onShown, { kind: 'moduleAddedInside', name: name.trim(), inside: holder }),
    [moduleEdit],
  );
  /**
   * Makes a contract module named `name` relating `participants` (W71),
   * said with `modules`, their identifiers. Answers the contract module
   * made, which the caller shows.
   */
  const addContractModule = useCallback(
    (name: string, participants: string[], modules: readonly string[], onShown: EditShown) =>
      moduleEdit((on) => on.addContractModule(name, participants), onShown, { kind: 'contractModuleAdded', name: name.trim(), modules }),
    [moduleEdit],
  );
  /** The modules a new contract module may relate (W71), or null when nothing is open. */
  const contractParticipants = useCallback(async (): Promise<ContractParticipants | null> => {
    const on = coreRef.current;
    if (!on) return null;
    return on.contractParticipants();
  }, []);
  /** The contract table of the contract module `id` (CA14), or null when nothing is open or `id` is none. */
  const contractTable = useCallback(async (id: string): Promise<ContractTable | null> => {
    const on = coreRef.current;
    if (!on) return null;
    return on.contractTable(id);
  }, []);
  /** Renames the argument package or, when `contract`, the contract module `id` (W58, W73). */
  const renameModule = useCallback(
    (id: string, name: string, onShown: EditShown, contract = false) =>
      moduleEdit((on) => on.renameModule(id, name), onShown, { kind: 'moduleRenamed', name: name.trim(), contract }),
    [moduleEdit],
  );
  /**
   * Sets the case's own name, that of its package `id` (W93), in `language`
   * (LG6), which leaves it in `written`, and is all that changes when it is
   * `retagged`, as the Case Explorer on screen offered it: at another revision the core refuses it as out of date.
   */
  const setCaseName = useCallback(
    (id: string, name: string, language: string, { written, retagged }: { written: string | null; retagged: boolean }, onShown: EditShown) => {
      const revision = shown.current ?? 0;
      return moduleEdit(async (on) => on.setCaseName(id, name, language, await followingEdits(revision)), onShown, { kind: 'caseRenamed', name: name.trim(), language: written, retagged });
    },
    [moduleEdit, followingEdits],
  );
  /**
   * Removes the argument package `id`, named `name` in the status (W59), as
   * the Case Explorer on screen offered it: at another revision the core
   * refuses it as out of date.
   */
  const removeModule = useCallback(
    (id: string, name: string, onShown: EditShown, contract = false) => {
      const revision = shown.current ?? 0;
      return moduleEdit(async (on) => on.removeModule(id, await followingEdits(revision)), onShown, { kind: 'moduleRemoved', name, contract });
    },
    [moduleEdit, followingEdits],
  );
  /**
   * Removes the pattern package `id`, the copy of the pattern `name` (W82),
   * as the Case Explorer on screen offered it: at another revision the core
   * refuses it as out of date.
   */
  const removePattern = useCallback(
    (id: string, name: string, onShown: EditShown, language?: string | null) => {
      const revision = shown.current ?? 0;
      return moduleEdit(async (on) => on.removePattern(id, await followingEdits(revision)), onShown, { kind: 'patternRemoved', name, language });
    },
    [moduleEdit, followingEdits],
  );
  /** What refers to a term or a category, at the revision on screen; null if it changed before the answer came. */
  const glossaryUses = useCallback(async (id: string): Promise<GlossaryUses | null> => {
    const on = coreRef.current;
    if (!on) return null;
    try {
      const answer = await on.glossaryUses(id);
      return answer && answer.revision === shown.current ? answer : null;
    } catch {
      return null;
    }
  }, []);
  /**
   * Mark Defeated or Clear Defeat for the node or line `at` (W87, W88), with
   * the revision it is of; null if the document changed before it came.
   */
  const defeatChoice = useCallback(async (at: string, line: LineEnds | null): Promise<DefeatChoice | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.defeatChoice(at, line);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, []);
  /**
   * The challenge items of a node's or a line's menu, with the revision they
   * are of; null if the document changed before they came.
   */
  const challengeChoices = useCallback(async (at: string, line: LineEnds | null): Promise<{ revision: number; choices: AddChoice[] } | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.challengeChoices(at, line);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return { revision, choices: answer.choices };
    } catch {
      return null;
    }
  }, []);
  /**
   * The add menu's choices for `parent` (null: the empty canvas), with the
   * revision they are of; null if the document changed before they came.
   */
  const addChoices = useCallback(async (parent: string | null): Promise<{ revision: number; choices: AddChoice[] } | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.addChoices(parent);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return { revision, choices: answer.choices };
    } catch {
      return null;
    }
  }, []);

  /**
   * The review's revision a save asked now is of: the core's, once the
   * edits on their way are answered, as the case's is the revision on
   * screen then. The page's own, from the problem list, can be behind it:
   * 0 before the list first comes, or before the list brings an agent's
   * finding or one just filed, and a save at it would be refused as
   * changed meanwhile though nothing changed during it. A change after
   * this is still refused (AF-REPORT-009). Read from the history, not the
   * review, which would be made whole for its revision alone. When the
   * core does not answer, the page's, or the one the proposals made again
   * in the background left (RS6).
   */
  const reviewAsked = useCallback(async (on: Laned, request: number): Promise<number> => {
    try {
      return (await on.history()).reviewRevision;
    } catch {
      // The page's, below.
    }
    const rebased = rebasedReview.current;
    return rebased?.request === request ? Math.max(reviewRevisionNow.current, rebased.revision) : reviewRevisionNow.current;
  }, []);

  /**
   * File ▸ Save, or Save As… when `as` and the shell has a save dialog.
   * Waits for the edits on their way first; when one of them was refused (a
   * field left by Ctrl+S with text the core does not take), nothing is
   * saved and the status keeps saying why, so the user does not take that
   * text to be in the file. Answers whether the case was saved: a cancelled
   * dialog or a refusal is not, and the status says why.
   *
   * With `withReview`, the review on screen is saved after the case, when
   * it has something to save (SG5 of the agent save plan), and the status
   * says how each fared; without, the case alone (the closing question's
   * Save, which asked about the review first).
   */
  const save = useCallback(
    async (as: boolean, withReview = true): Promise<boolean> => {
      const on = coreRef.current;
      if (!on || shown.current === null || fileName === null) return false;
      // A file open read-only (GF-1) is never saved over: refused before
      // the desktop asks where to save it (Save As…, Ctrl+Shift+S). Before
      // its history has loaded, the core's is asked (#1027); the desktop
      // refuses before its dialog too.
      const request = latest.current;
      const readOnly = history !== null ? history.readOnly : await on.history().then((past) => past.readOnly, () => null);
      // Another file opened meanwhile: this save is not that file's.
      if (request !== latest.current) return false;
      if (readOnly) {
        setState({ kind: 'saveRefused', code: 'AF-SAVE-013' });
        return false;
      }
      const outcomes = await Promise.allSettled([...inflight.current]);
      if (outcomes.some((outcome) => outcome.status === 'fulfilled' && outcome.value === 'refused')) return false;
      const saving = as && on.saveAs ? on.saveAs : on.save;
      // The revision on screen once the edits on their way are answered:
      // what the user asked to save.
      const revision = shown.current;
      if (revision === null) return false;
      const reviewRevision = withReview ? await reviewAsked(on, request) : null;
      if (request !== latest.current) return false;
      let result;
      try {
        result = await saving(fileName, revision, reviewRevision);
      } catch {
        // Not the file: the shell or the core failed to answer.
        result = { result: 'refused', code: 'AF-SAVE-007' } as const;
      }
      if (request !== latest.current) return result.result === 'saved';
      if (result.result === 'cancelled') return false;
      if (result.result === 'refused') {
        setState({ kind: 'saveRefused', code: result.code, document: result.document });
        return false;
      }
      setFileName(result.name);
      // The browser cannot tell whether the download was kept (S7). A save
      // to another folder lists the references it rewrote (SF8).
      setState({ kind: 'saved', name: result.name, downloaded: on.saveAs === null, relinked: result.relinked, review: result.review });
      // Saved elsewhere, a relative reference names another file: the
      // desktop forgets the linked files read, and the away elements that
      // read through to them are drawn again (SF3).
      if (as && on.saveAs) void relinked();
      try {
        const past = await on.history();
        if (request === latest.current) setHistory(past);
      } catch {
        // The next edit's answer brings it.
      }
      refreshRecent(on);
      return true;
    },
    [fileName, history, refreshRecent, relinked, reviewAsked],
  );

  /**
   * File ▸ Save Review and Save Review As… (RR7): the review as the page
   * shows it, with the case at the revision on screen. Whether it was saved.
   */
  const saveReview = useCallback(
    async (as: boolean): Promise<boolean> => {
      const on = coreRef.current;
      if (!on || shown.current === null || fileName === null) return false;
      const request = latest.current;
      await Promise.allSettled([...inflight.current]);
      const revision = shown.current;
      const reviewRevision = await reviewAsked(on, request);
      if (revision === null || request !== latest.current) return false;
      const saving = as && on.saveReviewAs ? on.saveReviewAs : on.saveReview;
      let result: SaveResult;
      try {
        result = await saving(fileName, revision, reviewRevision, Date.now());
      } catch {
        result = { result: 'refused', code: 'AF-SAVE-007' };
      }
      if (request !== latest.current) return result.result === 'saved';
      if (result.result === 'cancelled') return false;
      if (result.result === 'refused') {
        setState({ kind: 'reviewSaveRefused', code: result.code });
        return false;
      }
      setState({ kind: 'reviewSaved', name: result.name, downloaded: on.saveReviewAs === null, markdown: false });
      try {
        const past = await on.history();
        if (request === latest.current) setHistory(past);
      } catch {
        // The next edit's answer brings it.
      }
      return true;
    },
    [fileName, reviewAsked],
  );
  /** File ▸ Export Review as Markdown… (RR10): `text`, which the page made. */
  const saveReviewMarkdown = useCallback(
    async (text: string): Promise<void> => {
      const on = coreRef.current;
      if (!on || fileName === null) return;
      let result: SaveResult;
      try {
        result = await on.saveReviewMarkdown(fileName, text);
      } catch {
        result = { result: 'refused', code: 'AF-SAVE-007' };
      }
      if (result.result === 'cancelled') return;
      if (result.result === 'refused') setState({ kind: 'reviewSaveRefused', code: result.code });
      else setState({ kind: 'reviewSaved', name: result.name, downloaded: on.saveReviewAs === null, markdown: true });
    },
    [fileName],
  );
  /** Export Findings… (CR9 of the challenge round): `text`, made of what the Review tab lists, saved or downloaded. */
  const saveFindings = useCallback(
    async (text: string, format: 'md' | 'csv'): Promise<void> => {
      const on = coreRef.current;
      if (!on || fileName === null) return;
      let result: SaveResult;
      try {
        result = await on.saveFindings(fileName, text, format);
      } catch {
        result = { result: 'refused', code: 'AF-SAVE-007' };
      }
      if (result.result === 'cancelled') return;
      if (result.result === 'refused') setState({ kind: 'findingsExportRefused', code: result.code });
      else setState({ kind: 'findingsExported', name: result.name, downloaded: on.saveReviewAs === null });
    },
    [fileName],
  );
  /** Export as CSV… of the Claims and evidence tab (CA-5, #1330): `text`, the register as the tab shows it, saved or downloaded. */
  const saveClaimsEvidence = useCallback(
    async (text: string): Promise<void> => {
      const on = coreRef.current;
      if (!on || fileName === null) return;
      let result: SaveResult;
      try {
        result = await on.saveClaimsEvidence(fileName, text);
      } catch {
        result = { result: 'refused', code: 'AF-SAVE-007' };
      }
      if (result.result === 'cancelled') return;
      if (result.result === 'refused') setState({ kind: 'cseExportRefused', code: result.code });
      else setState({ kind: 'cseExported', name: result.name, downloaded: on.saveReviewAs === null });
    },
    [fileName],
  );
  /** An export the core makes, saved or downloaded by `make`, said in the status bar as what it is (`as`). */
  const exported = useCallback(
    async (make: (on: Core, file: string) => Promise<SaveResult>, as: 'picture' | 'page' | 'kit' = 'picture'): Promise<void> => {
      const on = coreRef.current;
      if (!on || fileName === null) return;
      let result: SaveResult;
      try {
        result = await make(on, fileName);
      } catch (error) {
        // Wanting the Japanese faces, which could not be fetched (#1124):
        // said so, as nothing else went wrong; the diagram shown stays.
        if (error instanceof StartError) {
          setState({ kind: 'fontsFailed', open: false });
          return;
        }
        result = { result: 'refused', code: 'AF-EXPORT-005' };
      }
      if (result.result === 'cancelled') return;
      if (result.result === 'refused') setState({ kind: 'svgExportRefused', code: result.code });
      else setState({ kind: 'svgExported', name: result.name, downloaded: on.saveAs === null, as });
    },
    [fileName],
  );
  /** File ▸ Export ▸ Diagram as SVG… (X1): the file the core makes for `request`. */
  const exportSvg = useCallback(
    (request: Omit<SvgExport, 'file'>) => exported((on, file) => on.exportSvg({ ...request, file })),
    [exported],
  );
  /**
   * File ▸ Export ▸ Interactive Diagram… (X3): the page the core makes for
   * `request`, with the viewer `viewer` loads; one that did not load is
   * refused as the export module is (AF-EXPORT-007). A file opened while
   * the viewer loads ends the export, which would write that file's case
   * under the name of the one asked for.
   */
  const exportPage = useCallback(
    (request: Omit<PageExport, 'file' | 'viewer'>, viewer: () => Promise<ExportViewer>) =>
      exported(async (on, file): Promise<SaveResult> => {
        const asked = latest.current;
        let loaded: ExportViewer;
        try {
          loaded = await viewer();
        } catch {
          return { result: 'refused', code: 'AF-EXPORT-007' };
        }
        if (latest.current !== asked || coreRef.current !== on) return { result: 'cancelled' };
        return on.exportPage({ ...request, viewer: loaded, file });
      }, request.kit ? 'kit' : 'page'),
    [exported],
  );
  /**
   * A review report opened in place of the review (RR6), by `read`: the
   * shell's dialog, the report beside the case, or bytes the page read.
   * Null from `read` is a dialog cancelled. A proposal open is closed by
   * the core first, so everything is read again as after an edit.
   */
  const openReview = useCallback(
    async (read: (on: Core) => Promise<ReviewOpened | null>, onShown: EditShown): Promise<void> => {
      let opened: ReviewOpened | null = null;
      await edit(
        async (on) => {
          // A file the shell could not read is a refusal, said in words.
          opened = await read(on).catch(
            (): ReviewOpened => ({ result: 'refused', code: 'AF-REPORT-011', arguments: [] }),
          );
          if (opened === null) return { result: 'unchanged' };
          if (opened.result === 'refused') return { result: 'refused', code: opened.code };
          return { result: 'shown', revision: opened.revision, proposal: null };
        },
        'proposal',
        null,
        null,
        onShown,
      );
      const answer = opened as ReviewOpened | null;
      if (answer?.result === 'opened') {
        const { findings, marks, proposals, stale, orphaned } = answer;
        setState({ kind: 'reviewOpened', findings, marks, proposals, stale, orphaned });
      } else if (answer?.result === 'refused') {
        setState({ kind: 'reviewOpenRefused', code: answer.code, arguments: answer.arguments });
      }
    },
    [edit],
  );

  /**
   * A change file held beside the file open (#1489), by `read`: the shell's
   * dialog or bytes the page read; null is a dialog cancelled. Answers
   * whether one was opened. Nothing in the file open changes.
   */
  const openChanges = useCallback(async (read: (on: Core) => Promise<ChangesOpened | null>): Promise<boolean> => {
    const on = coreRef.current;
    if (!on) return false;
    const request = latest.current;
    const answer = await read(on).catch((): ChangesOpened => ({ result: 'refused', code: 'AF-CHANGE-010', arguments: [] }));
    // Another file opened, or being opened, meanwhile: the core may hold the
    // change file beside that one, where nothing would show it.
    if (answer?.result === 'opened' && (request !== latest.current || coreAhead.current.size > 0)) {
      await on.closeChanges();
      return false;
    }
    const impact = answer?.result === 'opened' ? await on.changeImpact().catch(() => null) : null;
    if (request !== latest.current || answer === null) return false;
    if (answer.result === 'refused') {
      setState({ kind: 'changesRefused', code: answer.code, arguments: answer.arguments });
      return false;
    }
    if (impact === null) {
      await on.closeChanges();
      setState({ kind: 'changesRefused', code: 'AF-CHANGE-010', arguments: [] });
      return false;
    }
    setState({ kind: 'changesOpened', name: impact.name, again: openOf(impact).length, unknown: unknownOf(impact) });
    return true;
  }, []);
  const closeChanges = useCallback(async (): Promise<void> => {
    if (await coreRef.current?.closeChanges()) setState({ kind: 'changesClosed' });
  }, []);

  /** Restores the copy offered, as one change that Edit ▸ Undo takes back (R5). */
  const restoreRecovery = useCallback(
    (onShown: EditShown) => {
      setRecovery(null);
      // Its review is later than a report kept from an earlier Save: that
      // one is not offered over it now, and stays kept (SG5).
      setReportWaiting(false);
      const on = coreRef.current;
      const request = latest.current;
      void edit((on) => on.recovery.restore(), 'restore', null, null, onShown, { kind: 'restored' }).then(
        // One restored, the desktop offers no other; one that held what the
        // file holds went, and the next is offered (#1088).
        () => {
          if (on) offerNext(on, request);
        },
        () => undefined,
      );
    },
    [edit, offerNext],
  );
  /** Discards the copy offered: the only way one is deleted. */
  const discardRecovery = useCallback(() => {
    const on = coreRef.current;
    setRecovery(null);
    if (!on) return;
    const request = latest.current;
    void on.recovery.discard().then(
      () => {
        if (request !== latest.current) return;
        setState({ kind: 'recoveryDiscarded' });
        // The desktop's next copy set aside beside the file (#1088).
        offerNext(on, request);
      },
      () => undefined,
    );
  }, [offerNext]);

  /**
   * Brings back the review of the report kept from the case's Save (SG5),
   * in place of the review as Open Review… puts one, with changes not
   * saved; the case stays as it opened.
   */
  const openWaitingReport = useCallback(
    (onShown: EditShown) => {
      setReportWaiting(false);
      void openReview(async (on) => (on.handedOver ? on.handedOver.open(Date.now()) : null), onShown);
    },
    [openReview],
  );
  /** Discards the report kept from the case's Save. */
  const discardWaitingReport = useCallback(() => {
    const on = coreRef.current;
    setReportWaiting(false);
    if (!on?.handedOver) return;
    const request = latest.current;
    // Said once it is gone: a discard that failed leaves it, asked about again.
    void on.handedOver.discard().then(
      () => {
        if (request === latest.current) setState({ kind: 'reportDiscarded' });
      },
      () => undefined,
    );
  }, []);

  // A copy of the changes not saved, about a second after the last one, and
  // removed at once when there are none (R2, R3). A change to the review
  // asks for one too, a second after it: the copy keeps findings, which
  // nothing else does (FI12). A copy that cannot be kept is said once per
  // file (R8).
  const notKeptSaid = useRef(false);
  useEffect(() => {
    notKeptSaid.current = false;
  }, [opened]);
  const reviewRevision = problems?.reviewRevision ?? 0;
  const reviewRevisionNow = useRef(reviewRevision);
  reviewRevisionNow.current = reviewRevision;
  // Whether the review has changes not saved to a report is the core's
  // (RR8): read again with each change to the review, which an edit of the
  // case does not bring.
  useEffect(() => {
    const on = coreRef.current;
    if (!on || reviewRevision === 0) return;
    const request = latest.current;
    void on.history().then(
      (past) => {
        if (request === latest.current) setHistory(past);
      },
      () => undefined,
    );
  }, [reviewRevision]);

  // The open proposals made again after each change of the case (RS6 of
  // docs/roadmap/responsiveness.md, P8): not inside the change, but one a
  // call in the second lane, asked while the history of the revision on
  // screen says some wait. A call asked for a revision no longer on screen
  // is dropped unsent: the newer revision's history asks again, and the
  // core makes them again for it. Once none waits the review is read again:
  // with the problem list, which carries the review's revision, if that
  // moved, or else at once (`rebased`).
  const [rebasing, setRebasing] = useState(false);
  const [rebased, setRebased] = useState(0);
  const rebaseAsked = useRef(0);
  // The review's revision the last rebase left, of the opening it was
  // made in: Save Review saves it before the problem list brings it.
  const rebasedReview = useRef<{ request: number; revision: number } | null>(null);
  // The opening whose slices were being asked and not all answered.
  const underway = useRef<number | null>(null);
  useEffect(() => {
    rebaseAsked.current += 1;
    const mine = rebaseAsked.current;
    const on = coreRef.current;
    if (!on || !history || history.rebasing === 0 || history.revision !== shown.current) {
      // Every one made again by another call while the slices were asked
      // (Save Review, an accept, an agent's review): none is left to say
      // so, so the review and the problem list are read again here.
      if (on && history && history.rebasing === 0 && history.revision === shown.current && underway.current === latest.current) {
        readProblems(on, latest.current);
        setRebased((count) => count + 1);
      }
      underway.current = null;
      setRebasing(false);
      return;
    }
    const request = latest.current;
    underway.current = request;
    const revision = history.revision;
    const wanted = () => mine === rebaseAsked.current && request === latest.current;
    setRebasing(true);
    const next = () => {
      on.derived('rebaseNext', revision, wanted).then(
        (made) => {
          // Dropped for a revision moved past with no history of its own
          // (a layout that failed): no newer run asks, so none says so.
          if (made === DROPPED) {
            if (mine === rebaseAsked.current) setRebasing(false);
            return;
          }
          if (!wanted()) return;
          if (made && made.waiting > 0) {
            next();
            return;
          }
          setRebasing(false);
          underway.current = null;
          // The review moved: the problem list brings its revision, and the
          // review is read again with it. Otherwise it is read again here,
          // no proposal being checked now.
          if (made && made.reviewRevision !== reviewRevisionNow.current) {
            rebasedReview.current = { request, revision: made.reviewRevision };
            setReviewStale(true);
            readProblems(on, request);
          } else setRebased((count) => count + 1);
        },
        () => {
          if (wanted()) setRebasing(false);
        },
      );
    };
    next();
  }, [history, readProblems]);
  useEffect(() => {
    if (!core || !history || fileName === null || recovery !== null) return;
    const { revision, modified } = history;
    const name = fileName;
    const request = latest.current;
    const keep = () => {
      core.recovery.keep(name, revision).then(
        (kept) => {
          const said = keepSaid(kept, notKeptSaid.current, request === latest.current);
          if (said === null) return;
          if (said.kind === 'recoveryNotKept') notKeptSaid.current = true;
          setState(said);
        },
        () => undefined,
      );
    };
    if (!modified && (reviewRevision === 0 || !history.reviewModified)) {
      keep();
      return;
    }
    const timer = setTimeout(keep, RECOVERY_DELAY);
    return () => clearTimeout(timer);
    // Kept again once the proposals are made again after a change (RS6):
    // one kept while they waited records them as not current (PP11).
  }, [core, history, fileName, recovery, reviewRevision, rebased]);

  // The diagram's text follows DATUM's type tokens, so the user's text size.
  const sentStyle = useRef('');
  // Each change of text sizes is numbered: only the last one's answer says
  // what the core holds, whatever order the answers come in.
  const styleRequest = useRef(0);
  /**
   * Lays the diagram out again for other text sizes. Answers whether a new
   * layout is shown. A theme or pixel-ratio change gives the same sizes:
   * nothing to lay out.
   */
  const setTextStyle = useCallback(
    async (style: TextStyle): Promise<boolean> => {
      const key = JSON.stringify(style);
      if (!core || key === sentStyle.current) return false;
      const mine = ++styleRequest.current;
      try {
        await core.setStyle(style);
        const next = await core.diagram();
        // Kept only once the core has it, so a failure is tried again.
        if (mine === styleRequest.current) sentStyle.current = key;
        showRelayout(next);
        return true;
      } catch (error) {
        setState(relayoutFailed(error));
        return false;
      }
    },
    [core, showRelayout],
  );

  /**
   * Shows the argument package `id` as the diagram, or the whole case for
   * null. Answers whether it is shown; the diagram comes as a new layout of
   * the same revision.
   */
  const showPackage = useCallback(
    async (id: string | null): Promise<boolean> => {
      if (!core) return false;
      const shown = await showInstead(core, (on) => on.showPackage(id), diagramRef.current);
      if (shown.next !== undefined) showRelayout(shown.next);
      if (shown.failed) setState(shown.failed);
      return shown.shown;
    },
    [core, showRelayout],
  );

  /**
   * Shows the architecture view (CA9) of the module of modules `id`, or of
   * the whole case for null. Answers whether it is shown; the diagram comes
   * as a new layout of the same revision.
   */
  const showArchitecture = useCallback(
    async (id: string | null): Promise<boolean> => {
      if (!core) return false;
      const shown = await showInstead(core, (on) => on.showArchitecture(id), diagramRef.current);
      if (shown.next !== undefined) showRelayout(shown.next);
      if (shown.failed) setState(shown.failed);
      return shown.shown;
    },
    [core, showRelayout],
  );

  /**
   * A change to the review (milestone 4, step 1): not an edit of the
   * document, so nothing of the diagram is read again; the problem list is,
   * which carries the review's revision (FI6, FI10).
   */
  const changeReview = useCallback(
    async (run: (on: Core) => Promise<ReviewResult>): Promise<ReviewResult> => {
      const on = coreRef.current;
      if (!on) return { result: 'refused', code: 'AF-REVIEW-010', arguments: [] };
      const request = latest.current;
      let result: ReviewResult;
      try {
        result = await run(on);
      } catch {
        // The shell or the core did not answer: not a refusal of the finding.
        return { result: 'refused', code: REVIEW_NOT_ANSWERED, arguments: [] };
      }
      if (result.result === 'done' && request === latest.current) {
        setReviewStale(true);
        readProblems(on, request);
      }
      return result;
    },
    [readProblems],
  );

  return {
    core,
    state,
    showPackage,
    showArchitecture,
    changeReview,
    diagram,
    outline,
    packages,
    problems,
    /** Whether the problem list is being made again: its last answer is kept, and is not to be acted on (RS10). */
    problemsChecking,
    problemsUnread,
    /**
     * Whether the review has changed and is not yet asked for again: the
     * one shown is older, and is not to be acted on (RS10). It is asked for
     * once the problem list brings the review's new revision.
     */
    reviewStale,
    /**
     * Whether the open proposals are being made again on the revision on
     * screen (RS6): each still waiting is shown as last judged, and says so
     * once it has taken 300 ms.
     */
    rebasing,
    /** Counts the times every open proposal was made again and the review did not move: the review is read again after each. */
    rebased,
    relinked,
    fileName,
    recent,
    recentRead,
    reading,
    asked,
    history,
    opened,
    openFile,
    opening,
    cancelOpen,
    openExample,
    newCase,
    newPattern,
    openProposedPattern,
    pattern,
    openRecent,
    openLibrary,
    openShipped,
    clearRecent,
    closeFile,
    chooseFile,
    importGsnMetamodel,
    setTextStyle,
    addChoices,
    moveChallenge,
    challengeChoices,
    challenge,
    recordChallenge,
    defeatChoice,
    setDefeated,
    clearDeclaration,
    tagUntagged,
    acpChoices,
    multiplicityChoices,
    setMultiplicity,
    addAcp,
    add,
    awayChoices,
    addAway,
    addModuleReference,
    removal,
    remove,
    acpRemoval,
    removeAcp,
    lineRemoval,
    removeLine,
    linkAcp,
    moveTargets,
    moveToModule,
    connectTargets,
    connectChildren,
    connectChild,
    connect,
    move,
    moveRefused,
    setUndeveloped,
    setUninstantiated,
    setPublic,
    clearAwayText,
    setSupportedByContract,
    addTermContext,
    repair,
    renumber,
    foldStrategy,
    addChoice,
    removeChoice,
    setText,
    setStatementLanguage,
    furtherDescription,
    setPatternText,
    setLocation,
    setArtifact,
    citableEvidence,
    citeEvidence,
    stopCiting,
    caseInputs,
    setCovers,
    removeResource,
    removeArtifact,
    addTerm,
    setTermText,
    setTermCategories,
    removeTerm,
    declareParameter,
    applyPattern,
    removeParameter,
    addCategory,
    setCategoryName,
    removeCategory,
    addModule,
    addModuleInside,
    addContractModule,
    contractParticipants,
    contractTable,
    renameModule,
    setCaseName,
    setPackageDescription,
    removeModule,
    removePattern,
    glossaryUses,
    undo,
    redo,
    editsPending,
    settledHistory,
    proposal,
    /** Says `state` in the status bar: for a change the caller ran itself. */
    say: setState,
    /** Says news that is no edit in the status bar, an agent's or a second language's (#1482), beside the user's last edit and its Undo (#1075). */
    sayNews: (news: DocumentState) => setState((before) => besideEdit(before, news)),
    /**
     * The review changed outside the page, by an agent (DL8): the problem
     * list, which carries the review's revision, is read again, and with
     * it the review.
     */
    reviewChanged: () => {
      const on = coreRef.current;
      if (!on) return;
      setReviewStale(true);
      readProblems(on, latest.current);
    },
    /** An agent's save wrote the case or its review (SG6): said, and what is saved read again. */
    agentSaved: (said: DocumentState) => {
      const on = coreRef.current;
      if (!on) return;
      const request = latest.current;
      setState((before) => besideEdit(before, said));
      void on.history().then(
        (past) => {
          if (request === latest.current) setHistory(past);
        },
        () => undefined,
      );
    },
    save,
    saveReview,
    saveReviewMarkdown,
    saveFindings,
    saveClaimsEvidence,
    exportSvg,
    exportPage,
    openReview,
    openChanges,
    closeChanges,
    recovery,
    restoreRecovery,
    discardRecovery,
    reportWaiting,
    openWaitingReport,
    discardWaitingReport,
  };
}

/** What a change of the glossary gave: the outcome, the element an add made, and a refusal's code. */
export interface GlossaryAnswer {
  outcome: TextOutcome;
  element: string | null;
  code: string | null;
}

/** A derived answer as the page holds it: the last one, and whether it is being made again (RS10). */
export interface Derived<V> {
  value: V | null;
  /** Asked again and not yet answered: the value is kept, and is not to be acted on. */
  checking: boolean;
}

/**
 * What the core derives from the case, read again whenever the diagram is:
 * at each revision, in the interface language after a change of it, and
 * after a layout. Each read waits in the second lane (core/lanes.ts) and is
 * dropped unsent once a newer one is asked. The answers that come are shown
 * in the order they were asked, an older one only before a newer, and the
 * value is marked as being checked until the last one asked is answered.
 */
function useRead<K extends DerivedName>(core: Laned | null, diagram: DiagramAt | null, method: K, on = true): Derived<NonNullable<DerivedAnswer<K>>> {
  type V = NonNullable<DerivedAnswer<K>>;
  const [value, setValue] = useState<V | null>(null);
  const [checking, setChecking] = useState(false);
  const asked = useRef(0);
  const shown = useRef(0);
  useEffect(() => {
    asked.current += 1;
    const request = asked.current;
    const show = (next: V | null) => {
      if (request === asked.current) setChecking(false);
      if (request < shown.current) return;
      shown.current = request;
      setValue(next);
    };
    if (!core || !diagram) {
      show(null);
      return;
    }
    // Not read while off: the last answer stays, to be read again when on.
    if (!on) {
      setChecking(false);
      return;
    }
    setChecking(true);
    core.derived(method, diagram.revision, () => request === asked.current).then(
      (next) => {
        if (next !== DROPPED) show((next ?? null) as V | null);
        // Dropped for another revision with nothing asked since (the
        // diagram of an edit that could not be read): the value is checked
        // by its revision alone.
        else if (request === asked.current) setChecking(false);
      },
      () => show(null),
    );
  }, [core, diagram, method, on]);
  return { value, checking };
}

/**
 * The SCCG catalogue built in (milestone 3, step 5): asked for once the
 * core is there; the same for every case, with none open too.
 */
export function useGuidelines(core: Core | null) {
  const [guidelines, setGuidelines] = useState<Guidelines | null | 'unavailable'>(null);
  useEffect(() => {
    if (!core) return;
    let current = true;
    // None, or no answer: the panel says the catalogue is unavailable.
    core.guidelines().then(
      (found) => {
        if (current) setGuidelines(found ?? 'unavailable');
      },
      () => {
        if (current) setGuidelines('unavailable');
      },
    );
    return () => {
      current = false;
    };
  }, [core]);
  return guidelines;
}

/**
 * The open case's review (milestone 4, step 1): read again when the
 * document changes, since a finding's state is against the case as it is,
 * when the review does (`reviewRevision`, from the problem list), and once
 * every open proposal is made again after a change (`rebased`, RS6).
 */
export function useReview(
  core: Laned | null,
  diagram: DiagramAt | null,
  reviewRevision: number | null,
  of = 0,
  rebased = 0,
): Derived<Review> & { /** The case's revision the review shown was read at (the browser tests read it). */ at: number | null } {
  // Held with the file it was read for (`of`, the count of files opened):
  // an earlier file's review is none, from the render that shows the new
  // file, so what it holds (the active review request, DL16) is never taken
  // for the new file's while the new one is read.
  const [review, setReview] = useState<{ found: Review | null; of: number; at: number | null }>({ found: null, of, at: null });
  const [checking, setChecking] = useState(false);
  const asked = useRef(0);
  useEffect(() => {
    asked.current += 1;
    const request = asked.current;
    if (!core || !diagram) {
      setReview({ found: null, of, at: null });
      setChecking(false);
      return;
    }
    setChecking(true);
    // In the second lane, dropped unsent once a newer read is asked.
    core.derived('review', diagram.revision, () => request === asked.current).then(
      (found) => {
        if (request !== asked.current) return;
        if (found !== DROPPED) setReview({ found, of, at: diagram.revision });
        setChecking(false);
      },
      () => {
        if (request !== asked.current) return;
        setReview({ found: null, of, at: null });
        setChecking(false);
      },
    );
  }, [core, diagram, reviewRevision, of, rebased]);
  return { value: review.of === of ? review.found : null, checking: review.of === of && checking, at: review.of === of ? review.at : null };
}

/** The case's glossary. */
export function useGlossary(core: Laned | null, diagram: DiagramAt | null): Derived<Glossary> {
  return useRead(core, diagram, 'glossary');
}

/** Where the statements use the glossary's terms (L4). */
export function useTermUses(core: Laned | null, diagram: DiagramAt | null): Derived<TermUses> {
  return useRead(core, diagram, 'termUses');
}

/**
 * The proposal open and what it adds, changes and removes (PP4), read at
 * each revision; null when none is open.
 */
export function useProposing(core: Laned | null, diagram: DiagramAt | null): Derived<Proposing> {
  return useRead(core, diagram, 'proposing');
}

/**
 * The evidence register: each node drawn as a Solution (EV1), its locations
 * in the interface language. Read only while `on`: while the register is
 * shown or a Solution's locations are (RS11). While it is off the core is
 * not asked and the last answer stays, so the tab and Element Properties
 * show it until the read made when it is on again comes.
 */
export function useEvidence(core: Laned | null, diagram: DiagramAt | null, on: boolean): Derived<EvidenceRegister> {
  return useRead(core, diagram, 'evidence', on);
}

/**
 * The CSE register: each pairing of evidence with a claim (CS1). Read only
 * while the user has it on (CS11); while it is off the core is not asked.
 */
export function useCse(core: Laned | null, diagram: DiagramAt | null, on: boolean): Derived<CseRegister> {
  return useRead(core, on ? diagram : null, 'cse');
}

/**
 * The two languages the open case's texts are written in, and the others
 * it holds (LG2, LG4): read again with each diagram, since a text written
 * in a language the file did not hold, or the interface language changed,
 * can change them. Null while nothing is open.
 */
export function useEditLanguages(core: Core | null, diagram: DiagramAt | null): [EditLanguages | null, (next: EditLanguages) => void] {
  const [languages, setLanguages] = useState<EditLanguages | null>(null);
  // What a choice of the second language answered (#1322): the revision,
  // and so the diagram, stay, and the core's answer is taken as it is.
  // A read begun before it is not taken after it.
  const taken = useRef(0);
  const take = useCallback((next: EditLanguages) => {
    taken.current += 1;
    setLanguages((now) => (sameLanguages(now, next) ? now : next));
  }, []);
  useEffect(() => {
    if (!core || !diagram) {
      setLanguages(null);
      return;
    }
    let current = true;
    const asked = taken.current;
    core.editLanguages().then(
      (next) => {
        if (current && asked === taken.current) setLanguages((now) => (sameLanguages(now, next) ? now : next));
      },
      () => {
        if (current) setLanguages(null);
      },
    );
    return () => {
      current = false;
    };
  }, [core, diagram]);
  return [languages, take];
}

/** What `tagUntagged` answers when there was nothing left to tag: not a code, which starts with AF-. */
export const UNTAGGED_UNCHANGED = 'unchanged';

/**
 * How many of the open case's texts have no language (#1195), with the
 * languages its file holds, for Edit ▸ Set language of untagged texts…:
 * counted only when `ask` is called, as the menu bar is used, and once for
 * each revision, never after every edit on its own. Null while nothing is
 * open, or the count for the diagram shown has not been asked or answered.
 */
export function useUntaggedTexts(core: Core | null, diagram: DiagramAt | null): [UntaggedTexts | null, () => void] {
  const [untagged, setUntagged] = useState<UntaggedTexts | null>(null);
  // The revision last asked about, so that one is asked once.
  const asked = useRef<{ core: Core; revision: number } | null>(null);
  const revision = diagram?.revision ?? null;
  const ask = useCallback(() => {
    if (!core || revision === null) return;
    if (asked.current?.core === core && asked.current.revision === revision) return;
    const mine = { core, revision };
    asked.current = mine;
    core.untaggedTexts(null).then(
      (next) => {
        // An answer overtaken by a later revision's is not shown over it.
        if (next && asked.current === mine) setUntagged(next);
      },
      () => {
        // Asked again the next time the menu bar is used.
        if (asked.current === mine) asked.current = null;
      },
    );
  }, [core, revision]);
  return [untagged && revision !== null && untagged.revision === revision ? untagged : null, ask];
}

function sameLanguages(a: EditLanguages | null, b: EditLanguages | null): boolean {
  if (a === null || b === null) return a === b;
  return a.interface === b.interface && a.english === b.english && a.second === b.second && (a.secondFrom ?? null) === (b.secondFrom ?? null) && a.others.join() === b.others.join();
}

/**
 * What Element Properties shows: the core's details of the selected node or
 * relationship, read again when the diagram is (its text follows the
 * language). An answer for a selection that has since changed is dropped.
 */
export function useDetails(core: Core | null, selected: string | null, diagram: DiagramAt | null) {
  const [details, setDetails] = useState<Details | null>(null);
  useEffect(() => {
    if (!core || !selected || !diagram) {
      setDetails(null);
      return;
    }
    let current = true;
    // A node by its id; else one edge, whose relationship the core describes.
    const edge = diagram.diagram.nodes.some((node) => node.id === selected) ? null : findEdge(diagram.diagram, selected);
    const read: Promise<Details | null> = edge
      ? core.relationship(edge.relationship).then((relationship) => relationship && { type: 'relationship', relationship, edge, revision: diagram.revision })
      : core.element(selected).then((element) => element && { type: 'element', element, revision: diagram.revision });
    read.then(
      (next) => {
        if (current) setDetails(next);
      },
      () => {
        if (current) setDetails(null);
      },
    );
    return () => {
      current = false;
    };
  }, [core, selected, diagram]);
  return details;
}

/** The open document as the page uses it: its answers from the core, and its commands. */
export type CaseDocument = ReturnType<typeof useDocument>;
