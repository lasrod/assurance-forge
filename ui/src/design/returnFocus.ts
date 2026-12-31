// Where the focus goes as a dialog closes (#1242, WCAG 2.4.3): the one way,
// for every dialog, in the stand-in of DATUM's Dialog beside this file.
// DATUM gives the focus back to what had it as the dialog opened, and, where
// that has gone, to the dialog's `returnFocus`, or to nothing without one
// (DATUM decisions/0055): a context menu's item has always gone, and so had
// what opened a dialog that then removed it. In this order:
//
// 1. what opened it: the control in the dialog it was opened over, else the
//    last one with the focus, or pressed, outside every menu and dialog: the
//    Case Explorer's row, the diagram, the menu bar's title, a button;
// 2. where that has gone and its panel is still there, what is left round
//    it: the row chosen there, else the first Tab stop;
// 3. where the window's width has moved its panel to another dock (#1243),
//    the same control drawn anew there, else the panel's Tab stop as in 2;
//    and where the panel is not shown any more, its tab, or the button that
//    shows it, or, where the application has shown another in its place, as
//    Review once an agent is asked, that one's tab; else the diagram,
//    or the contract table that covers it. DATUM's docks keep their elements for another panel, so an element is asked which panel it shows
//    (`PANEL_OF`, which the application's panels are drawn with);
// 4. with no case open, the page's first button, the welcome page's.
//
// What opened it can go after it got the focus, as an accepted proposal's
// Accept does once the review is read again: that is watched for until the
// focus moves, or the pointer is pressed.

import { useLayoutEffect, useRef } from 'react';

const OVERLAY = '.datum-popover, .datum-dialog';
const FOCUSABLE = 'a[href], button, input, select, textarea, [tabindex]';
/** What holds more than one panel: from these on, an ancestor says nothing of where the person was. */
const WHOLE = '.datum-workspace-tabs, .datum-workspace-stack, .datum-workspace-dock, .datum-workspace, main, .datum-app, body';
/** The attribute that names a panel, on what is round its content. */
export const PANEL_OF = 'data-af-panel';
/** DATUM's element for whichever of a dock's panels is shown, which can have the focus itself. */
const TAB_PANEL = '[role="tabpanel"]';
/** The row chosen in a list, a tree or a table: where a person was in it. */
const CHOSEN = ':is([role="option"], [role="treeitem"], [role="row"])[aria-selected="true"]';

/** Where a dialog was opened from. */
interface Origin {
  /** The control, and, where it was in another dialog or a menu, the one outside them. */
  from: HTMLElement[];
  /** What was round the last of them; null before anything had the focus. */
  place: Place | null;
}

/** An element outside every menu and dialog, and where it was then. */
interface Place {
  element: HTMLElement;
  /** What it is called, where that names it alone in its panel: the same control drawn anew has that name. */
  name: string | null;
  /** The parts of the page round it, up to its panel, the nearest first. */
  round: Element[];
  /** The panel it is in; null in none, as on the diagram. */
  panel: string | null;
  /** How DATUM's Workspace arranged its docks then, by the window's width. */
  tier: string | null;
}

/** The last element with the focus, or pressed, outside every menu and dialog. */
let outside: Place | null = null;
/** Safari gives a button pressed no focus, but what holds it: what is pressed is remembered until a key is. */
let pressed: HTMLElement | null = null;

function remember(element: HTMLElement) {
  outside = { element, name: null, round: partsRound(element), panel: panelOf(element), tier: tierNow() };
}

if (typeof document !== 'undefined') {
  document.addEventListener(
    'focusin',
    (event) => {
      const at = event.target;
      if (!(at instanceof HTMLElement) || at.closest(OVERLAY)) return;
      if (pressed?.isConnected && at !== pressed && at.contains(pressed)) return;
      pressed = null;
      remember(at);
    },
    true,
  );
  document.addEventListener(
    'pointerdown',
    (event) => {
      pressed = null;
      const at = event.target instanceof Element ? event.target.closest<HTMLElement>(FOCUSABLE) : null;
      const over = at?.closest(OVERLAY);
      if (!at || at.matches(':disabled') || over?.matches('.datum-popover')) return;
      pressed = at;
      if (!over) remember(at);
    },
    true,
  );
  // A key says where the person is: a press can leave the focus where it was, as one on a tree's open and close mark does.
  document.addEventListener(
    'keydown',
    () => {
      pressed = null;
      const at = document.activeElement;
      if (at instanceof HTMLElement && at.matches(FOCUSABLE) && !at.closest(OVERLAY)) remember(at);
    },
    true,
  );
}

