// Which docks are open, how large, and which stacked views are hidden: the
// viewer's own convenience, kept in this browser only. The page works the
// same without it. DATUM's Workspace changes it; the page only keeps it.

import type { WorkspaceDockId, WorkspaceLayout, WorkspaceMeasure } from './design';

type WorkspaceTier = WorkspaceMeasure['tier'];

const KEY = 'assurance-forge.workspace.v3';
/** Earlier versions: the layout alone (v1), and the layout with a tab (v2). */
const EARLIER = ['assurance-forge.workspace.v2', 'assurance-forge.workspace.v1'];

const DOCKS: readonly WorkspaceDockId[] = ['start', 'end', 'bottom'];

/**
 * The Problems panel starts closed, its rail showing: until the problem list
 * exists it holds one sentence, and the canvas needs the height more. Once
 * the user opens it, it stays open (the layout is kept).
 */
export const DEFAULT_LAYOUT: WorkspaceLayout = { open: { start: true, end: true, bottom: false }, size: {} };

/**
 * The bottom dock's height, in rem, until the user drags it: tall enough for
 * the Review tab's list beside its detail, with the bar above them. Not kept:
 * the layout keeps only the user's own height, so a later default reaches
 * those who never set one, and a reset is this height again.
 */
export const BOTTOM_HEIGHT = 18;

/**
 * The layout as the Workspace is given it: the bottom dock at
 * {@link BOTTOM_HEIGHT} where the user set no height. Not at the narrow tier,
 * where every view is in the bottom dock and DATUM sizes it.
 */
export function shownLayout(layout: WorkspaceLayout, tier: WorkspaceTier | null): WorkspaceLayout {
  if (tier === 'narrow' || typeof layout.size.bottom === 'number') return layout;
  return { ...layout, size: { ...layout.size, bottom: BOTTOM_HEIGHT } };
}

/**
 * The layout to keep from a change the Workspace makes to the one it was
 * shown: the default height it was given is not the user's, so it is kept
 * as none until they drag the dock.
 */
export function keptLayout(next: WorkspaceLayout, kept: WorkspaceLayout): WorkspaceLayout {
  if (typeof kept.size.bottom === 'number' || next.size.bottom !== BOTTOM_HEIGHT) return next;
  const size = { ...next.size };
  delete size.bottom;
  return { ...next, size };
}

/** A size as DATUM takes it: rem above 0, or null for the default. Anything else is dropped. */
function sizes(value: unknown): Record<string, number | null> {
  if (!value || typeof value !== 'object') return {};
  return Object.fromEntries(
    Object.entries(value).filter(([, size]) => size === null || (typeof size === 'number' && Number.isFinite(size) && size > 0)),
  ) as Record<string, number | null>;
}

/** A stored layout, checked: what is not a layout is the default. */
export function readLayout(value: unknown): WorkspaceLayout {
  const stored = value as Partial<WorkspaceLayout> | null;
  if (!stored || typeof stored.open !== 'object' || stored.open === null) return DEFAULT_LAYOUT;
  const open = Object.fromEntries(
    DOCKS.map((dock) => [dock, typeof stored.open?.[dock] === 'boolean' ? stored.open[dock] : DEFAULT_LAYOUT.open[dock]]),
  ) as WorkspaceLayout['open'];
  const hidden = Array.isArray(stored.hidden) ? stored.hidden.filter((id): id is string => typeof id === 'string') : undefined;
  return {
    open,
    size: sizes(stored.size) as WorkspaceLayout['size'],
    ...(hidden ? { hidden } : {}),
    ...(stored.viewSize ? { viewSize: sizes(stored.viewSize) } : {}),
  };
}

export function loadLayout(): WorkspaceLayout {
  try {
    for (const key of [KEY, ...EARLIER]) {
      const stored = localStorage.getItem(key);
      if (stored === null) continue;
      const value: unknown = JSON.parse(stored);
      // v2 kept the layout under `layout`; v1 and v3 keep the layout itself.
      return readLayout(key === EARLIER[0] && value && typeof value === 'object' ? (value as { layout?: unknown }).layout : value);
    }
  } catch {
    // No storage, or something unreadable in it: the default.
  }
  return DEFAULT_LAYOUT;
}

export function saveLayout(layout: WorkspaceLayout) {
  try {
    localStorage.setItem(KEY, JSON.stringify(layout));
    // Earlier versions' entries go only once this one is saved.
    EARLIER.forEach((key) => localStorage.removeItem(key));
  } catch {
    // Storage is a convenience.
  }
}

