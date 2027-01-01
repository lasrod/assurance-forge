// What a view of the centre is (docs/roadmap/interface-views.md): what stands
// in place of the diagram, such as the Assurance Overview. App is given the
// list of them (views.ts) and names none.

import type { ComponentType, ReactNode, Ref } from 'react';
import type { ChangeReport, ChangeSuggestion, ChangeVerdict, ChangesOpened, Core, KeptSuggestion, OutlineDescription, OutlineRow, Package } from '../core/Core';
import type { Language, Words } from '../i18n/messages';
import type { PanelId } from '../shell/layout';

export interface CentreView {
  /** Its own among the views, and not `diagram`, which every view returns to. */
  id: string;
  /** Its words in each language: its name, in the switch over the diagram and in the View menu, and any others of its own. */
  words: Words<'viewName'>;
  /** Whether it is offered for what is open. Nothing is asked while no diagram is there. */
  offered: (open: { pattern: boolean; copy: boolean }) => boolean;
  /**
   * What an agent let to read the case reads there beside it, where the view's
   * application answers tools of its own (MF28): the case, `{case}`, with that,
   * as the question whether an agent may read names it.
   */
  agentsRead?: Words<'agentsRead'>;
  /** What it adds to the menus, in this order. */
  entries?: readonly CentreViewEntry[];
  /**
   * There from when a file is open until another is, so that its state
   * outlives a look at the diagram. Not `shown`, it draws nothing and asks
   * the core nothing.
   */
  Component: ComponentType<CentreViewProps>;
}

/** An entry of a view in a menu: there always, and unavailable, with why, while the view is not offered. */
export interface CentreViewEntry {
  menu: 'review';
  /** Which of the view's `actions` choosing it calls. */
  action: string;
  /** Its name, and why it is unavailable for what is open. */
  words: Words<'name' | 'notOffered'>;
}

/** What a view holds that is not saved, for the question before it is lost. */
export interface ViewWork {
  /** What it is of, as the question names it. */
  name: string;
  /** Saves it, and answers whether it did. */
  save: () => Promise<boolean>;
}

/** What a view does when an entry of its is chosen, by the entry's action. */
export type CentreViewActions = Readonly<Record<string, () => void>>;

/** All a view is given: what it reads, and what it may ask of the workspace. */
export interface CentreViewProps {
  core: Core;
  shown: boolean;
  /** Where it puts what its entries do. Called within the user's press, which a browser wants of what opens a file dialog; the view may be hidden. */
  actions: Ref<CentreViewActions>;
  /** Shows this view: after an entry was chosen, once there is something to show. */
  show: () => void;
  /** Another whenever the core may answer otherwise: after an edit, a check, a change of the review or of the language. */
  version: string;
  language: Language;
  /** The element selected, by its SACM id. */
  selected: string | null;
  /** The case's name, or its file's. */
  title: string;
  outline: readonly OutlineRow[];
  /** The ACPs' descriptions, which have no row (V14). */
  descriptions: readonly OutlineDescription[];
  packages: readonly Package[];
  /** Selects an element, which Element Properties then shows, and stays in this view, the focus where it is. The diagram has it in sight when next shown. */
  select: (id: string) => void;
  /** Says what the view holds that is not saved, so that it is asked about before it is lost; null once it holds nothing. */
  holds: (work: ViewWork | null) => void;
  /** Shows an element in the diagram, which takes the focus. */
  showElement: (id: string) => void;
  /** Shows a module's diagram, which takes the focus. */
  showModule: (id: string) => void;
  openPanel: (panel: PanelId) => void;
  review: CentreViewReview;
  /**
   * The change file the core holds beside the case (#1489). `open` holds the
   * one `read` answers in place of any other, and answers whether it does:
   * not where none was chosen, or it was refused, which the status bar says.
   */
  changeFile: { open: (read: (on: Core) => Promise<ChangesOpened | null>) => Promise<boolean>; close: () => Promise<void> };
}

/** The review as a view reads and changes it. What changes it answers why not, in words, or null. */
export interface CentreViewReview {
  /** What agents suggested, of any change file; undefined while there is no review. */
  suggestions: readonly KeptSuggestion[] | undefined;
  decide: (report: ChangeReport, verdict: ChangeVerdict, reason: string) => Promise<string | null>;
  undecide: (report: ChangeReport) => Promise<string | null>;
  /** Decides as an agent suggested, or takes that away: the one read, never one in its place. */
  accept: (report: ChangeReport, suggestion: ChangeSuggestion) => Promise<string | null>;
  dismiss: (report: Pick<ChangeReport, 'artifact' | 'question' | 'name'>, suggestion: ChangeSuggestion) => Promise<string | null>;
  /** Who a decision is recorded as, with what changes that. */
  recordedAs: ReactNode;
  /** That name alone; null where the user gave none. */
  recordedName: string | null;
  /** Asks an agent to review from this node on; null where no agent can be asked. */
  ask: ((id: string) => void) | null;
  /** A saved review found beside the file and not opened. */
  unopened: { name: string; onOpen: () => void } | null;
}
