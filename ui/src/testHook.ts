// What the browser tests read about the page. Only a build made with
// `--mode e2e` has it: in any other build the condition is false at build time
// and the code is removed.

import type { DiagramAt } from './core/Core';
import type { Viewport } from './canvas/draw';

export interface TestState {
  revision: number | null;
  drawn: { nodes: number; edges: number };
  /** What was drawn from, to compare the browser's text widths with the core's. */
  diagram: DiagramAt | null;
  /** Diagram coordinates to canvas CSS px, as drawn. */
  viewport: Viewport | null;
  /** The selected node's SACM id, or the selected edge's key: its relationship and two ends, with spaces between. */
  selected: string | null;
  /** The node or the edge under the pointer, named the same way. */
  hovered: string | null;
  /** The node being dragged to another place, or null. */
  dragging?: string | null;
  /** What the proposal open adds and changes, as marked (PP4); null when none is. */
  proposed?: { added: string[]; changed: string[]; theirs?: string[] } | null;
  /** The nodes of the user's review request, those checked and those being checked, as marked (DL16, step 2); null when none is. */
  requested?: { nodes: string[]; checked: string[]; being: string[] } | null;
  found?: { whole: string[]; part: string[] } | null;
  /** The nodes the Case Explorer's selected row names, drawn in full and the rest faint (#1309). */
  chosen?: string[];
  /** The canvas's active row (#1293): its node's id, or for a reference row its parent's and its node's after a space each; null when none is. */
  active?: string | null;
  /** What the focus ring is drawn around: a node by `drawnKey`, a line by `edgeKey`; null when none is (#1293, #1291). */
  focus?: string | null;
  /** How many times the canvas was painted. */
  paints: number;
}

/**
 * The case's revision each answer read after an edit is of, as shown: the
 * browser's timings (e2e/capture, P2 of the responsiveness plan) wait for
 * all of them to be of the revision on screen. Null where none is shown or
 * the page does not read it now (the Evidence register, RS11).
 */
export interface TestReads {
  problems: number | null;
  evidence: number | null;
  glossary: number | null;
  termUses: number | null;
  /** The review's, which the timings do not wait for (e2e/rebase.spec.ts reads it). */
  review: number | null;
}

/** A call to the core as the two lanes sent it (core/lanes.ts, RS5): its name and its lane, in the order sent. */
export interface TestSent {
  method: string;
  lane: 'first' | 'second';
}

declare global {
  interface Window {
    __assuranceForge?: TestState;
    __assuranceForgeReads?: TestReads;
    __assuranceForgeSent?: TestSent[];
    /** The page's rule for the addresses a text holds (`addressesIn`), run over the corpus in each browser (#1086). */
    __assuranceForgeAddresses?: (text: string) => { text: string; href: string }[];
  }
}

export function report(state: Omit<TestState, 'paints'>) {
  if (import.meta.env.MODE === 'e2e') {
    window.__assuranceForge = { ...state, paints: (window.__assuranceForge?.paints ?? 0) + 1 };
  }
}

export function reportReads(reads: TestReads) {
  if (import.meta.env.MODE === 'e2e') window.__assuranceForgeReads = reads;
}

/** Records a call as the lanes send it, in the browser tests' build only. */
export function reportSent(method: string, lane: 'first' | 'second') {
  if (import.meta.env.MODE === 'e2e') (window.__assuranceForgeSent ??= []).push({ method, lane });
}

/**
 * Hands the browser tests the page's rule for the addresses a text holds,
 * so that e2e/address-corpus.spec.ts runs it over the corpus in each
 * engine's own URL parser (#1086).
 */
export function exposeAddresses(rule: (text: string) => { text: string; href: string }[]) {
  if (import.meta.env.MODE === 'e2e') window.__assuranceForgeAddresses = rule;
}
