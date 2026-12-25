// What a view of the centre is (docs/roadmap/interface-views.md): what stands
// in place of the diagram, such as the Assurance Overview. App is given the
// list of them (views.ts) and names none.

import type { ComponentType, ReactNode } from 'react';
import type { ChangeReport, ChangeSuggestion, ChangeVerdict, Core, KeptSuggestion, OutlineDescription, OutlineRow, Package } from '../core/Core';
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
   * There from when a file is open until another is, so that its state
   * outlives a look at the diagram. Not `shown`, it draws nothing and asks
   * the core nothing.
   */
  Component: ComponentType<CentreViewProps>;
}

/** All a view is given: what it reads, and what it may ask of the workspace. */
export interface CentreViewProps {
  core: Core;
  shown: boolean;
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
  /** Shows an element in the diagram, which takes the focus. */
  showElement: (id: string) => void;
  /** Shows a module's diagram, which takes the focus. */
  showModule: (id: string) => void;
  openPanel: (panel: PanelId) => void;
  review: CentreViewReview;
  /** The change file held (#1489), counted from 1 so that another in its place is read; 0 with none. */
  changeFile: { at: number; close: () => void };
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
  /** Asks an agent to review from this node on; null where no agent can be asked. */
  ask: ((id: string) => void) | null;
  /** A saved review found beside the file and not opened. */
  unopened: { name: string; onOpen: () => void } | null;
}
