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
//    it: the row selected there, else the first Tab stop;
// 3. where its panel has gone, as where the window's width moves it to
//    another dock (#1243): the same control drawn anew, else the panel's tab
//    or button, else the diagram. DATUM's docks keep their elements for
//    another panel, so what is left of a panel is asked which it shows;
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
/** A panel among others of its dock, as DATUM's Workspace draws it: under its tab, or in its stack. */
const TABBED = '.datum-workspace-tabs [role="tabpanel"]';
const STACKED = '.datum-workspace-stack-view[data-view]';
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
  /** What it is called: the same control drawn anew has the same name. */
  name: string | null;
  /** The parts of the page round it, up to its panel, the nearest first. */
  round: Element[];
  /** Its panel, where it is one among others of its dock. */
  view: string | null;
}

/** The last element with the focus, or pressed, outside every menu and dialog. */
let outside: Place | null = null;
/** Safari gives a button pressed no focus, but what holds it: what is pressed is remembered until a key is. */
let pressed: HTMLElement | null = null;

function remember(element: HTMLElement) {
  outside = { element, name: nameOf(element), round: partsRound(element), view: viewOf(element) };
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

/** The panel `element` is in, where it is one among others of its dock; null elsewhere. */
function viewOf(element: Element): string | null {
  const tab = element.closest(TABBED)?.getAttribute('aria-labelledby');
  return tab ? tab.slice(tab.lastIndexOf('-tab-') + '-tab-'.length) : (element.closest(STACKED)?.getAttribute('data-view') ?? null);
}

/** What `element` is, and is called; null for one its words do not name. */
function nameOf(element: Element): string | null {
  const words = element.getAttribute('aria-label') ?? element.textContent?.trim();
  return words ? `${element.getAttribute('role') ?? element.tagName} ${words}` : null;
}

/** The tab of the panel `view`, or the button that shows it, where it is not shown. */
function showsView(view: string): HTMLElement | null {
  const ways = [...document.querySelectorAll('.datum-workspace [role="tab"], .datum-workspace [data-workspace-rail-view], .datum-workspace [data-workspace-show-view]')];
  const its = (way: Element) => way.id.endsWith(`-tab-${view}`) || [way.getAttribute('data-workspace-rail-view'), way.getAttribute('data-workspace-show-view')].includes(view);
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
  return { from: [...over, ...(outside ? [outside.element] : [])], place: outside };
}

/** Where the focus goes back to, by the order above; null where nothing on the page takes it. */
function placeFor({ from, place }: Origin): HTMLElement | null {
  const there = from.find(takesFocus);
  if (there) return there;
  if (place) {
    // Its panel is the last part round it: there, and still the same one.
    const panel = place.round[place.round.length - 1];
    if (panel?.isConnected && viewOf(panel) === place.view) {
      for (const part of place.round) {
        const stop = part.isConnected ? tabStop(part) : null;
        if (stop) return stop;
      }
    } else {
      // One control of its name is the same one, drawn anew; of two, neither is known to be.
      const anew = [...document.querySelectorAll(`.datum-workspace :is(${FOCUSABLE})`)].filter((each) => place.name !== null && nameOf(each) === place.name).filter(takesFocus);
      const again = anew.length === 1 ? anew[0] : place.view === null ? null : showsView(place.view);
      if (again) return again;
    }
  }
  const diagram = document.querySelector('canvas.af-canvas');
  return takesFocus(diagram) ? diagram : ([...document.querySelectorAll('main')].map(tabStop).find((each) => each !== null) ?? null);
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
    // Nothing has it, or what holds the button that was pressed, as Safari leaves it, a dialog too.
    if (lost() || (held !== place && held?.contains(place))) {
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
