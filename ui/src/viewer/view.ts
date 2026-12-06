// Pan and zoom of the interactive page (DX13 of docs/roadmap/diagram-export.md):
// which part of the drawing the viewport shows, as the drawing's `viewBox`.
// Pure arithmetic: the viewer applies it.

/** The drawing's point at the viewport's top left, and CSS pixels per unit of the drawing. */
export interface View {
  x: number;
  y: number;
  scale: number;
}

export interface Size {
  width: number;
  height: number;
}

/** x, y, width, height in the drawing's units. */
export type Box = readonly [number, number, number, number];

export const MIN_SCALE = 0.05;
export const MAX_SCALE = 4;
/** What one press of Zoom in multiplies the scale by. */
export const ZOOM_STEP = 1.25;
/** What one press of a pan button moves, as a share of the viewport. */
export const PAN_STEP = 0.2;

/**
 * The whole of `bounds` in a viewport of `size`, centred with `margin`
 * pixels round it, never larger than drawn (100%): below the zoom's floor
 * where the drawing is that large, since the whole of it is what Fit shows.
 */
export function fit(bounds: Box, size: Size, margin = 16): View {
  const [x, y, width, height] = bounds;
  const room = { width: Math.max(1, size.width - 2 * margin), height: Math.max(1, size.height - 2 * margin) };
  const scale = Math.min(room.width / Math.max(1, width), room.height / Math.max(1, height), 1);
  return {
    x: x + width / 2 - size.width / 2 / scale,
    y: y + height / 2 - size.height / 2 / scale,
    scale,
  };
}

/**
 * `view` zoomed by `factor` about the viewport's point `at` (CSS pixels from
 * its top left), which stays where it is. From a fit below the floor it
 * zooms in from there and no further out.
 */
export function zoomAt(view: View, factor: number, at: { x: number; y: number }): View {
  const scale = Math.min(MAX_SCALE, Math.max(Math.min(MIN_SCALE, view.scale), view.scale * factor));
  const px = view.x + at.x / view.scale;
  const py = view.y + at.y / view.scale;
  return { x: px - at.x / scale, y: py - at.y / scale, scale };
}

/** `view` moved so the drawing follows the pointer by `dx`, `dy` CSS pixels. */
export function panBy(view: View, dx: number, dy: number): View {
  return { ...view, x: view.x - dx / view.scale, y: view.y - dy / view.scale };
}

/**
 * `view` moved as little as it takes to show `box` with `margin` pixels
 * round it in a viewport of `size`; a box larger than the viewport is
 * centred. The scale stays.
 */
export function reveal(view: View, box: Box, size: Size, margin = 24): View {
  const [x, y, width, height] = box;
  const m = margin / view.scale;
  const shownWidth = size.width / view.scale;
  const shownHeight = size.height / view.scale;
  const along = (start: number, length: number, from: number, shown: number) => {
    if (length + 2 * m > shown) return start + length / 2 - shown / 2;
    if (start - m < from) return start - m;
    if (start + length + m > from + shown) return start + length + m - shown;
    return from;
  };
  return { ...view, x: along(x, width, view.x, shownWidth), y: along(y, height, view.y, shownHeight) };
}

/** Whether `box` is wholly in what `view` shows of a viewport of `size`. */
export function shows(view: View, box: Box, size: Size): boolean {
  const [x, y, width, height] = box;
  return x >= view.x && y >= view.y && x + width <= view.x + size.width / view.scale && y + height <= view.y + size.height / view.scale;
}

const round = (value: number) => Math.round(value * 100) / 100;

/** The drawing's `viewBox` for `view` in a viewport of `size`. */
export function viewBox(view: View, size: Size): string {
  return [view.x, view.y, size.width / view.scale, size.height / view.scale].map(round).join(' ');
}
