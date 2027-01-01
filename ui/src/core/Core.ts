// The one interface the interface talks to. The browser build serves it with
// the core compiled to WebAssembly (wasmCore.ts); the desktop application
// serves it through Tauri (tauriCore.ts). Its types are generated from the
// Rust contract in crates/af-api.

import type {
  AgentFiled,
  AgentSaved,
  ArtifactField,
  Agents as ShellAgents,
  FindFilters,
  FindConnections,
  FindProblems,
  Found,
  ReviewAsk,
  ReviewScope,
  ChallengeEnding,
  Doubt,
  FindingShown,
  FindingRead,
  RecordResult,
  AcpChoices,
  AcpKind,
  AddChoices,
  DefeatChoice,
  AwayChoices,
  LinkedFile,
  LinkResult,
  ContractParticipants,
  ContractTable,
  DiagramAt,
  EditLanguages,
  SecondLanguage,
  UntaggedTexts,
  EditResult,
  ElementDetails,
  ElementKind,
  FoundRecovery,
  History,
  ImportOpened,
  ImportQuestions,
  KeepResult,
  ModuleTargets,
  MoveTargets,
  MultiplicityChoices,
  MultiplicityKind,
  OpenedFile,
  OpenPhase,
  OpenResult,
  Legend,
  Outline,
  Overview,
  OverviewPicture,
  Package,
  Problems,
  ModuleLine,
  RelationshipDetails,
  Removal,
  AcpRemoval,
  ConnectTargets,
  LineRemoval,
  CseRegister,
  EvidenceRegister,
  CaseInputs,
  CitableEvidence,
  Glossary,
  GlossaryUses,
  Guidelines,
  PacketResult,
  Proposing,
  Rebasing,
  Review,
  ReviewOpened,
  ChangeImpact,
  ChangeVerdict,
  ChangesOpened,
  ReviewResult,
  TermField,
  TermUses,
  SaveResult,
  SvgExport,
  PageExport,
  ExportSplitOffer,
  TextField,
  WhenHeld,
  PatternTopic,
  PatternFormResult,
  InstantiateFormResult,
  PatternSummaryResult,
  PatternPreview,
  PatternUseAsk,
  LibraryPattern,
} from '../../../crates/af-api/bindings/api';

export type * from '../../../crates/af-api/bindings/api';

/** `type.control` and `type.metadata`, resolved: they follow the user's text size. */
export interface TextStyle {
  textSize: number;
  textLineHeight: number;
  identifierSize: number;
  identifierLineHeight: number;
}

/** A file opened lately, as the welcome page lists it. */
export interface RecentFile {
  /** What names it to `Recent.open`. */
  id: string;
  /** Its file name. */
  name: string;
  /** Where it is, when the shell knows: its path in the desktop application, null in the browser. */
  location: string | null;
  /** When it was last opened, in milliseconds since 1970. */
  openedAt: number;
  nodes: number;
  edges: number;
}

/**
 * The files opened lately, kept on this machine only. The desktop application
 * keeps their paths and reads them again; the browser, which cannot read a
 * file again, keeps a copy of each as it was when opened.
 */
export interface Recent {
  /** Most recent first. Empty when there are none, or the shell cannot keep any. */
  list(): Promise<RecentFile[]>;
  /**
   * Opens one, or answers null when it is no longer there: it is then off the
   * list, and what was open stays open. `wanted` is asked once the file is
   * read and before it reaches the core: when it answers false the core is
   * left as it was, and the answer is null.
   */
  open(id: string, wanted: () => boolean): Promise<OpenedFile | null>;
  /** Takes every file off the list. */
  clear(): Promise<void>;
  /**
   * A file the page read itself (a file input, a drop) has opened. The
   * browser keeps it; the desktop application, which was given no path,
   * does not. The page need not wait for it: `list` answers with it.
   */
  remember(name: string, bytes: Uint8Array, result: OpenResult): Promise<void>;
  /** Whether the list holds copies of the files (the browser), which the welcome page says. */
  readonly keepsCopies: boolean;
}

/** A report the browser keeps from a Save, by its id, with when that was. */
export interface KeptReview {
  id: string;
  savedAt: number;
}

/** The browser's reports kept from the case's Save (`Core.handedOver`). */
export interface HandedOver {
  /**
   * Every report kept for the file just opened as `name`, the newest first,
   * by whichever tab (#1821): one kept for another file of that name, other
   * bytes, is neither offered nor removed. Rejects where the browser does
   * not answer, asked twice.
   */
  waiting(name: string): Promise<KeptReview[]>;
  /**
   * The review of the one `id`, in place of the review as Open Review… puts a report
   * (RR6), the case as it is, with changes not saved: no file may hold it,
   * so its usual protections hold, and the next Save hands it over again.
   * That report goes; the others stay kept, offered at the next opening.
   */
  open(id: string, at: number): Promise<ReviewOpened>;
  /** Discards the one `id`. Rejects where it could not be: it is kept, and offered at the next opening. */
  discard(id: string): Promise<void>;
  /**
   * Whether File ▸ Save can keep the review here: not for a new case, nor
   * while the browser keeps nothing (its report handed over is then only
   * downloaded, and Save Review saves the review).
   */
  keeps(): Promise<boolean>;
}

/**
 * Copies of the changes not saved, against a crash (plan decisions R1 to R8).
 * The core makes and reads each copy; the shell keeps it: the desktop
 * application in the working folder beside the file, the browser in this
 * browser's IndexedDB. A copy goes when its changes are saved, undone or
 * given up (Close, opening another file, closing the window); only an end
 * without a close leaves it.
 */
export interface Recovery {
  /**
   * The copy kept for the file just opened as `name`: one to offer, until it
   * is restored or discarded, or one that cannot be read and was set aside,
   * said once, which `discard` deletes until `next` is asked (#1783). Null
   * when there is none. While one is offered, no copy is written over it,
   * and closing the file leaves it.
   */
  found(name: string): Promise<FoundRecovery | null>;
  /** Restores the copy found, as one command Edit ▸ Undo takes back. */
  restore(): Promise<EditResult>;
  /** Discards the copy found: the only way one is deleted. */
  discard(): Promise<void>;
  /**
   * The next copy an earlier session left for the file and this shell set
   * aside (#1062, #1088; in the browser, one it could not read when the
   * file was opened, #1747), newest first, to
   * offer as the copy found once the one before it is answered; the same
   * one again while it is undecided (a page loaded again). Null while the
   * file's own copy is undecided, once one is restored (the others wait for
   * the next open), when none is left, or once the case is saved to another
   * file.
   */
  next?(): Promise<FoundRecovery | null>;
  /**
   * Keeps a copy of the document at `revision`, the file `name`, while it
   * has changes that are not saved, and removes it when it has none.
   * `skipped` when the document is no longer at `revision`, or a copy found
   * is still to be decided.
   */
  keep(name: string, revision: number): Promise<KeepResult>;
}

/**
 * A file of the user's pattern library (TP9) as it is listed: its name, and
 * a stamp that changes when its content does. Its text is asked for only
 * when it has not been read at that stamp (`PatternLibrary.text`).
 */
export interface LibraryFile {
  /** What names it to `PatternLibrary.text` and `PatternLibrary.open`. */
  id: string;
  /** Its file name. */
  name: string;
  stamp: string;
}

/**
 * Where patterns of the user's library come from (TP9): a folder the
 * desktop application keeps, or the files picked in this browser, kept as
 * copies. The patterns shipped with the application are the interface's.
 */
export interface LibrarySource {
  /** What names it to `PatternLibrary.remove`: a folder's path, or `picked`. */
  id: string;
  kind: 'folder' | 'picked';
  /** A folder's path; null for the files picked. */
  location: string | null;
  /** Whether it could be read: a folder gone stays with nothing in it. */
  found: boolean;
  /** Its files, any of which may be no pattern: the core says which. */
  files: LibraryFile[];
}

/**
 * The user's pattern library (pattern templates plan, TP9), kept on this
 * machine only: the folders the desktop application reads, or copies of the
 * files picked in this browser, in an IndexedDB store of their own that only
 * the user empties.
 */
export interface PatternLibrary {
  /** Its sources, in the order they were added, each file with its stamp: no file's content is read. */
  list(): Promise<LibrarySource[]>;
  /**
   * The text of the file `id`: null when it is gone or cannot be read, and
   * empty, which is no pattern, when it is not UTF-8 or too large.
   */
  text(id: string): Promise<string | null>;
  /** The desktop's folder dialog: the folder chosen kept, or null when cancelled. Null in the browser. */
  readonly addFolder: (() => Promise<string | null>) | null;
  /** The browser's: files the page read, each a pattern, kept as copies. Null in the desktop. */
  readonly addFiles: ((files: { name: string; bytes: Uint8Array }[]) => Promise<void>) | null;
  /** Takes a folder (desktop) or a copy (browser) off the library: no file on disk changes. */
  remove(id: string): Promise<void>;
  /**
   * Opens a file of the library as a recent file opens, or answers null
   * when it is no longer there or `wanted` answers false once it is read.
   */
  open(id: string, wanted: () => boolean): Promise<OpenedFile | null>;
}

