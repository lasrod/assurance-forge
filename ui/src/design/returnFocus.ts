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
// 2. where that has gone, the part of its panel round it that is still
//    there: its Tab stop, such as a tree's selected row;
// 3. where its panel has gone too, the diagram;
// 4. with no case open, the page's first button, the welcome page's.
//
// What opened it can go after it got the focus, as an accepted proposal's
// Accept does once the review is read again: that is watched for until the
// focus moves, or the pointer is pressed.

import { useLayoutEffect, useRef } from 'react';

const OVERLAY = '.datum-popover, .datum-dialog';
const FOCUSABLE = 'a[href], button, input, select, textarea, [tabindex]';
/** What holds every panel: past these, an ancestor says nothing of where the person was. */
const WHOLE = '.datum-workspace, main, .datum-app, body';

/** Where a dialog was opened from. */
interface Origin {
  /** The control, and, where it was in another dialog or a menu, the one outside them. */
  from: HTMLElement[];
  /** The parts of the page round the last of them, the nearest first, as they were then. */
  round: Element[];
}

/** The last element with the focus, or pressed, outside every menu and dialog, and what was round it. */
let outside: { element: HTMLElement; round: Element[] } | null = null;
/** Safari gives a button pressed no focus, but what holds it: what is pressed is remembered until a key is. */
let pressed: HTMLElement | null = null;

function remember(element: HTMLElement) {
  outside = { element, round: partsRound(element) };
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
      const at = event.target instanceof Element && !event.target.closest(OVERLAY) ? event.target.closest<HTMLElement>(FOCUSABLE) : null;
      if (!at || at.matches(':disabled')) return;
      pressed = at;
      remember(at);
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

/** The first Tab stop in `part`. */
function tabStop(part: Element): HTMLElement | null {
  return [...part.querySelectorAll<HTMLElement>(FOCUSABLE)].find((each) => each.tabIndex >= 0 && takesFocus(each)) ?? null;
}

/** Where the focus is now, or was last outside every overlay: what a dialog opening now was opened from. */
function originNow(): Origin {
  const at = document.activeElement;
  const over = at instanceof HTMLElement && at.closest(OVERLAY) ? [at] : [];
  return { from: [...over, ...(outside ? [outside.element] : [])], round: outside?.round ?? [] };
}

/** Where the focus goes back to, by the order above; null where nothing on the page takes it. */
function placeFor({ from, round }: Origin): HTMLElement | null {
  const there = from.find(takesFocus);
  if (there) return there;
  const panel = round.filter((part) => part.isConnected);
  for (const part of panel) {
    const stop = tabStop(part);
    if (stop) return stop;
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
    // Nothing has it, or what holds the button that was pressed, as Safari leaves it.
    if (lost() || (held !== place && held?.contains(place) && held.closest(OVERLAY) === null)) {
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