/**
 * The registers a user turns on from the View menu, kept as the layout is: in
 * this browser, the user's own, and never in a file. The CSE register (the
 * Claims and evidence tab) is off until the user turns it on (CS11): it comes
 * from a standard few cases follow, and a case that does not follow it never
 * sees it.
 */
export interface Optional {
  cse: boolean;
}

const OPTIONAL_KEY = 'assurance-forge.optional.v1';

export const DEFAULT_OPTIONAL: Optional = { cse: false };

/** A stored choice, checked: anything but `true` is off. */
export function readOptional(value: unknown): Optional {
  const stored = value as Partial<Optional> | null;
  return { cse: !!stored && typeof stored === 'object' && stored.cse === true };
}

export function loadOptional(): Optional {
  try {
    const stored = localStorage.getItem(OPTIONAL_KEY);
    if (stored !== null) return readOptional(JSON.parse(stored));
  } catch {
    // No storage, or something unreadable in it: the default.
  }
  return DEFAULT_OPTIONAL;
}

export function saveOptional(optional: Optional) {
  try {
    localStorage.setItem(OPTIONAL_KEY, JSON.stringify(optional));
  } catch {
    // Storage is a convenience.
  }
}

/**
 * View ▸ Development mode (DL18), kept as the registers a user turns on are:
 * in this browser, the user's own, and never in a file. Off until the user
 * turns it on: what it shows (the review packet, PK6) is for developing and
 * checking the review, not for reviewing.
 */
const DEVELOPMENT_KEY = 'assurance-forge.development.v1';

/** A stored choice, checked: anything but `true` is off. */
export function readDevelopment(value: unknown): boolean {
  return value === true;
}

export function loadDevelopment(): boolean {
  try {
    const stored = localStorage.getItem(DEVELOPMENT_KEY);
    if (stored !== null) return readDevelopment(JSON.parse(stored));
  } catch {
    // No storage, or something unreadable in it: off.
  }
  return false;
}

export function saveDevelopment(on: boolean) {
  try {
    localStorage.setItem(DEVELOPMENT_KEY, JSON.stringify(on));
  } catch {
    // Storage is a convenience.
  }
}

/** A severity the Problems panel filters by (PL8). */
export type SeverityFilter = 'error' | 'warning' | 'info';
/** A source the Problems panel filters by: where to look, not which check found it (PL8). */
export type SourceFilter = 'argument' | 'file' | 'diagram' | 'evidence' | 'glossary' | 'guidelines' | 'review' | 'cse';

export const SEVERITY_FILTERS: readonly SeverityFilter[] = ['error', 'warning', 'info'];
export const SOURCE_FILTERS: readonly SourceFilter[] = ['argument', 'file', 'diagram', 'evidence', 'glossary', 'guidelines', 'review', 'cse'];

/**
 * The Problems panel's filters, kept as the layout is (PL8): what is turned
 * off, so that everything is on at first and a source added later is too.
 */
export interface ProblemFilters {
  severities: SeverityFilter[];
  sources: SourceFilter[];
}

const FILTERS_KEY = 'assurance-forge.problem-filters.v1';

export const DEFAULT_FILTERS: ProblemFilters = { severities: [], sources: [] };

/** Stored filters, checked: what is no filter is dropped. */
export function readProblemFilters(value: unknown): ProblemFilters {
  const stored = value as Partial<Record<keyof ProblemFilters, unknown>> | null;
  if (!stored || typeof stored !== 'object') return DEFAULT_FILTERS;
  const of = <F extends string>(list: unknown, known: readonly F[]): F[] =>
    Array.isArray(list) ? known.filter((each) => list.includes(each)) : [];
  return { severities: of(stored.severities, SEVERITY_FILTERS), sources: of(stored.sources, SOURCE_FILTERS) };
}

export function loadProblemFilters(): ProblemFilters {
  try {
    const stored = localStorage.getItem(FILTERS_KEY);
    if (stored !== null) return readProblemFilters(JSON.parse(stored));
  } catch {
    // No storage, or something unreadable in it: the default.
  }
  return DEFAULT_FILTERS;
}

export function saveProblemFilters(filters: ProblemFilters) {
  try {
    localStorage.setItem(FILTERS_KEY, JSON.stringify(filters));
  } catch {
    // Storage is a convenience.
  }
}