/** A pattern file chosen for Use pattern… (W80): its name and its text. */
export interface PickedPattern {
  name: string;
  text: string;
}

/** A line of a relationship: the nodes it runs from and to. */
export interface LineEnds {
  from: string;
  to: string;
}

/** The user's answer to an agent's question (DL6, DL7). */
export type AgentAnswer = 'once' | 'whileOpen' | 'always' | 'notNow';

/**
 * The web page's pairing with af-mcp (milestone 5, step 3, WL5): the code it
 * shows, and how far it got: dialing af-mcp, unanswered after about a
 * minute of it (#1465; it dials on), answered by one whose messages this
 * page does not know (`differs`), connected, refused with a code
 * (AF-MCP-020 to AF-MCP-022), or blocked by the browser's local network
 * access (WL10).
 */
export interface AgentsPairing {
  code: string;
  state: 'dialing' | 'unanswered' | 'differs' | 'connected' | 'refused' | 'blocked';
  refused: string | null;
}

export type { ShellAgents };

/**
 * af-mcp as the desktop has it (milestone 5, step 4): beside the
 * application, on its system, and whether it is there. The browser has none.
 */
export interface AgentServer {
  path: string;
  os: 'windows' | 'macos' | 'linux' | string;
  found: boolean;
  /** The Claude Desktop bundle the desktop package carries, if it carries one (DI11). */
  bundle?: string | null;
  /** The Claude Code plugin's marketplace folder the desktop package carries, if it carries one (DI11). */
  plugin?: string | null;
  /** The application runs from a place that does not last, whose path is not one to copy (DI10). */
  temporary?: 'appImage' | 'translocated' | null;
}

/**
 * What the desktop's shell opens for agents, named and never a path (DI11): a file the package carries, or the link
 * that installs af-mcp in VS Code or Cursor, which the shell builds from its own af-mcp's path (#1321).
 */
export type AgentFile = 'bundle' | 'plugin' | 'vscode' | 'cursor';

/** An AI tool on this computer that the desktop connects itself (#1619, DI16): af-connect's `Tool`. */
export type AgentToolName = 'claudeDesktop' | 'claudeCode' | 'codex';

/** How a tool is set up, and what connecting it would do: af-connect's `Found`, by its codes. */
export type AgentTool = {
  tool: AgentToolName;
  /** Its settings file, where the tool was found. */
  settings: string | null;
  /** What a change leaves beside the settings: a copy of the file, or for Claude Code the entry that goes; null where none is made. */
  copy: string | null;
  /** The command it would start once connected, with the arguments an af-mcp was given before. */
  runs: string;
  /** A word for the settings file and the entry in it, or that it has none: another once either changes or connecting would do another thing with it; null where no settings were read. */
  entry: string | null;
  /** What else the entry holds than what is shown of it, by name alone (`env`): it goes with the entry. Of one with an address that is all but the host. */
  more: readonly string[];
} & (
  | { state: 'absent' | 'notConnected' | 'unreadable' | 'noProgram' }
  | { state: 'connected'; args: string[] }
  | { state: 'other'; command: string }
  | { state: 'package'; version: string | null; older: boolean; also: string | null }
);

/** What a change of an AI tool came to: the copy it left, which is another than the one foreseen where that name was taken by then. */
export interface AgentToolDone {
  copy: string | null;
}

/** What a change of an AI tool is refused with: its code, and the copy it left of what was there, or could not delete, or the part of one it could not delete. */
export interface AgentToolRefusal {
  code: string;
  copy: string | null;
}

/** The desktop's shell connects the AI tools; each change refused with an AgentToolRefusal. */
export interface AgentTools {
  look(): Promise<AgentTool[]>;
  /** `seen` is the tool's `entry` as the user was shown it: refused where it is another by now. */
  connect(tool: AgentToolName, seen: string | null): Promise<AgentToolDone>;
  disconnect(tool: AgentToolName, seen: string | null): Promise<AgentToolDone>;
}

/** The agents as a shell has them, with the web page's pairing; the desktop has none. */
export type Agents = ShellAgents & { pairing?: AgentsPairing | null };

/**
 * Agents over MCP (milestone 5, steps 2 and 3): the setting, the questions
 * the user answers, the clients that have called. The desktop's link
 * (tauriCore.ts) and the browser's (webAgents.ts).
 */
export interface AgentsLink {
  /** The browser's link, which reaches af-mcp by the pairing code and cannot know where it is; the desktop's is not. */
  readonly web: boolean;
  /** The agents as they are now. */
  state(): Promise<Agents>;
  /** af-mcp beside the desktop application, for the setup of each client; null in the browser. */
  server(): Promise<AgentServer | null>;
  /** Opens the bundle with its program, the plugin's folder in the file manager, or a client's install link: the desktop's only (DI11, #1321). */
  openFile?(which: AgentFile): Promise<void>;
  /** Connects the AI tools on this computer: the desktop's only (#1619). */
  tools?: AgentTools;
  /** The user copied the pairing code to give to their agent: the wait for af-mcp starts again (#1465). The browser's only. */
  codeCopied?(): void;
  /** Agents (MCP) on or off, with the clients always allowed to file, as the page keeps them (DL5, DL7). */
  set(on: boolean, always: string[]): Promise<Agents>;
  /** The user's answer to the question `id`, with `library` whether they included their pattern library in a question to read (TP15, #900). */
  answer(id: string, answer: AgentAnswer, library: boolean): Promise<Agents>;
  /** The user stops sharing their pattern library with `client`, by its MCP name; reading the case stays (TP15, #900). */
  withdrawLibrary(client: string): Promise<Agents>;
  /** The user withdraws Always for this client from `client`, by its MCP name, on or off: it is asked at its next filing (#1280). */
  withdrawAlways(client: string): Promise<Agents>;
  /** How many findings an agent files on the case before the user is asked whether it may file more (ASVS V2.4.1, #1151), as the page keeps it per user beside the setting: held by the shell's link, within 1 to 500. A question waiting below a raised cap is answered by it: the agents as they are then. */
  setFindingsCap(cap: number): Promise<Agents>;
  /** Calls `changed` when the agents change, `filed` when one files in the review (DL8, DL10), and `saved` when one's `save` wrote the case or its review (SG6 of the agent save plan; the desktop's only). */
  listen(changed: () => void, filed: (what: AgentFiled) => void, saved?: (what: AgentSaved) => void): Promise<() => void>;
  /** The user's active review request and the node selected now, for an agent's `review_request` (DL16); in the browser, the case's name as the page shows it, which answers name it by (the desktop knows its own). */
  tell(asked: ReviewAsk | null, selected: string | null, caseName?: string | null): Promise<void>;
  /** The patterns of the library the Patterns tab lists, with their texts, for an agent's `patterns` and `pattern` (TP15, #900): by where each comes from and its file's name, never a path. Each replaces what was told before. */
  tellPatterns(patterns: LibraryPattern[]): Promise<void>;
}

/**
 * AF-OPEN-004: the user cancelled an open (RS8 of
 * docs/roadmap/responsiveness.md). The desktop's core answers it; in the
 * browser the worker is stopped and the page answers it. Nothing is open
 * after it.
 */
export const OPEN_CANCELLED = 'AF-OPEN-004';

/** How many phases an open has (`OpenPhase`, RS9). */
export const OPEN_PHASES = 3;

/** An open's phase as the core tells it, as it starts (RS9). */
export interface OpenPhaseHeard {
  phase: OpenPhase;
  /** The file's name, where the shell knows it and the page may not: a file chosen in the desktop's open dialog. */
  name: string | null;
}

/**
 * An accept followed by File ▸ Save (SG9 of the agent save plan): what the
 * accept made, and how the save went; `save` is null when the accept was
 * not applied, and nothing was saved. A save refused leaves the accept made.
 */
export interface AcceptedSaved {
  edit: EditResult;
  save: SaveResult | null;
}

