// Which docks are open, how large, and which stacked views are hidden: the
// viewer's own convenience, kept in this browser only. The page works the
// same without it. DATUM's Workspace changes it; the page only keeps it.

import type { WorkspaceDockId, WorkspaceLayout, WorkspaceMeasure } from '../design';
import type { Language, ThemeChoice } from '../i18n/messages';

type WorkspaceTier = WorkspaceMeasure['tier'];

const KEY = 'assurance-forge.workspace.v3';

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
 * Find's height over the panels under it, in rem, until the user drags it:
 * tall enough for its field and several results. Not kept, as
 * {@link BOTTOM_HEIGHT} is not.
 */
export const FIND_HEIGHT = 24;

/**
 * The layout as the Workspace is given it: the bottom dock at
 * {@link BOTTOM_HEIGHT} and Find at {@link FIND_HEIGHT} where the user set no
 * height. Not at the narrow tier, where every view is in the bottom dock and
 * DATUM sizes it.
 */
export function shownLayout(layout: WorkspaceLayout, tier: WorkspaceTier | null): WorkspaceLayout {
  if (tier === 'narrow') return layout;
  return {
    ...layout,
    size: typeof layout.size.bottom === 'number' ? layout.size : { ...layout.size, bottom: BOTTOM_HEIGHT },
    viewSize: typeof layout.viewSize?.find === 'number' ? layout.viewSize : { ...layout.viewSize, find: FIND_HEIGHT },
  };
}

/**
 * The layout to keep from a change the Workspace makes to the one it was
 * shown: a default height it was given is not the user's, so it is kept
 * as none until they drag it.
 */
export function keptLayout(next: WorkspaceLayout, kept: WorkspaceLayout): WorkspaceLayout {
  const layout = { ...next };
  if (typeof kept.size.bottom !== 'number' && next.size.bottom === BOTTOM_HEIGHT) {
    layout.size = { ...next.size };
    delete layout.size.bottom;
  }
  if (typeof kept.viewSize?.find !== 'number' && next.viewSize?.find === FIND_HEIGHT) {
    layout.viewSize = { ...next.viewSize };
    delete layout.viewSize.find;
  }
  return layout;
}

/**
 * Whether an open panel can be sized now (#1295): a splitter shows. In a
 * narrow and short window the dock is as tall as what it holds, and DATUM
 * hides its splitter; a size set there would only show later, elsewhere.
 */
export function panelsSizable(root: ParentNode = document): boolean {
  return [...root.querySelectorAll('.datum-workspace > .datum-splitter')].some((splitter) => splitter.getClientRects().length > 0);
}

/**
 * Whether the view `id` shows now, as the Workspace last measured it: its
 * dock open, and it the selected tab, a stacked view not hidden, or the
 * only view. Before the first measure, none does.
 */
export function viewShown(measure: WorkspaceMeasure | null, id: string): boolean {
  return measure?.docks.some((dock) => dock.views.some((view) => view.id === id && view.shown)) ?? false;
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
    const stored = localStorage.getItem(KEY);
    if (stored !== null) return readLayout(JSON.parse(stored));
  } catch {
    // No storage, or something unreadable in it: the default.
  }
  return DEFAULT_LAYOUT;
}

export function saveLayout(layout: WorkspaceLayout) {
  try {
    localStorage.setItem(KEY, JSON.stringify(layout));
  } catch {
    // Storage is a convenience.
  }
}

/**
 * The panels View ▸ Panels lists, in its order. Each is on or off for the
 * user, kept as the layout is: in this browser, the user's own, and never in
 * a file. Off, a panel is not in the workspace at all, tab and rail; on, it is
 * in its dock. The diagram is the centre, not a panel, and is always there.
 */
export const PANELS = ['find', 'caseExplorer', 'argumentNavigator', 'elementProperties', 'patternProperties', 'problems', 'glossary', 'evidence', 'guidelines', 'review', 'patterns', 'cse', 'legend'] as const;
export type PanelId = (typeof PANELS)[number];

/**
 * The panels of the pattern editor (pattern templates plan, TP19): in the
 * workspace and in View ▸ Panels only while a pattern file is open. A case's
 * menu does not list them, so the case editor shows nothing of patterns.
 */
export const PATTERN_PANELS: readonly PanelId[] = ['patternProperties'];

/** The panels View ▸ Panels lists: the pattern editor's only for a pattern file. */
export function listedPanels(pattern: boolean): PanelId[] {
  return PANELS.filter((id) => pattern || !PATTERN_PANELS.includes(id));
}

/**
 * The panels off until the user turns them on. The CSE register (the Claims
 * and evidence tab) is (CS11): it comes from a standard few cases follow, and
 * a case that does not follow it never sees it. The Legend is (#1320): it is
 * for a reader who does not know GSN's symbols yet. Find is (#1918): it comes
 * with Ctrl+F, and takes no room until then.
 */
export const OFF_AT_FIRST: readonly PanelId[] = ['find', 'cse', 'legend'];

/**
 * The user's own choices, by panel: only the panels they turned on or off, so
 * that a panel they never chose for follows its default, and a panel added
 * later starts as its default says.
 */
export type PanelChoices = Partial<Record<PanelId, boolean>>;

const PANELS_KEY = 'assurance-forge.panels.v1';

export function isPanel(id: string): id is PanelId {
  return (PANELS as readonly string[]).includes(id);
}

/** Whether a panel is on: the user's choice, or its default. */
export function panelOn(choices: PanelChoices, id: PanelId): boolean {
  return choices[id] ?? !OFF_AT_FIRST.includes(id);
}

