// Until DATUM's Workspace keeps the focus in the view that held it when a
// resize regroups the docks (#1118): its stand-in. DATUM rescues focus lost
// to the page on a tier change, onto the first dock's selected tab; this
// chooses the view that held it, wherever the new tier puts it, and focuses
// the same control there, or the view's own place to start. A closed dock
// is not opened for it, and focus on a rail is left to DATUM's rescue.

import { useEffect, useRef, type RefObject } from 'react';
import type { WorkspaceHandle, WorkspaceMeasure } from '@assurance-forge/datum-react';

type Tier = WorkspaceMeasure['tier'];

/**
 * What held focus in a view: the view, and the control, as itself and by
 * what finds it again once the view is drawn anew: its test id, its role
 * (or its element's name, for a native control) and its words. A text
 * field's caret is read from the element itself when it is restored, also
 * once it is drawn no more: it is where the user left it.
 */
export interface HeldFocus {
  view: string;
  element: Element;
  testId: string | null;
  role: string;
  text: string;
  /** Which of the controls alike it was, in their order: of two tree items for one element, the second. */
  index: number;
}

const root = () => document.querySelector<HTMLElement>('.datum-workspace');

/** The view `element` is in, as `measure` says the workspace shows it now; null outside the docks. */
export function viewHolding(element: Element | null, measure: WorkspaceMeasure): string | null {
  const workspace = root();
  if (!element || !workspace?.contains(element)) return null;
  const stacked = element.closest<HTMLElement>('.datum-workspace-stack-view[data-view]');
  if (stacked && workspace.contains(stacked)) return stacked.dataset.view ?? null;
  const dock = element.closest<HTMLElement>('.datum-workspace-dock[data-dock]');
  if (!dock || !workspace.contains(dock)) return null;
  // A dock of tabs, or of one view, shows one at a time.
  const shown = measure.docks.find((each) => each.id === dock.dataset.dock)?.views.filter((view) => view.shown) ?? [];
  return shown.length === 1 ? shown[0]!.id : null;
}

/** Where the view `view` is drawn: its block in a stack, or its dock, tabs and all. */
function viewPlace(view: string, measure: WorkspaceMeasure): HTMLElement | null {
  const workspace = root();
  if (!workspace) return null;
  const stacked = [...workspace.querySelectorAll<HTMLElement>('.datum-workspace-stack-view[data-view]')].find((each) => each.dataset.view === view);
  if (stacked) return stacked;
  const dock = measure.docks.find((each) => each.views.some((shown) => shown.id === view && shown.shown));
  return dock ? workspace.querySelector<HTMLElement>(`:scope > .datum-workspace-dock[data-dock="${dock.id}"]`) : null;
}

/** What a control says: its label, its field's label, or its text. */
function words(element: Element): string {
  const labelled = element.getAttribute('aria-labelledby');
  const label =
    element.getAttribute('aria-label') ??
    (labelled ? labelled.split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join(' ') : null) ??
    ((element as HTMLInputElement).labels?.[0]?.textContent || null) ??
    // Not a field's text, which typing changes.
    (isField(element) ? null : element.textContent);
  return (label ?? '').trim();
}

const isField = (element: Element) => element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement || element instanceof HTMLSelectElement;

const roleOf = (element: Element) => element.getAttribute('role') ?? element.tagName.toLowerCase();

/** What finds `element` again in `view`, drawn at `place`. */
export function heldFocus(view: string, element: Element, place: HTMLElement | null): HeldFocus {
  const held = { view, element, testId: element.getAttribute('data-testid'), role: roleOf(element), text: words(element), index: 0 };
  return { ...held, index: Math.max(0, place ? alike(place, held).indexOf(element as HTMLElement) : 0) };
}

/** The caret of `from`, a text field, put in `to`, the same field drawn anew, while it holds the same text. */
function keepCaret(from: Element, to: Element | null) {
  const field = (element: Element | null) => (element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement ? element : null);
  const [was, now] = [field(from), field(to)];
  if (!was || !now || was === now || was.value !== now.value) return;
  try {
    if (was.selectionStart !== null && was.selectionEnd !== null) now.setSelectionRange(was.selectionStart, was.selectionEnd, was.selectionDirection ?? undefined);
  } catch {
    // A field of a type with no caret.
  }
}

/** Whether `element` is the control `held` names: itself, or one drawn anew in its place. */
export function sameControl(element: Element | null, held: HeldFocus): boolean {
  if (!element) return false;
  if (element === held.element) return true;
  return roleOf(element) === held.role && element.getAttribute('data-testid') === held.testId && words(element) === held.text;
}

const FOCUSABLE = 'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';
/** What can take focus, by Tab or by a script: a roving item too. */
const TAKES_FOCUS = 'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]';

/** The controls in `place` that are the control `held` names, in their order. */
function alike(place: HTMLElement, held: Omit<HeldFocus, 'index'>): HTMLElement[] {
  return [...place.querySelectorAll<HTMLElement>(held.testId ? `[data-testid="${CSS.escape(held.testId)}"]` : TAKES_FOCUS)].filter(
    (each) => each.matches(TAKES_FOCUS) && roleOf(each) === held.role && each.getAttribute('data-testid') === held.testId && words(each) === held.text,
  );
}