export interface Core {
  /** Reads a SACM 2.3 XMI file. A refused file leaves nothing open. Its diagram is laid out as its last phase. */
  open(bytes: Uint8Array, name?: string): Promise<OpenResult>;
  /**
   * Hears each phase of every open as it starts, the core's phases of
   * reading the file, checking the case and laying out the diagram (RS9):
   * a file read by the page, one the shell read (the desktop's open
   * dialog, a recent file), each heard while it is on its way. Answers
   * what stops hearing them.
   */
  onOpenPhase(heard: (phase: OpenPhaseHeard) => void): () => void;
  /**
   * Cancels the open on its way, if one is (RS8): it answers refused with
   * {@link OPEN_CANCELLED} and leaves nothing open; the case open before
   * was given up when it began. The desktop's core answers so at the
   * open's next phase; the browser stops the core's worker and starts
   * another, and answers so at once. Nothing is done when no open is on
   * its way.
   */
  cancelOpen(): Promise<void>;
  /**
   * Opens a new case (W51): an assurance case package named `caseName`
   * holding an argument package named `packageName`, with one top-level
   * Goal, G1, that says nothing yet. It has no file: it is `name` until it
   * is saved, and Save asks where. It opens saved, as a file does.
   */
  newCase(name: string, caseName: string, packageName: string): Promise<OpenResult>;
  /**
   * Opens a new pattern (W64; pattern templates plan, TP2, TP3): a new case
   * as `newCase` makes it, its root package named `patternName` and
   * abstract, with `identifier` and `version` as its tagged values. It has
   * no file, as a new case has none, and opens in the pattern editor.
   */
  newPattern(name: string, patternName: string, packageName: string, identifier: string, version: string): Promise<OpenResult>;
  /**
   * Whether the window hands Ctrl+N (⌘N) to the page, so File ▸ New Case
   * has it: the desktop's does; a browser keeps it for a window of its own.
   */
  readonly newCaseShortcut: boolean;
  /** Closes what is open: after it nothing is. */
  close(): Promise<void>;
  /** The diagram of what is open, or null. */
  diagram(): Promise<DiagramAt | null>;
  /** What the details panel shows for the node with this SACM id. */
  element(id: string): Promise<ElementDetails | null>;
  /** What the details panel shows for the relationship with this SACM id, when the diagram draws it. */
  relationship(id: string): Promise<RelationshipDetails | null>;
  /** What the details panel shows for the line `id` of the architecture view shown (#1684); null for any other. */
  moduleLine(id: string): Promise<ModuleLine | null>;
  /** The argument as a tree, the one the diagram is laid out from; null when nothing is open. */
  outline(): Promise<Outline | null>;
  /** The Assurance Overview's figures (#1488); null when nothing is open. */
  overview(): Promise<Overview | null>;
  /** The overview's pictures of `ids`, each a module, or a node and what is under it, with the identifiers alone; null before the fonts are handed in. */
  overviewPictures(ids: string[]): Promise<OverviewPicture[] | null>;
  /** The legend of GSN's symbols, each a small diagram, and those the diagram shown draws (#1320); null before the fonts are handed in. */
  legend(): Promise<Legend | null>;
  /** The open file's packages, depth first; empty when nothing is open. */
  packages(): Promise<Package[]>;
  /** What the export dialog offers to split the diagram shown at, for the case's file `file` (X2); null when nothing is open. */
  exportSplitOffer(file: string): Promise<ExportSplitOffer | null>;
  /** The evidence register: each node drawn as a Solution, with its locations; null when nothing is open. */
  evidence(): Promise<EvidenceRegister | null>;
  /**
   * Sets the location of the evidence `evidence`, in `language`, one of
   * `editLanguages` (W45, W46; LG1): in the Resource `resource` it cites, or
   * with none in a new one, in an artifact package named `newPackageName`
   * when the file has none. An empty text clears the value in `language`.
   * Without a language, in the interface language, unchecked.
   */
  setEvidenceLocation(evidence: string, resource: string | null, newPackageName: string, text: string, language?: string): Promise<EditResult>;
  /**
   * Sets `field`, the name, the version or the date, of the Artifact
   * `artifact` the evidence `evidence` cites, or with none of the only one,
   * or of a new one, which holds that alone, in an artifact package named
   * `newPackageName` when the file has none (W53). An empty text clears it
   * and never removes the Artifact; a date is held as typed. A name is
   * written in `language`, checked as a node's name is (LG6); without it,
   * it keeps its own.
   */
  setEvidenceArtifact(evidence: string, artifact: string | null, newPackageName: string, field: ArtifactField, text: string, language?: string): Promise<EditResult>;
  /**
   * Removes the Resource `resource`, which nothing cites, with what it holds
   * (W52), as asked at `revision`: the repair of its AF-REG-003 problem.
   */
  removeResource(resource: string, revision: number): Promise<EditResult>;
  /**
   * Removes the Artifact `artifact`, which nothing cites, with what it holds
   * (W103, #1380), as asked at `revision`: the repair of its AF-REG-005 problem.
   */
  removeArtifact(artifact: string, revision: number): Promise<EditResult>;
  /**
   * What a piece of evidence may cite (W101, #1380): every Artifact and
   * Resource of the open file, with the evidence citing each; null when
   * nothing is open.
   */
  citableEvidence(): Promise<CitableEvidence | null>;
  /**
   * The evidence `evidence` cites the Artifact or Resource `element` the
   * file holds already, after what it cites already (W101): nothing about
   * the element changes.
   */
  citeEvidence(evidence: string, element: string): Promise<EditResult>;
  /**
   * The evidence `evidence` stops citing the Artifact or Resource
   * `element` (W104, #1380): only the citation goes, never the element.
   */
  stopCiting(evidence: string, element: string): Promise<EditResult>;
  /** The inputs the open file has, which a report may be said to cover without naming one anew (V37, #1489); null when nothing is open. */
  caseInputs(): Promise<CaseInputs | null>;
  /**
   * The report `artifact` covers the input `key` at `version`, in place of any
   * other version of it, or with null stops covering it (W106, #1489), for
   * this report alone. `name`, in `language`, is for a key the file has no
   * input for, and null for one it has.
   */
  setCovers(artifact: string, key: string, name: string | null, language: string | null, version: string | null): Promise<EditResult>;
  /** The CSE register: each pairing of a piece of evidence with a claim it supports or challenges; null when nothing is open. */
  cse(): Promise<CseRegister | null>;
  /** The case's glossary: every terminology package and its terms; null when nothing is open. */
  glossary(): Promise<Glossary | null>;
  /** The SCCG catalogue built in (milestone 3, step 5): the same for every case, with none open too. */
  guidelines(): Promise<Guidelines | null>;
  /**
   * The open case's review (milestone 4, step 1): its findings, each with its
   * state against the case as it is; null when nothing is open. Not part of
   * the file: it has a revision of its own (FI6).
   */
  review(): Promise<Review | null>;
  /**
   * Makes the next open proposal that waits again on the case as it is,
   * one a call (RS6 of docs/roadmap/responsiveness.md): after a change of
   * the case the page asks for each in the second lane, until none waits
   * (`History.rebasing`). How many still wait; null when nothing is open.
   */
  rebaseNext(): Promise<Rebasing | null>;
  /**
   * Makes the open proposal `id` again on the case as it is, if it waits,
   * with those built on the same, before the others that wait (RS6): what
   * the Review tab asks for the one it opens next (RT9). Answers as
   * {@link rebaseNext}, which is still asked for the rest.
   */
  settleProposal(id: string): Promise<Rebasing | null>;
  /**
   * Files a finding on the node `node`, citing `guidelines` of its profile
   * (FI3); `at` is the time, milliseconds since 1970 (the core has no clock).
   */
  fileFinding(node: string, guidelines: string[], problem: string, repair: string | null, reviewer: string | null, at: number): Promise<ReviewResult>;
  /** Changes what the finding `id` says (FI3), which said `shown` as the edit began: AF-REVIEW-076 when it says something else now (#1800). */
  editFinding(id: string, shown: FindingShown, guidelines: string[], problem: string, repair: string | null, at: number): Promise<ReviewResult>;
  /**
   * Resolves the finding `id`, by `by`, `note` saying how: AF-REVIEW-080 without one. `shown` is what
   * it said to them, and how it was resolved: AF-REVIEW-076 when that is
   * another now (#1800), for a challenge ended too.
   */
  resolveFinding(id: string, shown: FindingShown, by: string | null, note: string | null, at: number): Promise<ReviewResult>;
  /** Opens the finding `id` again. */
  reopenFinding(id: string): Promise<ReviewResult>;
  /** The finding `id`, which said `shown`, still applies to its node as it is now (FI4): AF-REVIEW-076 when it, or an agent's word on it, is another now. */
  confirmFinding(id: string, shown: FindingShown): Promise<ReviewResult>;
  /**
   * The finding `id`, which said `shown`, no longer applies, as the agent's
   * word shown says (#1929): AF-REVIEW-079 for one that needs
   * work, AF-REVIEW-076 when it or the word is another now.
   */
  confirmNoLonger(id: string, shown: FindingShown, by: string | null, at: number): Promise<ReviewResult>;
  /**
   * The findings `each` no longer apply, as the agent's words shown say, all confirmed in one step and recorded so
   * (#1929): all or none, refused as `confirmNoLonger` refuses the first it would.
   */
  confirmTogether(each: FindingRead[], by: string | null, at: number): Promise<ReviewResult>;
  /** Takes back the last decision on the finding `id` (#1929), the history's `takesBack`: it is as it was before, an agent's word on it too, and those confirmed together with it. */
  takeBackFinding(id: string): Promise<ReviewResult>;
  /** Removes the finding `id`, one filed by mistake. */
  removeFinding(id: string): Promise<ReviewResult>;
  /**
   * The review packet of the node `node` (milestone 4, step 3, PK1): what
   * SCCG says a reviewer of it is given, with the user's `intent`, as shown
   * and as JSON.
   */
  packet(node: string, intent: string | null): Promise<PacketResult>;
  /** Marks the pass `pass` of `node` (null for a profile without passes) as having found nothing (PK7). */
  markNothingFound(node: string, pass: string | null, by: string | null, at: number): Promise<ReviewResult>;
  /** Removes that mark. */
  removeMark(node: string, pass: string | null): Promise<ReviewResult>;
  /** Removes the assessment of the guideline `guideline` of `node` (D3 of the SCCG 0.12 plan): it is then not assessed. */
  removeAssessment(node: string, guideline: string): Promise<ReviewResult>;
  /** Asks the user's own agent to review `nodes` (DL16): a review request, replacing the one active; its id is the result's `finding`. */
  askReview(scope: ReviewScope, nodes: string[], by: string | null, at: number): Promise<ReviewResult>;
  /**
   * Asks the user's own agent to challenge `nodes` (CR3 of the challenge
   * round), as `askReview` asks for a review: one request is active at a
   * time, of either kind.
   */
  askChallenge(scope: ReviewScope, nodes: string[], by: string | null, at: number): Promise<ReviewResult>;
  /** Files a challenge on `node`: a finding with its kind of doubt (CR4). */
  fileChallenge(node: string, guidelines: string[], problem: string, repair: string | null, doubt: Doubt, reviewer: string | null, at: number): Promise<ReviewResult>;
  /** Resolves the challenge `id` as fixed or refuted, a refutation with its note (CR7). */
  resolveChallenge(id: string, shown: FindingShown, ending: ChallengeEnding, by: string | null, note: string | null, at: number): Promise<ReviewResult>;
  /**
   * Records the challenge `id` in the case (CR7): a counter goal on its
   * node, its statement the finding's problem, as one undo step, from the
   * case of `revision`; the finding names it.
   */
  recordChallenge(id: string, shown: FindingShown, by: string | null, note: string | null, at: number, revision: number): Promise<RecordResult>;
  /**
   * Refutes the challenge `id` with `note`, its reason, and records it in
   * the case (CR8): its counter goal, a second counter goal stating the
   * note that challenges the first one's line, and that line marked
   * defeated, as one undo step, from the case of `revision`; the finding is
   * refuted, naming both.
   */
  recordRefutation(id: string, shown: FindingShown, by: string | null, note: string | null, at: number, revision: number): Promise<RecordResult>;
  /** Withdraws the active review request `id` (DL16). */
  withdrawReviewRequest(id: string, at: number): Promise<ReviewResult>;
  /** Dismisses the active review request `id`, every node checked (DL16). */
  dismissReviewRequest(id: string, at: number): Promise<ReviewResult>;
  /**
   * Starts a proposal (milestone 4, step 2), answering the finding `answers`
   * if given, and shows it: every view is then of the case as it leaves it,
   * and every edit goes into it (PP3).
   */
  startProposal(answers: string | null, by: string | null, at: number): Promise<EditResult>;
  /** Opens the proposal `id` and shows it; a stale or decided one is refused. */
  openProposal(id: string): Promise<EditResult>;
  /** Closes the proposal open and shows the case again, keeping it (PP8). */
  closeProposal(at: number): Promise<EditResult>;
  /**
   * Accepts the proposal `id` as one undo step (PP5), closing it first if it
   * is open; with `resolve`, those of the findings it answers that are in
   * `findings`, each as it was shown, are resolved with that note, and any
   * other stays open. AF-REVIEW-076, and nothing accepted, where one of them
   * has changed since.
   */
  acceptProposal(id: string, resolve: string | null, findings: FindingRead[], by: string | null, at: number): Promise<EditResult>;
  /** Accepts the chain `ids` as one undo step (AU4), each answered finding in `findings` resolved with its note in `resolve`, in order, as `acceptProposal` does. */
  acceptChain(ids: string[], resolve: (string | null)[], findings: FindingRead[], by: string | null, at: number): Promise<EditResult>;
  /**
   * Save when I accept a proposal (SG9 of the agent save plan): the accept
   * of `acceptProposal`, then File ▸ Save of the case and its review with
   * no dialog, in one call to the shell, so nothing is taken between them.
   * The desktop's alone: null or absent in the browser, which does not
   * offer the setting until it has a save that writes a file in place
   * (question 6).
   */
  readonly acceptProposalSaving?: ((id: string, resolve: string | null, findings: FindingRead[], by: string | null, at: number) => Promise<AcceptedSaved>) | null;
  /** The accept of `acceptChain`, then File ▸ Save, as `acceptProposalSaving`. */
  readonly acceptChainSaving?: ((ids: string[], resolve: (string | null)[], findings: FindingRead[], by: string | null, at: number) => Promise<AcceptedSaved>) | null;
  /**
   * Accepts the new pattern proposed as `id` (TP18 b; pattern templates
   * plan, T8): recorded accepted, the case unchanged; its findings are
   * resolved as `acceptProposal` resolves them. `openProposedPattern` then
   * opens it.
   */
  acceptPatternProposal(id: string, resolve: string | null, findings: FindingRead[], by: string | null, at: number): Promise<ReviewResult>;
  /**
   * Opens the new pattern the accepted proposal `id` holds in place of the
   * case (TP18 b; T8), with no file, named `name`, its changes not saved
   * until the user saves it where they choose.
   */
  openProposedPattern(name: string, id: string): Promise<OpenResult>;
  /** Rejects the proposal `id`, which is not open, with an optional note (PP6). */
  rejectProposal(id: string, by: string | null, note: string | null, at: number): Promise<ReviewResult>;
  /** Sets why the proposal `id` is proposed (AU8), a person's while it waits; null or empty clears it. */
  setProposalWhy(id: string, why: string | null): Promise<ReviewResult>;
  /** Opens the rejected proposal `id` again, or an accepted one whose accept was undone, with those accepted in the same step (#1655). */
  reopenProposal(id: string): Promise<ReviewResult>;
  /** Makes the stale proposal `id` again on the case as it is (PP7). */
  remakeProposal(id: string, at: number): Promise<ReviewResult>;
  /** Removes the proposal `id`, open or rejected; the open one is closed first. */
  removeProposal(id: string, at: number): Promise<EditResult>;
  /** The proposal open and what it adds, changes and removes (PP4); null when none is. */
  proposing(): Promise<Proposing | null>;
  /** Where the diagram's statements use the glossary's terms, in UTF-16 offsets; null when nothing is open. */
  termUses(): Promise<TermUses | null>;
  /** What refers to a term or a category, which is not removed while anything does; null when nothing is open. */
  glossaryUses(id: string): Promise<GlossaryUses | null>;
  /**
   * Adds a term written `text`, defined as `definition` (none when empty)
   * in `language`, one of the two, as one undo step, to the
   * terminology package `package`, or to the file's one; with none, to a new
   * one named `newPackageName`. Refused with AF-TERM-008 when the file has
   * several and none is named.
   */
  addTerm(packageId: string | null, newPackageName: string, text: string, definition: string, language: string, categories: string[]): Promise<EditResult>;
  /**
   * Sets the name, text, definition or source of a term: a definition in
   * `language`, one of `editLanguages` (LG1), a name taking it (LG6).
   * Without a language, in the interface language, unchecked.
   */
  setTermText(id: string, field: TermField, text: string, language?: string): Promise<EditResult>;
  /** Sets the categories of a term, in the order given. */
  setTermCategories(id: string, categories: string[]): Promise<EditResult>;
  /** Removes a term: refused (AF-TERM-009) while anything refers to it. */
  removeTerm(id: string): Promise<EditResult>;
  /**
   * Adds a glossary, an empty terminology package, named `name` in
   * `language`, one of the two, or English without one (W110, #1602).
   * Refused with AF-TERM-013 for a name another glossary has.
   */
  addGlossary(name: string, language?: string): Promise<EditResult>;
  /** Renames a glossary, the name taking `language` (LG6); without one, keeping its own (W111). */
  setGlossaryName(id: string, name: string, language?: string): Promise<EditResult>;
  /** Adds a category named `name` in `language`, one of the two (LG6), or English without one, placed as a term is. */
  addCategory(packageId: string | null, newPackageName: string, name: string, language?: string): Promise<EditResult>;
  /** Renames a category, the name taking `language` (LG6); without one, keeping its own. */
  setCategoryName(id: string, name: string, language?: string): Promise<EditResult>;
  /** Removes a category: refused (AF-TERM-009) while anything refers to it. */
  removeCategory(id: string): Promise<EditResult>;
  /**
   * Adds an empty argument package named `name` beside the argument package
   * `beside`, or where W57 puts one for null; `element` is the package.
   */
  addModule(beside: string | null, name: string): Promise<EditResult>;
  /**
   * Adds an empty argument package named `name` inside the argument package
   * `inside`, which then holds modules (W57, MX21 a); refused (AF-EDIT-087)
   * inside one that holds an argument. `element` is the package.
   */
  addModuleInside(inside: string, name: string): Promise<EditResult>;
  /** The modules a new contract module may relate (W71), each with why it cannot when it has no interface or several; null when nothing is open. */
  contractParticipants(): Promise<ContractParticipants | null>;
  /** The contract table of the contract module `id` (GSN v3 Table 2:9-1; CA14), derived from the case; null when nothing is open or `id` is no contract module. */
  contractTable(id: string): Promise<ContractTable | null>;
  /**
   * Makes a contract module named `name` relating the argument packages
   * `participants`, two or more, through their interfaces (W71); `element`
   * is the contract module.
   */
  addContractModule(name: string, participants: string[]): Promise<EditResult>;
  /** Renames the argument package or contract module `id` (W58, W73). */
  renameModule(id: string, name: string): Promise<EditResult>;
  /**
   * Sets the case's own name, that of its package `id` at the top of the
   * file (W93), as the Case Explorer of `revision` offered it, in `language`
   * as `setCategoryName` (LG6).
   */
  setCaseName(id: string, name: string, language: string | undefined, revision: number): Promise<EditResult>;
  /**
   * Sets the description of the module, contract module or case `id` to
   * `text` in `language`, one of `editLanguages`, as a statement is written
   * (W102, #1358): one edit, one undo step. An empty text removes that
   * language's, and the description with its last. AF-EDIT-139 for any
   * other package.
   */
  setPackageDescription(id: string, text: string, language: string): Promise<EditResult>;
  /**
   * Removes the argument package `id`, which holds nothing and which nothing
   * refers to or into (W59), as the Case Explorer of `revision` offered it.
   */
  removeModule(id: string, revision: number): Promise<EditResult>;
  /**
   * Removes the pattern package `id`, the copy of a pattern a use made, whole
   * (W82), as the Case Explorer of `revision` offered it: refused while an
   * instance names it (AF-EDIT-106).
   */
  removePattern(id: string, revision: number): Promise<EditResult>;
  /** The problem list at the revision: errors, then warnings, then information; null when nothing is open. */
  problems(): Promise<Problems | null>;
  /**
   * What a search of the case for `typed` finds, whichever module the
   * diagram is of (#1918): at most `limit` results a group, each group with
   * its full count, among what `filters` allow. The results are counted under
   * the element `near` too, the one selected. Null when nothing is open.
   */
  find(typed: string, limit: number, filters: FindFilters, near: string | null): Promise<Found | null>;
  /** What the element `id` is connected to, one step away: nothing of what is there no more, and null when nothing is open. */
  connections(id: string): Promise<FindConnections[] | null>;
  /** Gives the core the problem list in words, for {@link find} to look through while the case is at its revision. */
  findInProblems(problems: FindProblems): Promise<void>;
  /**
   * The add menu for the node with this SACM id, or for the empty canvas
   * when null: the six kinds, each with the code of why it cannot be added
   * there. Null when nothing is open.
   */
  addChoices(parent: string | null): Promise<AddChoices | null>;
  /**
   * Adds an element of `kind` under the node `parent`, or at the top level
   * when null, from the add menu of `revision`: refused (AF-EDIT-009) when
   * the document has changed since.
   */
  add(parent: string | null, kind: ElementKind, revision: number): Promise<EditResult>;
  /**
   * The files the open case cites by `href` (modular-files plan SF2), each
   * with whether it has been read in this opening. The desktop gives each
   * the path it names from the case's folder; the browser knows none.
   * Empty when nothing is open.
   */
  linkedFiles(): Promise<LinkedFile[]>;
  /**
   * Hands the core the bytes of a file the user picked or dropped as the
   * one the case cites as `document`; read strictly and held read-only.
   */
  linkFile(document: string, bytes: Uint8Array): Promise<LinkResult>;
  /** Records that the page has no bytes for the file the case cites as `document`, by `code` (AF-LINKED-003). */
  linkFailed(document: string, code: string): Promise<boolean>;
  /**
   * The desktop's: reads the file the case cites as `document` from the
   * case's folder, once the user chose to (SF2). Null in the browser, which
   * reads only a file the user picks.
   */
  readonly readLinkedFile: ((document: string) => Promise<LinkResult>) | null;
  /**
   * The away goal, assumption and justification the add menu offers under
   * the node `parent`, each with the code of why it cannot be added, and
   * the elements of other modules each may cite (W60, W61). Null when
   * nothing is open.
   */
  awayChoices(parent: string): Promise<AwayChoices | null>;
  /**
   * Adds an away element of `kind` under the node `parent`, citing the
   * element `cites` of another module (W60 to W62): an away goal by
   * support, or as context when `asContext`; an assumption or a
   * justification as context. In a contract module it is cited through the
   * interface of `module`, the one it was chosen in, or of the first that
   * publishes it when null; elsewhere `module` is not read (W72, #1771).
   * From the add menu of `revision`: refused (AF-EDIT-009) when the
   * document has changed since.
   */
  addAway(parent: string, kind: ElementKind, cites: string, asContext: boolean, module: string | null, revision: number): Promise<EditResult>;
  /**
   * Adds a module reference under the node `parent`, naming the argument
   * package `module` (W68): in support of a Goal, or as context of a Goal
   * or a Strategy when `asContext`. From the add menu of `revision`:
   * refused (AF-EDIT-009) when the document has changed since.
   */
  addModuleReference(parent: string, module: string, asContext: boolean, revision: number): Promise<EditResult>;
  /**
   * Which challengers, a Goal and a Solution, may challenge the node with
   * this SACM id, or with `line` the line between those two nodes of the
   * relationship with this id, each with the code of why it cannot. Null
   * when nothing is open.
   */
  challengeChoices(at: string, line: LineEnds | null): Promise<AddChoices | null>;
  /**
   * Challenges the node or line `at` with a new element of `kind`, from the
   * menu of `revision`: refused (AF-EDIT-009) when the document has changed
   * since. The element answered is the new challenger.
   */
  challenge(at: string, line: LineEnds | null, kind: ElementKind, revision: number): Promise<EditResult>;
  /**
   * Mark Defeated, or Clear Defeat when it is defeated, for the node with
   * this SACM id, or with `line` the line between those two nodes of the
   * relationship with this id (W87, W88), with the code of why it cannot.
   * Null when nothing is open.
   */
  defeatChoice(at: string, line: LineEnds | null): Promise<DefeatChoice | null>;
  /**
   * Marks the node or line `at` defeated, or clears its defeat (W87, W88),
   * from the menu of `revision`: refused (AF-EDIT-009) when the document
   * has changed since. One undo step.
   */
  setDefeated(at: string, line: LineEnds | null, defeated: boolean, revision: number): Promise<EditResult>;
  /**
   * Sets the declaration of the relationship `relationship`, a line's,
   * back to asserted (W89, #940), from the properties of `revision`:
   * refused (AF-EDIT-009) when the document has changed since. One undo
   * step. Its details' `clearRefusal` says whether it can be.
   */
  clearDeclaration(relationship: string, revision: number): Promise<EditResult>;
  /** The assurance claim points the line `line` of `relationship` may take, and the identifier the next one takes; null when nothing is open. */
  acpChoices(relationship: string, line: LineEnds): Promise<AcpChoices | null>;
  /**
   * The balls the line `line` of `relationship` may carry (W55): none, a
   * solid ball and a hollow ball, each with why it cannot be chosen; null
   * when nothing is open.
   */
  multiplicityChoices(relationship: string, line: LineEnds): Promise<MultiplicityChoices | null>;
  /**
   * Sets the ball of the line `line` of `relationship` to `kind`, or removes
   * it for null (W55), from the menu of `revision`: refused (AF-EDIT-009)
   * when the document has changed since. A ball set marks the node at the
   * line's lower end uninstantiated too; a hollow ball or none removes a
   * solid ball's label. Refused on a line that takes none (AF-EDIT-053), to a
   * node under several (AF-EDIT-054), or on an instance of a pattern element
   * (AF-EDIT-052).
   */
  setMultiplicity(relationship: string, line: LineEnds, kind: MultiplicityKind | null, revision: number): Promise<EditResult>;
  /** Why the node `id` cannot take an ACP: `AF-EDIT-030` for a Solution or a Context, `AF-EDIT-029` otherwise. */
  acpNodeRefusal(id: string): Promise<string | null>;
  /**
   * Adds an ACP of `kind` to the line `line` of `relationship`, from the
   * menu of `revision`; a confidence argument's package is named
   * `packageName`. The confidence Claim is the element answered.
   */
  addAcp(relationship: string, line: LineEnds, kind: AcpKind, packageName: string, revision: number): Promise<EditResult>;
  /**
   * Names the goal `claim`, the top goal of another argument package, as an
   * ACP of the line `line` of `relationship` (W36), from the menu of
   * `revision`. Nothing is answered as made: the goal stays where it is.
   */
  linkAcp(relationship: string, line: LineEnds, claim: string, revision: number): Promise<EditResult>;
  /**
   * What removing the node with this SACM id would delete: the node, then
   * what goes with it; or the code of why it cannot be removed. Null when
   * nothing is open.
   */
  removal(id: string): Promise<Removal | null>;
  /**
   * Removes the node with this SACM id and what goes with it, as the
   * removal of `revision` said: refused (AF-EDIT-009) when the document has
   * changed since. `element` is the node it was drawn under, to select.
   */
  remove(id: string, revision: number): Promise<EditResult>;
  /**
   * What removing the ACP that `relationship` carries for the Claim `claim`
   * would delete: its description, or its confidence argument, which the
   * user keeps or deletes; or the code of why it cannot be removed. Null
   * when nothing is open.
   */
  acpRemoval(relationship: string, claim: string): Promise<AcpRemoval | null>;
  /**
   * Removes that ACP, with its confidence argument when `withArgument`, as
   * the removal of `revision` said: refused (AF-EDIT-009) when the document
   * has changed since.
   */
  removeAcp(relationship: string, claim: string, withArgument: boolean, revision: number): Promise<EditResult>;
  /**
   * What removing the line `line` of `relationship` would take with it: the
   * labels of its ACPs; or the code of why it cannot be removed (W37). Null
   * when nothing is open.
   */
  lineRemoval(relationship: string, line: LineEnds): Promise<LineRemoval | null>;
  /**
   * Removes the line `line` of `relationship`, the nodes at its ends
   * staying, as the removal of `revision` said: refused (AF-EDIT-009) when
   * the document has changed since. `element` is the line's upper end.
   */
  removeLine(relationship: string, line: LineEnds, revision: number): Promise<EditResult>;
  /**
   * Renumbers the nodes `elements`, which share one identifier, the first
   * keeping it (W38), as their problem of `revision` offered: refused
   * (AF-EDIT-009) when the document has changed since.
   */
  renumber(elements: string[], revision: number): Promise<EditResult>;
  /**
   * Makes the Strategy `id` the reasoning of the one relationship above it
   * (W39), as its problem of `revision` offered: refused (AF-EDIT-009) when
   * the document has changed since.
   */
  foldStrategy(id: string, revision: number): Promise<EditResult>;
  /**
   * Adds a choice below the Goal `id`, over its support lines, which become
   * its alternatives (W83; pattern plan G5): only in a pattern file
   * (AF-EDIT-069). The choice is the element answered.
   */
  addChoice(id: string, revision: number): Promise<EditResult>;
  /** Removes the choice `id`, its alternatives kept under the Goal (W85). */
  removeChoice(id: string, revision: number): Promise<EditResult>;
  /**
   * Where the node with this SACM id may be moved: for every node of the
   * diagram, and for the top level, the code of why not, or null; or the
   * code of why it cannot be moved at all. Null when nothing is open.
   */
  moveTargets(id: string): Promise<MoveTargets | null>;
  /**
   * Moves the node with this SACM id, with what is under it, under the node
   * `to`, or to the top level when null, as the targets of `revision` said:
   * refused (AF-EDIT-009) when the document has changed since. `element` is
   * the node moved.
   */
  moveNode(id: string, to: string | null, revision: number): Promise<EditResult>;
  /**
   * Which modules the node with this SACM id may be moved into, with what
   * is under it only through it (W105, #1359): every module, with the code
   * of why it cannot take the node, or null; or the code of why the node
   * cannot be moved at all. Null when nothing is open.
   */
  moduleTargets(id: string): Promise<ModuleTargets | null>;
  /**
   * Moves the node with this SACM id into the module `module`, as the
   * targets of `revision` said: refused (AF-EDIT-009) when the document has
   * changed since. `element` is the node moved.
   */
  moveToModule(id: string, module: string, revision: number): Promise<EditResult>;
  /**
   * Where the node with this SACM id may be given another parent (W47 to
   * W50): for every node of the diagram, the code of why not, or null; or
   * the code of why it cannot be connected at all. Null when nothing is open.
   */
  connectTargets(id: string): Promise<ConnectTargets | null>;
  /**
   * Gives the node with this SACM id another parent, or its first, the node
   * `to`, as the targets of `revision` said: refused (AF-EDIT-009) when the
   * document has changed since. `asContext` is the line chosen where the
   * targets allowed both (an away goal or a module reference joined to
   * nothing, W47; #1324), else null. `element` is the node connected.
   */
  connectNode(id: string, to: string, asContext: boolean | null, revision: number): Promise<EditResult>;
  /**
   * What may be connected under the node with this SACM id (W96; #1324):
   * for every node of the diagram, the code of why not, or null, and the
   * lines it may take; or the code of why nothing can be. An element of
   * another module is cited by an away element of the parent's module, one
   * joined to nothing reused. Null when nothing is open.
   */
  connectChildren(parent: string): Promise<ConnectTargets | null>;
  /**
   * Connects the node `child` under the node `parent`, as the targets of
   * `revision` said, by the line `asContext` chooses where both were
   * allowed, else null. `element` is the node connected under it: the away
   * element made or reused for an element of another module.
   */
  connectChild(parent: string, child: string, asContext: boolean | null, revision: number): Promise<EditResult>;
  /** Shows the argument package `id` as the diagram, or the whole case for null. Whether it is shown. */
  showPackage(id: string | null): Promise<boolean>;
  /** Shows the architecture view of the module of modules `id`, or of the whole case for null (CA9). Whether it is shown. */
  showArchitecture(id: string | null): Promise<boolean>;
  /** Moves the challenge the node `id` makes onto the line `line` of a relationship, as the targets of `revision` said. */
  moveToLine(id: string, line: { relationship: string } & LineEnds, revision: number): Promise<EditResult>;
  /**
   * Marks the Goal or Strategy with this SACM id undeveloped, or clears the mark.
   * `unchanged` when it was that already; refused when it is neither
   * (AF-EDIT-021) or is supported (AF-EDIT-022).
   */
  setUndeveloped(id: string, undeveloped: boolean, revision: number): Promise<EditResult>;
  /**
   * Marks the node with this SACM id uninstantiated, or clears the mark
   * (W54). `unchanged` when it was that already; refused for a node of no
   * known kind (AF-EDIT-002), and when clearing it would leave an
   * implementation constraint (AF-EDIT-050) or another element's abstract
   * form (AF-EDIT-051) concrete, or marking it would make an instance of a
   * pattern element abstract (AF-EDIT-052).
   */
  setUninstantiated(id: string, uninstantiated: boolean, revision: number): Promise<EditResult>;
  /**
   * Makes the node public, or clears the mark: a citation of it in its
   * module's interface (W67; modular plan MX16). `module`, one of its
   * `publicIn`, says in which module (W107): published there and in every
   * module between, or no longer there nor in any around it.
   */
  setPublic(id: string, isPublic: boolean, revision: number, module?: string): Promise<EditResult>;
  /** Clears the away element `id`'s own identifier, name and statement (W95, AF-GSN-015's repair; #742), as asked at `revision`. */
  clearAwayText(id: string, revision: number): Promise<EditResult>;
  /**
   * Marks the Goal with this SACM id to be supported by contract, or clears
   * the mark (W70; modular plan MX18). `unchanged` when it was that
   * already; refused when it is not a Goal or is a counter goal
   * (AF-EDIT-078), an away goal (AF-EDIT-067), or supported (AF-EDIT-077).
   */
  setSupportedByContract(id: string, supportedByContract: boolean, revision: number): Promise<EditResult>;
  /**
   * Adds the term with SACM id `term` as context of the node `node` (W44),
   * as asked at `revision`; the new context is the element answered.
   * Refused as a Context is there (AF-EDIT-001, 002, 005), for no term
   * (AF-EDIT-046), and when it is a context of the node already (AF-EDIT-047).
   */
  addTermContext(node: string, term: string, revision: number): Promise<EditResult>;
  /**
   * Joins the node with this SACM id by context in place of the support
   * line `relationship` draws, as a problem of `revision` offered: refused
   * (AF-EDIT-009) when the document has changed since.
   */
  repairJoin(id: string, relationship: string, revision: number): Promise<EditResult>;
  /**
   * Sets the identifier, name or statement of the node with this SACM id.
   * `unchanged` when it was that already; refused (AF-EDIT-011 to 014) when
   * it cannot be set.
   */
  setText(id: string, field: TextField, text: string, language?: string): Promise<EditResult>;
  /**
   * Says the text of the node `id`'s statement in `from` (a language tag as
   * the file has it; empty for a text with none) is in `to`, one of
   * `editLanguages` (#1307): one edit, one undo step. Where `to` holds a
   * text, `whenHeld` says whether it is refused (AF-EDIT-135), swapped or
   * replaced. AF-EDIT-134 when the statement holds no text in `from`.
   */
  setStatementLanguage(id: string, from: string, to: string, whenHeld: WhenHeld): Promise<EditResult>;
  /** Removes the text of the node `id`'s statement in `language` (empty for none), the others kept (#1307). */
  removeStatementText(id: string, language: string): Promise<EditResult>;
  /**
   * Adds a description to the node `id` after its others, holding `text` in
   * `language`, one of `editLanguages` (W97, #1364): one edit, one undo
   * step. AF-EDIT-137 where the node has no statement; `unchanged` for an
   * empty text.
   */
  addDescription(id: string, text: string, language: string): Promise<EditResult>;
  /**
   * Sets the text in `language` of the node `id`'s further description
   * `key`, its SACM id as the details give it (`furtherDescriptionKeys`),
   * to `text`, as a statement is written (W98, #1364); an empty text
   * removes that language's, and the description with its last. The key
   * names it wherever an edit or an undo made meanwhile has moved it.
   * AF-EDIT-136 where `key` is no further description of the node now.
   */
  setDescriptionText(id: string, key: string, text: string, language: string): Promise<EditResult>;
  /** Removes the node `id`'s further description `key`, its SACM id, with every language it holds (W99, #1364); AF-EDIT-136 where it is none now. */
  removeDescription(id: string, key: string): Promise<EditResult>;
  /**
   * The two languages the open case's texts are written in, English and the
   * second (LG4), and the others it holds, read only; null when nothing is
   * open. Every page edit of a text passes one of the two.
   */
  editLanguages(): Promise<EditLanguages | null>;
  /**
   * Chooses the open case's second language for the session (#1322):
   * `language`, a BCP 47 tag, or with null English alone. Nothing is
   * written to the file, and its revision stays: the file holds the
   * language once a text is written in it (LG4). Refused while the case's
   * texts hold another second language (AF-EDIT-132, with that language
   * and how many texts hold it), for no tag (AF-EDIT-128) or English
   * (AF-EDIT-133).
   */
  chooseSecondLanguage(language: string | null): Promise<SecondLanguage>;
  /** Takes back the choice of the second language (#1322): LG4 reads it from the file, else the interface language, again. */
  clearSecondLanguage(): Promise<SecondLanguage>;
  /**
   * How many texts of the open case have no language, and, with
   * `language`, how many tagging them with it would tag and leave (#1195,
   * W92), with the languages the file holds; null when nothing is open.
   */
  untaggedTexts(language: string | null): Promise<UntaggedTexts | null>;
  /**
   * Tags each text of the case that has no language with `language`, a
   * BCP 47 tag the person chose (#1195, W92), from the count of
   * `revision`: refused (AF-EDIT-009) when the document has changed since,
   * AF-EDIT-128 for a tag that is not well-formed, AF-EDIT-129 for one that
   * is neither English nor the second language of a case that holds one. One undo step; `unchanged`
   * when nothing was tagged.
   */
  tagUntagged(language: string, revision: number): Promise<EditResult>;
  /**
   * Sets a topic of the open pattern's description (W77): one held in
   * several languages in `language`, one of `editLanguages`, as a statement
   * is; the name taking it (LG6). `unchanged` when it was that already;
   * refused (AF-EDIT-090) in a case.
   */
  setPatternText(topic: PatternTopic, text: string, language?: string): Promise<EditResult>;
  /**
   * Declares `token` a parameter of the open pattern (W79): an abstract term
   * written so, with `definition` when not empty, in the file's glossary or
   * a new one named `newPackageName`. Applied names the term made; refused
   * with AF-EDIT-091 in a case, 092 for not one token, 093 when taken.
   */
  declareParameter(token: string, definition: string, newPackageName: string): Promise<EditResult>;
  /**
   * What Use pattern… asks of the pattern file whose text is `text` (W80,
   * W81): its form, or why no use can be made of it (AF-EDIT-094 to 100, 099 retired by T7).
   * Nothing need be open.
   */
  patternForm(text: string): Promise<PatternFormResult>;
  /**
   * What Instantiate… on the node `id` asks (pattern templates plan, T10;
   * TP17): the Goal the branch drawn with pattern notation hangs from, and
   * the form of the pattern it makes, whose elements keep the case's ids.
   * The use is then `usePattern` with `instantiate` and an empty text.
   */
  instantiateForm(id: string): Promise<InstantiateFormResult>;
  /**
   * What the Patterns panel shows of the pattern file whose text is `text`
   * (TP9): its name, identifier, version and intent, its problems, why Use
   * pattern… refuses it, and its content's digest; refused with AF-EDIT-094
   * for what is not a pattern file. Nothing open changes.
   */
  patternSummary(text: string): Promise<PatternSummaryResult>;
  /**
   * What File ▸ Import GSN Metamodel File… shows first (GF-2): what refuses
   * the file open read-only, and each choice and away context, listed as
   * confirmation of how each is carried; refused with AF-IMPORT-007 when no
   * GSN Metamodel file is open. Nothing changes.
   */
  importQuestions(): Promise<ImportQuestions>;
  /**
   * File ▸ Import GSN Metamodel File… (GF-2, GM5): the file open read-only
   * imported as a SACM 2.3 case, read back strictly, written to a new file
   * and opened in its place. The desktop asks where in its save dialog,
   * which starts beside the file, or with `name` when it has no path, and
   * refuses the file itself (AF-IMPORT-009); the browser downloads it as
   * `name`. Refused, nothing is written and the file stays open; cancelled,
   * nothing changes.
   */
  importGsnMetamodel(name: string): Promise<ImportOpened>;
  /**
   * Uses the pattern whose file text is `text` in the open case as `ask`
   * says, as asked at `revision` (W80, W81): one undo step. Applied names
   * the Goal that stands for the pattern's top.
   */
  usePattern(text: string, ask: PatternUseAsk, revision: number): Promise<EditResult>;
  /**
   * What the use `ask` of the pattern whose file text is `text` would leave
   * (W80: Use pattern…'s preview): the Goal's branch laid out, with what it
   * adds and changes, or why the use would be refused. Nothing of the case
   * changes.
   */
  patternPreview(text: string, ask: PatternUseAsk): Promise<PatternPreview>;
  /**
   * Use pattern…'s file in the system's open dialog, where the shell has
   * one (W80): its name and text, or null when the dialog is cancelled.
   * Null in the browser, which chooses a file with a file input.
   */
  readonly pickPatternFile: (() => Promise<PickedPattern | null>) | null;
  /**
   * Takes back the last command, and opens again with an accept the
   * proposals it accepted, which `reopened` then names (#1949). With
   * `revision`, only where the case is at it still: `unchanged` else.
   */
  undo(revision?: number | null): Promise<EditResult>;
  /** Makes again the last command undo took back. */
  redo(): Promise<EditResult>;
  /** Whether Edit ▸ Undo and Redo can be chosen, and whether the document has changes not saved. */
  history(): Promise<History>;
  /**
   * File ▸ Save of the document at `revision`, the one on screen. The
   * desktop application writes the file the document was read from or last
   * saved to, or asks where when there is none; the browser downloads it as
   * `name`. Refused with an `AF-SAVE-*` code when nothing was saved (the
   * file on disk is then as it was), and with `AF-SAVE-006` when the
   * document is no longer at `revision`.
   *
   * Then the review (SG5 of the agent save plan), when `reviewRevision`,
   * the review's revision on screen, is given and the review has changes
   * not saved: the desktop writes its report, the one it was opened from
   * or last saved to, else `<case>.review.json` beside the case, asking
   * first when a file there is not its report (a case with no path, saved
   * where the user chooses, takes its review beside it, as Save As…
   * does); the browser downloads
   * `<case>.review.json` too. The answer's `review` says how that went;
   * the case is saved whatever it says. Null saves the case alone.
   */
  save(name: string, revision: number, reviewRevision: number | null): Promise<SaveResult>;
  /**
   * File ▸ Save As…, where the shell has a save dialog; null in the
   * browser, which downloads. The review, when `reviewRevision` is given
   * and it holds something, goes beside the new file as
   * `<case>.review.json` (SG5).
   */
  readonly saveAs: ((name: string, revision: number, reviewRevision: number | null) => Promise<SaveResult>) | null;
  /**
   * File ▸ Save Review (RR7) of the case file `caseName`, at `at` by the
   * page's clock. The desktop application writes the report the review was
   * opened from or last saved to, or asks where, beside the case by
   * default; the browser downloads `<case>.review.json`. `revision` in the
   * answer is the review's. Saving the review does not save the case. A
   * review no longer at `reviewRevision`, or a case no longer at `revision`,
   * is not saved (AF-REPORT-009).
   */
  /** `written`: refused once the report was handed over as a download, which holds the review as it was then (#1997). */
  saveReview(caseName: string, revision: number, reviewRevision: number, at: number): Promise<SaveResult & { written?: true }>;
  /** File ▸ Save Review As…, where the shell has a save dialog; null in the browser. */
  readonly saveReviewAs: ((caseName: string, revision: number, reviewRevision: number, at: number) => Promise<SaveResult>) | null;
  /**
   * File ▸ Open Review… by the shell's own dialog (RR6): null when it is
   * cancelled. Null in the browser, which reads a file the page chose and
   * gives it to `openReviewBytes`.
   */
  readonly openReviewDialog: ((at: number) => Promise<ReviewOpened | null>) | null;
  /**
   * Review ▸ Open Change File… by the shell's own dialog (#1489): null when
   * it is cancelled. Null in the browser, as `openReviewDialog` is.
   */
  readonly openChangesDialog: (() => Promise<ChangesOpened | null>) | null;
  /** A change file's bytes, held beside the open case in place of any before; one refused leaves that. */
  openChangesBytes(bytes: Uint8Array): Promise<ChangesOpened>;
  /** Lets the change file go; whether there was one. */
  closeChanges(): Promise<boolean>;
  /** What the change file held affects in the case as it is now; null with no case or no file. */
  changeImpact(): Promise<ChangeImpact | null>;
  /** Decides on a report the change file affects, kept in the review (#1489), on the `question` it was shown with; `stillValid` needs its reason. */
  decideChange(artifact: string, question: string, verdict: ChangeVerdict, reason: string | null, by: string | null, at: number): Promise<ReviewResult>;
  /** Takes back what was decided of a report for the change file held. */
  undecideChange(artifact: string, question: string): Promise<ReviewResult>;
  /** Takes away what an agent suggested of a report for the change file held. */
  dismissSuggestion(artifact: string, question: string, made: number): Promise<ReviewResult>;
  /** Decides as the suggestion made at `made` says; refused when that one is not held any more. */
  acceptSuggestion(artifact: string, question: string, made: number, by: string | null, at: number): Promise<ReviewResult>;
  /** A report's bytes, in place of the review (RR6). */
  openReviewBytes(bytes: Uint8Array, at: number): Promise<ReviewOpened>;
  /**
   * The report beside the case, which the desktop offers as it opens one
   * (RR9). Null in the browser, which cannot see beside a file.
   */
  readonly reviewBeside: { exists(): Promise<boolean>; open(at: number): Promise<ReviewOpened | null> } | null;
  /**
   * File ▸ Export Review as Markdown… (RR10): `text`, which the page made of
   * the case at `revision`, as `<case>.review.md`. The desktop refuses it, as
   * the two below, once the case is not at that revision (AF-SAVE-006).
   */
  saveReviewMarkdown(caseName: string, revision: number, text: string): Promise<SaveResult>;
  /**
   * Export Findings… (CR9 of the challenge round): `text`, which the page
   * made of what the Review tab lists, as `<case>.findings.md` or `.csv`,
   * saved where the user chooses in the desktop and downloaded in the browser.
   */
  saveFindings(caseName: string, revision: number, text: string, format: 'md' | 'csv'): Promise<SaveResult>;
  /**
   * Export as CSV… of the Claims and evidence tab (CA-5, #1330): `text`,
   * which the page made of the register as the tab shows it, as
   * `<case>.claims-and-evidence.csv`, saved where the user chooses in the
   * desktop and downloaded in the browser.
   */
  saveClaimsEvidence(caseName: string, revision: number, text: string): Promise<SaveResult>;
  /**
   * File ▸ Export ▸ Diagram as SVG… (X1 of the diagram export plan): the
   * file the core makes for `request`, saved where the user chooses in the
   * desktop and downloaded in the browser. `saved` names it; nothing of the
   * case changes.
   */
  exportSvg(request: SvgExport): Promise<SaveResult>;
  /**
   * File ▸ Export ▸ Interactive Diagram… (X3 of the diagram export plan):
   * the page the core makes for `request`, one HTML file with the viewer
   * `request` hands in, saved or downloaded as an SVG is. With
   * `request.kit`, File ▸ Export ▸ Diagram for a Website… (X5): the website
   * kit, a `.zip` of the viewer as a module, its data and its faces.
   */
  exportPage(request: PageExport): Promise<SaveResult>;
  /**
   * The desktop window is to close while changes are not saved: the shell
   * holds it and calls `ask`, which answers with `quit` or not at all. Null
   * in the browser, where the page asks through `beforeunload`.
   */
  readonly closeGuard: { listen(ask: () => void): Promise<() => void>; quit(): Promise<void> } | null;
  /**
   * Opens a web address in the system's browser (#1038, CS9): the desktop's
   * shell, which opens only an http or https address, as the parser writes
   * it, that the open case holds, and refuses anything else with a code
   * (`address-refused`, `address-not-held`, `address-unopened`). Null in the
   * browser, where a link opens a new tab itself (`noopener noreferrer`).
   */
  readonly openAddress: ((href: string) => Promise<void>) | null;
  /**
   * Opens one of the product's own addresses, such as the SCCG catalogue's
   * licence, in the system's browser (#1081, CS12): the desktop's shell,
   * which opens only an address on the fixed list it holds and refuses
   * anything else with `address-refused`. Null in the browser, where the
   * link opens a new tab itself (`noopener noreferrer`).
   */
  readonly openProductAddress: ((href: string) => Promise<void>) | null;
  /** The interface's language, a BCP 47 tag such as `en` or `ja`: what a text written in no named language is in, and where a case's own starts (`readIn`). */
  setLanguage(language: string): Promise<void>;
  /**
   * The language the open case's texts are read in (#1690): the diagram and
   * every other answer that quotes them, a text missing in it as before.
   * Until it is first called for a case the core reads it in the language
   * `editLanguages` starts it in. Answers whether it changed: read the
   * diagram again, a new layout of the same revision. Never an edit.
   */
  readIn(language: string): Promise<boolean>;
  /**
   * The Japanese faces, fetched if they are not in yet (#1124): the
   * browser's core only, started without them; the desktop's has them.
   */
  japaneseFaces?: () => Promise<void>;
  /**
   * View ▸ Draw shared elements once (#996): a shared leaf drawn once, with
   * a line from each node that uses it, when `once`; else once under each of
   * them, the default. Answers whether the diagram changes: read it again
   * with `diagram`, a new layout of the same revision.
   */
  setSharedLeaves(once: boolean): Promise<boolean>;
  /** The diagram's text sizes in CSS px, from DATUM's type tokens. */
  setStyle(style: TextStyle): Promise<void>;
  /** Frees what the core holds. It is not used after. */
  dispose(): void;
  /** The file named when the application started, the first time it is asked; else null. */
  initialFile(): Promise<OpenedFile | null>;
  /**
   * The system's open dialog, where the shell has one: it opens the file
   * chosen, or answers null when the dialog is cancelled. Null in the
   * browser, which chooses a file with a file input.
   */
  readonly openDialog: (() => Promise<OpenedFile | null>) | null;
  readonly recent: Recent;
  readonly library: PatternLibrary;
  readonly recovery: Recovery;
  /**
   * The review's report the case's Save handed over as a second download
   * (SG5 of the agent save plan), which the browser may block unseen: kept
   * in the browser until the review is saved by Save Review or opened from
   * that report, and offered when the case opens again. Null in the
   * desktop, which writes the report itself.
   */
  readonly handedOver: HandedOver | null;
  readonly agents: AgentsLink | null;
}