/** The parts of the page round `element`, up to its panel. */
function partsRound(element: Element): Element[] {
  const parts: Element[] = [];
  for (let at = element.parentElement; at && !at.matches(WHOLE); at = at.parentElement) parts.push(at);
  return parts;
}

/** The panel `element` is in, is the tab of, or, a dock's element, shows now; null for none. */
function panelOf(element: Element): string | null {
  const round = element.closest(`[${PANEL_OF}]`) ?? (element.matches(TAB_PANEL) ? element.querySelector(`[${PANEL_OF}]`) : null);
  if (round) return round.getAttribute(PANEL_OF);
  const tab = element.matches('.datum-workspace [role="tab"]') ? element.id : '';
  return tab.includes('-tab-') ? tab.slice(tab.lastIndexOf('-tab-') + '-tab-'.length) : null;
}

const tierNow = () => document.querySelector('.datum-workspace')?.getAttribute('data-tier') ?? null;

/** The tab of the panel drawn now where `place` was, the docks being as they were. */
function inItsPlace({ round, tier }: Place): HTMLElement | null {
  const holder = tier === tierNow() ? round.find((part) => part.isConnected && part.matches(TAB_PANEL)) : undefined;
  const tab = document.getElementById(holder?.getAttribute('aria-labelledby') ?? '');
  return takesFocus(tab) ? tab : null;
}

/** What is round the content of `panel`, where it is drawn. */
const drawn = (panel: string) => document.querySelector(`[${PANEL_OF}="${panel}"]`);

/** What `element` is, and is called; null for one its words do not name. */
function nameOf(element: Element): string | null {
  const words = element.getAttribute('aria-label') ?? element.textContent?.trim();
  return words ? `${element.getAttribute('role') ?? element.tagName} ${words}` : null;
}

