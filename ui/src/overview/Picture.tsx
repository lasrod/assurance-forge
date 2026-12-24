// A module, or a claim and what is under it, as a small diagram of the
// overview (#1488): the core's own layout, painted by the canvas's own
// painter, marked with what the overview says of each node. A press on a
// node shows it in the diagram; the lists and the Argument Navigator lead
// there by keyboard.

import { useEffect, useMemo, useRef, useState } from 'react';
import { palette } from '../canvas/DiagramCanvas';
import { describedAcps, draw, hitAcp, hitTest, type ChangeMarks, type OverviewMark, type ProblemMarkSeverity } from '../canvas/draw';
import type { Diagram, OverviewElement } from '../core/Core';
import { measuredFamilies, watchCanvasStyle, type CanvasStyle } from '../design';

/** The most a picture is enlarged: its identifiers then have about the size of a list's. */
export const LARGEST = 0.32;
/** The least: under it the identifiers are hard to read, so a wider picture scrolls. The braking example is whole in a window 1280 px wide, a projector's. */
const SMALLEST = 0.23;

/** Room above and below the nodes, in CSS px: a problem's mark is on a node's top corner, and an incomplete node's ring hangs under it. */
const ABOVE = 6;
const BELOW = 12;

export function marksOf(elements: ReadonlyMap<string, OverviewElement>): {
  overview: ReadonlyMap<string, OverviewMark>;
  problems: ReadonlyMap<string, ProblemMarkSeverity>;
} {
  const overview = new Map<string, OverviewMark>();
  const problems = new Map<string, ProblemMarkSeverity>();
  for (const element of elements.values()) {
    overview.set(element.id, {
      review: element.review,
      unfinished: element.incomplete.length > 0 ? 'incomplete' : element.gap ? 'gap' : null,
    });
    if (element.errors > 0) problems.set(element.id, 'error');
    else if (element.warnings + element.findings > 0 || element.unanswered) problems.set(element.id, 'warning');
  }
  return { overview, problems };
}

export function Picture({
  diagram,
  marks,
  label,
  onShow,
}: {
  diagram: Diagram;
  marks: ReturnType<typeof marksOf> | { change: ChangeMarks };
  /** What a screen reader is told it is. */
  label: string;
  onShow: (id: string) => void;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const host = useRef<HTMLDivElement>(null);
  const [style, setStyle] = useState<CanvasStyle | null>(null);
  const [width, setWidth] = useState(0);
  const [hovered, setHovered] = useState<string | null>(null);
  const colours = useMemo(() => (canvas.current && style ? palette(canvas.current, style) : null), [style]);
  const { bounds } = diagram;
  const scale = width > 0 ? Math.max(SMALLEST, Math.min(LARGEST, width / bounds.width)) : 0;
  const wide = Math.max(width, Math.ceil(bounds.width * scale));
  const scrolls = wide > width;
  const height = Math.ceil(bounds.height * scale) + ABOVE + BELOW;

  useEffect(() => {
    const element = host.current;
    if (!element) return;
    const watch = watchCanvasStyle(element, setStyle);
    setStyle(watch.style);
    const measure = () => setWidth(element.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => {
      watch.dispose();
      observer.disconnect();
    };
  }, []);

  const viewport = useMemo(() => ({ scale, offsetX: (wide - bounds.width * scale) / 2 - bounds.x * scale, offsetY: ABOVE - bounds.y * scale }), [scale, wide, bounds]);

  useEffect(() => {
    const element = canvas.current;
    const context = element?.getContext('2d');
    if (!element || !context || !style || !colours || scale === 0) return;
    const { dpr } = style;
    element.width = Math.round(wide * dpr);
    element.height = Math.round(height * dpr);
    draw(context, diagram, viewport, { ...colours, grid: 'transparent' }, measuredFamilies, { width: wide, height, dpr }, { selected: null, hovered, ...marks });
  }, [diagram, viewport, style, colours, wide, height, scale, hovered, marks]);

  // One that scrolls starts with its top node in the middle.
  useEffect(() => {
    const element = host.current;
    if (!element || !scrolls) return;
    const top = diagram.nodes.reduce<Diagram['nodes'][number] | null>((least, node) => (least === null || node.shape.rect.y < least.shape.rect.y ? node : least), null);
    if (top) element.scrollLeft = (top.shape.rect.x + top.shape.rect.width / 2 - bounds.x) * scale - width / 2;
    // Again only for another size: a review filed must not move it.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [scrolls, scale, width]);

  const at = (event: React.MouseEvent<HTMLCanvasElement>) => {
    const box = event.currentTarget.getBoundingClientRect();
    const [x, y] = [event.clientX - box.left, event.clientY - box.top];
    const node = hitTest(diagram, viewport, x, y);
    if (node) return node.id;
    // An ACP's description; one that opens a confidence argument is another module's.
    const acp = hitAcp(diagram, viewport, x, y);
    return acp && describedAcps(diagram).includes(acp) ? acp.claim : null;
  };
  return (
    <div ref={host} className="af-overview-picture" {...(scrolls ? { tabIndex: 0, role: 'group', 'aria-label': label } : {})}>
      <canvas
        ref={canvas}
        role="img"
        aria-label={label}
        style={{ inlineSize: wide, blockSize: height, cursor: hovered ? 'pointer' : undefined }}
        data-testid="overview-picture"
        data-nodes={diagram.nodes.length}
        onMouseMove={(event) => setHovered(at(event))}
        onMouseLeave={() => setHovered(null)}
        onClick={(event) => {
          const id = at(event);
          if (id) onShow(id);
        }}
      />
    </div>
  );
}
