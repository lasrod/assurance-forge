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
  /** The nodes of the user's review request and those checked, as marked (DL16); null when none is. */
  requested?: { nodes: string[]; checked: string[] } | null;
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
}

declare global {
  interface Window {
    __assuranceForge?: TestState;
    __assuranceForgeReads?: TestReads;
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