/**
 * The controls in `place` to focus for `held`, the first that takes it:
 * the same control, its tab included, at its place among those alike; else
 * the item a list or a tree keeps its Tab stop on; else the first control
 * in the view's body, not its header's Hide.
 */
export function focusTargets(place: HTMLElement, held: HeldFocus): HTMLElement[] {
  const same = alike(place, held);
  const body = place.querySelector<HTMLElement>('[role="tabpanel"]') ?? place.querySelector<HTMLElement>('.datum-panel-body') ?? place;
  return [
    same[held.index],
    ...same,
    body.querySelector<HTMLElement>('[role="treeitem"][tabindex="0"], [role="option"][tabindex="0"], [role="row"][tabindex="0"]'),
    body.querySelector<HTMLElement>(FOCUSABLE),
  ].filter((each): each is HTMLElement => each !== null && each !== undefined);
}

/** How many measures a restore waits for its view to be drawn. */
const WAIT = 3;

/**
 * Keeps focus in the view that held it across a resize that regroups the
 * docks (#1118, WCAG 2.4.3): that view's tab is chosen and focus goes back
 * to the same control in it. Nothing is done when focus stayed on the
 * control, was not in a view, or was lost to the page before the resize.
 */
export function useWorkspaceFocusKept(workspace: RefObject<WorkspaceHandle | null>, measure: WorkspaceMeasure | null) {
  const measured = useRef(measure);
  measured.current = measure;
  // What held focus at each tier, as last seen at it: the tier's own, so that
  // the focus DATUM moves once the tier has changed does not replace it.
  const held = useRef<Partial<Record<Tier, HeldFocus | null>>>({});
  const tier = useRef<Tier | null>(null);
  const restoring = useRef<{ held: HeldFocus; waits: number } | null>(null);
  const moving = useRef(false);
  const keepRef = useRef<(target: Element | null) => void>(() => {});

  useEffect(() => {
    /** Notes what `target` holds, at the tier drawn, while the measure is of that tier: not while a tier is being drawn. */
    const keep = (target: Element | null) => {
      const now = measured.current;
      const at = root()?.dataset.tier as Tier | undefined;
      if (!now || !at || at !== now.tier) return;
      const view = viewHolding(target, now);
      held.current[at] = view && target ? heldFocus(view, target, viewPlace(view, now)) : null;
    };
    keepRef.current = keep;
    const onFocus = (event: FocusEvent) => {
      // Focus moved by anything but this restore: the restore is not wanted now.
      if (!moving.current && root()?.dataset.tier === measured.current?.tier) restoring.current = null;
      keep(event.target instanceof Element ? event.target : null);
    };
    const onAct = () => (restoring.current = null);
    document.addEventListener('focusin', onFocus);
    document.addEventListener('pointerdown', onAct, true);
    document.addEventListener('keydown', onAct, true);
    return () => {
      document.removeEventListener('focusin', onFocus);
      document.removeEventListener('pointerdown', onAct, true);
      document.removeEventListener('keydown', onAct, true);
    };
  }, []);

  useEffect(() => {
    if (!measure) return;
    const before = tier.current;
    tier.current = measure.tier;
    if (before !== null && before !== measure.tier) {
      // A restore still waiting, through two tiers in a row, goes on to the next.
      const was = restoring.current?.held ?? held.current[before] ?? null;
      restoring.current = null;
      const active = document.activeElement;
      // DATUM moves focus only when the workspace held it: focus on the page
      // now was lost before the resize, and is not taken back.
      const rescued = active !== null && active !== document.body && (root()?.contains(active) ?? false);
      if (was && rescued && !sameControl(active, was)) {
        const dock = measure.docks.find((each) => each.views.some((view) => view.id === was.view));
        // Never a dock the user closed, nor a view they hid in a stack: its rail is there.
        const hidden = root()?.querySelector(`[data-workspace-show-view="${CSS.escape(was.view)}"]`);
        if (dock?.open && !hidden) {
          restoring.current = { held: was, waits: WAIT };
          if (!dock.views.some((view) => view.id === was.view && view.shown)) workspace.current?.showView(was.view);
        }
      }
    }
    const wanted = restoring.current;
    const place = wanted ? viewPlace(wanted.held.view, measure) : null;
    if (wanted && place) {
      restoring.current = null;
      moving.current = true;
      const target = focusTargets(place, wanted.held).find((each) => {
        each.focus();
        return document.activeElement === each;
      });
      moving.current = false;
      if (target) keepCaret(wanted.held.element, target);
    } else if (wanted) {
      // Its view drawn at a measure soon, or never: then given up.
      wanted.waits -= 1;
      if (wanted.waits <= 0) restoring.current = null;
    }
    // Again with this measure, whose views a tab chosen since may have changed.
    else keepRef.current(document.activeElement);
  }, [measure, workspace]);
}