/** Stored choices, checked: what is not a known panel with true or false is dropped. */
export function readPanels(value: unknown): PanelChoices {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return {};
  return Object.fromEntries(Object.entries(value).filter(([id, on]) => isPanel(id) && typeof on === 'boolean')) as PanelChoices;
}

/**
 * The choices once View ▸ Panels says which of the panels it `listed` are
 * checked: each whose check differs from whether it is on is the user's
 * choice now. A panel it did not list keeps its choice. The panels turned
 * on come with them, to be shown.
 */
export function choosePanels(choices: PanelChoices, checked: readonly string[], listed: readonly PanelId[] = PANELS): { choices: PanelChoices; turnedOn: PanelId[] } {
  const changed = listed.filter((id) => checked.includes(id) !== panelOn(choices, id));
  if (changed.length === 0) return { choices, turnedOn: [] };
  const next = { ...choices };
  for (const id of changed) next[id] = checked.includes(id);
  return { choices: next, turnedOn: changed.filter((id) => next[id]) };
}

export function loadPanels(): PanelChoices {
  try {
    const stored = localStorage.getItem(PANELS_KEY);
    if (stored !== null) return readPanels(JSON.parse(stored));
  } catch {
    // No storage, or something unreadable in it: the defaults.
  }
  return {};
}

/** Kept only when the user changes a panel: a choice not made is not written. */
export function savePanels(choices: PanelChoices) {
  try {
    localStorage.setItem(PANELS_KEY, JSON.stringify(choices));
  } catch {
    // Storage is a convenience.
  }
}

/**
 * View ▸ Development mode (DL18), kept as the panels a user turns on are:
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

/**
 * View ▸ Draw shared elements once (#996), kept as Development mode is: in
 * this browser, the user's own, and never in a file. Off until the user turns
 * it on: a shared leaf is drawn under each node that uses it.
 */
const SHARED_ONCE_KEY = 'assurance-forge.shared-once.v1';

/** A stored choice, checked: anything but `true` is off. */
export function readSharedOnce(value: unknown): boolean {
  return value === true;
}

export function loadSharedOnce(): boolean {
  try {
    const stored = localStorage.getItem(SHARED_ONCE_KEY);
    if (stored !== null) return readSharedOnce(JSON.parse(stored));
  } catch {
    // No storage, or something unreadable in it: off.
  }
  return false;
}

export function saveSharedOnce(on: boolean) {
  try {
    localStorage.setItem(SHARED_ONCE_KEY, JSON.stringify(on));
  } catch {
    // Storage is a convenience.
  }
}

// Read before the first render so a returning presenter never flashes the list.
const HIDE_RECENT_KEY = 'assurance-forge.hide-recent.v1';

export function loadHideRecent(): boolean {
  try {
    return localStorage.getItem(HIDE_RECENT_KEY) === 'true';
  } catch {
    return false;
  }
}

export function saveHideRecent(on: boolean): boolean {
  try {
    localStorage.setItem(HIDE_RECENT_KEY, String(on));
    return true;
  } catch {
    return false;
  }
}

/** A severity the Problems panel filters by (PL8). */
export type SeverityFilter = 'error' | 'warning' | 'info';

export const SEVERITY_FILTERS: readonly SeverityFilter[] = ['error', 'warning', 'info'];

/**
 * The Problems panel's filters, kept as the layout is (PL8, PF4): the
 * severities turned off, so that everything is on at first, and the kinds
 * hidden, each a problem's code (PF2). Never in a file.
 */
export interface ProblemFilters {
  severities: SeverityFilter[];
  kinds: string[];
}

const FILTERS_KEY = 'assurance-forge.problem-filters.v2';

export const DEFAULT_FILTERS: ProblemFilters = { severities: [], kinds: [] };

/** What a kind kept may be: a code as the core sends one, never anything longer. */
const KIND = /^[A-Za-z][A-Za-z0-9-]{0,63}$/;

/** The most kinds kept: far more than the codes there are. */
const MOST_KINDS = 500;

/** Stored filters, checked: what is no filter is dropped, a kind given twice is one. */
export function readProblemFilters(value: unknown): ProblemFilters {
  const stored = value as Partial<Record<keyof ProblemFilters, unknown>> | null;
  if (!stored || typeof stored !== 'object') return DEFAULT_FILTERS;
  const severities = Array.isArray(stored.severities) ? SEVERITY_FILTERS.filter((each) => (stored.severities as unknown[]).includes(each)) : [];
  const kinds = Array.isArray(stored.kinds)
    ? [...new Set(stored.kinds.filter((each): each is string => typeof each === 'string' && KIND.test(each)))].slice(0, MOST_KINDS)
    : [];
  return { severities, kinds };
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

/**
 * View > Appearance: the theme and the language chosen (#2032), null where
 * none was. public/splash.js reads the same two before the application's
 * script is there, so the splash starts in them: the names and the values are
 * held equal by e2e/startup.spec.ts.
 */
const THEME_KEY = 'assurance-forge.theme.v1';
const LANGUAGE_KEY = 'assurance-forge.language.v1';

function kept<Choice extends string>(key: string, choices: readonly Choice[]): Choice | null {
  try {
    const stored = localStorage.getItem(key);
    return choices.find((choice) => choice === stored) ?? null;
  } catch {
    return null;
  }
}

function keep(key: string, choice: string) {
  try {
    localStorage.setItem(key, choice);
  } catch {
    // Storage is a convenience.
  }
}

export const loadTheme = () => kept<ThemeChoice>(THEME_KEY, ['system', 'light', 'dark']);
export const saveTheme = (theme: ThemeChoice) => keep(THEME_KEY, theme);
export const loadLanguage = () => kept<Language>(LANGUAGE_KEY, ['en', 'ja']);
export const saveLanguage = (language: Language) => keep(LANGUAGE_KEY, language);
