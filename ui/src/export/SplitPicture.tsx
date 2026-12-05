// The diagram shown, drawn in the export dialog to pick where it is split
// (X2, DX7 of docs/roadmap/diagram-export.md): fitted to its box, the nodes
// it may be cut at in full and the rest faint, each node cut at outlined
// with the off-diagram triangle on its top. A click on a node it may be cut
// at cuts there, or no longer. The canvas's own painter draws it; the list
// beside it does the same from the keyboard.

import { useEffect, useMemo, useRef, useState, type MouseEvent } from 'react';

import { palette } from '../canvas/DiagramCanvas';
import { draw, fit, hitTest } from '../canvas/draw';
import type { Diagram } from '../core/Core';
import { measuredFamilies, watchCanvasStyle, type CanvasStyle } from '../design';

export function SplitPicture({
  diagram,
  candidates,
  chosen,
  label,
  onToggle,
}: {
  diagram: Diagram;
  /** The nodes it may be cut at. */
  candidates: ReadonlySet<string>;
  /** The nodes it is cut at. */
  chosen: ReadonlySet<string>;
  /** What a screen reader is told it is. */
  label: string;
  onToggle: (node: string) => void;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [style, setStyle] = useState<CanvasStyle | null>(null);
  const [size, setSize] = useState({ width: 0, height: 0 });
  const [hovered, setHovered] = useState<string | null>(null);
  const colours = useMemo(() => (canvas.current && style ? palette(canvas.current, style) : null), [style]);

  useEffect(() => {
    const element = canvas.current;
    if (!element) return;
    const watch = watchCanvasStyle(element, setStyle);
    setStyle(watch.style);
    const measure = () => setSize({ width: element.clientWidth, height: element.clientHeight });
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => {
      watch.dispose();
      observer.disconnect();
    };
  }, []);

  const viewport = useMemo(
    // The whole diagram, however small that makes it: the picture does not pan.
    () => (size.width > 0 && size.height > 0 ? fit(diagram.bounds, size.width, size.height, 0) : null),
    [diagram, size],
  );

  useEffect(() => {
    const element = canvas.current;
    const context = element?.getContext('2d');
    if (!element || !context || !style || !colours || !viewport) return;
    const dpr = style.dpr;
    element.width = Math.round(size.width * dpr);
    element.height = Math.round(size.height * dpr);
    draw(context, diagram, viewport, colours, measuredFamilies, { ...size, dpr }, { selected: null, hovered, cuts: { candidates, chosen } });
  }, [diagram, viewport, style, colours, size, hovered, candidates, chosen]);

  const nodeAt = (event: MouseEvent<HTMLCanvasElement>) => {
    if (!viewport) return null;
    const rect = event.currentTarget.getBoundingClientRect();
    const node = hitTest(diagram, viewport, event.clientX - rect.left, event.clientY - rect.top);
    return node && candidates.has(node.id) ? node.id : null;
  };

  return (
    <canvas
      ref={canvas}
      className="af-split-picture"
      role="img"
      aria-label={label}
      data-testid="export-split-picture"
      data-viewport={viewport ? JSON.stringify(viewport) : undefined}
      style={{ cursor: hovered ? 'pointer' : 'default' }}
      onMouseMove={(event) => setHovered(nodeAt(event))}
      onMouseLeave={() => setHovered(null)}
      onClick={(event) => {
        const node = nodeAt(event);
        if (node) onToggle(node);
      }}
    />
  );
}