/** The controls of `part` called `name`. */
const called = (part: Element, name: string) => [...part.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((each) => nameOf(each) === name);

/** The tab of `panel`, or the button that shows it, where it is not shown. */
function showsPanel(panel: string): HTMLElement | null {
  const ways = [...document.querySelectorAll('.datum-workspace [role="tab"], .datum-workspace [data-workspace-rail-view], .datum-workspace [data-workspace-show-view]')];
  const its = (way: Element) => panelOf(way) === panel || [way.getAttribute('data-workspace-rail-view'), way.getAttribute('data-workspace-show-view')].includes(panel);
  return ways.filter(its).find(takesFocus) ?? null;
}

/** Whether `element` takes the focus now: in the page and shown, not disabled, nor behind a dialog. */
function takesFocus(element: Element | null): element is HTMLElement {
  return (
    element instanceof HTMLElement &&
    element.isConnected &&
    element.matches(FOCUSABLE) &&
    !element.matches(':disabled') &&
    !element.closest('[inert], [hidden], [aria-hidden="true"]') &&
    (element.checkVisibility?.({ visibilityProperty: true }) ?? true)
  );
}

/** The Tab stop in `part` where a person was: the row chosen, else the first. */
function tabStop(part: Element): HTMLElement | null {
  const stops = [...part.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((each) => each.tabIndex >= 0 && takesFocus(each));
  return stops.find((each) => each.matches(CHOSEN)) ?? stops[0] ?? null;
}

/** Where the focus is now, or was last outside every overlay: what a dialog opening now was opened from. */
function originNow(): Origin {
  const at = document.activeElement;
  const over = at instanceof HTMLElement && at.closest(OVERLAY) ? [pressed && at.contains(pressed) ? pressed : at] : [];
  if (outside?.panel != null) {
    const [name, panel] = [nameOf(outside.element), drawn(outside.panel)];
    outside.name = name !== null && panel !== null && called(panel, name).length === 1 ? name : null;
  }
  return { from: [...over, ...(outside ? [outside.element] : [])], place: outside && { ...outside } };
}

/** Where the focus goes back to, by the order above; null where nothing on the page takes it. */
function placeFor({ from, place }: Origin): HTMLElement | null {
  const there = from.find((each) => takesFocus(each) && (each !== place?.element || panelOf(each) === place.panel));
  if (there) return there;
  const panel = place?.panel != null ? drawn(place.panel) : null;
  if (place && (place.panel === null || (panel !== null && place.round.includes(panel)))) {
    for (const part of place.round) {
      const stop = part.isConnected ? tabStop(part) : null;
      if (stop) return stop;
    }
  } else if (place?.panel != null) {
    const anew = panel && place.name !== null ? called(panel, place.name).filter(takesFocus) : [];
    const again = anew.length === 1 ? anew[0] : panel ? tabStop(panel) : (inItsPlace(place) ?? showsPanel(place.panel));
    if (again) return again;
  }
  // The diagram's canvas, whose host takes its focus (#1293).
  const diagram = document.querySelector('.af-canvas-host');
  if (takesFocus(diagram)) return diagram;
  // The contract table covers it (#1256).
  const table = document.querySelector('.af-contract-table');
  return (table && tabStop(table)) ?? ([...document.querySelectorAll('main')].map(tabStop).find((each) => each !== null) ?? null);
}

/** Does `then` once a dialog that has just gone has given the focus back, so that what it does with the focus comes last. */
export function afterReturn(then: () => void) {
  const wait = (frames: number) => void requestAnimationFrame(() => (frames === 0 ? then() : wait(frames - 1)));
  wait(SETTLED);
}

/** Whether nothing has the focus. */
const lost = () => document.activeElement === null || document.activeElement === document.body;

/** The frames after which DATUM has given the focus back: the one after the dialog went, and one for what that drew. */
const SETTLED = 2;

/**
 * Once a dialog opened from `origin` has gone: gives the focus a place where
 * nothing has it, then, and again if what has it leaves the page, until it
 * moves or the pointer is pressed.
 */
function keepFocus(origin: Origin) {
  let held: Element | null = null;
  let frame = 0;
  const watch = new MutationObserver(() => {
    if (held?.isConnected !== false || frame !== 0) return;
    // A frame later, for what the page itself does with the focus then.
    frame = requestAnimationFrame(() => {
      frame = 0;
      give();
    });
  });
  const stop = () => {
    cancelAnimationFrame(frame);
    watch.disconnect();
    document.removeEventListener('focusin', moved, true);
    document.removeEventListener('pointerdown', stop, true);
  };
  const moved = (event: FocusEvent) => {
    if (event.target !== held) stop();
  };
  const give = () => {
    const place = placeFor(origin);
    held = document.activeElement;
    // Nothing has it; or what holds the button that was pressed, as Safari
    // leaves it, a dialog too; or a dock's element that had it, and shows
    // another panel now.
    const another = held?.matches(TAB_PANEL) && origin.place?.panel != null && panelOf(held) !== origin.place.panel;
    if (lost() || (held !== place && (held?.contains(place) || another))) {
      held = place;
      place?.focus();
    }
    // In another dialog, or the page's own choice since: that has it from now on.
    if (held === null || held.closest(OVERLAY)) stop();
  };
  const settle = (frames: number) => {
    frame = requestAnimationFrame(() => {
      if (frames > 1) return settle(frames - 1);
      frame = 0;
      give();
      if (held === null || held.closest(OVERLAY)) return;
      document.addEventListener('focusin', moved, true);
      document.addEventListener('pointerdown', stop, true);
      watch.observe(document.body, { childList: true, subtree: true });
    });
  };
  settle(SETTLED);
}

/**
 * A dialog's `returnFocus`: where it was opened from, remembered as it opens,
 * and kept to once it has closed, by the order this file's head says.
 */
export function useReturnFocus(open: boolean): () => HTMLElement | null {
  // Read as it renders open, before the focus goes into it, as DATUM does.
  const origin = useRef<Origin | null>(null);
  const was = useRef(false);
  if (open && !was.current) origin.current = originNow();
  was.current = open;
  useLayoutEffect(() => {
    if (!open) return;
    const from = origin.current;
    return () => {
      if (from) keepFocus(from);
    };
  }, [open]);
  return () => (origin.current ? placeFor(origin.current) : null);
}
