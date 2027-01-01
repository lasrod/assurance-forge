// The selection's menu: what each item is called when chosen, and what the menu
// open holds. An item that adds a node is that kind's own name.

import type { DefeatChoice, AcpChoice, AcpGoal, AddChoice, AwayChoices, HeldLine, LineEnds, ModuleTargets, MultiplicityChoices, NodeKind } from '../core/Core';
import type { ContractOffer, PublicOffer } from './addMenu';
import type { ContextMenuSource } from '../design';

/** The menu item that removes the node; the others are the kinds to add. */
export const REMOVE = 'remove';
/** The menu item that opens a web address (#1038, CS5): its id is this, then the address. */
export const OPEN_ADDRESS = 'open-address:';
/** Open evidence where no location is a web address: unavailable, with why. */
export const OPEN_NONE = 'open-none';
// The Element menu's one item when the selection offers nothing (#1453).
export const ELEMENT_NOTHING = 'element-nothing';
/** Show the description or confidence argument attached to this line. */
export const SHOW_ACP = 'showAcp:';
/** Remove an ACP of the line, by its Claim's SACM id. */
export const REMOVE_ACP = 'removeAcp:';
/** Remove an ACP of the line and its confidence argument, by its Claim's SACM id (R6). */
export const REMOVE_ACP_ARGUMENT = 'removeAcpArgument:';
/** Remove the line itself (W37). */
export const REMOVE_LINE = 'removeLine';
/** Link an ACP of the line to a goal that exists, by its Claim's SACM id. */
export const LINK_ACP = 'linkAcp:';
/** The menu items of a move: start one, make it here, give it up. */
export const MOVE = 'move';
export const MOVE_HERE = 'moveHere';
export const MOVE_CANCEL = 'moveCancel';
/** The menu item that gives a node another parent (W47): chosen as a move is. */
export const CONNECT = 'connect';
/** The menu item that connects an element under the node (W96; #1324): chosen as a move is. */
export const CONNECT_CHILD = 'connectChild';
/** Cite existing evidence… on a Solution's menu (#1380, W101). */
export const CITE_EVIDENCE = 'citeEvidence';
/** Move to Module… on a node's menu (W105, #1359). */
export const MOVE_TO_MODULE = 'moveToModule';
/** The kind question's items, where either line is allowed (#1324). */
export const JOIN_SUPPORT = 'joinSupport';
export const JOIN_CONTEXT = 'joinContext';
/** The node's menu item that selects the line that places its row (#1291): Alt+↑'s. */
export const SELECT_LINE = 'selectLine';
/** The menu item that marks a Goal or a Strategy undeveloped, or clears the mark. */
export const UNDEVELOPED = 'undeveloped';
/** The Case Explorer's menu items (W57 to W59). */
export const NEW_MODULE = 'new-module';
export const NEW_MODULE_INSIDE = 'new-module-inside';
export const ARCHITECTURE_VIEW = 'architecture-view';
export const WHOLE_CASE = 'whole-case';
export const CASE_MODULES = 'case-modules';
export const RENAME_MODULE = 'rename-module';
export const RENAME_CASE = 'rename-case';
/** The Case Explorer's items that add a glossary and rename one (W110, W111). */
export const NEW_GLOSSARY = 'new-glossary';
export const RENAME_GLOSSARY = 'rename-glossary';
export const REMOVE_MODULE = 'remove-module';
/** The Case Explorer's item that removes a pattern's copy from the case (W82). */
export const REMOVE_PATTERN = 'remove-pattern';
export const NEW_CONTRACT_MODULE = 'new-contract-module';
/** The menu item that marks a node uninstantiated, or clears the mark (W54). */
export const UNINSTANTIATED = 'uninstantiated';
/** The menu items that add a choice below a Goal and remove one (W83, W85; pattern plan G5). */
export const ADD_CHOICE = 'add-choice';
export const REMOVE_CHOICE = 'remove-choice';
/** The menu item that makes a node public, or private (W67, MX16). */
export const PUBLIC = 'public';
/** The menu item that marks a Goal to be supported by contract, or clears the mark (W70, MX18). */
export const CONTRACT = 'supported-by-contract';
/** A line's ball (W55): the submenu, and its choices by this prefix and `none`, `many` or `optional`. */
export const MULTIPLICITY = 'multiplicity';
export const MULTIPLICITY_CHOICE = 'multiplicity:';
/** The menu items that challenge a node or a line: this prefix and the challenger's kind. */
export const CHALLENGE = 'challenge:';
/** Mark Defeated, or Clear Defeat, on a node or a line (W87, W88). */
export const DEFEAT = 'defeat';
/** An away element of a kind, chosen in a dialog (W60). */
export const AWAY = 'away:';
/** A module reference, its module chosen in a dialog (W68). */
export const MODULE_REFERENCE = 'moduleReference';
export const ACP = 'acp:';
/** A Solution's or Context's Add ACP, which says why it is not yet. */
export const ACP_NODE = 'acpNode';
/** Ask an agent to review… (DL16). */
export const ASK_REVIEW = 'askReview';
export const ASK_CHALLENGE = 'askChallenge';
/** Use pattern… on a Goal, or on the empty canvas (W80). */
export const USE_PATTERN = 'use-pattern';
export const INSTANTIATE = 'instantiate';
// A node's menu's submenus (#1450): the rarer additions, and the challenges.
export const ADD_MORE = 'add-more';
export const CHALLENGE_MENU = 'challenge-menu';

/** The menu open: for a node, a line or the empty canvas, with what the core offers there at `revision`. */
export type AddMenu = {
  revision: number;
  parent: string | null;
  about: NodeKind | null;
  at: { x: number; y: number };
  source: ContextMenuSource;
  choices: AddChoice[];
  /**
   * For a Goal or a Strategy whose undeveloped mark can be changed: what it is now, its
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
  /**
   * A line's menu: the ACPs it carries, which it offers to show or remove, with how
   * many nodes its argument has where that may go too, or in `stays` the
   * line whose reasoning, not shown, keeps it, which the menu then says.
   */
  acpsOn?: { claim: string; label: string; argument: number | null; stays?: HeldLine | null }[];
  /**
   * A menu that changes nothing. A line's only shows the ACPs on it. A
   * node's, in a file open read-only (GF-1) or a pattern's copy
   * (TP14), opens what the node's text holds (#1038, CS5), asks an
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
};
