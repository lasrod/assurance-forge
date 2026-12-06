// The stand-in for an unavailable control's reason (UT4 of
// docs/roadmap/ui-text.md), which DATUM does not have yet: where its bubble
// goes beside the control, its timing on hover, and the rule that one is
// open at a time. When DATUM has it, this file goes with Unavailable.tsx and
// MenuItem.tsx, which uses it for a menu item's reason (UT5).

import { useCallback, useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode, type RefObject } from 'react';

/** DATUM's tooltip delay: how long the pointer rests on a control before its tip opens. */
export const TIP_DELAY = 600;
/** DATUM's: long enough to move the pointer onto the tip, which keeps it open (WCAG 1.4.13). */
export const TIP_CLOSE_DELAY = 200;
/** Its gap from the control. */
const GAP = 4;
/** DATUM's overlay margin, `--datum-space-8`: how near it comes to the window's edge. */
const EDGE = 8;

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * Where a bubble of `size` goes for a control at `anchor` in a window of
 * `room`: below it and start-aligned; above it where it does not fit below;
 * kept in the window.
 */
export function placeBelow(anchor: Box, size: { width: number; height: number }, room: { width: number; height: number }): { x: number; y: number } {
  const below = anchor.y + anchor.height + GAP;
  const y = below + size.height <= room.height - EDGE ? below : Math.max(EDGE, anchor.y - GAP - size.height);
  const x = Math.min(Math.max(EDGE, anchor.x), room.width - EDGE - size.width);
  return { x: Math.max(EDGE, x), y };
}

/**
 * Where a bubble of `size` goes beside a menu item at `item`, in the menu at
 * `menu`: past the menu's end edge, level with the item, as DATUM places a
 * menu item's help; before its start edge where it does not fit after; below
 * the whole menu, or above it, where it fits beside neither, so it never
 * covers the menu's other items. Kept in the window.
 */
export function placeBeside(item: Box, menu: Box, size: { width: number; height: number }, room: { width: number; height: number }): { x: number; y: number } {
  const after = menu.x + menu.width + GAP;
  const before = menu.x - GAP - size.width;
  const y = Math.max(EDGE, Math.min(item.y, room.height - EDGE - size.height));
  if (after + size.width <= room.width - EDGE) return { x: after, y };
  if (before >= EDGE) return { x: before, y };
  const x = Math.max(EDGE, Math.min(menu.x, room.width - EDGE - size.width));
  const below = menu.y + menu.height + GAP;
  if (below + size.height <= room.height - EDGE) return { x, y: below };
  return { x, y: Math.max(EDGE, menu.y - GAP - size.height) };
}

/** The one tip open: opening another closes it. */
let current: (() => void) | null = null;

/**
 * Says `close`'s tip is open, closing any other: another reason, and a
 * toggletip. DATUM's Toggletip keeps a one-open rule of its own, and from
 * outside closes only as the next interaction closes it: a wheel is the one
 * that does nothing else. (DATUM's tooltips and an informing consequence
 * popup close on it too, as they close on any next interaction.)
 */
export function claimTip(close: () => void) {
  if (current !== close) current?.();
  current = close;
  if (document.querySelector('.datum-toggletip[aria-expanded="true"]')) document.documentElement.dispatchEvent(new WheelEvent('wheel', { bubbles: true }));
}

/** Closes the tip that is open, as a toggletip opens. */
export function closeTip() {
  const close = current;
  current = null;
  close?.();
}

/** Says `close`'s tip is closed. */
export function releaseTip(close: () => void) {
  if (current === close) current = null;
}

/** Whether the pointer is one that hovers: a mouse or a pen, not a finger. */
export function hovers(event: { pointerType: string }) {
  return event.pointerType === 'mouse' || event.pointerType === 'pen';
}

/** Whether a focus came from the keyboard, as `:focus-visible` says; true where a browser cannot say. */
export function focusVisible(element: Element) {
  try {
    return element.matches(':focus-visible');
  } catch {
    return true;
  }
}

/** Why a tip is open: any one keeps it. */
interface Open {
  /** Clicked open, or Enter or Space. */
  pinned: boolean;
  /** The pointer rested on the control, or is on the tip. */
  hovered: boolean;
  /** The control has the keyboard's focus. */
  focused: boolean;
}

const CLOSED: Open = { pinned: false, hovered: false, focused: false };

/**
 * A tip's state and the handlers that open and close it. `anchor` is the
 * control, `bubble` the tip; a press outside both, Escape, and a window blur
 * close it; opening it closes any other. Escape on the control closes the
 * tip alone; with `keepEscape` only while the tip was asked for (a click,
 * Enter or Space), so a tip that opened on hover lets it through.
 */
