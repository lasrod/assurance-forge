// A stand-in for an overlay DATUM lacks: a tooltip anchored at a rectangle,
// with no trigger element, for a place on a canvas such as a use of a term
// (L5 of the terminology plan; docs/spikes/term-canvas.md). It owns its
// timing, as the one DATUM is asked for will. When DATUM has it, this file
// goes and index.ts exports DATUM's in its place.
//
// It is never the only route to what it says: Element Properties lists the
// same text.

import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';

/** A rectangle in client px. */
export interface AnchorRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** It opens at once when the pointer comes onto another target this soon after it closed. */
const SKIP_MS = 300;
/** It stays this long after the pointer leaves the target and itself. */
const CLOSE_MS = 200;
/** Its gap from the rectangle. */
const GAP = 4;
/** DATUM's overlay margin, `--datum-space-8`: how near it comes to the window's edge. */
const EDGE = 8;

interface Open {
  anchor: AnchorRect;
  subject: string;
}

/**
 * The tooltip of `subject`, the target the pointer is on, at `anchor`; null
 * when it is on none. Text only, with spans for the languages of a case's
 * texts it quotes; no control. It opens after `delay` ms, stays open while
 * the pointer is on it, and closes on a press or a wheel outside it, a window
 * blur, and Escape, which does nothing else.
 */
export function AnchoredTooltip({
  anchor,
  subject,
  delay,
  children,
  'data-testid': testId,
}: {
  anchor: AnchorRect | null;
  subject: string | null;
  delay: number;
  children: ReactNode;
  'data-testid'?: string;
}) {
  const [open, setOpen] = useState<Open | null>(null);
  const openRef = useRef<Open | null>(null);
  openRef.current = open;
  const openTimer = useRef<number | undefined>(undefined);
  const closeTimer = useRef<number | undefined>(undefined);
  const closedAt = useRef(-Infinity);
  const overTip = useRef(false);
  // What it says is its target's: kept while it closes, when the target is
  // already gone, and while it waits to move to another.
  const said = useRef<ReactNode>(null);
  if (subject !== null && subject === open?.subject) said.current = children;

  const clearTimers = () => {
    window.clearTimeout(openTimer.current);
    window.clearTimeout(closeTimer.current);
  };
  const close = useRef(() => {
    clearTimers();
    overTip.current = false;
    if (openRef.current) closedAt.current = performance.now();
    setOpen(null);
  }).current;

  // The latest rectangle, read when the timer fires.
  const latest = useRef(anchor);
  latest.current = anchor;
  const target = useRef(subject);
  target.current = subject;
  useEffect(() => {
    const current = openRef.current;
    if (subject !== null && latest.current) {
      window.clearTimeout(closeTimer.current);
      window.clearTimeout(openTimer.current);
      if (current?.subject === subject) return;
      if (current || performance.now() - closedAt.current < SKIP_MS) {
        setOpen({ anchor: latest.current, subject });
        return;
      }
      openTimer.current = window.setTimeout(() => {
        if (latest.current) setOpen({ anchor: latest.current, subject });
      }, delay);
      return;
    }
    window.clearTimeout(openTimer.current);
    if (current && !overTip.current) {
      window.clearTimeout(closeTimer.current);
      closeTimer.current = window.setTimeout(close, CLOSE_MS);
    }
  }, [subject, delay, close]);

  const shown = open !== null;
  useEffect(() => {
    if (!shown) return;
    const inside = (target: EventTarget | null) => target instanceof Element && tip.current?.contains(target);
    // Escape closes it. Where the focus is on the page or a canvas, it
    // does nothing else (a canvas's Escape would clear its selection); in a
    // field, a menu or a dialog it still does what it does there.
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      const target = event.target;
      // A canvas's focus may be on the element that holds it (the diagram's, #1293).
      const canvas = target instanceof HTMLCanvasElement || (target instanceof Element && target.querySelector(':scope > canvas') !== null);
      if (target === document.body || target === document.documentElement || canvas) {
        event.preventDefault();
        event.stopPropagation();
      }
      close();
    };
    const onDown = (event: PointerEvent) => {
      if (!inside(event.target)) close();
    };
    const onWheel = (event: WheelEvent) => {
      if (!inside(event.target)) close();
    };
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('pointerdown', onDown, true);
    window.addEventListener('wheel', onWheel, { capture: true, passive: true });
    window.addEventListener('blur', close);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('pointerdown', onDown, true);
      window.removeEventListener('wheel', onWheel, { capture: true });
      window.removeEventListener('blur', close);
    };
  }, [shown, close]);

  useEffect(() => clearTimers, []);

  // Below the rectangle, start-aligned; above it where it does not fit; kept
  // in the window. Hidden until it is placed, and placed again when what it
  // says changes, which may have grown.
  const tip = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState<{ x: number; y: number } | null>(null);
  const box = open?.anchor;
  const content = said.current;
  useLayoutEffect(() => {
    const element = tip.current;
    if (!element || !box) {
      if (place) setPlace(null);
      return;
    }
    const room = document.documentElement;
    const width = element.offsetWidth;
    const height = element.offsetHeight;
    const below = box.y + box.height + GAP;
    const y = below + height <= room.clientHeight - EDGE ? below : Math.max(EDGE, box.y - GAP - height);
    const x = Math.min(Math.max(EDGE, box.x), room.clientWidth - EDGE - width);
    if (place?.x !== x || place?.y !== y) setPlace({ x, y });
  }, [box, place, content]);

  if (!open) return null;
  return (
    <div
      ref={tip}
      role="tooltip"
      className="datum-tooltip af-anchored-tooltip"
      style={{ left: place?.x ?? 0, top: place?.y ?? 0, visibility: place ? 'visible' : 'hidden' }}
      onPointerEnter={() => {
        overTip.current = true;
        window.clearTimeout(closeTimer.current);
      }}
      onPointerLeave={() => {
        overTip.current = false;
        // Back on its target, it stays.
        if (target.current !== null) return;
        window.clearTimeout(closeTimer.current);
        closeTimer.current = window.setTimeout(close, CLOSE_MS);
      }}
      data-testid={testId}
    >
      {said.current}
    </div>
  );
}
