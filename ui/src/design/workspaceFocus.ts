// Until DATUM's Workspace keeps the focus in the view that held it when a
// resize regroups the docks (#1118): its stand-in. DATUM rescues focus lost
// to the page on a tier change, onto the first dock's selected tab; this
// chooses the view that held it, wherever the new tier puts it, and focuses
// the same control there, or the view's own place to start.

import { useEffect, useRef, type RefObject } from 'react';
import type { WorkspaceHandle, WorkspaceMeasure } from '@assurance-forge/datum-react';

type Tier = WorkspaceMeasure['tier'];

/** What held focus in a view: the view, and the control by its role and words, to find it again once the view is drawn anew. */
export interface HeldFocus {
  view: string;
  role: string | null;
  text: string;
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

/** Where the view `view` is drawn: its block in a stack, its tab's panel, or its dock alone. */
function viewPlace(view: string, measure: WorkspaceMeasure): HTMLElement | null {
  const workspace = root();
  if (!workspace) return null;
  const stacked = [...workspace.querySelectorAll<HTMLElement>('.datum-workspace-stack-view[data-view]')].find((each) => each.dataset.view === view);
  if (stacked) return stacked;
  const dock = measure.docks.find((each) => each.views.some((shown) => shown.id === view && shown.shown));
  const block = dock ? workspace.querySelector<HTMLElement>(`:scope > .datum-workspace-dock[data-dock="${dock.id}"]`) : null;
  return block?.querySelector<HTMLElement>('[role="tabpanel"]') ?? block ?? null;
}

const words = (element: Element) => (element.getAttribute('aria-label') ?? element.textContent ?? '').trim();

const FOCUSABLE = 'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

/**
 * The control in `place` to focus for `held`: the one of the same role and
 * words, else the item a list or a tree keeps its Tab stop on, else the
 * first control there.
 */
export function focusTarget(place: HTMLElement, held: HeldFocus): HTMLElement | null {
  if (held.role) {
    const same = [...place.querySelectorAll<HTMLElement>(`[role="${held.role}"]`)].find((each) => words(each) === held.text);
    if (same) return same;
  }
  return (
    place.querySelector<HTMLElement>('[role="treeitem"][tabindex="0"], [role="option"][tabindex="0"], [role="row"][tabindex="0"]') ??
    place.querySelector<HTMLElement>(FOCUSABLE)
  );
}

/**
 * Keeps focus in the view that held it across a resize that regroups the
 * docks (#1118, WCAG 2.4.3): that view's tab is chosen and focus goes back
 * inside it. Nothing is done when focus stayed in the view, or was not in one.
 */
export function useWorkspaceFocusKept(workspace: RefObject<WorkspaceHandle | null>, measure: WorkspaceMeasure | null) {
  const measured = useRef(measure);
  measured.current = measure;
  // What held focus at each tier, as last seen at it: the tier's own, so that
  // the focus DATUM moves once the tier has changed does not replace it.
  const held = useRef<Partial<Record<Tier, HeldFocus | null>>>({});
  const tier = useRef<Tier | null>(null);
  const restoring = useRef<HeldFocus | null>(null);
  /** Notes what `target` holds, at the tier drawn, while the measure is of that tier: not while a tier is being drawn. */
  const keep = (target: Element | null) => {
    const now = measured.current;
    const at = root()?.dataset.tier as Tier | undefined;
    if (!now || !at || at !== now.tier) return;
    const view = viewHolding(target, now);
    held.current[at] = view && target ? { view, role: target.getAttribute('role'), text: words(target) } : null;
  };

  useEffect(() => {
    const onFocus = (event: FocusEvent) => keep(event.target instanceof Element ? event.target : null);
    // Until its view is drawn, which may take more than one measure; never once the user acts.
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
      const was = held.current[before] ?? null;
      restoring.current = was && viewHolding(document.activeElement, measure) !== was.view ? was : null;
      // Its tab chosen, wherever this tier holds it; drawn at the next measure.
      if (restoring.current && !measure.docks.some((dock) => dock.views.some((view) => view.id === was!.view && view.shown))) {
        workspace.current?.showView(restoring.current.view);
        return;
      }
    }
    const wanted = restoring.current;
    const place = wanted ? viewPlace(wanted.view, measure) : null;
    if (wanted && place) {
      restoring.current = null;
      focusTarget(place, wanted)?.focus();
    }
    // Again with this measure, whose views a tab chosen since may have changed.
    else if (!wanted) keep(document.activeElement);
  }, [measure, workspace]);
}
