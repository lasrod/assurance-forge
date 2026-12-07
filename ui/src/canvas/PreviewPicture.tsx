// Use pattern…'s preview (W80): the Goal's branch as the use would leave
// it, drawn by the canvas's own painter, fitted to its box, the nodes the
// use adds and the Goal whose statement it takes marked as a proposal's
// are (PP4). A picture: it pans, selects and edits nothing.

import { useEffect, useMemo, useRef, useState } from 'react';

import type { Diagram } from '../core/Core';
import { measuredFamilies, watchCanvasStyle, type CanvasStyle } from '../design';
import { palette } from './DiagramCanvas';
import { draw, fit } from './draw';

export function PreviewPicture({
  diagram,
  added,
  addedLines,
  changed,
  label,
}: {
  diagram: Diagram;
  added: readonly string[];
  /** The relationships of the lines the use adds. */
  addedLines: readonly string[];
  changed: readonly string[];
  /** What a screen reader is told it is. */
  label: string;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [style, setStyle] = useState<CanvasStyle | null>(null);
  const [size, setSize] = useState({ width: 0, height: 0 });
  const colours = useMemo(() => (canvas.current && style ? palette(canvas.current, style) : null), [style]);
  const proposed = useMemo(() => ({ added: new Set([...added, ...addedLines]), changed: new Set(changed) }), [added, addedLines, changed]);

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
    // The whole branch, however small that makes it: the picture does not pan.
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
    draw(context, diagram, viewport, colours, measuredFamilies, { ...size, dpr }, { selected: null, hovered: null, proposed });
  }, [diagram, viewport, style, colours, size, proposed]);

  return (
    <canvas
      ref={canvas}
      className="af-preview-picture"
      role="img"
      aria-label={label}
      data-testid="use-pattern-picture"
      data-nodes={diagram.nodes.length}
      data-added={added.length}
    />
  );
}
