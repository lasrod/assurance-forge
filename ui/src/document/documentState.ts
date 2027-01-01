// What the page says of the document and of what was last done to it, and the
// types its commands and the features share.
import type { CoversSaid } from '../properties/Covers';
import type { ArtifactField, BallGone, ChangeVerdict, SaveResult, Declaration, HeldLine, Core, DiagramAt, NodeKind, OpenPhase, OpenResult, MoveTargets, ConnectTarget, MultiplicityKind, RemovalCiter, TextField, PatternTopic, Relinked, Unmarked } from '../core/Core';
import { StartError } from '../core/start';
import type { StartCause } from '../core/startCause';
import type { HeldChange } from '../diagram/addMenu';
import type { TextOutcome } from '../properties/textDraft';

/** The frontend's own code: a review call the shell or the core did not answer. */
export const REVIEW_NOT_ANSWERED = 'AF-REVIEW-011';

/**
 * What the status line says, of the document and of what was last done to
 * it. A state an edit gave carries `made`, the revision the edit made, which
 * the status line's Undo takes back while it is the last (UT3).
 */
/**
 * Proposals accepted; `modules`, how the public marks they set changed
 * what modules share (MX16, #753); `saved`, how the save that followed
 * went, with Save when I accept a proposal on (SG9 of the agent save plan);
 * `made`, the revision of the case the accept made.
 */
export interface ProposalAccepted {
  kind: 'proposalAccepted';
  ids: readonly string[];
  modules?: ModuleSharing[];
  /** An element could not be read, so `modules` may leave some out (#1799). */
  sharingUnread?: boolean;
  saved?: SaveResult;
  made?: number;
}

/** Proposals rejected. */
export interface ProposalRejected {
  kind: 'proposalRejected';
  ids: readonly string[];
  /** Those built on the first that were to be rejected with it and were not, with why (#1799). */
  refused?: readonly { id: string; code: string }[];
}

/** Proposals open again (#1655). */
export interface ProposalReopened {
  kind: 'proposalReopened';
  ids: readonly string[];
}

/** What was decided of proposals, after which the next is opened (RT9). */
export type ProposalDecided = ProposalAccepted | ProposalRejected;

/**
 * `made`: the revision of the edit whose Undo the status line offers;
 * `edit`: that edit's own message, when this one is an agent's news said
 * beside it (#1075); `marksTaken`: the marks of passes the edit took away, a
 * challenge open again with its counter goal gone (PK7, #1854).
 */
export type DocumentState = Said & { made?: number; marksTaken?: readonly Unmarked[]; edit?: Said & { made?: number; marksTaken?: readonly Unmarked[] } };

/**
 * A module whose sharing a public mark changed (MX16): narrowed, it shares
 * only its public elements, `cited` names the away elements that are
 * reported for it, and `references` the module references that stand for
 * other goals (V16); or it shares all its elements again.
 */
export interface ModuleSharing {
  module: string;
  narrowed: boolean;
  cited?: string;
  references?: string;
}

/**
 * What setting a node's public mark in one of several modules changed
 * (W107, GSN v3 §1:4.6.5): the modules it is now public in, or no longer,
 * the goal's context that went with it, and the modules' sharing.
 */
export interface Promotion {
  modules: string[];
  context: string[];
  sharing: ModuleSharing[];
  /** The away elements that cite what is not public since, named. */
  unpublished?: string;
}