export function useTip(anchor: RefObject<HTMLElement | null>, bubble: RefObject<HTMLElement | null>, keepEscape: 'always' | 'pinned' = 'always') {
  const [why, setWhy] = useState<Open>(CLOSED);
  const open = why.pinned || why.hovered || why.focused;
  const pinned = useRef(false);
  pinned.current = why.pinned;
  const openTimer = useRef<number | undefined>(undefined);
  const closeTimer = useRef<number | undefined>(undefined);
  // Closed by a click or Escape while the pointer is on it: hover does not
  // open it again until the pointer leaves.
  const over = useRef(false);
  const quiet = useRef(false);

  const close = useCallback(() => {
    window.clearTimeout(openTimer.current);
    window.clearTimeout(closeTimer.current);
    setWhy(CLOSED);
  }, []);
  const set = useCallback((change: Partial<Open>) => setWhy((now) => ({ ...now, ...change })), []);

  useEffect(() => {
    if (!open) return;
    claimTip(close);
    const inside = (target: EventTarget | null) =>
      target instanceof Node && (anchor.current?.contains(target) === true || bubble.current?.contains(target) === true);
    // Escape closes it, and does nothing else where the focus is on its
    // control: a dialog it is in stays open. Elsewhere, the key does what it does there too.
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      if (inside(event.target) && (keepEscape === 'always' || pinned.current)) {
        event.preventDefault();
        event.stopPropagation();
      }
      quiet.current = over.current;
      close();
    };
    const onDown = (event: PointerEvent) => {
      if (!inside(event.target)) close();
    };
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('pointerdown', onDown, true);
    window.addEventListener('blur', close);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('pointerdown', onDown, true);
      window.removeEventListener('blur', close);
      releaseTip(close);
    };
  }, [open, close, anchor, bubble, keepEscape]);

  useEffect(
    () => () => {
      window.clearTimeout(openTimer.current);
      window.clearTimeout(closeTimer.current);
    },
    [],
  );

  /** The pointer came onto the control or the tip. */
  const enter = useCallback(
    (event: { pointerType: string }) => {
      if (!hovers(event)) return;
      over.current = true;
      window.clearTimeout(closeTimer.current);
      if (quiet.current) return;
      window.clearTimeout(openTimer.current);
      openTimer.current = window.setTimeout(() => set({ hovered: true }), TIP_DELAY);
    },
    [set],
  );
  /** The pointer left the control or the tip: it closes unless it comes back soon. */
  const leave = useCallback(
    (event: { pointerType: string }) => {
      if (!hovers(event)) return;
      over.current = false;
      quiet.current = false;
      window.clearTimeout(openTimer.current);
      window.clearTimeout(closeTimer.current);
      closeTimer.current = window.setTimeout(() => set({ hovered: false }), TIP_CLOSE_DELAY);
    },
    [set],
  );
  /** On the tip itself, it stays: the pointer can move onto it. */
  const onTip = useCallback(() => window.clearTimeout(closeTimer.current), []);

  return {
    open,
    pinned: why.pinned,
    close,
    /** Closed, and not opened again by the pointer resting where it is. */
    dismiss: useCallback(() => {
      quiet.current = over.current;
      close();
    }, [close]),
    pin: useCallback(() => {
      window.clearTimeout(openTimer.current);
      set({ pinned: true });
    }, [set]),
    focus: useCallback((focused: boolean) => set({ focused }), [set]),
    enter,
    leave,
    onTip,
  };
}

/** Where a bubble of `size` goes for the control `from`, in a window of `room`. */
export type Placer = (from: HTMLElement, size: { width: number; height: number }, room: { width: number; height: number }) => { x: number; y: number };

/**
 * Keeps `bubble` beside `anchor` while `open`: in the top layer where the
 * browser has popovers, so no panel clips it, and placed again when the page
 * scrolls or the window changes size.
 */
export function usePlaced(
  open: boolean,
  anchor: RefObject<HTMLElement | null>,
  bubble: RefObject<HTMLElement | null>,
  content: unknown,
  place: Placer = (from, size, room) => placeBelow(from.getBoundingClientRect(), size, room),
): CSSProperties {
  const [at, setAt] = useState<{ x: number; y: number } | null>(null);
  useLayoutEffect(() => {
    const element = bubble.current;
    if (!open || !element) {
      setAt(null);
      return;
    }
    try {
      if (typeof element.showPopover === 'function' && !element.matches(':popover-open')) element.showPopover();
    } catch {
      // A browser with no popovers: it is placed in the page, fixed.
    }
    const placeNow = () => {
      const from = anchor.current;
      if (!from) return;
      const room = document.documentElement;
      const next = place(from, { width: element.offsetWidth, height: element.offsetHeight }, { width: room.clientWidth, height: room.clientHeight });
      setAt((now) => (now?.x === next.x && now?.y === next.y ? now : next));
    };
    placeNow();
    window.addEventListener('scroll', placeNow, true);
    window.addEventListener('resize', placeNow);
    return () => {
      window.removeEventListener('scroll', placeNow, true);
      window.removeEventListener('resize', placeNow);
      try {
        if (element.isConnected && element.matches(':popover-open')) element.hidePopover();
      } catch {
        // A browser with no popovers: `hidden` hides it.
      }
    };
    // The placer is the caller's rule, not a value that changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, anchor, bubble, content]);
  return { left: at?.x ?? 0, top: at?.y ?? 0, visibility: at ? 'visible' : 'hidden' };
}

/** The text of a tip, beside the control it is about: plain text only. */
export function TipBubble({
  open,
  anchor,
  bubble,
  id,
  onPointerEnter,
  onPointerLeave,
  children,
  place,
  silent,
  'data-testid': testId,
}: {
  open: boolean;
  anchor: RefObject<HTMLElement | null>;
  bubble: RefObject<HTMLSpanElement | null>;
  id?: string;
  onPointerEnter: () => void;
  onPointerLeave: (event: { pointerType: string }) => void;
  children: ReactNode;
  /** Where it goes: below the control unless said otherwise. */
  place?: Placer;
  /** Kept from a screen reader, which hears the text elsewhere. */
  silent?: boolean;
  'data-testid'?: string;
}) {
  const style = usePlaced(open, anchor, bubble, children, place);
  return (
    <span
      ref={bubble}
      id={id}
      role="tooltip"
      popover="manual"
      hidden={!open}
      className="datum-tooltip af-tip"
      aria-hidden={silent || undefined}
      style={style}
      onPointerEnter={onPointerEnter}
      onPointerLeave={onPointerLeave}
      data-testid={testId}
    >
      {children}
    </span>
  );
}