export type Said =
  | { kind: 'starting' }
  | { kind: 'recentGone' }
  | { kind: 'libraryGone' }
  | { kind: 'failed'; code: string; detail: string; cause: StartCause | null }
  | { kind: 'empty' }
  /** The recent files cleared from the welcome page: said, as the list going is not (#1065). */
  | { kind: 'recentCleared' }
  | { kind: 'recentClearFailed' }
  | { kind: 'unreadable' }
  /** The example's file could not be fetched. */
  | { kind: 'exampleMissing' }
  /** A file fetched after the start did not come, and the site has another build than this page (#1568); `failed` says which. */
  | { kind: 'updatedMeanwhile'; failed: 'exampleNotLoaded' | 'exporterNotLoaded' | 'fontsMissing' | 'fontsFailed' | 'fontsNotLoaded' }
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
  /** An assurance claim point removed: its label, whether its confidence argument went too, and the module references that stand for the goal it kept (V16, #1827). */
  | { kind: 'acpRemoved'; label: string; withArgument: boolean; references?: RemovalCiter[] }
  /**
   * A line removed: the identifiers of its ends, the labels of the ACPs
   * that went with it, the ball on it, which went too (W37, W55), and the
   * module references that stand for a goal its ACP kept (V16, #1827).
   */
  | { kind: 'lineRemoved'; from: string; to: string; acps: string[]; ball: BallGone | null; references?: RemovalCiter[] }
  /** A goal that exists named as an assurance claim point: the ACP's label, and the module references that stand for it since (W36, #1827). */
  | { kind: 'acpLinked'; label: string; references?: RemovalCiter[] }
  | { kind: 'textChanged'; field: TextField }
  /**
   * A statement's text said to be in another language, or removed (#1307):
   * what was done, the languages by tag (null for none), and the language
   * the diagram shows the statement in now, where that changed ('' for no
   * text at all, LG5).
   */
  | { kind: 'statementLanguage'; action: 'move' | 'swap' | 'replace' | 'remove'; from: string | null; to: string | null; shownNow?: string }
  /** A further description added, changed or removed (#1364): the number its label shows, 2 for the second description. */
  | { kind: 'furtherDescription'; action: 'changed' | 'removed'; place: number }
  /** A topic of the pattern's description set in Pattern Properties (W77). */
  | { kind: 'patternTextChanged'; topic: PatternTopic }
  /** The description of the module, contract module or case shown set in Element Properties (W102). */
  | { kind: 'packageDescriptionChanged' }
  /** A solid ball's label set on a node it marked uninstantiated too (PT6): its identifier. */
  | { kind: 'labelMarked'; identifier: string }
  /**
   * A node removed, with `more` elements under it, the labels of the ACPs
   * that went with it, and the modules whose interface went too, which share
   * all their elements again (MX16), and the module references that stand for
   * a goal its ACP kept (V16, #1827).
   */
  | { kind: 'removed'; removed: NodeKind; identifier: string; more: number; acps: string[]; publications: string[]; sharedAgain: string[]; described: string[]; references?: RemovalCiter[] }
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
   * `cited`, the away elements that first mark reports, and `references`,
   * the module references it gives other goals (V16), named. With
   * `promotion`, where its module is held in others (W107), in which.
   */
  | { kind: 'publicSet'; isPublic: boolean; identifier: string; module?: string; cited?: string; references?: string; promotion?: Promotion }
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
  /** A glossary added, or renamed (W110, W111, #1602): its name, the case's text, in its language. */
  | { kind: 'glossaryAdded'; name: string; language: string | null }
  | { kind: 'glossaryRenamed'; name: string; language: string | null }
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
  /** `what`: what was said of the edit taken back, or made again, as it was made; absent where it is not known (#2023). */
  | { kind: 'undone'; what?: DocumentState }
  | { kind: 'redone'; what?: DocumentState }
  /** A kind of problem hidden, or shown again, taken back (`redone`, made again) by Undo (#2023). */
  | { kind: 'problemFilter'; hid: string[]; shown: string[]; redone: boolean }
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
  | { kind: 'restored'; unread?: string[] }
  | { kind: 'findingsRestored' }
  /** A proposal started, closed, accepted or rejected (milestone 4, step 2); `decided`, what was accepted or rejected just before the one shown was opened (RT9), or opened again with it (#1655). */
  | { kind: 'proposalShown'; id: string; decided?: ProposalDecided | ProposalReopened }
  | ProposalReopened
  | { kind: 'proposalClosed'; id: string }
  | ProposalAccepted
  | ProposalRejected
  | { kind: 'proposalRemoved'; id: string }
  | { kind: 'proposalRemade'; id: string }
  /** `notJudged`: how many of the pass's guidelines could not be judged, which its mark does not say found nothing. */
  | { kind: 'markSet'; node: string; pass: string; notJudged: number }
  | { kind: 'markRemoved'; node: string; pass: string }
  | { kind: 'assessmentRemoved'; node: string; guideline: string }
  /** A report a change affects decided on, or its decision taken back with null (#1489). */
  | { kind: 'changeDecided'; name: string | null; verdict: ChangeVerdict | null }
  | { kind: 'suggestionDismissed'; name: string | null }
  | { kind: 'markTaken'; node: string; pass: string }
  | { kind: 'challengeMarkTaken'; node: string }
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
  /** Go back found no field of a text not applied (S11). */
  | { kind: 'unappliedGone' }
  /** Go back did not find it, though the case has the text, or does not say (S11). */
  | { kind: 'unappliedNotShown' }
  /** Agents (MCP) turned on from the review request (R10). */
  | { kind: 'agentsTurnedOn' }
  /** The cap on an agent's findings not taken by the shell's link (#1151). */
  | { kind: 'agentFindingsCapNotSet' }
  /** Agents (MCP) kept or turned off, as the link did not take the user's limit on findings (#1922). */
  | { kind: 'agentsKeptOff' }
  /** Always for this client withdrawn from a client in the Agents dialog, or not (#1280): by the name it is shown by. */
  | { kind: 'agentAlwaysStopped'; client: string; stopped: boolean }
  /** A stale finding said to still apply (RV5). */
  | { kind: 'findingConfirmed'; id: string }
  /** A finding resolved; `left` when an agent's word that it no longer applies was confirmed: how many are left to confirm (#1929); `together`, how many were in that step, where more than it. */
  | { kind: 'findingResolved'; id: string; left?: number; together?: number }
  /** A decision on a finding taken back (#1929); `together`, how many confirmed with it were too. */
  | { kind: 'findingTakenBack'; id: string; together?: number }
  /** Undo of the decision on finding `id` refused, as it has changed since; null for a decision that was not made (#1929). */
  | { kind: 'notTakenBack'; id: string | null }
  /** Undo took back nothing: something was changed since it was pressed, or, `crossed`, a proposal was opened or closed (#1997). */
  | { kind: 'notUndone'; crossed?: true }
  /** Redo made nothing again: a proposal was opened or closed since it was pressed (#1997). */
  | { kind: 'notRedone' }
  /** The new pattern `id` is accepted, and was not opened. */
  | { kind: 'patternNotOpened'; id: string }
  /** The review was saved with the new pattern `id` accepted, and it was then taken back: the file says otherwise (#1997). */
  | { kind: 'savedAsAccepted'; id: string }
  /** The proposals `ids` not accepted, as the finding `changed` is not as it was read (#1929). */
  | { kind: 'notAccepted'; ids: readonly string[]; changed: string }
  /** A finding removed in the Review tab: said, as focus goes on to another row (#1054). */
  | { kind: 'findingRemoved'; id: string }
  /** Why a proposal is proposed, saved (AU8): said, as the heading focus goes to says nothing new (#1054). */
  | { kind: 'proposalWhySaved'; id: string; cleared: boolean }
  /** The review request cancelled in the Review tab (DL16, RP4), with the findings filed for it, kept (RP9). */
  | { kind: 'reviewCancelled'; id: string; findings: number; challenge?: boolean }
  /** Asking, withdrawing or dismissing a review request refused (DL16): why, in words. */
  | { kind: 'reviewRequestRefused'; text: string }
  /** What was answered of a copy or a review kept; `unread`, what could not be read as the file opened, said with it still. */
  | { kind: 'recoveryDiscarded'; unread?: string[] }
  | { kind: 'recoveryNotDiscarded'; unread?: string[] }
  | { kind: 'unreadCopyKept'; unread?: string[] }
  | { kind: 'reportDiscarded'; unread?: string[] }
  | { kind: 'reportNotDiscarded' }
  /** Copies found that cannot be read (R7), each code in the order met: every one said (#1106). */
  | { kind: 'recoverySetAside'; codes: string[] }
  | { kind: 'recoveryNotKept'; code: string }
  /** A copy no longer needed that could not be deleted (#1795): of the file `name`. */
  | { kind: 'recoveryNotRemoved'; name: string }
  /** This session's copy is kept with another's there: beside the file on the desktop, in the browser's storage (#1062, #1747, #1828). */
  | { kind: 'recoveryEarlierSetAside'; inBrowser?: boolean };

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

/** What a change of the glossary gave: the outcome, the element an add made, and a refusal's code. */
export interface GlossaryAnswer {
  outcome: TextOutcome;
  element: string | null;
  code: string | null;
}
