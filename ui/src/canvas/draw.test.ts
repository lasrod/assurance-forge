import { describe, expect, it } from 'vitest';
import type { Diagram, DiagramEdge, DiagramNode, Point, Rect } from '../core/Core';
import { insideClearance } from './outset';
import {
  boundsOf,
  hitLink,
  openLinks,
  copyToShow,
  cutEdge,
  drawnKey,
  drawnNode,
  drawnNodes,
  keepInPlace,
  nodeInPlace,
  reveal,
  draw,
  fitIdentifier,
  focusRings,
  ringBeyond,
  outsetPolygon,
  snapper,
  strokeRows,
  EDGE_REACH,
  edgeDistance,
  edgeKey,
  findEdge,
  fit,
  hitAway,
  hitEdge,
  hitModuleReference,
  hitOneEdge,
  hitId,
  hitProblemMark,
  hitTerm,
  hitTest,
  insideShape,
  underline,
  MAX_SCALE,
  MIN_SCALE,
  pan,
  PROBLEM_MARK_CLEAR,
  problemMarkCentre,
  problemMarkSize,
  requestedMarkCentre,
  requestedMarkSize,
  toDiagram,
  zoomAbout,
  type Families,
  type Marks,
  type Palette,
} from './draw';

const clampTo = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

describe('fit', () => {
  it('centres a small diagram at 100%', () => {
    const viewport = fit({ x: 0, y: 0, width: 200, height: 100 }, 1000, 800);
    expect(viewport.scale).toBe(1);
    expect(viewport.offsetX).toBe(400);
    expect(viewport.offsetY).toBe(350);
  });

  it('shrinks a large diagram to fit, keeping its aspect', () => {
    const viewport = fit({ x: 20, y: 20, width: 4000, height: 1000 }, 1000, 800);
    expect(viewport.scale).toBeCloseTo((1000 - 32) / 4000);
    // The diagram's left edge lands on the margin.
    expect(20 * viewport.scale + viewport.offsetX).toBeCloseTo(16);
  });

  it('stays within the zoom range', () => {
    expect(fit({ x: 0, y: 0, width: 1e7, height: 1e7 }, 800, 600).scale).toBe(MIN_SCALE);
    expect(fit({ x: 0, y: 0, width: 1, height: 1 }, 800, 600).scale).toBeLessThanOrEqual(MAX_SCALE);
  });
});


/** A context that records the text drawn, and its font, and measures 0.5 em per character. */
function recorder() {
  const texts: string[] = [];
  const fonts: string[] = [];
  /** The fill style at each fill, and the stroke style at each stroke. */
  const fills: string[] = [];
  const strokes: string[] = [];
  /** The line width at each stroke, and every dash pattern set. */
  const textAlphas: number[] = [];
  const widths: number[] = [];
  const dashes: number[][] = [];
  const rects: { style: string; x: number; y: number; width: number; height: number }[] = [];
  /** Each rectangle added to a path, as a decorator's parts are. */
  const paths: { x: number; y: number; width: number; height: number }[] = [];
  /** Each outline stroked as a rectangle, with the dash pattern it was stroked in. */
  const outlines: { style: string; dash: number[] }[] = [];
  /** Each arc added to a path: its centre, radius and angles. */
  const arcs: { x: number; y: number; radius: number; start: number; end: number }[] = [];
  /** The global alpha at each fill. */
  const alphas: number[] = [];
  /** Where each outline stroked as a rectangle is. */
  const framed: { x: number; y: number; width: number; height: number }[] = [];
  /** The points of each path, as begun, moved to and drawn to. */
  const shapes: { x: number; y: number }[][] = [];
  /** Each point a path moves or draws a line to, in order, across paths. */
  const vertices: Point[] = [];
  /** Each rounded rectangle and each ellipse added to a path. */
  const rounds: { x: number; y: number; width: number; height: number; radii: number | number[] }[] = [];
  const ellipses: { x: number; y: number; rx: number; ry: number; start: number; end: number }[] = [];
  let alpha = 1;
  let dash: number[] = [];
  let lineWidth = 1;
  let font = '10px x';
  let fillStyle = '';
  let strokeStyle = '';
  const context = new Proxy(
    {},
    {
      get: (_, name) => {
        if (name === 'fillText')
          return (text: string) => {
            texts.push(text);
            textAlphas.push(alpha);
            fonts.push(font);
          };
        if (name === 'measureText') return (text: string) => ({ width: text.length * 0.5 * parseFloat(font.split(' ')[1]) });
        if (name === 'font') return font;
        if (name === 'fill')
          return () => {
            fills.push(fillStyle);
            alphas.push(alpha);
          };
        if (name === 'stroke')
          return () => {
            strokes.push(strokeStyle);
            widths.push(lineWidth);
          };
        if (name === 'setLineDash')
          return (pattern: number[]) => {
            dashes.push(pattern);
            dash = pattern;
          };
        if (name === 'beginPath') return () => shapes.push([]);
        if (name === 'moveTo' || name === 'lineTo')
          return (x: number, y: number) => {
            shapes.at(-1)?.push({ x, y });
            vertices.push({ x, y });
          };
        if (name === 'strokeRect')
          return (x: number, y: number, width: number, height: number) => {
            outlines.push({ style: strokeStyle, dash });
            framed.push({ x, y, width, height });
          };
        if (name === 'rect') return (x: number, y: number, width: number, height: number) => paths.push({ x, y, width, height });
        if (name === 'roundRect')
          return (x: number, y: number, width: number, height: number, radii: number | number[]) => rounds.push({ x, y, width, height, radii });
        if (name === 'ellipse')
          return (x: number, y: number, rx: number, ry: number, _rotation: number, start: number, end: number) => ellipses.push({ x, y, rx, ry, start, end });
        if (name === 'arc') return (x: number, y: number, radius: number, start: number, end: number) => arcs.push({ x, y, radius, start, end });
        if (name === 'fillRect') return (x: number, y: number, width: number, height: number) => rects.push({ style: fillStyle, x, y, width, height });
        return () => undefined;
      },
      set: (_, name, value) => {
        if (name === 'font') font = value as string;
        if (name === 'fillStyle') fillStyle = value as string;
        if (name === 'strokeStyle') strokeStyle = value as string;
        if (name === 'lineWidth') lineWidth = value as number;
        if (name === 'globalAlpha') alpha = value as number;
        return true;
      },
    },
  ) as unknown as CanvasRenderingContext2D;
  return { context, texts, textAlphas, fonts, fills, strokes, widths, dashes, rects, paths, outlines, arcs, alphas, shapes, framed, vertices, rounds, ellipses };
}

const palette: Palette = {
  ground: '#fff',
  grid: '#ddd',
  fill: '#fefefe',
  line: '#000',
  text: '#000',
  secondary: '#666',
  module: '#d7d7d7',
  hover: '#eee',
  selectedFill: '#def',
  selectedLine: '#00f',
  forced: false,
  error: '#c00',
  onError: '#fff',
  warning: '#fa0',
  onWarning: '#000',
  proposed: '#08f',
  requested: '#05c',
};
const families: Families = { text: 'sans', identifier: 'mono' };

function node(id: string, x: number): DiagramNode {
  const rect = { x, y: 0, width: 200, height: 80 };
  return {
    id,
    copyUnder: null,
    package: null,
    kind: 'goal',
    shape: { type: 'rectangle', rect },
    text: [
      { text: id, role: 'identifier', x, baseline: 12, width: 20, size: 12, weight: 400 },
      { text: `Statement of ${id}`, role: 'statement', x, baseline: 40, width: 100, size: 14, weight: 400 },
    ],
    terms: [],
    links: [],
    decorators: [],
    away: null,
    opensModule: null,
    opensArchitecture: false,
    bounds: rect,
  };
}

const diagram: Diagram = {
  nodes: [node('G1', 0), node('G2', 5000)],
  edges: [],
  bounds: { x: 0, y: 0, width: 5200, height: 80 },
};

describe('draw', () => {
  it('draws only what is in view', () => {
    const { context } = recorder();
    const drawn = draw(context, diagram, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(drawn).toEqual({ nodes: 1, edges: 0 });
  });

  it('draws only identifiers when the text would be under 7 px', () => {
    const near = recorder();
    draw(near.context, diagram, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(near.texts).toEqual(['G1', 'Statement of G1']);

    const far = recorder();
    draw(far.context, diagram, { scale: 0.4, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(far.texts).toEqual(['G1']);
  });

  it('far out, sets an identifier too wide for its node smaller, and cuts it short only past 9 px', () => {
    // The recorder measures a character as half the font size. A node is 200
    // wide, so 180 is the room; at 40% the 12 px identifier is a 30 px font.
    const named = (id: string): DiagramNode => ({ ...node('G1', 0), text: [{ ...node('G1', 0).text[0], text: id }] });
    const view = { scale: 0.4, offsetX: 0, offsetY: 0 };
    const at = { width: 800, height: 600, dpr: 1 };
    // 14 characters: 210 at 12 px, so set at 12 × 180 / 210 ≈ 10.3 px, whole.
    const smaller = recorder();
    draw(smaller.context, { nodes: [named('c_definition12')], edges: [], bounds: diagram.bounds }, view, palette, families, at);
    expect(smaller.texts).toEqual(['c_definition12']);
    expect(parseFloat(smaller.fonts[0].split(' ')[1])).toBeCloseTo((12 * 180) / 210 / 0.4, 3);
    // 30 characters: past 9 px, so its start and an ellipsis, never blank.
    const cut = recorder();
    draw(cut.context, { nodes: [named('REQ_SYS_BRAKE_CONTROLLER_0001')], edges: [], bounds: diagram.bounds }, view, palette, families, at);
    expect(cut.texts).toHaveLength(1);
    expect(cut.texts[0]).toMatch(/^REQ_SYS_BRAKE_.*…$/);
    expect(parseFloat(cut.fonts[0].split(' ')[1])).toBeCloseTo(9 / 0.4, 3);
  });

  it('cuts an identifier short only as far as it must', () => {
    const measure = (text: string) => Array.from(text).length;
    expect(fitIdentifier('G1', 5, measure)).toBe('G1');
    expect(fitIdentifier('ABCDEFGH', 5, measure)).toBe('ABCD…');
    expect(fitIdentifier('ABCDEFGH', 1, measure)).toBe('');
    // By character, not by UTF-16 unit.
    expect(fitIdentifier('論証ナビゲーター', 4, measure)).toBe('論証ナ…');
    // `[Module]G1` (MX22) gives up its module before its identifier.
    expect(fitIdentifier('[Vehicle]G1', 11, measure)).toBe('[Vehicle]G1');
    expect(fitIdentifier('[Vehicle]Sn12', 5, measure)).toBe('Sn12');
    expect(fitIdentifier('[Vehicle]Sn12', 3, measure)).toBe('Sn…');
  });

  it('draws no letter decorator far out, and treats a node with only an identifier the same', () => {
    const assumption: DiagramNode = {
      ...node('A1', 0),
      kind: 'assumption',
      decorators: [{ type: 'letter', text: 'A', x: 190, baseline: 90, size: 12 }],
    };
    const bare: DiagramNode = { ...node('G9', 300), text: [node('G9', 300).text[0]] };
    const far = recorder();
    draw(far.context, { nodes: [assumption, bare], edges: [], bounds: diagram.bounds }, { scale: 0.4, offsetX: 0, offsetY: 0 }, palette, families, {
      width: 800,
      height: 600,
      dpr: 1,
    });
    expect(far.texts).toEqual(['A1', 'G9']);
  });

  it("draws an away element's module symbol always, and its identifier as a link only near enough to read", () => {
    const away: DiagramNode = {
      ...node('AG', 0),
      away: {
        divider: 56,
        tab: { x: 60, y: 61, width: 6, height: 3 },
        symbol: { x: 60, y: 64, width: 14, height: 8 },
        label: [{ text: 'Braking', role: 'module', x: 79, baseline: 72, width: 50, size: 12, weight: 400 }],
        cites: 'BG1',
        package: 'pkg_braking',
        file: null,
      },
    };
    const shown: Diagram = { nodes: [away], edges: [], bounds: away.bounds };
    const near = recorder();
    draw(near.context, shown, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(near.texts).toContain('Braking');
    expect(near.fonts[near.texts.indexOf('Braking')]).toContain('mono');
    // Its underline, in the identifier's colour.
    expect(near.rects).toContainEqual({ style: palette.secondary, x: 79, y: 74, width: 50, height: 1 });
    const far = recorder();
    draw(far.context, shown, { scale: 0.3, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(far.texts).not.toContain('Braking');
    // The symbol is drawn either way: tab and body in the module's light shade, as the SVG draws them.
    expect(far.fills.filter((style) => style === palette.module)).toHaveLength(2);
    // Outlined in the secondary colour, the node's own outline in its line colour.
    expect(far.strokes.filter((style) => style === palette.secondary)).toHaveLength(2);
    expect(far.strokes).toContain(palette.line);
    // Read through to a linked file it opens nothing, so is not underlined.
    const linked: DiagramNode = { ...away, away: away.away && { ...away.away, file: 'linked-steering.sacm.xmi' } };
    const through = recorder();
    draw(through.context, { ...shown, nodes: [linked] }, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(through.texts).toContain('Braking');
    expect(through.rects).not.toContainEqual({ style: palette.secondary, x: 79, y: 74, width: 50, height: 1 });
  });

  it('draws the to-be-supported-by-contract decorator, tabs and body, outlined and unshaded, near and far (R29)', () => {
    const symbol = { x: 84, y: 84, width: 32, height: 18 };
    const tabs: [typeof symbol, typeof symbol] = [
      { x: 84, y: 80, width: 32 / 3, height: 4 },
      { x: 116 - 32 / 3, y: 102, width: 32 / 3, height: 4 },
    ];
    const goal: DiagramNode = { ...node('G2', 0), decorators: [{ type: 'contract', symbol, tabs }] };
    for (const scale of [1, 0.3]) {
      const drawn = recorder();
      draw(drawn.context, { nodes: [goal], edges: [], bounds: goal.bounds }, { scale, offsetX: 0, offsetY: 0 }, palette, families, {
        width: 800,
        height: 600,
        dpr: 1,
      });
      // The shape's rectangle, then the decorator's parts, each on the device's pixels (#1090).
      const snap = snapper({ scale, offsetX: 0, offsetY: 0, dpr: 1 });
      expect(drawn.paths).toEqual([goal.bounds, tabs[0], tabs[1], symbol].map((part) => snap.rect(part, 1)));
      // The node's fill, then each part in the ground colour, outlined in the line colour.
      expect(drawn.fills.filter((style) => style === palette.ground)).toHaveLength(3);
      expect(drawn.strokes.filter((style) => style === palette.line)).toHaveLength(4);
    }
  });

  it('draws identifiers in the identifier family, near and far, and the rest in the text family', () => {
    const near = recorder();
    draw(near.context, diagram, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(near.fonts).toEqual(['400 12px mono', '400 14px sans']);

    const far = recorder();
    draw(far.context, diagram, { scale: 0.4, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(far.fonts).toEqual(['400 30px mono']);
  });
});

describe('the view', () => {
  it('zooms about a point, which stays where it is', () => {
    const before = { scale: 1, offsetX: 10, offsetY: 20 };
    const after = zoomAbout(before, 2, 300, 200);
    expect(after.scale).toBe(2);
    expect(toDiagram(after, 300, 200)).toEqual(toDiagram(before, 300, 200));
  });

  it('keeps the zoom between 10% and 400%', () => {
    expect(zoomAbout({ scale: 3, offsetX: 0, offsetY: 0 }, 10, 0, 0).scale).toBe(MAX_SCALE);
    expect(zoomAbout({ scale: 0.2, offsetX: 0, offsetY: 0 }, 0.01, 0, 0).scale).toBe(MIN_SCALE);
  });

  it('pans by screen pixels', () => {
    expect(pan({ scale: 2, offsetX: 10, offsetY: 20 }, 5, -5)).toEqual({ scale: 2, offsetX: 15, offsetY: 15 });
  });
});

describe('hit testing', () => {
  const rect = { x: 0, y: 0, width: 100, height: 50 };
  const shaped = (shape: DiagramNode['shape']): DiagramNode => ({ ...node('N', 0), shape, bounds: rect });

  it('follows the shape, not its box', () => {
    const ellipse = shaped({ type: 'ellipse', rect });
    expect(insideShape(ellipse, { x: 50, y: 25 })).toBe(true);
    expect(insideShape(ellipse, { x: 3, y: 3 })).toBe(false);
    const parallelogram = shaped({ type: 'parallelogram', rect, skew: 20 });
    // The top left corner is outside the slanted edge, the bottom left inside.
    expect(insideShape(parallelogram, { x: 5, y: 2 })).toBe(false);
    expect(insideShape(parallelogram, { x: 5, y: 48 })).toBe(true);
    expect(insideShape(parallelogram, { x: 95, y: 48 })).toBe(false);
    expect(insideShape(shaped({ type: 'rectangle', rect }), { x: 101, y: 25 })).toBe(false);
  });

  it('follows a dome: its half ellipse above its base, its box below (an away assumption)', () => {
    const dome = shaped({ type: 'dome', rect, dome: 30 });
    expect(insideShape(dome, { x: 50, y: 1 })).toBe(true);
    expect(insideShape(dome, { x: 3, y: 3 })).toBe(false);
    expect(insideShape(dome, { x: 1, y: 45 })).toBe(true);
  });

  it('follows a diamond: its corners are outside (a choice, E14)', () => {
    const diamond = shaped({ type: 'diamond', rect });
    expect(insideShape(diamond, { x: 50, y: 25 })).toBe(true);
    expect(insideShape(diamond, { x: 70, y: 15 })).toBe(true);
    expect(insideShape(diamond, { x: 3, y: 3 })).toBe(false);
    expect(insideShape(diamond, { x: 97, y: 47 })).toBe(false);
  });

  it('follows a rounded top: its top corners round, its bottom square (an away context)', () => {
    const top = shaped({ type: 'roundedTop', rect, radius: 20 });
    expect(insideShape(top, { x: 2, y: 2 })).toBe(false);
    expect(insideShape(top, { x: 98, y: 2 })).toBe(false);
    expect(insideShape(top, { x: 50, y: 1 })).toBe(true);
    expect(insideShape(top, { x: 1, y: 49 })).toBe(true);
    expect(insideShape(top, { x: 99, y: 49 })).toBe(true);
  });

  it("finds an away element's module, symbol or identifier, and nothing else of it", () => {
    const away: DiagramNode = {
      ...node('AG', 0),
      away: {
        divider: 56,
        tab: { x: 60, y: 61, width: 6, height: 3 },
        symbol: { x: 60, y: 64, width: 14, height: 8 },
        label: [{ text: 'Braking', role: 'module', x: 79, baseline: 72, width: 50, size: 11, weight: 400 }],
        cites: 'BG1',
        package: 'pkg_braking',
        file: null,
      },
    };
    const shown: Diagram = { nodes: [away], edges: [], bounds: away.bounds };
    const viewport = { scale: 1, offsetX: 0, offsetY: 0 };
    expect(hitAway(shown, viewport, 100, 68)).toEqual({ cites: 'BG1', package: 'pkg_braking' });
    expect(hitAway(shown, viewport, 65, 68)).toEqual({ cites: 'BG1', package: 'pkg_braking' });
    expect(hitAway(shown, viewport, 100, 30)).toBeNull();
    expect(hitAway(shown, viewport, 20, 68)).toBeNull();
    expect(hitAway(diagram, viewport, 100, 68)).toBeNull();
    // Far out the label is not drawn, so it opens nothing; the symbol still does.
    const far = { scale: 0.25, offsetX: 0, offsetY: 0 };
    expect(hitAway(shown, far, 100 * 0.25, 68 * 0.25)).toBeNull();
    expect(hitAway(shown, far, 65 * 0.25, 68 * 0.25)).toEqual({ cites: 'BG1', package: 'pkg_braking' });
    // An away element read through to a linked file opens nothing: its module is not in this file.
    const linked: DiagramNode = { ...away, away: away.away && { ...away.away, file: 'linked-steering.sacm.xmi' } };
    const throughFile: Diagram = { nodes: [linked], edges: [], bounds: linked.bounds };
    expect(hitAway(throughFile, viewport, 100, 68)).toBeNull();
    expect(hitAway(throughFile, viewport, 65, 68)).toBeNull();
  });

  it("follows a module reference's tab, and opens its module from the tab or its identifier (R27)", () => {
    const tab = { x: 0, y: -12, width: 33, height: 12 };
    const reference: DiagramNode = {
      ...shaped({ type: 'moduleReference', rect, tab }),
      kind: 'moduleReference',
      text: [{ text: 'Braking', role: 'identifier', x: 30, baseline: 20, width: 40, size: 11, weight: 400 }],
      opensModule: 'pkg_braking',
      bounds: { x: 0, y: -12, width: 100, height: 62 },
    };
    // The tab is the shape; beside it, above the rectangle, is not.
    expect(insideShape(reference, { x: 10, y: -6 })).toBe(true);
    expect(insideShape(reference, { x: 80, y: -6 })).toBe(false);
    const shown: Diagram = { nodes: [reference], edges: [], bounds: reference.bounds };
    const viewport = { scale: 1, offsetX: 0, offsetY: 0 };
    expect(hitModuleReference(shown, viewport, 10, -6)).toBe('pkg_braking');
    expect(hitModuleReference(shown, viewport, 50, 16)).toBe('pkg_braking');
    expect(hitModuleReference(shown, viewport, 50, 40)).toBeNull();
    // A contract reference opens its contract module from either tab (R30),
    // and nothing when its contract module is not drawn (AF-VIEW-022).
    const bottomTab = { x: 67, y: 50, width: 33, height: 12 };
    const contract: DiagramNode = { ...reference, kind: 'contractReference', shape: { type: 'contractReference', rect, tab, bottomTab }, opensModule: 'contract_braking' };
    expect(insideShape(contract, { x: 90, y: 56 })).toBe(true);
    expect(hitModuleReference({ ...shown, nodes: [contract] }, viewport, 10, -6)).toBe('contract_braking');
    expect(hitModuleReference({ ...shown, nodes: [contract] }, viewport, 90, 56)).toBe('contract_braking');
    const undrawn: DiagramNode = { ...contract, opensModule: null };
    expect(hitModuleReference({ ...shown, nodes: [undrawn] }, viewport, 10, -6)).toBeNull();
  });

  it('finds the node under a canvas point through the viewport', () => {
    const viewport = { scale: 0.5, offsetX: 100, offsetY: 0 };
    // G1 spans 0 to 200 by 0 to 80 in the diagram: 100 to 200 by 0 to 40 on the canvas.
    expect(hitTest(diagram, viewport, 150, 20)?.id).toBe('G1');
    expect(hitTest(diagram, viewport, 50, 20)).toBeNull();
  });
});

describe('selected and hovered', () => {
  it('fill and outline the node, each its own way', () => {
    const plain = recorder();
    draw(plain.context, diagram, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    // A node is filled with its own colour, not the ground's.
    expect(plain.fills).toEqual(['#fefefe']);

    const selected = recorder();
    draw(selected.context, diagram, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 }, {
      selected: 'G1',
      hovered: null,
    });
    expect(selected.fills).toEqual(['#def']);
    // The outline and the line inside it (#1391).
    expect(selected.strokes).toEqual(['#00f', '#00f']);

    const hovered = recorder();
    draw(hovered.context, diagram, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 }, {
      selected: null,
      hovered: 'G1',
    });
    expect(hovered.fills).toEqual(['#eee']);
    expect(hovered.strokes).toEqual(['#000']);
  });

  it('double the selected node\'s outline in normal colours too, not by its colour alone (WCAG 1.4.1, #1296, #1391)', () => {
    const size = { width: 800, height: 600, dpr: 1 };
    // At 200%, in CSS px: each line is as wide on screen at every zoom.
    const zoomed = { scale: 2, offsetX: 0, offsetY: 0 };
    /** The widths of the node's strokes on screen: its outline, and the line inside it when doubled. */
    const outline = (marks: Marks, colours: Palette = palette, drawing: Diagram = diagram) => {
      const drawn = recorder();
      draw(drawn.context, drawing, zoomed, colours, families, size, marks);
      return drawn.widths.map((width) => width * zoomed.scale);
    };
    expect(outline({ selected: null, hovered: null })).toEqual([1]);
    expect(outline({ selected: null, hovered: 'G1' })).toEqual([1]);
    expect(outline({ selected: 'G1', hovered: null })).toEqual([1, 1]);
    expect(outline({ selected: 'G1', hovered: 'G1' })).toEqual([1, 1]);
    // In forced colours the same, in the selection's colour (Highlight).
    expect(outline({ selected: 'G1', hovered: null }, { ...palette, forced: true })).toEqual([1, 1]);
    expect(outline({ selected: null, hovered: null }, { ...palette, forced: true })).toEqual([1]);
    // While a move is chosen the node moved keeps the plain outline, and a
    // place it may go has the heavier one: they still differ by weight. In
    // forced colours the node moved stays doubled.
    const both = { ...diagram, nodes: [node('G1', 0), node('G2', 250)] };
    const moving = { selected: 'G1', hovered: null, move: { source: 'G1', allowed: new Set(['G2']) } };
    expect(outline(moving, palette, both)).toEqual([1, 2]);
    expect(outline(moving, { ...palette, forced: true }, both)).toEqual([1, 1, 2]);
    // A choice's solid diamond would show neither a heavier outline nor a
    // line inside: selected, it keeps the plain one, ringed instead (below),
    // and the heavier still says hovered (#1353).
    const rect = { x: 82, y: 100, width: 36, height: 20 };
    const choice = { nodes: [{ ...node('ch', 0), kind: 'choice', shape: { type: 'diamond', rect }, text: [], bounds: rect }], edges: [], bounds: rect } as Diagram;
    expect(outline({ selected: 'ch', hovered: null }, palette, choice)[0]).toBe(1);
    expect(outline({ selected: null, hovered: 'ch' }, palette, choice)).toEqual([2]);
  });

  it('draws the line inside along each shape, as far in, and a heavy outline in place of it in a shape too small for it (#1391)', () => {
    const size = { width: 800, height: 600, dpr: 1 };
    const view = { scale: 1, offsetX: 0, offsetY: 0 };
    const rect = { x: 10, y: 20, width: 120, height: 60 };
    const drawnAs = (shape: DiagramNode['shape'], selected: string | null = 'G1', scale = 1) => {
      const drawn = recorder();
      draw(drawn.context, { ...diagram, nodes: [{ ...node('G1', 0), shape, bounds: shape.rect }] }, { ...view, scale }, palette, families, size, { selected, hovered: null });
      return drawn;
    };
    // The outline's middle on x.5 (one row), the line's 2px further in on every side.
    const round = drawnAs({ type: 'roundedRectangle', rect, radius: 8 });
    expect(round.rounds).toEqual([
      { x: 10.5, y: 20.5, width: 120, height: 60, radii: 8 },
      { x: 12.5, y: 22.5, width: 116, height: 56, radii: 6 },
    ]);
    const top = drawnAs({ type: 'roundedTop', rect, radius: 8 });
    expect(top.rounds[1]).toEqual({ x: 12.5, y: 22.5, width: 116, height: 56, radii: [6, 6, 0, 0] });
    const ellipse = drawnAs({ type: 'ellipse', rect });
    expect(ellipse.ellipses[1]).toMatchObject({ x: 70.5, y: 50.5, rx: 58, ry: 28 });
    const dome = drawnAs({ type: 'dome', rect, dome: 20 });
    expect(dome.ellipses[1]).toMatchObject({ x: 70.5, y: 40.5, rx: 58, ry: 18 });
    expect(dome.shapes.at(-1)!.slice(-2)).toEqual([
      { x: 128.5, y: 78.5 },
      { x: 12.5, y: 78.5 },
    ]);
    // A parallelogram's level sides as far in as a rectangle's, its slanted ones 2px in along their normal.
    const slanted = drawnAs({ type: 'parallelogram', rect, skew: 20 });
    const inner = slanted.shapes.filter((points) => points.length === 4)[1];
    expect(inner[0].y).toBeCloseTo(22.5, 9);
    expect(inner[2].y).toBeCloseTo(78.5, 9);
    const [a, d] = [{ x: 30.5, y: 20.5 }, { x: 10.5, y: 80.5 }];
    const across = Math.abs((d.x - a.x) * (inner[3].y - a.y) - (d.y - a.y) * (inner[3].x - a.x)) / Math.hypot(d.x - a.x, d.y - a.y);
    expect(across).toBeCloseTo(2, 9);
    // A reference's inside its rectangle alone, not its tab.
    const tab = { x: 10, y: 8, width: 40, height: 12 };
    const reference = drawnAs({ type: 'moduleReference', rect, tab });
    expect(reference.paths).toEqual([
      { x: 10.5, y: 20.5, width: 120, height: 60 },
      { x: 10.5, y: 8.5, width: 40, height: 12 },
      { x: 12.5, y: 22.5, width: 116, height: 56 },
    ]);
    // A neutral node's line dashed as its outline is.
    const neutral = drawnAs({ type: 'neutral', rect });
    expect(neutral.strokes).toHaveLength(2);
    expect(neutral.dashes.filter((dash) => dash.length > 0)).toEqual([[4, 3]]);
    // Not selected: the outline alone, 1px.
    expect(drawnAs({ type: 'rectangle', rect }, null).widths).toEqual([1]);
    // 8px or less on screen: no line inside, and the outline 2px instead, so
    // the selection is still not told by colour alone (WCAG 1.4.1).
    const onScreen = (drawn: ReturnType<typeof recorder>, scale: number) => drawn.widths.map((width) => width * scale);
    expect(onScreen(drawnAs({ type: 'rectangle', rect: { ...rect, height: 8 } }), 1)).toEqual([2]);
    expect(onScreen(drawnAs({ type: 'rectangle', rect }, 'G1', 8 / 60), 8 / 60)).toEqual([2]);
    expect(onScreen(drawnAs({ type: 'ellipse', rect }, 'G1', 8 / 60), 8 / 60)).toEqual([2]);
    expect(onScreen(drawnAs({ type: 'rectangle', rect: { ...rect, height: 9 } }), 1)).toEqual([1, 1]);
    // Unselected that small, the plain 1px.
    expect(onScreen(drawnAs({ type: 'rectangle', rect }, null, 8 / 60), 8 / 60)).toEqual([1]);
  });

  it('draws the nodes a Case Explorer row names in full and the rest faint, none as selected (#1309)', () => {
    const both = { ...diagram, nodes: [node('G1', 0), node('G2', 200)] };
    const chosen = recorder();
    draw(chosen.context, both, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 }, {
      selected: null,
      hovered: null,
      chosen: new Set(['G1']),
    });
    // Each in its own fill, not the selection's; G1 in full, G2 faint.
    expect(chosen.fills).toEqual(['#fefefe', '#fefefe']);
    expect(chosen.strokes).toEqual(['#000', '#000']);
    expect(chosen.alphas[0]).toBe(1);
    expect(chosen.alphas[1]).toBeLessThan(1);

    // None named: everything in full.
    const none = recorder();
    draw(none.context, both, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 }, {
      selected: null,
      hovered: null,
      chosen: null,
    });
    expect(none.alphas).toEqual([1, 1]);
  });
});

describe('a shared leaf drawn under each parent (#996)', () => {
  const copy = (under: string, x: number): DiagramNode => ({ ...node('Sn1', x), kind: 'solution', copyUnder: under });
  const shared: Diagram = {
    nodes: [node('G1', 0), copy('G1', 300), copy('G2', 600), copy('G3', 900)],
    edges: [],
    bounds: { x: 0, y: 0, width: 1100, height: 80 },
  };
  const view = { scale: 1, offsetX: 0, offsetY: 0 };
  const size = { width: 1200, height: 600, dpr: 1 };

  it('selected, marks every copy: the one element', () => {
    const selected = recorder();
    draw(selected.context, shared, view, palette, families, size, { selected: 'Sn1', hovered: null });
    expect(selected.fills).toEqual(['#fefefe', '#def', '#def', '#def']);
    const none = recorder();
    draw(none.context, shared, view, palette, families, size);
    expect(none.fills).toEqual(['#fefefe', '#fefefe', '#fefefe', '#fefefe']);
  });

  it('a click on any copy is the element; each copy is keyed by the parent it is under', () => {
    expect(hitId(shared, view, 700, 40)).toBe('Sn1');
    expect(hitTest(shared, view, 700, 40)?.copyUnder).toBe('G2');
    expect(shared.nodes.map(drawnKey)).toEqual(['G1', 'Sn1 G1', 'Sn1 G2', 'Sn1 G3']);
  });

  it('is found by its id, the copy asked for or else the first', () => {
    expect(drawnNodes(shared, 'Sn1').map((each) => each.copyUnder)).toEqual(['G1', 'G2', 'G3']);
    expect(drawnNode(shared, 'Sn1', 'G3')?.bounds.x).toBe(900);
    expect(drawnNode(shared, 'Sn1')?.bounds.x).toBe(300);
    expect(drawnNode(shared, 'Sn1', 'nowhere')?.bounds.x).toBe(300);
    expect(drawnNode(shared, 'G1')?.copyUnder).toBeNull();
    expect(boundsOf(shared, 'Sn1')?.x).toBe(300);
  });

  it('is pointed at where a copy is in view: the one asked for, else the first in view', () => {
    // The whole row in view: the copy asked for, else the first.
    expect(copyToShow(shared, 'Sn1', view, 1200, 600, 'G2')?.copyUnder).toBe('G2');
    expect(copyToShow(shared, 'Sn1', view, 1200, 600)?.copyUnder).toBe('G1');
    // Only the copy under G3 in view: that one, whichever was asked for.
    const right = { scale: 1, offsetX: -850, offsetY: 0 };
    expect(copyToShow(shared, 'Sn1', right, 400, 600, 'G1')?.copyUnder).toBe('G3');
    expect(copyToShow(shared, 'Sn1', right, 400, 600)?.copyUnder).toBe('G3');
    // None in view: the one asked for, else the first; with no view, the same.
    const away = { scale: 1, offsetX: 0, offsetY: -1000 };
    expect(copyToShow(shared, 'Sn1', away, 1200, 600, 'G2')?.copyUnder).toBe('G2');
    expect(copyToShow(shared, 'Sn1', away, 1200, 600)?.copyUnder).toBe('G1');
    expect(copyToShow(shared, 'Sn1', null, 1200, 600, 'G3')?.copyUnder).toBe('G3');
    expect(copyToShow(shared, 'G1', right, 400, 600)?.id).toBe('G1');
  });
});

describe('a proposal open', () => {
  it('outlines a node it adds whole and one it changes in dashes, in its own colour', () => {
    const at = { scale: 1, offsetX: 0, offsetY: 0 };
    const size = { width: 800, height: 600, dpr: 1 };
    const none = recorder();
    draw(none.context, diagram, at, palette, families, size);
    expect(none.outlines).toEqual([]);

    const added = recorder();
    draw(added.context, diagram, at, palette, families, size, {
      selected: null,
      hovered: null,
      proposed: { added: new Set(['G1']), changed: new Set() },
    });
    expect(added.outlines).toEqual([{ style: '#08f', dash: [] }]);

    const changed = recorder();
    draw(changed.context, diagram, at, palette, families, size, {
      selected: null,
      hovered: null,
      proposed: { added: new Set(), changed: new Set(['G1']) },
    });
    expect(changed.outlines).toHaveLength(1);
    expect(changed.outlines[0]?.style).toBe('#08f');
    expect(changed.outlines[0]?.dash.length).toBe(2);
  });

  it("outlines the square of an ACP whose description it changes, not of one that names a goal drawn (#1595)", () => {
    const at = { scale: 1, offsetX: 0, offsetY: 0 };
    const size = { width: 800, height: 600, dpr: 1 };
    const acp = (claim: string, x: number) => ({ claim, package: null, description: claim !== 'G1', square: { x, y: 200, width: 8, height: 8 }, label: { ...diagram.nodes[0]!.text[0]!, text: claim } });
    const line = { ...edge('E1', [{ x: 104, y: 180 }], { x: 104, y: 260 }), acps: [acp('ACP1', 100), acp('G1', 140)] };
    // Found by its Claim, to be brought into view: its square and its label. A Claim drawn as a node is the node.
    const { square, label } = line.acps[0]!;
    const found = boundsOf({ ...diagram, edges: [line] }, 'ACP1')!;
    expect(found.x).toBe(Math.min(square.x, label.x));
    expect(found.x + found.width).toBe(Math.max(square.x + square.width, label.x + label.width));
    expect(found.y + found.height).toBeGreaterThanOrEqual(square.y + square.height);
    expect(boundsOf({ ...diagram, edges: [line] }, 'G1')).toEqual(drawnNode(diagram, 'G1')!.bounds);
    const drawing = recorder();
    draw(drawing.context, { ...diagram, edges: [line] }, at, palette, families, size, {
      selected: null,
      hovered: null,
      proposed: { added: new Set(), changed: new Set(['ACP1', 'G1']) },
    });
    // ACP1, and the node G1 itself.
    expect(drawing.outlines).toHaveLength(2);
    // Around the label too, which the outline would else run through.
    const around = drawing.framed.find((each) => each.x < square.x && each.y < square.y && each.x + each.width > square.x + square.width)!;
    expect(around.x + around.width).toBeGreaterThan(label.x + label.width);
  });

  it("marks an ACP's description with a problem beside its square, away from its label, and is pointed at there", () => {
    const at = { scale: 1, offsetX: 0, offsetY: 0 };
    const text = { ...diagram.nodes[0]!.text[0]!, size: 11, width: 30 };
    const acp = (claim: string, of: string | null, x: number, baseline: number) => ({ claim, package: of, description: of === null, square: { x: 400, y: 400, width: 10, height: 10 }, label: { ...text, text: claim, x, baseline } });
    const marks = new Map<string, 'warning'>([['ACP1', 'warning'], ['ACP2', 'warning']]);
    const on = (across: boolean, ...acps: ReturnType<typeof acp>[]): Diagram => ({
      ...diagram,
      edges: [{ ...edge('E1', across ? [{ x: 300, y: 405 }, { x: 500, y: 405 }] : [{ x: 405, y: 300 }, { x: 405, y: 500 }], across ? { x: 510, y: 405 } : { x: 405, y: 510 }), acps }],
    });
    // The mark is 16 px across, and 2 px from the square: beside the line, never on it.
    for (const [across, x, baseline, where] of [
      [false, 414, 409, { x: 390, y: 405 }], // the label on the right
      [false, 366, 409, { x: 420, y: 405 }], // on the left
      [false, 390, 392, { x: 390, y: 405 }], // above: either side
      [true, 390, 392, { x: 405, y: 420 }], // above
      [true, 390, 425, { x: 405, y: 390 }], // below
      [true, 414, 392, { x: 405, y: 420 }], // at a corner
      [true, 366, 425, { x: 405, y: 390 }],
    ] as const) {
      const shown = on(across, acp('ACP1', null, x, baseline));
      expect(hitProblemMark(shown, at, where.x, where.y, marks), `${across} ${x} ${baseline}`).toMatchObject({ id: 'ACP1', at: where });
      const fills = (problems: typeof marks) => {
        const drawing = recorder();
        draw(drawing.context, shown, at, palette, families, { width: 800, height: 600, dpr: 1 }, { selected: null, hovered: null, problems });
        return drawing.fills.length;
      };
      expect(fills(marks)).toBe(fills(new Map()) + 2);
    }
    // Two close together on a line: a press is the nearer's.
    const lower = acp('ACP2', null, 414, 421);
    const two = on(false, acp('ACP1', null, 414, 409), { ...lower, square: { ...lower.square, y: 412 } });
    expect(hitProblemMark(two, at, 390, 405, marks)?.id).toBe('ACP1');
    expect(hitProblemMark(two, at, 390, 417, marks)?.id).toBe('ACP2');
    // One that opens a confidence argument is marked there, on its goal.
    expect(hitProblemMark(on(false, acp('ACP2', 'confidence', 414, 409)), at, 390, 405, marks)).toBeNull();
  });

  it('says in the overview how far an ACP’s description is reviewed, and that it has something to resolve', () => {
    const at = { scale: 0.3, offsetX: 0, offsetY: 0 };
    const acp = (claim: string, x: number, of: string | null) => ({ claim, package: of, description: of === null, square: { x, y: 200, width: 8, height: 8 }, label: { ...diagram.nodes[0]!.text[0]!, text: claim } });
    const line = { ...edge('E1', [{ x: 104, y: 180 }], { x: 104, y: 260 }), acps: [acp('ACP1', 100, null), acp('ACP2', 140, 'confidence')] };
    const drawnWith = (review: 'never' | 'partly' | 'reviewed', problems = new Map<string, 'warning'>()) => {
      const drawing = recorder();
      const overview = new Map(['ACP1', 'ACP2'].map((id) => [id, { review, unfinished: null }]));
      draw(drawing.context, { ...diagram, nodes: [], edges: [line] }, at, palette, families, { width: 800, height: 600, dpr: 1 }, { selected: null, hovered: null, overview, problems });
      return drawing;
    };
    // One square: ACP2 opens another module, which says it there.
    expect(drawnWith('never').outlines).toEqual([{ style: palette.line, dash: [2, 2] }]);
    expect(drawnWith('partly').outlines).toEqual([{ style: palette.line, dash: [] }]);
    const last = (review: 'partly' | 'reviewed') => drawnWith(review).rects.at(-1)!;
    expect(last('partly')).toMatchObject({ style: palette.ground, width: 9 });
    expect(last('reviewed')).toMatchObject({ style: palette.line, width: 9 });
    const none = drawnWith('never').fills.length;
    expect(drawnWith('never', new Map([['ACP1', 'warning'], ['ACP2', 'warning']])).fills).toHaveLength(none + 2);
  });
});

describe('a review request', () => {
  const at = { scale: 1, offsetX: 0, offsetY: 0 };
  const size = { width: 800, height: 600, dpr: 1 };
  const requested = { nodes: new Set(['G1']), checked: new Set<string>(), being: new Set<string>() };
  const drawn = (marks: { checked?: string[]; being?: string[] }, viewport = at) => {
    const drawing = recorder();
    draw(drawing.context, diagram, viewport, palette, families, size, {
      selected: null,
      hovered: null,
      requested: { nodes: requested.nodes, checked: new Set(marks.checked ?? []), being: new Set(marks.being ?? []) },
    });
    return drawing;
  };
  const whole = (arc: { start: number; end: number }) => arc.start === 0 && arc.end === Math.PI * 2;
  // The mark's arcs: those centred on the top left corner of the outline, 6 px outside the node.
  const markArcs = (drawing: ReturnType<typeof recorder>, x = -6, y = -6) => drawing.arcs.filter((arc) => arc.x === x && arc.y === y);

  it('outlines a node in dots whatever its check', () => {
    for (const marks of [{}, { being: ['G1'] }, { checked: ['G1'] }]) {
      const drawing = drawn(marks);
      // Dots: a dash far shorter than its gap.
      const dotted = drawing.dashes.find((pattern) => pattern.length === 2);
      expect(dotted && dotted[0]! < dotted[1]!).toBe(true);
      expect(drawing.strokes).toContain('#05c');
    }
  });

  it('marks a node to check, being checked and checked at its top left corner, told apart by shape', () => {
    // To check: a ring on the node's fill, and nothing filled in the request's colour.
    const toCheck = drawn({});
    expect(markArcs(toCheck).length).toBeGreaterThan(0);
    expect(markArcs(toCheck).every(whole)).toBe(true);
    expect(toCheck.fills).toContain(palette.fill);
    expect(toCheck.fills).not.toContain('#05c');

    // Being checked: the ring, and its left half filled in the request's colour.
    const being = drawn({ being: ['G1'] });
    expect(being.fills).toContain('#05c');
    expect(markArcs(being).some((arc) => arc.start === Math.PI / 2 && arc.end === (Math.PI * 3) / 2)).toBe(true);
    expect(markArcs(being).some(whole)).toBe(true);

    // Checked: a disc in the request's colour, with its tick in the node's fill; no half.
    const checked = drawn({ checked: ['G1'], being: ['G1'] });
    expect(checked.fills).toContain('#05c');
    expect(checked.strokes).toContain(palette.fill);
    expect(markArcs(checked).every(whole)).toBe(true);
    expect(markArcs(checked)).toHaveLength(1);
  });

  it('draws the mark in CSS px whatever the zoom, smaller far out, and clear of the problem mark at 25%', () => {
    expect(requestedMarkSize(1)).toBe(14);
    expect(requestedMarkSize(0.5)).toBe(14);
    expect(requestedMarkSize(0.25)).toBe(8);
    expect(requestedMarkSize(0.1)).toBe(8);
    expect(requestedMarkSize(0.25)).toBeLessThanOrEqual(problemMarkSize(0.25));
    const far = { scale: 0.25, offsetX: 100, offsetY: 100 };
    // At 25%, its radius is 4 px, as drawn, 6 px outside the node's corner.
    expect(markArcs(drawn({ checked: ['G1'] }, far), 94, 94).map((arc) => arc.radius)).toEqual([4]);
    // Beside the problem mark of the same node, of every shape a node has, never on it.
    const shapes: DiagramNode['shape'][] = [
      { type: 'rectangle', rect: { x: 0, y: 0, width: 200, height: 80 } },
      { type: 'ellipse', rect: { x: 0, y: 0, width: 120, height: 60 } },
      { type: 'circle', rect: { x: 0, y: 0, width: 50, height: 50 } },
      { type: 'parallelogram', rect: { x: 0, y: 0, width: 200, height: 80 }, skew: 20 },
      { type: 'roundedRectangle', rect: { x: 0, y: 0, width: 200, height: 80 }, radius: 16 },
    ];
    for (const shape of shapes) {
      const shaped = { ...diagram.nodes[0]!, shape };
      const ours = requestedMarkCentre(shaped, far);
      const theirs = problemMarkCentre(shaped, far, []);
      const reach = (requestedMarkSize(0.25) + problemMarkSize(0.25)) / 2;
      expect(Math.hypot(ours.x - theirs.x, ours.y - theirs.y), shape.type).toBeGreaterThan(reach);
    }
  });

  it('draws the mark of a node just out of view whose mark is in it', () => {
    // G1 begins 3 px right of the canvas: its mark, 6 px left of it, is in view.
    const drawing = drawn({}, { scale: 1, offsetX: 803, offsetY: 0 });
    expect(markArcs(drawing, 797, -6).length).toBeGreaterThan(0);
  });

  it('is not drawn while a proposal is', () => {
    const both = recorder();
    draw(both.context, diagram, at, palette, families, size, {
      selected: null,
      hovered: null,
      requested,
      proposed: { added: new Set(['G1']), changed: new Set() },
    });
    expect(both.strokes).not.toContain('#05c');
    expect(both.fills).not.toContain('#05c');
    expect(both.outlines).toEqual([{ style: '#08f', dash: [] }]);
  });

  it('is not drawn with no request open', () => {
    const none = recorder();
    draw(none.context, diagram, at, palette, families, size, { selected: null, hovered: null, requested: null });
    expect(none.strokes).not.toContain('#05c');
    expect(none.fills).not.toContain('#05c');
  });
});

describe('underline', () => {
  // DATUM's Diagram canvas: straight lines on whole device pixels (#1082).
  it('puts its top on a whole device pixel and makes it whole device pixels thick', () => {
    // dpr 1, scale 1.5, offset 0.3: (40 + 2) * 1.5 + 0.3 = 63.3 rounds to 63; 1px is one row.
    const one = underline(40, 2, 1, { scale: 1.5, offsetX: 0, offsetY: 0.3, dpr: 1 });
    expect(one.y * 1.5 + 0.3).toBeCloseTo(63, 9);
    expect(one.height * 1.5).toBeCloseTo(1, 9);
    // dpr 1.25: 63.3 CSS px is device row 79.125, rounded to 79; 1px is 1.25 rows, rounded to 1.
    const fractional = underline(40, 2, 1, { scale: 1.5, offsetX: 0, offsetY: 0.3, dpr: 1.25 });
    expect((fractional.y * 1.5 + 0.3) * 1.25).toBeCloseTo(79, 9);
    expect(fractional.height * 1.5 * 1.25).toBeCloseTo(1, 9);
    // dpr 2: 2px of the hovered line is four rows.
    const hovered = underline(40, 2, 2, { scale: 1.5, offsetX: 0, offsetY: 0.3, dpr: 2 });
    expect((hovered.y * 1.5 + 0.3) * 2).toBeCloseTo(127, 9);
    expect(hovered.height * 1.5 * 2).toBeCloseTo(4, 9);
  });

  // DATUM's Diagram canvas: baseline + 2px at 100%, the offset scaling with
  // the text, so the line neither cuts descenders zoomed in nor floats
  // below the text zoomed out (design review of #1089).
  it('keeps its gap below the baseline in proportion to the text', () => {
    const gapAt = (scale: number) => underline(40, 2, 1, { scale, offsetX: 0, offsetY: 0, dpr: 1 }).y * scale - 40 * scale;
    expect(gapAt(4)).toBeCloseTo(8, 9);
    expect(gapAt(0.5)).toBeCloseTo(1, 9);
  });

  // At a fractional ratio the line under the pointer stays twice the line at
  // rest: at 1.5 the rest line is 2 rows, the hovered one 4, not 3.
  it('keeps the hovered line twice as thick as the line at rest', () => {
    for (const dpr of [1, 1.25, 1.5, 2, 3]) {
      const rest = underline(40, 2, 1, { scale: 1, offsetX: 0, offsetY: 0, dpr }).height * dpr;
      const hovered = underline(40, 2, 2, { scale: 1, offsetX: 0, offsetY: 0, dpr }).height * dpr;
      expect(hovered, `dpr ${dpr}`).toBeCloseTo(2 * rest, 9);
    }
  });

  it('is never thinner than one device pixel', () => {
    const thin = underline(40, 2, 1, { scale: 1, offsetX: 0, offsetY: 0, dpr: 0.4 });
    expect(thin.height * 0.4).toBeCloseTo(1, 9);
  });
});

describe('terms', () => {
  // "Statement of G1" at x 0, baseline 40, size 14: "of" used at x 70, 14 wide.
  const marked: Diagram = {
    ...diagram,
    nodes: [
      { ...node('G1', 0), terms: [{ term: 't_of', occurrence: 0, x: 70, baseline: 40, width: 14, size: 14 }] },
      node('G2', 5000),
    ],
  };
  const screen = { width: 800, height: 600, dpr: 1 };
  // What is drawn as a rectangle, but the ground.
  const underlines = (rects: { style: string }[]) => rects.filter((rect) => rect.style !== palette.ground);

  it('underlines each use 1px in the secondary colour, and the hovered one 2px in the text colour', () => {
    const plain = recorder();
    draw(plain.context, marked, { scale: 2, offsetX: 0, offsetY: 0 }, palette, families, screen, { selected: null, hovered: null, terms: { hovered: null } });
    // At baseline + 2 units (2px at 100%, 4 screen px at scale 2: the gap
    // scales with the text), inset 1 unit at both ends, 1 screen px high.
    expect(underlines(plain.rects)).toEqual([{ style: '#666', x: 71, y: 42, width: 12, height: 0.5 }]);

    const hovered = recorder();
    draw(hovered.context, marked, { scale: 2, offsetX: 0, offsetY: 0 }, palette, families, screen, {
      selected: null,
      hovered: null,
      terms: { hovered: { node: 'G1', occurrence: 0 } },
    });
    expect(underlines(hovered.rects)).toEqual([{ style: '#000', x: 71, y: 42, width: 12, height: 1 }]);
  });

  it('snap to whole device pixels, its top and its thickness, wherever the view is (#1082)', () => {
    // At scale 1.5 and offset 0.3 the unsnapped top, (40 + 2) * 1.5 + 0.3 =
    // 63.3 CSS px, spreads a 1px line over two device rows.
    const plain = recorder();
    draw(plain.context, marked, { scale: 1.5, offsetX: 0, offsetY: 0.3 }, palette, families, screen, { selected: null, hovered: null, terms: { hovered: null } });
    const [rect] = plain.rects.filter((each) => each.style !== palette.ground);
    const device = (y: number) => y * 1.5 + 0.3;
    expect(device(rect.y)).toBeCloseTo(63, 9);
    expect(device(rect.y + rect.height)).toBeCloseTo(64, 9);
  });

  it('draws no underline where only identifiers are drawn', () => {
    const far = recorder();
    draw(far.context, marked, { scale: 0.3, offsetX: 0, offsetY: 0 }, palette, families, screen, { selected: null, hovered: null, terms: { hovered: null } });
    expect(underlines(far.rects)).toEqual([]);
  });

  it('finds a use on its stretch of the line, and none where the text is too small to read', () => {
    const viewport = { scale: 1, offsetX: 0, offsetY: 0 };
    expect(hitTerm(marked, viewport, 75, 35)?.mark.term).toBe('t_of');
    expect(hitTerm(marked, viewport, 75, 35)?.node).toBe('G1');
    // Beside it on the line, and above the line box.
    expect(hitTerm(marked, viewport, 60, 35)).toBeNull();
    expect(hitTerm(marked, viewport, 75, 20)).toBeNull();
    // Far out, no use is found.
    expect(hitTerm(marked, { scale: 0.3, offsetX: 0, offsetY: 0 }, 75 * 0.3, 35 * 0.3)).toBeNull();
  });
});

/** An edge along `points` to `tip`, its arrowhead pointing down. */
function edge(relationship: string, points: { x: number; y: number }[], tip: { x: number; y: number }, line: DiagramEdge['line'] = 'solid'): DiagramEdge {
  const all = [...points, tip];
  const xs = all.map((point) => point.x);
  const ys = all.map((point) => point.y);
  return {
    relationship,
    from: 'G1',
    to: 'G2',
    toRelationship: false,
    kind: line === 'dashed' ? 'challenge' : 'supportedBy',
    line,
    points,
    arrowhead: line === 'solid' ? 'filled' : 'open',
    head: [tip, { x: tip.x - 5, y: tip.y - 10 }, { x: tip.x + 5, y: tip.y - 10 }],
    acps: [],
    multiplicity: null,
    cross: null,
    heads: [],
    bounds: { x: Math.min(...xs) - 5, y: Math.min(...ys), width: Math.max(...xs) - Math.min(...xs) + 10, height: Math.max(...ys) - Math.min(...ys) },
  };
}

describe('a choice (E14)', () => {
  const unit = { scale: 1, offsetX: 0, offsetY: 0 };
  const at = { width: 800, height: 600, dpr: 1 };
  const rect = { x: 82, y: 100, width: 36, height: 20 };
  const choice: DiagramNode = {
    ...node('ch', 0),
    kind: 'choice',
    shape: { type: 'diamond', rect },
    text: [],
    decorators: [{ type: 'choiceLabel', label: { text: '1 of 3', role: 'choice', x: 124, baseline: 114, width: 30, size: 11, weight: 400 } }],
    bounds: { ...rect, width: 72 },
  };

  it('fills its diamond solid in the line colour and draws its label beside it, near only', () => {
    const near = recorder();
    draw(near.context, { nodes: [choice], edges: [], bounds: choice.bounds }, unit, palette, families, at);
    expect(near.fills[0]).toBe(palette.line);
    expect(near.texts).toEqual(['1 of 3']);
    expect(near.fonts).toEqual(['400 11px mono']);
    const far = recorder();
    draw(far.context, { nodes: [choice], edges: [], bounds: choice.bounds }, { scale: 0.3, offsetX: 0, offsetY: 0 }, palette, families, at);
    expect(far.texts).toEqual([]);
  });

  it('draws its second selected line 1px outside it, as one inside would not show on the solid diamond (WCAG 1.4.1, #1353, #1425)', () => {
    const diagram = { nodes: [choice], edges: [], bounds: choice.bounds };
    for (const scale of [1, 2]) {
      const view = { ...unit, scale };
      const plain = recorder();
      draw(plain.context, diagram, view, palette, families, at, { selected: null, hovered: null });
      const selected = recorder();
      draw(selected.context, diagram, view, palette, families, at, { selected: 'ch', hovered: null });
      // One stroke more: the ring, after the diamond, in the selection's
      // colour and 1px on screen, as the diamond's own.
      expect(selected.strokes.length).toBe(plain.strokes.length + 1);
      expect(selected.strokes.slice(-1)).toEqual([palette.selectedLine]);
      expect(selected.widths.slice(-2).map((width) => width * scale)).toEqual([1, 1]);
      // A diamond about the same centre, each side 0.5px + 1px + 0.5px (half
      // the diamond's outline, the gap, half the ring) out from the
      // diamond's on screen: 1px of ground at every zoom.
      const ring = selected.shapes.filter((points) => points.length === 4).at(-1)!;
      const [top, right, bottom, left] = ring;
      // The diamond as drawn, on the device's pixels.
      const inner = snapper({ ...view, dpr: 1 }).rect(rect, 1);
      const centre = { x: inner.x + inner.width / 2, y: inner.y + inner.height / 2 };
      expect(top.x).toBeCloseTo(centre.x);
      expect(right.y).toBeCloseTo(centre.y);
      expect(bottom.y - centre.y).toBeCloseTo(centre.y - top.y);
      expect(right.x - centre.x).toBeCloseTo(centre.x - left.x);
      // The distance from the diamond's top-right side to the ring's.
      const a = rect.width / 2;
      const b = rect.height / 2;
      const side = Math.hypot(a, b);
      const across = (((right.x - centre.x) * b) / side - a * (b / side)) * scale;
      expect(across).toBeCloseTo(2);
      expect((((centre.y - top.y) * a) / side - b * (a / side)) * scale).toBeCloseTo(2);
    }
    // Panned by a part of a pixel, and at a ratio of 1.5, the ground stays as
    // wide as the lines on every side: the ring is about the drawn diamond.
    for (const [dpr, offset] of [[1, 0.4], [1, 0.75], [1.5, 0.3], [2, 0.6]]) {
      const view = { scale: 1, offsetX: offset, offsetY: offset };
      const panned = recorder();
      draw(panned.context, diagram, view, palette, families, { ...at, dpr }, { selected: 'ch', hovered: null });
      const inner = snapper({ ...view, dpr }).rect(rect, 1);
      const [top, right, bottom, left] = panned.shapes.filter((points) => points.length === 4).at(-1)!;
      const slope = Math.min(inner.width, inner.height) / Math.hypot(inner.width, inner.height);
      const steep = Math.max(inner.width, inner.height) / Math.hypot(inner.width, inner.height);
      const rows = strokeRows(1, dpr);
      for (const out of [(right.x - (inner.x + inner.width)) * slope, (inner.x - left.x) * slope, (inner.y - top.y) * steep, (bottom.y - (inner.y + inner.height)) * steep])
        expect(out * dpr, `ratio ${dpr}, panned ${offset}`).toBeCloseTo(2 * rows);
    }
    // Its label kept clear: the ring is cut 2px short of it, open there.
    const labelled = recorder();
    draw(labelled.context, diagram, unit, palette, families, at, { selected: 'ch', hovered: null });
    const room = rect.width + rect.height;
    expect(labelled.paths).toContainEqual({ x: rect.x - room, y: rect.y - room, width: 124 - 2 - (rect.x - room), height: rect.height + 2 * room });
    // The focus ring goes outside the ring, 3px of ground after it, as
    // after a shape; a proposal's outline outside its furthest point.
    const marks = { selected: 'ch', hovered: null };
    expect(ringBeyond('ch', marks, false, choice)).toBe(2.5);
    expect(ringBeyond('ch', { selected: null, hovered: null }, false, choice)).toBe(0);
    expect(ringBeyond('ch', { ...marks, move: { source: 'ch', allowed: new Set<string>() } }, true, choice)).toBe(0);
    const proposedOn = { ...marks, proposed: { added: new Set(['ch']), changed: new Set<string>() } };
    const past = (2.5 * Math.hypot(36, 20)) / 20;
    expect(ringBeyond('ch', proposedOn, false, choice)).toBeCloseTo(5 + past + 1 + 1);
    const outlined = recorder();
    draw(outlined.context, diagram, unit, palette, families, at, proposedOn);
    const plainProposal = recorder();
    draw(plainProposal.context, diagram, unit, palette, families, at, { ...proposedOn, selected: null });
    // Each placed from the snapped outline on whole device pixels (#1090),
    // within a device pixel of where it would be unsnapped.
    const snap = snapper({ ...unit, dpr: 1 });
    const near = (drawn: Rect, exact: Rect) => {
      expect(Math.abs(drawn.x - exact.x)).toBeLessThanOrEqual(1);
      expect(Math.abs(drawn.y - exact.y)).toBeLessThanOrEqual(1);
      expect(Math.abs(drawn.x + drawn.width - (exact.x + exact.width))).toBeLessThanOrEqual(1);
      expect(Math.abs(drawn.y + drawn.height - (exact.y + exact.height))).toBeLessThanOrEqual(1);
    };
    expect(plainProposal.framed).toEqual([snap.around(rect, 1, 5, 2)]);
    near(plainProposal.framed[0], { x: rect.x - 5, y: rect.y - 5, width: rect.width + 10, height: rect.height + 10 });
    const pushed = 5 + past + 1;
    expect(outlined.framed).toEqual([snap.around(rect, 1, pushed, 2)]);
    near(outlined.framed[0], { x: rect.x - pushed, y: rect.y - pushed, width: rect.width + 2 * pushed, height: rect.height + 2 * pushed });
    // Hovered alone, no ring: the heavier outline still says hovered.
    const hovered = recorder();
    draw(hovered.context, diagram, unit, palette, families, at, { selected: null, hovered: 'ch' });
    expect(hovered.strokes).not.toContain(palette.selectedLine);
    // Selected as well, it keeps the plain one, as any selected node does.
    const both = recorder();
    draw(both.context, diagram, unit, palette, families, at, { selected: 'ch', hovered: 'ch' });
    expect(both.widths.slice(-2)).toEqual([1, 1]);
    // Resting on a change its outline is 2px: the ring is as far from it.
    const resting = recorder();
    const change = { nodes: new Map([['ch', 'rests' as const]]), lines: new Set<string>() };
    draw(resting.context, diagram, unit, palette, families, at, { ...marks, change });
    expect(resting.widths.slice(-2)).toEqual([2, 1]);
    expect(ringBeyond('ch', { ...marks, change }, false, choice)).toBe(3);
    // In forced colours too: the same two 1px lines, no heavier outline.
    const forced = recorder();
    draw(forced.context, diagram, unit, { ...palette, forced: true }, families, at, { selected: 'ch', hovered: null });
    expect(forced.widths.slice(-2)).toEqual([1, 1]);
    expect(forced.strokes.at(-1)).toBe(palette.selectedLine);
    // While it is the node a move is chosen for, the places it may go are
    // the marked ones: no ring.
    const moving = recorder();
    draw(moving.context, diagram, unit, palette, families, at, { selected: 'ch', hovered: null, move: { source: 'ch', allowed: new Set<string>() } });
    const unmarked = recorder();
    draw(unmarked.context, diagram, unit, palette, families, at, { selected: null, hovered: null });
    expect(moving.strokes.length).toBe(unmarked.strokes.length);
    // In forced colours it keeps both lines, as any node moved does.
    const forcedMove = recorder();
    draw(forcedMove.context, diagram, unit, { ...palette, forced: true }, families, at, { selected: 'ch', hovered: null, move: { source: 'ch', allowed: new Set<string>() } });
    expect(forcedMove.strokes.length).toBe(unmarked.strokes.length + 1);
    // And the focus ring stays as clear of the outer one.
    const moved = { selected: 'ch', hovered: null, move: { source: 'ch', allowed: new Set<string>() } };
    expect(ringBeyond('ch', moved, true, choice, true)).toBe(2.5);
  });

  it('draws no arrowhead on the line into it', () => {
    const line = edge('i', [{ x: 100, y: 0 }, { x: 100, y: 100 }], { x: 100, y: 100 });
    const into = { ...line, arrowhead: 'none' as const, head: [line.head[0], line.head[0], line.head[0]] };
    const headed = recorder();
    draw(headed.context, { nodes: [], edges: [line], bounds: line.bounds }, unit, palette, families, at);
    const bare = recorder();
    draw(bare.context, { nodes: [], edges: [into], bounds: line.bounds }, unit, palette, families, at);
    // The line alone: one stroke and one fill fewer than with a head.
    expect(bare.strokes.length).toBe(headed.strokes.length - 1);
    expect(bare.fills.length).toBe(headed.fills.length - 1);
  });
});

describe('the defeated cross (DF3, DF4)', () => {
  const unit = { scale: 1, offsetX: 0, offsetY: 0 };
  const at = { width: 800, height: 600, dpr: 1 };
  const cross = {
    strokes: [
      [{ x: 0, y: 0 }, { x: 200, y: 80 }],
      [{ x: 200, y: 0 }, { x: 0, y: 80 }],
    ] as [[{ x: number; y: number }, { x: number; y: number }], [{ x: number; y: number }, { x: number; y: number }]],
  };

  it('draws two strokes over a defeated node, near and far, in the line colour', () => {
    const plain = node('G1', 0);
    const defeated: DiagramNode = { ...plain, decorators: [{ type: 'defeated', cross }] };
    for (const scale of [1, 0.3]) {
      const view = { ...unit, scale };
      const without = recorder();
      draw(without.context, { nodes: [plain], edges: [], bounds: plain.bounds }, view, palette, families, at);
      const with_ = recorder();
      draw(with_.context, { nodes: [defeated], edges: [], bounds: plain.bounds }, view, palette, families, at);
      expect(with_.strokes.length).toBe(without.strokes.length + 2);
      expect(with_.strokes.slice(-2)).toEqual([palette.line, palette.line]);
      expect(with_.widths.slice(-2).map((width) => width * scale)).toEqual([1.5, 1.5]);
    }
  });

  it("draws two strokes across a defeated line, in the line's colour", () => {
    const line = edge('i', [{ x: 100, y: 0 }, { x: 100, y: 100 }], { x: 100, y: 100 });
    const defeated: DiagramEdge = {
      ...line,
      cross: {
        strokes: [
          [{ x: 95, y: 45 }, { x: 105, y: 55 }],
          [{ x: 105, y: 45 }, { x: 95, y: 55 }],
        ],
      },
    };
    const without = recorder();
    draw(without.context, { nodes: [], edges: [line], bounds: line.bounds }, unit, palette, families, at);
    const with_ = recorder();
    draw(with_.context, { nodes: [], edges: [defeated], bounds: line.bounds }, unit, palette, families, at);
    expect(with_.strokes.length).toBe(without.strokes.length + 2);
    expect(with_.strokes.slice(-2)).toEqual([palette.line, palette.line]);
  });
});

describe('the architecture view (CA9 to CA11)', () => {
  const unit = { scale: 1, offsetX: 0, offsetY: 0 };
  const at = { width: 800, height: 600, dpr: 1 };
  const symbol: DiagramNode = {
    ...node('pkg_vehicle', 0),
    kind: 'module',
    decorators: [
      {
        type: 'connector',
        square: { x: 96, y: -4, width: 8, height: 8 },
        label: { text: 'VehicleInterface', role: 'interface', x: 70, baseline: 16, width: 60, size: 11, weight: 400 },
        interfaces: ['api_vehicle'],
      },
    ],
    opensModule: 'pkg_vehicle',
  };

  it('draws an interface connector: its square outlined and its identifier, which goes far out', () => {
    const near = recorder();
    draw(near.context, { nodes: [symbol], edges: [], bounds: symbol.bounds }, unit, palette, families, at);
    // On the device's pixels (#1090).
    const square = { x: 96, y: -4, width: 8, height: 8 };
    expect(near.paths).toContainEqual(snapper({ ...unit, dpr: 1 }).rect(square, 1));
    expect(near.texts).toContain('VehicleInterface');
    const far = recorder();
    draw(far.context, { nodes: [symbol], edges: [], bounds: symbol.bounds }, { scale: 0.4, offsetX: 0, offsetY: 0 }, palette, families, at);
    expect(far.paths).toContainEqual(snapper({ scale: 0.4, offsetX: 0, offsetY: 0, dpr: 1 }).rect(square, 1));
    expect(far.texts).not.toContain('VehicleInterface');
  });

  it('draws every head of a link: a composite’s two chevrons, and a filled head back', () => {
    const line = edge('pkg_a->pkg_b', [{ x: 100, y: 80 }, { x: 100, y: 190 }], { x: 100, y: 200 });
    const plain = recorder();
    draw(plain.context, { nodes: [], edges: [line], bounds: line.bounds }, unit, palette, families, at);
    const both = recorder();
    const back = { ...line, heads: [{ arrowhead: 'filled' as const, points: [{ x: 100, y: 80 }, { x: 95, y: 90 }, { x: 105, y: 90 }] }] };
    draw(both.context, { nodes: [], edges: [back], bounds: line.bounds }, unit, palette, families, at);
    // One more stroke and one more fill, in the line's colour: the head back.
    expect(both.strokes.length).toBe(plain.strokes.length + 1);
    expect(both.fills.length).toBe(plain.fills.length + 1);
    expect(both.fills.at(-1)).toBe(palette.line);
  });
});

describe('relationships', () => {
  // A bent line from (100, 80) down, across and down to (300, 200); and a second relationship beside it.
  const bent = edge('i1', [{ x: 100, y: 80 }, { x: 100, y: 140 }, { x: 300, y: 140 }, { x: 300, y: 190 }], { x: 300, y: 200 });
  const other = edge('k1', [{ x: 400, y: 80 }, { x: 400, y: 190 }], { x: 400, y: 200 }, 'dashed');
  const withEdges: Diagram = { nodes: [node('G1', 0)], edges: [bent, other], bounds: { x: 0, y: 0, width: 500, height: 200 } };
  const unit = { scale: 1, offsetX: 0, offsetY: 0 };

  it('measures the distance to any part of a line, and to its arrowhead', () => {
    expect(edgeDistance(bent, { x: 200, y: 143 })).toBeCloseTo(3);
    expect(edgeDistance(bent, { x: 100, y: 100 })).toBe(0);
    expect(edgeDistance(bent, { x: 300, y: 200 })).toBe(0);
    expect(edgeDistance(bent, { x: 200, y: 100 })).toBeCloseTo(40);
  });

  it('takes the line within reach of the pointer, on screen', () => {
    expect(hitEdge(withEdges, unit, 200, 140 + EDGE_REACH)?.relationship).toBe('i1');
    expect(hitEdge(withEdges, unit, 200, 141 + EDGE_REACH)).toBeNull();
    // Zoomed out to 25% the reach is still 5 px on screen: 20 in the diagram.
    const far = { scale: 0.25, offsetX: 0, offsetY: 0 };
    expect(hitEdge(withEdges, far, 50, 35 + 4)?.relationship).toBe('i1');
    expect(hitEdge(withEdges, far, 50, 35 + 7)).toBeNull();
  });

  it('takes the nearer of two lines', () => {
    const close = edge('i2', [{ x: 104, y: 80 }, { x: 104, y: 190 }], { x: 104, y: 200 });
    const both: Diagram = { ...withEdges, edges: [bent, close] };
    expect(hitEdge(both, unit, 101, 100)?.relationship).toBe('i1');
    expect(hitEdge(both, unit, 103, 100)?.relationship).toBe('i2');
  });

  it('takes a solid ball’s label for its line, where the label is drawn (#1579)', () => {
    const label = { text: '0..x', role: 'multiplicity' as const, x: 109, baseline: 186, width: 40, size: 11, weight: 400 };
    const many: DiagramEdge = { ...edge('m1', [{ x: 100, y: 80 }, { x: 100, y: 190 }], { x: 100, y: 200 }), multiplicity: { kind: 'many', centre: { x: 100, y: 183 }, radius: 4, label } };
    const labelled: Diagram = { ...withEdges, edges: [many, other] };
    expect(hitEdge(labelled, unit, 140, 182)?.relationship).toBe('m1');
    expect(hitOneEdge(labelled, unit, 140, 182)).toMatchObject({ edge: { relationship: 'm1' }, ambiguous: false });
    expect(hitEdge(labelled, unit, 155, 182)).toBeNull();
    // Far out the label is not drawn: nothing is there to press.
    expect(hitEdge(labelled, { scale: 0.5, offsetX: 0, offsetY: 0 }, 70, 91)).toBeNull();
  });

  it('names no line where two are as near, as on a trunk they share', () => {
    // i3 leaves G1 along i1's first segment, then turns away.
    const sharing = edge('i3', [{ x: 100, y: 80 }, { x: 100, y: 140 }, { x: 0, y: 140 }, { x: 0, y: 190 }], { x: 0, y: 200 });
    const both: Diagram = { ...withEdges, edges: [bent, sharing] };
    expect(hitOneEdge(both, unit, 101, 100)).toEqual({ edge: null, ambiguous: true });
    // On a branch of its own, the line is named.
    expect(hitOneEdge(both, unit, 200, 141).edge?.relationship).toBe('i1');
    expect(hitOneEdge(both, unit, 50, 141).edge?.relationship).toBe('i3');
    expect(hitOneEdge(both, unit, 250, 100)).toEqual({ edge: null, ambiguous: false });
    // Two lines of one relationship: the one relationship is meant.
    const premises: Diagram = { ...withEdges, edges: [bent, { ...sharing, relationship: 'i1', to: 'G3' }] };
    expect(hitOneEdge(premises, unit, 101, 100).edge?.relationship).toBe('i1');
  });

  it('puts a node before the line under it', () => {
    // (100, 79) is on G1 and within reach of the line that leaves its bottom edge.
    expect(hitId(withEdges, unit, 100, 79)).toBe('G1');
    expect(hitId(withEdges, unit, 100, 100)).toBe('i1 G1 G2');
    expect(hitId(withEdges, unit, 250, 300)).toBeNull();
  });

  // A second line of the same relationship, to another node.
  const second = { ...edge('i1', [{ x: 100, y: 80 }, { x: 100, y: 290 }], { x: 100, y: 300 }), to: 'G3' };
  const two: Diagram = { ...withEdges, edges: [bent, second] };

  it('names each line of a relationship apart, and bounds a node or one line', () => {
    expect(edgeKey(bent)).toBe('i1 G1 G2');
    expect(edgeKey(second)).toBe('i1 G1 G3');
    expect(findEdge(two, 'i1 G1 G3')).toBe(second);
    expect(findEdge(two, 'i1')).toBeNull();
    expect(boundsOf(two, 'G1')).toEqual({ x: 0, y: 0, width: 200, height: 80 });
    expect(boundsOf(two, 'i1 G1 G2')).toEqual(bent.bounds);
    expect(boundsOf(two, 'i1 G1 G3')).toEqual(second.bounds);
    expect(boundsOf(two, 'nothing')).toBeNull();
  });

  it('marks only the selected line of a relationship with several', () => {
    const drawn = recorder();
    draw(drawn.context, { ...two, nodes: [] }, unit, palette, families, { width: 800, height: 600, dpr: 1 }, { selected: 'i1 G1 G3', hovered: null });
    // The other line of i1 and its arrowhead stay plain; the selected one is drawn last.
    expect(drawn.strokes).toEqual(['#000', '#000', '#00f', '#00f']);
    expect(drawn.widths).toEqual([1, 1, 3, 3]);
  });

  it('draws a challenge dashed and a neutral edge dotted', () => {
    const dotted = edge('n1', [{ x: 450, y: 80 }, { x: 450, y: 190 }], { x: 450, y: 200 }, 'dotted');
    const drawn = recorder();
    draw(drawn.context, { ...withEdges, nodes: [], edges: [bent, other, dotted] }, unit, palette, families, { width: 800, height: 600, dpr: 1 });
    // Each edge sets its pattern, then clears it for the arrowhead.
    expect(drawn.dashes).toEqual([[], [], [6, 4], [], [1.5, 3.5], []]);
  });

  it('draws a solid ball with its label and a hollow ball without, each in the line colour and weight (E13)', () => {
    const label = { text: 'one per command (99)', role: 'multiplicity' as const, x: 109, baseline: 186, width: 80, size: 11, weight: 400 };
    const many: DiagramEdge = { ...edge('m1', [{ x: 100, y: 80 }, { x: 100, y: 190 }], { x: 100, y: 200 }), multiplicity: { kind: 'many', centre: { x: 100, y: 183 }, radius: 4, label } };
    const optional: DiagramEdge = { ...edge('o1', [{ x: 300, y: 80 }, { x: 300, y: 190 }], { x: 300, y: 200 }), multiplicity: { kind: 'optional', centre: { x: 300, y: 183 }, radius: 4, label: null } };
    const drawn = recorder();
    draw(drawn.context, { ...withEdges, nodes: [], edges: [many, optional] }, unit, palette, families, { width: 800, height: 600, dpr: 1 }, {
      selected: 'm1 G1 G2',
      hovered: null,
    });
    // The optional line first, the selected one last: each line, its
    // arrowhead, then its ball, stroked in the line's colour and weight.
    expect(drawn.strokes).toEqual(['#000', '#000', '#000', '#00f', '#00f', '#00f']);
    expect(drawn.widths).toEqual([1, 1, 1, 3, 3, 3]);
    // Filled: the hollow ball with the ground, the solid one with the line.
    expect(drawn.fills).toEqual(['#000', '#fff', '#00f', '#00f']);
    // Only the solid ball's label, in the identifier family.
    expect(drawn.texts).toEqual(['one per command (99)']);
    expect(drawn.fonts[0]).toContain(families.identifier);

    // Far out, the balls alone.
    const far = recorder();
    draw(far.context, { ...withEdges, nodes: [], edges: [many] }, { scale: 0.3, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(far.texts).toEqual([]);
  });

  it('marks the selected line by colour and weight, and the hovered one by weight', () => {
    const drawn = recorder();
    draw(drawn.context, { ...withEdges, nodes: [] }, unit, palette, families, { width: 800, height: 600, dpr: 1 }, {
      selected: 'k1 G1 G2',
      hovered: 'i1 G1 G2',
    });
    // The hovered line and its arrowhead, then the selected ones, which are drawn last.
    expect(drawn.strokes).toEqual(['#000', '#000', '#00f', '#00f']);
    expect(drawn.widths).toEqual([2, 2, 3, 3]);

    const plain = recorder();
    draw(plain.context, { ...withEdges, nodes: [] }, unit, palette, families, { width: 800, height: 600, dpr: 1 });
    expect(plain.widths).toEqual([1, 1, 1, 1]);
  });
});

// DATUM's Diagram canvas: straight lines on whole device pixels (#1090).
describe('lines on device pixels', () => {
  const ratios = [1, 1.25, 1.5, 2, 3];
  const zooms = [0.51, 1, 1.37, 2];
  // Offsets and coordinates that are not whole, as panning and af-layout give.
  const offsetX = 13.37;
  const offsetY = 7.71;
  /** Where a line's two sides are, in device px, at `value` with `rows` rows. */
  const sides = (value: number, offset: number, scale: number, dpr: number, rows: number) => {
    const middle = (value * scale + offset) * dpr;
    return [middle - rows / 2, middle + rows / 2];
  };
  const whole = (value: number) => Math.abs(value - Math.round(value)) < 1e-6;

  it('rounds a 1px line to whole rows, at least one, and an n px line to n times those rows', () => {
    expect([0.4, 1, 1.25, 1.5, 1.75, 2, 3].map((dpr) => strokeRows(1, dpr))).toEqual([1, 1, 1, 2, 2, 2, 3]);
    expect([1, 1.5, 2, 3].map((dpr) => strokeRows(2, dpr))).toEqual([2, 4, 4, 6]);
    // A width that is not whole is rounded after the multiple: a selected line's 2.5.
    expect([1, 1.5, 2].map((dpr) => strokeRows(2.5, dpr))).toEqual([3, 5, 5]);
  });

  it('puts both sides of a line on whole device pixels, never more than half a pixel from where it was', () => {
    for (const dpr of ratios) {
      for (const scale of zooms) {
        const snap = snapper({ scale, offsetX, offsetY, dpr });
        for (const css of [1, 2, 2.5, 3]) {
          const rows = strokeRows(css, dpr);
          expect(snap.width(css) * scale * dpr, `width ${css} at ${dpr}`).toBeCloseTo(rows, 9);
          for (const value of [0, 10.3, 99.95, 417.123]) {
            const at = `${css}px at ${value}, dpr ${dpr}, zoom ${scale}`;
            for (const [snapped, offset] of [
              [snap.x(value, css), offsetX],
              [snap.y(value, css), offsetY],
            ]) {
              const [low, high] = sides(snapped, offset, scale, dpr, rows);
              expect(whole(low) && whole(high), at).toBe(true);
              expect(Math.abs((snapped - value) * scale * dpr), at).toBeLessThanOrEqual(0.5 + 1e-9);
            }
          }
        }
      }
    }
  });

  it("draws a node's outline and a line's straight runs on whole device pixels", () => {
    const curve = edge('i2', [{ x: 300.3, y: 10.1 }, { x: 320.7, y: 30.9 }, { x: 350.2, y: 40.4 }], { x: 352.1, y: 50.3 });
    const placed: Diagram = {
      nodes: [{ ...node('G1', 10.3), shape: { type: 'rectangle', rect: { x: 10.3, y: 0.45, width: 200.2, height: 80.6 } } }],
      edges: [
        edge('i1', [{ x: 110.45, y: 81.05 }, { x: 110.45, y: 140.7 }, { x: 260.15, y: 140.7 }, { x: 260.15, y: 189.6 }], { x: 260.15, y: 199.6 }),
        curve,
      ],
      bounds: { x: 0, y: 0, width: 400, height: 300 },
    };
    for (const dpr of ratios) {
      for (const scale of zooms) {
        const drawn = recorder();
        draw(drawn.context, placed, { scale, offsetX, offsetY }, palette, families, { width: 800, height: 600, dpr });
        const at = `dpr ${dpr}, zoom ${scale}`;
        // The line first: its width, then each run on whole pixels across it.
        const rows = drawn.widths[0] * scale * dpr;
        expect(rows, at).toBeCloseTo(strokeRows(1, dpr), 9);
        const route = drawn.vertices.slice(0, 4);
        const crisp = (value: number, offset: number) => sides(value, offset, scale, dpr, rows).every(whole);
        for (const [index, axis] of [
          [0, 'x'],
          [1, 'x'],
          [1, 'y'],
          [2, 'y'],
          [2, 'x'],
          [3, 'x'],
        ] as const) {
          expect(crisp(route[index][axis], axis === 'x' ? offsetX : offsetY), `${at}: point ${index} ${axis}`).toBe(true);
        }
        // Its runs stay straight: a vertical run's two ends share an x.
        expect(route[0].x).toBe(route[1].x);
        expect(route[1].y).toBe(route[2].y);
        expect(route[2].x).toBe(route[3].x);
        // The arrowhead's tip is on the line, and the head is moved whole.
        const head = drawn.vertices.slice(4, 7);
        expect(head[0].x).toBe(route[3].x);
        expect(head[1].x - head[0].x).toBeCloseTo(-5, 9);
        expect(head[2].x - head[0].x).toBeCloseTo(5, 9);
        expect(head[1].y - head[0].y).toBeCloseTo(-10, 9);
        // A curve's points are left where they are, so it is not bent into steps.
        expect(drawn.vertices.slice(7, 10)).toEqual(curve.points);
        // The node's outline: its rectangle's four sides.
        const outline = drawn.paths[0];
        const width = drawn.widths[4] * scale * dpr;
        expect(width, at).toBeCloseTo(strokeRows(1, dpr), 9);
        for (const x of [outline.x, outline.x + outline.width]) expect(sides(x, offsetX, scale, dpr, width).every(whole), `${at}: x ${x}`).toBe(true);
        for (const y of [outline.y, outline.y + outline.height]) expect(sides(y, offsetY, scale, dpr, width).every(whole), `${at}: y ${y}`).toBe(true);
      }
    }
  });

  it('keeps the focus ring and a proposal outline as far from the node outline on every side, a small selected one heavy (#1391)', () => {
    // Sides at fractional device positions, which round apart one by one.
    for (const rect of [
      { x: 10.2, y: 10.7, width: 100.4, height: 100 },
      { x: 10.7, y: 10.2, width: 100, height: 100.4 },
    ]) {
      const placed: Diagram = { ...diagram, nodes: [{ ...node('G1', 0), shape: { type: 'rectangle', rect }, bounds: rect }] };
      for (const dpr of [1, 1.5, 2]) {
        // At 7%, the node is 7px on screen: too small for the line inside, its selected outline is 2px.
        for (const [scale, selected] of [
          [1, null],
          [1, 'G1'],
          [0.07, null],
          [0.07, 'G1'],
        ] as const) {
          /** Device px per unit of the drawing. */
          const k = scale * dpr;
          const drawn = recorder();
          const marks: Marks = { selected, hovered: null, focus: 'G1', proposed: { added: new Set(['G1']), changed: new Set() } };
          draw(drawn.context, placed, { scale, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr }, marks);
          // The ring first (beneath the diagram), then the outline; the proposal's last.
          const [ring, outline] = drawn.paths;
          const [ringRows, outlineRows] = [drawn.widths[0] * k, drawn.widths[1] * k];
          // Selected: 1px with the line inside it, or 2px when too small for it.
          expect(outlineRows, `outline at ${scale}, dpr ${dpr}`).toBeCloseTo(strokeRows(selected && scale < 1 ? 2 : 1, dpr), 9);
          const proposal = drawn.framed[0];
          // strokeRect strokes no path the recorder sees: its width is a 2px line's.
          const proposalRows = strokeRows(2, dpr);
          /** The clear device px between the outline's outer sides and a ring's inner sides: left, top, right, bottom. */
          const gaps = (around: { x: number; y: number; width: number; height: number }, rows: number) => [
            outline.x * k - outlineRows / 2 - (around.x * k + rows / 2),
            outline.y * k - outlineRows / 2 - (around.y * k + rows / 2),
            (around.x + around.width) * k - rows / 2 - ((outline.x + outline.width) * k + outlineRows / 2),
            (around.y + around.height) * k - rows / 2 - ((outline.y + outline.height) * k + outlineRows / 2),
          ];
          const at = `${JSON.stringify(rect)}, dpr ${dpr}, zoom ${scale}, selected ${selected}`;
          for (const [what, sides] of [
            ['ring', gaps(ring, ringRows)],
            ['proposal', gaps(proposal, proposalRows)],
          ] as const) {
            expect(sides.every((gap) => Math.abs(gap - sides[0]) < 1e-6), `${what} ${at}: ${sides.join(' ')}`).toBe(true);
            expect(sides.every(whole) && sides[0] > 0, `${what} ${at}: ${sides.join(' ')}`).toBe(true);
          }
        }
      }
    }
  });

  it("keeps a line's focus ring as far from the line on both sides, plain or selected", () => {
    for (const x of [100.3, 100.7]) {
      const line = edge('i1', [{ x, y: 10.1 }, { x, y: 200.2 }], { x, y: 210.2 });
      const key = edgeKey(line);
      for (const dpr of [1, 1.5, 2]) {
        for (const selected of [null, key]) {
          const drawn = recorder();
          draw(drawn.context, { nodes: [], edges: [line], bounds: line.bounds }, { scale: 1, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr }, {
            selected,
            hovered: null,
            focus: key,
          });
          // The ring's two strokes, the outer then the clear inner one, each on the route (three points); then the line.
          const [outer, inner, width] = drawn.widths.slice(0, 3).map((each) => each * dpr);
          const ring = drawn.vertices[0].x * dpr;
          const drawnAt = drawn.vertices[6].x * dpr;
          const sides = [drawnAt - width / 2 - (ring - inner / 2), ring + inner / 2 - (drawnAt + width / 2)];
          const at = `x ${x}, dpr ${dpr}, selected ${selected}: ${sides.join(' ')}`;
          expect(Math.abs(sides[0] - sides[1]) < 1e-6, at).toBe(true);
          expect(sides.every(whole) && sides[0] > 0, at).toBe(true);
          expect(whole((outer - inner) / 2), at).toBe(true);
          expect(width, at).toBeCloseTo(strokeRows(selected ? 2.5 : 1, dpr), 9);
        }
      }
    }
  });

  it('keeps the line inside clear of the text: none while the text is drawn far, nor once the padding is thinner than the line and 1px (#1391)', () => {
    const rect = { x: 10, y: 20, width: 120, height: 60 };
    const widths = (texts: DiagramNode['text'], scale: number, dpr: number) => {
      const drawn = recorder();
      const shown: Diagram = { ...diagram, nodes: [{ ...node('G1', 0), shape: { type: 'rectangle', rect }, bounds: rect, text: texts }] };
      draw(drawn.context, shown, { scale, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr }, { selected: 'G1', hovered: null });
      return drawn.widths.slice(0, 2).map((width) => Math.round(width * scale * 1000) / 1000);
    };
    const doubled = [1, 1];
    // A node of 14px text is far below 50%, its identifier drawn across its middle: the heavy outline.
    const plainText = node('G1', 0).text;
    expect(widths(plainText, 0.5, 1)).toEqual(doubled);
    expect(widths(plainText, 0.49, 1).slice(0, 1)).toEqual([2]);
    // A goal of 18%, 120 by 60: far, heavy.
    expect(widths(plainText, 0.18, 1).slice(0, 1)).toEqual([2]);
    // Text large enough to be drawn as laid out: the padding (10 units) must hold the line's 2.5px and 1px of ground.
    const large = plainText.map((line) => ({ ...line, size: 40 }));
    expect(widths(large, 0.35, 1)).toEqual(doubled);
    expect(widths(large, 0.34, 1).slice(0, 1)).toEqual([2]);
    // At 1.5 the lines and the ground are 2 device rows each: 5 device px, 3.33px, so 4.33px of padding.
    expect(widths(large, 0.434, 1.5)).toEqual([1.333, 1.333]);
    expect(widths(large, 0.43, 1.5).slice(0, 1)).toEqual([2.667]);
  });

  it("keeps the line inside clear of an away element's compartment and of a public goal's decorator, nearer the outline than the text (#1391)", () => {
    const rect = { x: 10, y: 20, width: 120, height: 60 };
    const large = node('G1', 0).text.map((line) => ({ ...line, size: 40 }));
    const widths = (shown: Partial<DiagramNode>, scale: number) => {
      const drawn = recorder();
      const placed: Diagram = { ...diagram, nodes: [{ ...node('G1', 0), shape: { type: 'rectangle', rect }, bounds: rect, text: large, ...shown }] };
      draw(drawn.context, placed, { scale, offsetX: 0, offsetY: 0 }, palette, families, { width: 800, height: 600, dpr: 1 }, { selected: 'G1', hovered: null });
      return drawn.widths.slice(0, 2).map((width) => Math.round(width * scale * 1000) / 1000);
    };
    // The compartment keeps COMPARTMENT_PAD (4 units) above its label and symbol: 3.5px in 4 units, from 87.5%.
    const away: Partial<DiagramNode> = {
      away: {
        divider: 56,
        tab: { x: 20, y: 61, width: 6, height: 3 },
        symbol: { x: 20, y: 64, width: 14, height: 8 },
        label: [{ text: 'Braking', role: 'module', x: 39, baseline: 72, width: 50, size: 12, weight: 400 }],
        cites: 'BG1',
        package: 'pkg_braking',
        file: null,
      },
    };
    expect(widths(away, 0.875)).toEqual([1, 1]);
    expect(widths(away, 0.87).slice(0, 1)).toEqual([2]);
    // The public decorator sits PUBLIC_INSET (6 units) in from the top right: 3.5px in 6 units, from 58.3%.
    const exposed: Partial<DiagramNode> = {
      decorators: [{ type: 'public', tab: { x: 110, y: 26, width: 6, height: 3 }, symbol: { x: 110, y: 29, width: 14, height: 8 } }],
    };
    expect(widths(exposed, 0.584)).toEqual([1, 1]);
    expect(widths(exposed, 0.58).slice(0, 1)).toEqual([2]);
    // Without either, the same goal is doubled at both: its text keeps PADDING (10 units).
    expect(widths({}, 0.58)).toEqual([1, 1]);
  });

  it("measures what each shape and decoration keeps between its outline and what is inside, from af-layout's constants", () => {
    const none = { rounded: false, away: false, public: false, connector: false };
    expect(insideClearance(none)).toBe(10);
    // A Context's text, narrowed by half its radius, nears the rounded corner: 24 - hypot(2, 14).
    expect(insideClearance({ ...none, rounded: true })).toBeCloseTo(9.86, 2);
    expect(insideClearance({ ...none, away: true })).toBe(4);
    expect(insideClearance({ ...none, public: true })).toBe(6);
    // In a Context's corner the decorator's top right comes within 3.43 of the arc.
    expect(insideClearance({ ...none, rounded: true, public: true })).toBeCloseTo(3.43, 2);
    expect(insideClearance({ ...none, connector: true })).toBe(4);
  });

  it('doubles a selected outline as DATUM does: two lines of a 1px line\'s rows, as many between, inside the same outline, on whole pixels (#1391)', () => {
    // At 1, 1.5 and 2 the two lines and the ground between are 1, 2 and 2 device rows each.
    const expected = new Map([
      [1, 1],
      [1.25, 1],
      [1.5, 2],
      [2, 2],
      [3, 3],
    ]);
    for (const rect of [
      { x: 10.3, y: 0.45, width: 200.2, height: 80.6 },
      { x: 10.7, y: 0.2, width: 100, height: 100.4 },
    ]) {
      const placed: Diagram = { ...diagram, nodes: [{ ...node('G1', 0), shape: { type: 'rectangle', rect }, bounds: rect }] };
      for (const dpr of ratios) {
        for (const scale of zooms) {
          const drawnWith = (marks: Marks, colours: Palette = palette) => {
            const drawn = recorder();
            draw(drawn.context, placed, { scale, offsetX, offsetY }, colours, families, { width: 800, height: 600, dpr }, marks);
            return drawn;
          };
          const plain = drawnWith({ selected: null, hovered: null });
          for (const colours of [palette, { ...palette, forced: true }]) {
            const selected = drawnWith({ selected: 'G1', hovered: null }, colours);
            const at = `${JSON.stringify(rect)}, dpr ${dpr}, zoom ${scale}, forced ${colours.forced}`;
            // Two strokes, both in the selection's colour.
            expect(selected.strokes, at).toEqual([palette.selectedLine, palette.selectedLine]);
            const [outline, inner] = selected.paths;
            const [outlineRows, innerRows] = selected.widths.map((width) => width * scale * dpr);
            const rows = expected.get(dpr)!;
            expect(outlineRows, at).toBeCloseTo(rows, 9);
            expect(innerRows, at).toBeCloseTo(rows, 9);
            // The footprint unchanged: the outline where the plain one is, as wide.
            expect(outline, at).toEqual(plain.paths[0]);
            expect(selected.widths[0], at).toBe(plain.widths[0]);
            // Each side of each line on whole device pixels, and the ground
            // between the two as many rows as a line, on all four sides.
            const lineSides = (box: Rect, width: number) => ({
              left: sides(box.x, offsetX, scale, dpr, width),
              top: sides(box.y, offsetY, scale, dpr, width),
              right: sides(box.x + box.width, offsetX, scale, dpr, width),
              bottom: sides(box.y + box.height, offsetY, scale, dpr, width),
            });
            const out = lineSides(outline, outlineRows);
            const into = lineSides(inner, innerRows);
            for (const side of ['left', 'top', 'right', 'bottom'] as const) expect([...out[side], ...into[side]].every(whole), `${at}: ${side}`).toBe(true);
            const gaps = [into.left[0] - out.left[1], into.top[0] - out.top[1], out.right[0] - into.right[1], out.bottom[0] - into.bottom[1]];
            for (const gap of gaps) expect(gap, `${at}: ${gaps.join(' ')}`).toBeCloseTo(rows, 6);
          }
        }
      }
    }
  });
});

describe('reveal and keepInPlace', () => {
  const view = { scale: 2, offsetX: 10, offsetY: 20 };
  it('leaves a view that shows the bounds alone, and otherwise moves it no further than brings them in, to the margin from the nearer edge', () => {
    expect(reveal(view, { x: 0, y: 0, width: 10, height: 10 }, 100, 100)).toBe(view);
    // Past the right edge (210 to 230 on screen): brought in to 16 px from
    // it; the axis already in view stays.
    const right = reveal(view, { x: 100, y: 0, width: 10, height: 10 }, 100, 100);
    expect(right.scale).toBe(2);
    expect(110 * right.scale + right.offsetX).toBeCloseTo(100 - 16);
    expect(right.offsetY).toBe(view.offsetY);
    // Above and left of the canvas: in to 16 px from the top and the left.
    const before = reveal(view, { x: -40, y: -40, width: 10, height: 10 }, 100, 100);
    expect(-40 * before.scale + before.offsetX).toBeCloseTo(16);
    expect(-40 * before.scale + before.offsetY).toBeCloseTo(16);
  });
  it('centres bounds too large to show with the margins', () => {
    const moved = reveal(view, { x: 100, y: 0, width: 40, height: 10 }, 100, 100);
    expect(100 * moved.scale + moved.offsetX).toBeCloseTo((100 - 80) / 2);
    expect(moved.offsetY).toBe(view.offsetY);
  });
  it('keeps a node that moved in the layout where it was on the screen', () => {
    const kept = keepInPlace(view, { x: 5, y: 5, width: 1, height: 1 }, { x: 25, y: -5, width: 1, height: 1 });
    expect(25 * kept.scale + kept.offsetX).toBe(5 * view.scale + view.offsetX);
    expect(-5 * kept.scale + kept.offsetY).toBe(5 * view.scale + view.offsetY);
    expect(kept.scale).toBe(2);
  });
  it('is kept on the node selected while any of it is in view, else on the one nearest the centre (#1690)', () => {
    const at = (id: string, x: number, copyUnder: string | null = null) => ({ ...diagram.nodes[0], id, copyUnder, bounds: { x, y: 0, width: 20, height: 20 } });
    const row = { ...diagram, nodes: [at('A', 0), at('B', 40), at('C', 80), at('C', 200, 'B')] };
    const seen = { scale: 1, offsetX: 0, offsetY: 0 };
    const size = { width: 100, height: 20 };
    expect(nodeInPlace(row, seen, size, 'A', null)?.id).toBe('A');
    expect(nodeInPlace(row, seen, size, null, null)?.id).toBe('B');
    // Its copy under B is out of view, to the right.
    expect(nodeInPlace(row, seen, size, 'C', 'B')?.id).toBe('B');
    expect(nodeInPlace(row, seen, size, 'C', null)?.bounds.x).toBe(80);
    expect(nodeInPlace({ ...row, nodes: [] }, seen, size, 'A', null)).toBeUndefined();
  });
});

describe('problem marks (PL4, PL5)', () => {
  const view = { scale: 0.5, offsetX: 10, offsetY: 20 };
  const marks = new Map([['G1', 'error' as const]]);

  it('sit on the top right corner of the shape, 16 px on screen, shrinking to 8 px far out', () => {
    // G1 is 200 wide at 0, 0: its top right corner at half scale.
    expect(problemMarkCentre(diagram.nodes[0], view, [])).toEqual({ x: 110, y: 20 });
    // On an ellipse, on its curve at the top right.
    const round = { ...diagram.nodes[0], shape: { type: 'ellipse' as const, rect: { x: 0, y: 0, width: 200, height: 80 } } };
    const on = problemMarkCentre(round, { scale: 1, offsetX: 0, offsetY: 0 }, []);
    expect(((on.x - 100) / 100) ** 2 + ((on.y - 40) / 40) ** 2).toBeCloseTo(1);
    expect(on.x).toBeGreaterThan(150);
    expect(on.y).toBeLessThan(20);
    // On a dome, at its right shoulder, clear of the letter at its top right.
    const dome = { ...diagram.nodes[0], shape: { type: 'dome' as const, rect: { x: 0, y: 0, width: 200, height: 80 }, dome: 30 } };
    expect(problemMarkCentre(dome, { scale: 1, offsetX: 0, offsetY: 0 }, [])).toEqual({ x: 200, y: 30 });
    // On a narrow dome the arch's foot is near its letter: the mark goes
    // lower, clear of the letter at every zoom.
    const narrow = {
      ...diagram.nodes[0],
      shape: { type: 'dome' as const, rect: { x: 0, y: 0, width: 96, height: 80 }, dome: 24 },
      decorators: [{ type: 'letter' as const, text: 'A', x: 86, baseline: 9, size: 12 }],
    };
    for (const scale of [0.25, 0.5, 1, 2]) {
      const at = problemMarkCentre(narrow, { scale, offsetX: 0, offsetY: 0 }, []);
      const half = problemMarkSize(scale) / 2;
      expect(at.x).toBe(96 * scale);
      expect(at.y - half).toBeGreaterThan((9 + 12 * 0.25) * scale);
      expect(at.y).toBeLessThanOrEqual(80 * scale);
    }
    expect(problemMarkSize(4)).toBe(16);
    expect(problemMarkSize(0.5)).toBe(16);
    expect(problemMarkSize(0.375)).toBe(12);
    expect(problemMarkSize(0.25)).toBe(8);
    expect(problemMarkSize(0.1)).toBe(8);
  });

  it('keep clear of the public decorator at every zoom, on every shape it is drawn on (#1022)', () => {
    // The decorator as af-layout's public_mark places it: inside a box's top
    // right, 6 in from its sides; just outside a round outline at its top
    // right, its lower left 2 beyond the curve at 45 degrees; beside a dome's
    // letter, outside its right side.
    const decorated = (shape: DiagramNode['shape'], left: number, top: number, letter?: DiagramNode['decorators'][number]): DiagramNode => ({
      ...diagram.nodes[0]!,
      shape,
      decorators: [
        ...(letter ? [letter] : []),
        { type: 'public', tab: { x: left, y: top, width: 6, height: 3 }, symbol: { x: left, y: top + 3, width: 14, height: 8 } },
      ],
    });
    const onCurve = (width: number, height: number) => ({ x: (width / 2) * (1 + Math.SQRT1_2), y: (height / 2) * (1 - Math.SQRT1_2) });
    const ellipse = onCurve(120, 60);
    const circle = onCurve(50, 50);
    const nodes = {
      rectangle: decorated({ type: 'rectangle', rect: { x: 0, y: 0, width: 200, height: 80 } }, 200 - 6 - 14, 6),
      roundedRectangle: decorated({ type: 'roundedRectangle', rect: { x: 0, y: 0, width: 200, height: 80 }, radius: 24 }, 200 - 8.03 - 14, 8.03),
      ellipse: decorated({ type: 'ellipse', rect: { x: 0, y: 0, width: 120, height: 60 } }, ellipse.x + 2, ellipse.y - 2 - 11),
      circle: decorated({ type: 'circle', rect: { x: 0, y: 0, width: 50, height: 50 } }, circle.x + 2, circle.y - 2 - 11),
      dome: decorated({ type: 'dome', rect: { x: 0, y: 0, width: 96, height: 80 }, dome: 24 }, 100, -2, { type: 'letter', text: 'A', x: 86, baseline: 9, size: 12 }),
      lowDome: decorated({ type: 'dome', rect: { x: 0, y: 0, width: 96, height: 80 }, dome: 24 }, 82, -5),
    };
    const moves = new Set<string>();
    for (const [name, shaped] of Object.entries(nodes)) {
      const publicMark = shaped.decorators.find((decorator) => decorator.type === 'public')!;
      if (publicMark.type !== 'public') throw new Error('no public decorator');
      const { tab, symbol } = publicMark;
      for (const scale of [0.1, 0.25, 0.375, 0.5, 1, 2, 4]) {
        const view = { scale, offsetX: 7, offsetY: 300 };
        const at = problemMarkCentre(shaped, view, []);
        const half = problemMarkSize(scale) / 2;
        const clear = PROBLEM_MARK_CLEAR - 1e-6;
        for (const part of [tab, symbol]) {
          const box = { x: part.x * scale + 7, y: part.y * scale + 300, right: (part.x + part.width) * scale + 7, bottom: (part.y + part.height) * scale + 300 };
          // An error's disc: its nearest point at least the clearance away.
          const near = Math.hypot(Math.min(Math.max(at.x, box.x), box.right) - at.x, Math.min(Math.max(at.y, box.y), box.bottom) - at.y);
          expect(near, `${name} at ${scale}: the disc`).toBeGreaterThanOrEqual(half + clear);
          // A warning's triangle, within half to each side, half above and 0.8 half below.
          const apart = at.x - half - clear >= box.right || at.x + half + clear <= box.x || at.y - half - clear >= box.bottom || at.y + half * 0.8 + clear <= box.y;
          expect(apart, `${name} at ${scale}: the triangle`).toBe(true);
        }
        // Still at the node's right: where it was, or higher, or on a
        // round outline further round, above the middle of its side.
        const plain = problemMarkCentre({ ...shaped, decorators: shaped.decorators.filter((decorator) => decorator.type !== 'public') }, view, []);
        const { rect } = shaped.shape;
        const curve = (((at.x - 7) / scale - rect.x - rect.width / 2) / (rect.width / 2)) ** 2 + (((at.y - 300) / scale - rect.y - rect.height / 2) / (rect.height / 2)) ** 2;
        const slid = (shaped.shape.type === 'ellipse' || shaped.shape.type === 'circle') && Math.abs(curve - 1) < 1e-6 && at.x > plain.x;
        if (slid) {
          expect(at.y + half + PROBLEM_MARK_CLEAR, `${name} at ${scale}`).toBeLessThanOrEqual((rect.y + rect.height / 2) * scale + 300 + 1e-6);
        } else {
          expect(at.x, `${name} at ${scale}`).toBe(plain.x);
          expect(at.y, `${name} at ${scale}`).toBeLessThanOrEqual(plain.y);
        }
        moves.add(`${name} ${slid ? 'slides' : at.y < plain.y ? 'rises' : 'stays'}`);
        // The mark is hit where it is drawn, not on the decorator.
        const marked = { nodes: [shaped], edges: [], bounds: shaped.shape.rect };
        const one = new Map([['G1', 'error' as const]]);
        expect(hitProblemMark(marked, view, at.x, at.y, one)?.id, `${name} at ${scale}`).toBe('G1');
        const middle = { x: (symbol.x + symbol.width / 2) * scale + 7, y: (symbol.y + symbol.height / 2) * scale + 300 };
        expect(hitProblemMark(marked, view, middle.x, middle.y, one), `${name} at ${scale}`).toBeNull();
      }
    }
    // Near, a round node's mark goes down its curve, below the decorator;
    // far out, where that would reach the middle of its side, it rises. A
    // box's stays on its corner at 100%, where the decorator is clear of it.
    for (const move of ['ellipse slides', 'ellipse rises', 'circle slides', 'circle rises', 'rectangle stays', 'rectangle rises']) {
      expect(moves, move).toContain(move);
    }
    expect(problemMarkCentre(nodes.rectangle, { scale: 1, offsetX: 0, offsetY: 0 }, [])).toEqual({ x: 200, y: 0 });
    // Panned, it stays where it slid to, whatever rounding the pan brings.
    const wide = onCurve(240, 120);
    const panned = decorated({ type: 'ellipse', rect: { x: 0, y: 0, width: 240, height: 120 } }, Math.fround(wide.x + 2), Math.fround(wide.y - 2 - 11));
    const first = problemMarkCentre(panned, { scale: 0.8, offsetX: 0, offsetY: 0 }, []);
    expect(first.x).toBeGreaterThan(Math.fround(wide.x) * 0.8);
    for (let step = 0; step < 20000; step += 1) {
      const offsetY = step / 10;
      const at = problemMarkCentre(panned, { scale: 0.8, offsetX: 0, offsetY }, []);
      if (Math.abs(at.x - first.x) > 1e-6 || Math.abs(at.y - offsetY - first.y) > 1e-6) throw new Error(`moved at ${offsetY}: ${at.x}, ${at.y - offsetY}`);
    }
    // A node not public keeps its mark where it was: G1's corner.
    expect(problemMarkCentre(diagram.nodes[0], view, [])).toEqual({ x: 110, y: 20 });
  });

  it("keep clear of a defeated node's cross at every zoom, on every shape, public or not, and are hit where they are drawn (#1035)", () => {
    // The cross as af-layout draws it (DF3): along the diagonals of the
    // shape's box, each stroke as long either side of the centre, ending on
    // the outline where it meets it nearer. Found here by walking out from
    // the centre, apart from the layout's and the canvas's geometry.
    type Shape = DiagramNode['shape'];
    const inside = (shape: Shape, p: Point) => {
      const { x, y, width, height } = shape.rect;
      const [cx, cy] = [x + width / 2, y + height / 2];
      const inBox = p.x >= x && p.x <= x + width && p.y >= y && p.y <= y + height;
      if (shape.type === 'ellipse') return ((p.x - cx) / (width / 2)) ** 2 + ((p.y - cy) / (height / 2)) ** 2 <= 1;
      if (shape.type === 'circle') return Math.hypot(p.x - cx, p.y - cy) <= Math.min(width, height) / 2;
      if (shape.type === 'dome') return inBox && (p.y >= y + shape.dome || ((p.x - cx) / (width / 2)) ** 2 + ((p.y - y - shape.dome) / shape.dome) ** 2 <= 1);
      if (shape.type === 'roundedRectangle') {
        const r = shape.radius;
        const nx = clampTo(p.x, x + r, x + width - r);
        const ny = clampTo(p.y, y + r, y + height - r);
        return inBox && Math.hypot(p.x - nx, p.y - ny) <= r;
      }
      return inBox;
    };
    const crossOf = (shape: Shape) => {
      const { x, y, width, height } = shape.rect;
      const centre = { x: x + width / 2, y: y + height / 2 };
      const stroke = (dx: number, dy: number): [Point, Point] => {
        const unit = { x: dx * width, y: dy * height };
        const length = Math.hypot(unit.x, unit.y);
        const out = (sign: number) => {
          let t = 0;
          while (inside(shape, { x: centre.x + (sign * unit.x * (t + 0.01)) / length, y: centre.y + (sign * unit.y * (t + 0.01)) / length })) t += 0.01;
          return t;
        };
        const r = Math.min(out(1), out(-1));
        return [
          { x: centre.x - (unit.x / length) * r, y: centre.y - (unit.y / length) * r },
          { x: centre.x + (unit.x / length) * r, y: centre.y + (unit.y / length) * r },
        ];
      };
      return { type: 'defeated' as const, cross: { strokes: [stroke(1, 1), stroke(-1, 1)] as [[Point, Point], [Point, Point]] } };
    };
    const onCurve = (width: number, height: number) => ({ x: (width / 2) * (1 + Math.SQRT1_2), y: (height / 2) * (1 - Math.SQRT1_2) });
    const publicAt = (left: number, top: number) => ({ type: 'public' as const, tab: { x: left, y: top, width: 6, height: 3 }, symbol: { x: left, y: top + 3, width: 14, height: 8 } });
    const letter = { type: 'letter' as const, text: 'A', x: 86, baseline: 9, size: 12 };
    const box: Shape = { type: 'rectangle', rect: { x: 0, y: 0, width: 200, height: 80 } };
    const rounded: Shape = { type: 'roundedRectangle', rect: { x: 0, y: 0, width: 200, height: 80 }, radius: 24 };
    const ellipse: Shape = { type: 'ellipse', rect: { x: 0, y: 0, width: 120, height: 60 } };
    const circle: Shape = { type: 'circle', rect: { x: 0, y: 0, width: 50, height: 50 } };
    const dome: Shape = { type: 'dome', rect: { x: 0, y: 0, width: 96, height: 80 }, dome: 24 };
    const curveOfEllipse = onCurve(120, 60);
    const curveOfCircle = onCurve(50, 50);
    // Each shape plain and public, the decorator where af-layout puts it (as #1022's test above).
    // A context of two nodes to its right: the first line arrives at the
    // middle of its right side, the second at af-layout's next port up it
    // (`ports`: a fifth of the side, at least 14 and at most 42% of it),
    // where the mark would slide to.
    const near = Math.min(Math.max(0.2 * 60, 14), 0.42 * 60);
    const arriving = (from: string, offset: number): DiagramEdge => {
      const y = 30 + offset;
      const tip = { x: 60 + 60 * Math.sqrt(1 - (offset / 30) ** 2), y };
      return { ...edge(`X${from}`, [{ x: tip.x + 90, y }, { x: tip.x + 10, y }], tip), from, to: 'G1', kind: 'inContextOf', arrowhead: 'open', head: [tip, { x: tip.x + 10, y: y - 4 }, { x: tip.x + 10, y: y + 4 }] };
    };
    const contextLines = [arriving('G8', 0), arriving('G9', -near)];
    const shapes: [string, Shape, DiagramNode['decorators'], DiagramEdge[]?][] = [
      ['rectangle', box, []],
      ['public rectangle', box, [publicAt(200 - 6 - 14, 6)]],
      ['roundedRectangle', rounded, []],
      ['public roundedRectangle', rounded, [publicAt(200 - 8.03 - 14, 8.03)]],
      ['ellipse', ellipse, []],
      ['public ellipse', ellipse, [publicAt(curveOfEllipse.x + 2, curveOfEllipse.y - 2 - 11)]],
      ['circle', circle, []],
      ['public circle', circle, [publicAt(curveOfCircle.x + 2, curveOfCircle.y - 2 - 11)]],
      ['dome', dome, [letter]],
      ['public dome', dome, [letter, publicAt(100, -2)]],
      ['ellipse, context of two', ellipse, [], contextLines],
    ];
    // The mark's ink, an error's disc and a warning's triangle, from a point.
    const toInk = (p: Point, at: Point, half: number) => {
      const disc = Math.hypot(p.x - at.x, p.y - at.y) - half;
      const corners = [
        { x: at.x, y: at.y - half },
        { x: at.x + half, y: at.y + half * 0.8 },
        { x: at.x - half, y: at.y + half * 0.8 },
      ];
      const inTriangle = p.y <= at.y + half * 0.8 && Math.abs(p.x - at.x) <= ((p.y - (at.y - half)) / (1.8 * half)) * half;
      const edge = (c: Point, d: Point) => {
        const t = clampTo(((p.x - c.x) * (d.x - c.x) + (p.y - c.y) * (d.y - c.y)) / ((d.x - c.x) ** 2 + (d.y - c.y) ** 2), 0, 1);
        return Math.hypot(c.x + t * (d.x - c.x) - p.x, c.y + t * (d.y - c.y) - p.y);
      };
      const triangle = inTriangle ? 0 : Math.min(edge(corners[0]!, corners[1]!), edge(corners[1]!, corners[2]!), edge(corners[2]!, corners[0]!));
      return Math.min(disc, triangle);
    };
    const moves = new Set<string>();
    for (const [name, shape, decorators, lines = []] of shapes) {
      const defeat = crossOf(shape);
      const defeated: DiagramNode = { ...diagram.nodes[0]!, shape, decorators: [...decorators, defeat] };
      const bare: DiagramNode = { ...diagram.nodes[0]!, shape, decorators: decorators.filter((decorator) => decorator.type === 'letter') };
      const { rect } = shape;
      for (const scale of [0.1, 0.15, 0.2, 0.25, 0.3, 0.375, 0.5, 0.51, 0.75, 1, 1.5, 2, 3, 4]) {
        const view = { scale, offsetX: 7, offsetY: 300 };
        const on = (p: Point) => ({ x: p.x * scale + 7, y: p.y * scale + 300 });
        const at = problemMarkCentre(defeated, view, lines);
        const half = problemMarkSize(scale) / 2;
        const label = `${name} at ${scale}`;
        // And 2 px from each line that meets the node, as wide as a
        // selected line, 2.5 px: its pieces and its arrowhead's sides.
        for (const line of lines) {
          const pieces = [...line.points.slice(1).map((point, index) => [line.points[index]!, point] as const), ...line.head.map((point, index) => [point, line.head[(index + 1) % line.head.length]!] as const)];
          for (const [from, to] of pieces) {
            const [a, b] = [on(from), on(to)];
            const steps = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / 0.1));
            let nearest = Infinity;
            for (let step = 0; step <= steps; step += 1) {
              nearest = Math.min(nearest, toInk({ x: a.x + ((b.x - a.x) * step) / steps, y: a.y + ((b.y - a.y) * step) / steps }, at, half));
            }
            expect(nearest, `${label}: ${line.relationship}`).toBeGreaterThanOrEqual(PROBLEM_MARK_CLEAR + 1.25 - 1e-6);
          }
        }
        // The ink at least 2 px from each stroke's ink, 1.5 px wide: every
        // tenth of a pixel along it.
        for (const [from, to] of defeat.cross.strokes) {
          const [a, b] = [on(from), on(to)];
          const steps = Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / 0.1);
          let nearest = Infinity;
          for (let step = 0; step <= steps; step += 1) {
            nearest = Math.min(nearest, toInk({ x: a.x + ((b.x - a.x) * step) / steps, y: a.y + ((b.y - a.y) * step) / steps }, at, half));
          }
          expect(nearest, `${label}: the cross`).toBeGreaterThanOrEqual(PROBLEM_MARK_CLEAR + 0.75 - 1e-6);
        }
        // And clear of a public decorator, as #1022 keeps it; of an away
        // element's letter, in the box af-layout keeps for it; and of where
        // a line of context arrives, the middle of the right side.
        const obstacles: [string, { x: number; y: number; width: number; height: number }][] = [['arrival', { x: rect.x + rect.width, y: rect.y + rect.height / 2, width: 0, height: 0 }]];
        for (const decorator of decorators) {
          if (decorator.type === 'public') obstacles.push(['decorator', decorator.tab], ['decorator', decorator.symbol]);
          if (decorator.type === 'letter') obstacles.push(['letter', { x: decorator.x, y: decorator.baseline - decorator.size, width: decorator.size, height: decorator.size * 1.25 }]);
        }
        for (const [what, part] of obstacles) {
          const corner = on(part);
          const far = on({ x: part.x + part.width, y: part.y + part.height });
          const apart = at.x - half - PROBLEM_MARK_CLEAR >= far.x - 1e-6 || at.x + half + PROBLEM_MARK_CLEAR <= corner.x + 1e-6 || at.y - half - PROBLEM_MARK_CLEAR >= far.y - 1e-6 || at.y + half * 0.8 + PROBLEM_MARK_CLEAR <= corner.y + 1e-6;
          const near = Math.hypot(clampTo(at.x, corner.x, far.x) - at.x, clampTo(at.y, corner.y, far.y) - at.y);
          expect(apart && near >= half + PROBLEM_MARK_CLEAR - 1e-6, `${label}: the ${what}`).toBe(true);
        }
        // On the outline below its corner and above the middle of the side,
        // where a line of context arrives; or straight above the corner.
        const corner = problemMarkCentre(bare, view, []);
        const round = shape.type === 'ellipse' || shape.type === 'circle';
        const local = { x: (at.x - 7) / scale, y: (at.y - 300) / scale };
        const outline = round
          ? Math.abs(((local.x - rect.x - rect.width / 2) / (rect.width / 2)) ** 2 + ((local.y - rect.y - rect.height / 2) / (rect.height / 2)) ** 2 - 1) < 1e-6
          : Math.abs(local.x - rect.x - rect.width) < 1e-9;
        const slid = outline && at.y > corner.y + 1e-9 && at.y + half + PROBLEM_MARK_CLEAR <= (rect.y + rect.height / 2) * scale + 300 + 1e-6;
        const rose = Math.abs(at.x - corner.x) < 1e-9 && at.y < corner.y - 1e-9;
        const stayed = Math.abs(at.x - corner.x) < 1e-9 && Math.abs(at.y - corner.y) < 1e-9;
        expect(slid || rose || stayed, `${label}: ${at.x}, ${at.y} from ${corner.x}, ${corner.y}`).toBe(true);
        moves.add(`${name} ${slid ? 'slides' : rose ? 'rises' : 'stays'}`);
        // Drawn there, an error's disc, and hit there.
        const marked: Diagram = { nodes: [defeated], edges: lines, bounds: rect };
        const one = new Map([['G1', 'error' as const]]);
        const drawn = recorder();
        draw(drawn.context, marked, view, palette, families, { width: 4000, height: 4000, dpr: 1 }, { selected: null, hovered: null, problems: one });
        const disc = drawn.arcs.find((arc) => arc.radius === half && Math.abs(arc.x - at.x) < 1e-9 && Math.abs(arc.y - at.y) < 1e-9);
        expect(disc, `${label}: drawn`).toBeDefined();
        expect(hitProblemMark(marked, view, at.x, at.y, one)?.id, `${label}: hit`).toBe('G1');
      }
    }
    // Near, a box's mark goes down its right side and a round node's down
    // its curve; far out, where there is no room, each rises.
    for (const move of ['rectangle slides', 'rectangle rises', 'public rectangle slides', 'public rectangle rises', 'ellipse slides', 'ellipse rises', 'circle slides', 'circle rises']) {
      expect(moves, move).toContain(move);
    }
    // A pan moves it with the node exactly.
    const panned: DiagramNode = { ...diagram.nodes[0]!, shape: box, decorators: [crossOf(box)] };
    const first = problemMarkCentre(panned, { scale: 0.8, offsetX: 0, offsetY: 0 }, []);
    expect(first.y).toBeGreaterThan(0);
    for (let step = 0; step < 2000; step += 1) {
      const offsetY = step / 10;
      const at = problemMarkCentre(panned, { scale: 0.8, offsetX: 3, offsetY }, []);
      if (Math.abs(at.x - 3 - first.x) > 1e-9 || Math.abs(at.y - offsetY - first.y) > 1e-9) throw new Error(`moved at ${offsetY}: ${at.x}, ${at.y - offsetY}`);
    }
  });

  it('are hit within their size and a margin, and only on a node that has one', () => {
    expect(hitProblemMark(diagram, view, 110, 20, marks)?.id).toBe('G1');
    expect(hitProblemMark(diagram, view, 110 + 9, 20 - 9, marks)?.id).toBe('G1');
    expect(hitProblemMark(diagram, view, 110 + 11, 20, marks)).toBeNull();
    // The middle of the top, where a line arrives, is the node's, not the mark's.
    expect(hitProblemMark(diagram, view, 60, 20, marks)).toBeNull();
    expect(hitProblemMark(diagram, view, 110, 20, new Map())).toBeNull();
    expect(hitProblemMark(diagram, view, 110, 20, null)).toBeNull();
  });

  it('where two overlap, the one drawn on top is the one hit', () => {
    const near: Diagram = { nodes: [node('A', 0), node('B', 6)], edges: [], bounds: { x: 0, y: 0, width: 206, height: 80 } };
    const both = new Map([
      ['A', 'error' as const],
      ['B', 'warning' as const],
    ]);
    // A's corner is at 200, B's at 206: a point between is on both.
    expect(hitProblemMark(near, { scale: 1, offsetX: 0, offsetY: 0 }, 203, 0, both)?.id).toBe('B');
  });

  it('in forced colours, are outlined in the line colour before the glyph is drawn', () => {
    const forced = { ...palette, forced: true };
    const one = new Map([['G1', 'error' as const]]);
    const drawn = recorder();
    draw(drawn.context, diagram, { scale: 1, offsetX: 0, offsetY: 100 }, forced, families, { width: 800, height: 600, dpr: 1 }, { selected: null, hovered: null, problems: one });
    const outline = drawn.strokes.lastIndexOf(forced.line);
    const cross = drawn.strokes.lastIndexOf(forced.onError);
    expect(outline).toBeGreaterThan(-1);
    expect(cross).toBeGreaterThan(outline);
  });

  it('have 1px of ground round them on a selected or focused node, whose lines they sit over, and none on another (#1425)', () => {
    const size = { width: 800, height: 600, dpr: 1 };
    const view = { scale: 1, offsetX: 0, offsetY: 100 };
    for (const severity of ['error', 'warning'] as const) {
      const problems = new Map([['G1', severity]]);
      const halos = (marks: Partial<Marks>, colours = { ...palette, ground: 'halo' }) => {
        const drawn = recorder();
        draw(drawn.context, diagram, view, colours, families, size, { selected: null, hovered: null, problems, ...marks });
        return drawn.strokes.flatMap((style, at) => (style === colours.ground ? [drawn.widths[at]] : []));
      };
      expect(halos({})).toEqual([]);
      expect(halos({ selected: 'G2' })).toEqual([]);
      // Half of it is under the badge: 1px shows.
      expect(halos({ selected: 'G1' })).toEqual([2]);
      expect(halos({ focus: drawnKey(diagram.nodes.find((each) => each.id === 'G1')!) })).toEqual([2]);
      // In forced colours past the badge's own 1px outline.
      expect(halos({ selected: 'G1' }, { ...palette, ground: 'halo', forced: true })).toEqual([3]);
    }
  });

  it('are drawn in the status colours, a warning too, and not while a move is chosen', () => {
    const size = { width: 800, height: 600, dpr: 1 };
    const both = new Map([
      ['G1', 'error' as const],
      ['G2', 'warning' as const],
    ]);
    const near = { scale: 1, offsetX: -4900, offsetY: 100 };
    const drawn = recorder();
    draw(drawn.context, diagram, { scale: 1, offsetX: 0, offsetY: 100 }, palette, families, size, { selected: null, hovered: null, problems: both });
    expect(drawn.fills).toContain(palette.error);
    const warned = recorder();
    draw(warned.context, diagram, near, palette, families, size, { selected: null, hovered: null, problems: both });
    expect(warned.fills).toContain(palette.warning);
    expect(warned.fills).not.toContain(palette.error);
    const moving = recorder();
    draw(moving.context, diagram, { scale: 1, offsetX: 0, offsetY: 100 }, palette, families, size, {
      selected: null,
      hovered: null,
      problems: both,
      move: { source: 'G2', allowed: new Set() },
    });
    expect(moving.fills).not.toContain(palette.error);
  });
});

describe('the split picture’s cut mark (X2)', () => {
  const rect = { x: 0, y: 0, width: 240, height: 84 };
  it('sits where the export puts the off-diagram triangle: a third of the top’s straight stretch, at its left', () => {
    expect(cutEdge({ type: 'rectangle', rect })).toEqual([0, 80, 0]);
    expect(cutEdge({ type: 'parallelogram', rect, skew: 30 })).toEqual([30, 100, 0]);
    expect(cutEdge({ type: 'roundedRectangle', rect, radius: 12 })).toEqual([12, 84, 0]);
    const [a, b, y] = cutEdge({ type: 'ellipse', rect });
    expect([a, b]).toEqual([80, 160]);
    expect(y).toBeGreaterThan(0);
  });
  it('fits a diagram of any size when asked, below the canvas’s least zoom', () => {
    expect(fit({ x: 0, y: 0, width: 1e5, height: 10 }, 1016, 600, 0).scale).toBeCloseTo(0.01);
  });
});

describe('links', () => {
  // "Statement of G1" holds no address; a mark stands for one at x 70, 50 wide, on its line.
  const mark = { address: 'https://ex.org/a', occurrence: 0, x: 70, baseline: 40, width: 50, size: 14 };
  const linked: Diagram = { ...diagram, nodes: [{ ...node('G1', 0), links: [mark, { ...mark, address: 'javascript:alert(1)', occurrence: 1, x: 130 }] }, node('G2', 5000)] };
  const hrefOf = (address: string) => (address.startsWith('https://') ? address : null);
  const open = openLinks(linked, hrefOf);
  const screen = { width: 800, height: 600, dpr: 1 };
  const underlines = <R extends { style: string }>(rects: R[]) => rects.filter((rect) => rect.style !== palette.ground);

  it('are the marks whose address opens; a candidate the rule refuses is text', () => {
    expect(open.get('G1')).toEqual([{ mark, href: 'https://ex.org/a' }]);
    expect(open.has('G2')).toBe(false);
  });

  it('underline an address 1px in the text colour, and the hovered one 2px, its whole width', () => {
    const plain = recorder();
    draw(plain.context, linked, { scale: 2, offsetX: 0, offsetY: 0 }, palette, families, screen, { selected: null, hovered: null, links: { open, hovered: null } });
    expect(underlines(plain.rects)).toEqual([{ style: '#000', x: 70, y: 42, width: 50, height: 0.5 }]);
    const hovered = recorder();
    draw(hovered.context, linked, { scale: 2, offsetX: 0, offsetY: 0 }, palette, families, screen, { selected: null, hovered: null, links: { open, hovered: { node: 'G1', occurrence: 0 } } });
    expect(underlines(hovered.rects)).toEqual([{ style: '#000', x: 70, y: 42, width: 50, height: 1 }]);
    // Far out, where text cannot be read, none.
    const far = recorder();
    draw(far.context, linked, { scale: 0.3, offsetX: 0, offsetY: 0 }, palette, families, screen, { selected: null, hovered: null, links: { open, hovered: null } });
    expect(underlines(far.rects)).toEqual([]);
  });

  it('are found on their glyphs’ stretch of the line, never the node’s padding, nor where text is too small', () => {
    const viewport = { scale: 1, offsetX: 0, offsetY: 0 };
    expect(hitLink(linked, viewport, open, 90, 35)?.link.href).toBe('https://ex.org/a');
    expect(hitLink(linked, viewport, open, 60, 35)).toBeNull();
    expect(hitLink(linked, viewport, open, 90, 70)).toBeNull();
    // The refused candidate is not a link.
    expect(hitLink(linked, viewport, open, 140, 35)).toBeNull();
    expect(hitLink(linked, { scale: 0.3, offsetX: 0, offsetY: 0 }, open, 27, 10.5)).toBeNull();
  });

  it('are each drawn copy’s own: pointing at one copy of a shared leaf marks that copy only', () => {
    // A Solution under two goals is drawn twice with one SACM id (Shared leaves).
    const copy = (under: string, x: number): DiagramNode => ({ ...node('Sn1', x), copyUnder: under, links: [{ ...mark, x: x + 70 }] });
    const shared: Diagram = { ...diagram, nodes: [copy('G1', 0), copy('G2', 400)] };
    const both = openLinks(shared, hrefOf);
    expect([...both.keys()]).toEqual(['Sn1 G1', 'Sn1 G2']);
    const viewport = { scale: 1, offsetX: 0, offsetY: 0 };
    expect(hitLink(shared, viewport, both, 490, 35)?.node).toBe('Sn1 G2');
    const hovered = recorder();
    draw(hovered.context, shared, viewport, palette, families, screen, { selected: null, hovered: null, links: { open: both, hovered: { node: 'Sn1 G2', occurrence: 0 } } });
    expect(underlines(hovered.rects).map((rect) => [rect.x, rect.height])).toEqual([
      [70, 1],
      [470, 2],
    ]);
  });
});

describe('the focus ring (#1293, #1291)', () => {
  it('is one 2px ring 3px clear of the shape, in forced colours too (DATUM decisions/0023 point 5)', () => {
    expect(focusRings()).toEqual([[3, 5]]);
  });

  it('starts clear of a proposal’s or a review request’s outline, where the node has one', () => {
    const none = { selected: null, hovered: null };
    expect(ringBeyond('g1', none, false)).toBe(0);
    const proposed = { ...none, proposed: { added: new Set(['g1']), changed: new Set<string>() } };
    // The proposal's 2px outline is centred 5px out: its outer edge is 6px out.
    expect(ringBeyond('g1', proposed, false)).toBe(6);
    expect(ringBeyond('g2', proposed, false)).toBe(0);
    const requested = { ...none, requested: { nodes: new Set(['g1']), checked: new Set<string>() } };
    expect(ringBeyond('g1', requested, false)).toBe(7);
    // While a move is chosen, neither mark is drawn.
    expect(ringBeyond('g1', requested, true)).toBe(0);
  });

  it('follows a slanted or pointed shape: each side moved out by the same distance', () => {
    // A parallelogram, a Strategy's shape.
    const corners = [
      { x: 10, y: 0 },
      { x: 110, y: 0 },
      { x: 100, y: 40 },
      { x: 0, y: 40 },
    ];
    for (const points of [corners, [...corners].reverse()]) {
      const moved = outsetPolygon(points, 4);
      // The top side moved up by 4, the bottom down by 4.
      expect(Math.min(...moved.map((point) => point.y))).toBeCloseTo(-4);
      expect(Math.max(...moved.map((point) => point.y))).toBeCloseTo(44);
      // Each corner is 4 from the two sides it joins: the left side's line, x = 10 − y / 4.
      const left = moved.reduce((a, b) => (a.x + a.y / 4 < b.x + b.y / 4 ? a : b));
      const distance = Math.abs(left.x - (10 - left.y / 4)) / Math.hypot(1, 1 / 4);
      expect(distance).toBeCloseTo(4);
    }
  });
});

describe('what a change affects, in the overview (#1489)', () => {
  const node = (id: string, x: number, more: Partial<DiagramNode> = {}): DiagramNode =>
    ({
      id,
      kind: 'goal',
      shape: { type: 'rectangle', rect: { x, y: 0, width: 100, height: 40 } },
      bounds: { x, y: 0, width: 100, height: 40 },
      text: [],
      decorators: [],
      terms: [],
      links: [],
      ...more,
    }) as unknown as DiagramNode;
  const line = (relationship: string, from: string, to: string): DiagramEdge =>
    ({
      relationship,
      from,
      to,
      line: 'solid',
      arrowhead: 'none',
      points: [
        { x: 0, y: 50 },
        { x: 400, y: 50 },
      ],
      head: [{ x: 400, y: 50 }],
      heads: [],
      acps: [],
      bounds: { x: 0, y: 50, width: 400, height: 1 },
    }) as unknown as DiagramEdge;
  const nodes = [node('again', 0), node('rests', 150), node('unknown', 300), node('else', 450)];
  const diagram = { nodes, edges: [line('r', 'rests', 'again'), line('q', 'rests', 'else')], bounds: { x: 0, y: 0, width: 550, height: 60 } } as unknown as Diagram;
  const change = {
    nodes: new Map([
      ['again', 'again'],
      ['rests', 'rests'],
      ['unknown', 'unknown'],
    ] as const),
    lines: new Set([edgeKey({ relationship: 'r', from: 'rests', to: 'again' })]),
  };
  const drawn = (colours: Palette = palette, marks: Partial<Marks> = { change }, of: Diagram = diagram) => {
    const made = recorder();
    draw(made.context, of, { scale: 1, offsetX: 0, offsetY: 0 }, colours, families, { width: 550, height: 60, dpr: 1 }, { selected: null, hovered: null, ...marks });
    return made;
  };

  it('fills what is to be looked at again, and outlines what rests on it and the line between heavier', () => {
    const made = drawn();
    expect(made.fills.slice(0, 4)).toEqual([palette.warning, palette.fill, palette.fill, palette.fill]);
    // The two lines, then the four nodes.
    expect(made.strokes.slice(0, 6)).toEqual([palette.warning, palette.line, palette.warning, palette.warning, palette.line, palette.line]);
    expect(made.widths[0]).toBeGreaterThan(made.widths[1]!);
    expect(made.widths[3]).toBeGreaterThan(made.widths[5]!);
  });

  it('dashes what is not known, with a question mark inside the picture', () => {
    const made = drawn();
    expect(made.texts.filter((text) => text === '?')).toHaveLength(1);
    expect(made.dashes.filter((dash) => dash.length > 0)).toHaveLength(1);
    expect(drawn(palette, {}).texts).not.toContain('?');
  });

  it('dots what rests on what is not known, with no question mark', () => {
    const above = { change: { ...change, nodes: new Map([['else', 'aboveUnknown']] as const) } };
    const made = drawn(palette, above);
    expect(made.texts).not.toContain('?');
    const [dash] = made.dashes.filter((each) => each.length > 0);
    const [unknown] = drawn().dashes.filter((each) => each.length > 0);
    expect(dash![0]).toBeLessThan(unknown![0]!);
  });

  it('draws all else faint but for its text, and nothing faint without a change or in forced colours', () => {
    const label = [{ text: 'G9', x: 460, baseline: 20, width: 20, size: 12, weight: 500, role: 'identifier' }] as unknown as DiagramNode['text'];
    const written = drawn(palette, { change }, { ...diagram, nodes: [node('else', 450, { text: label })], edges: [] });
    expect(written.texts).toContain('G9');
    expect(written.textAlphas.every((alpha) => alpha === 1)).toBe(true);
    expect(drawn({ ...palette, forced: true }).alphas.every((alpha) => alpha === 1)).toBe(true);
    expect(drawn().alphas.some((alpha) => alpha < 1)).toBe(true);
    expect(drawn(palette, {}).alphas.every((alpha) => alpha === 1)).toBe(true);
  });

  it('tells what rests on it by weight in forced colours, not by the mark colour', () => {
    const made = drawn({ ...palette, forced: true });
    expect(made.strokes).not.toContain(palette.warning);
    expect(made.widths[0]).toBeGreaterThan(made.widths[1]!);
  });
});

describe('what Find found (FN14)', () => {
  const at = { scale: 1, offsetX: 0, offsetY: 0 };
  const size = { width: 1000, height: 600, dpr: 1 };
  const colours = { ...palette, found: '#808' };
  const drawing = (marks: Partial<Marks>, viewport = at, of = colours) => {
    const drawn = recorder();
    draw(drawn.context, diagram, viewport, of, families, size, { selected: null, hovered: null, ...marks });
    return drawn;
  };
  const bands = (drawn: ReturnType<typeof recorder>) => drawn.strokes.flatMap((style, index) => (style === '#808' ? [drawn.widths[index]] : []));
  const found = (whole: string[], part: string[] = []) => ({ found: { whole: new Set(whole), part: new Set(part) } });

  it('has a band about it, thinner when found in part, as wide at every zoom', () => {
    expect(bands(drawing({}))).toEqual([]);
    expect(bands(drawing(found(['G1'])))).toEqual([3]);
    expect(bands(drawing(found([], ['G1'])))).toEqual([1]);
    expect(bands(drawing(found(['G1']), { ...at, scale: 0.25 })).map((width) => width * 0.25)).toEqual([3]);
  });

  it('is beneath the diagram: nothing of a node or a line is painted over', () => {
    const lined = { ...diagram, edges: [edge('i1', [{ x: 100, y: 80 }, { x: 100, y: 190 }], { x: 100, y: 200 })] };
    const drawn = recorder();
    draw(drawn.context, lined, at, colours, families, size, { selected: null, hovered: null, ...found(['G1', 'i1']) });
    const last = drawn.strokes.lastIndexOf('#808');
    expect(drawn.strokes.slice(0, last).filter((style) => style === palette.line)).toEqual([]);
    expect(drawn.strokes.slice(last + 1)).toContain(palette.line);
    // A line's is on both its sides, the ground clear between: a defeated line's cross is read there.
    const [outer, inner] = [drawn.strokes.indexOf('#808'), drawn.strokes.indexOf('#808') + 1];
    expect(drawn.strokes[inner]).toBe(colours.ground);
    expect(drawn.widths[outer]! - drawn.widths[inner]!).toBe(6);
    expect(drawn.widths[inner]).toBeGreaterThan(10);
  });

  it('leaves each its own on two lines with one stem', () => {
    const lines = [edge('i1', [{ x: 100, y: 80 }, { x: 100, y: 190 }], { x: 100, y: 200 }), edge('i2', [{ x: 100, y: 80 }, { x: 100, y: 290 }], { x: 100, y: 300 })];
    const drawn = recorder();
    draw(drawn.context, { ...diagram, edges: lines }, at, colours, families, size, { selected: null, hovered: null, ...found(['i1', 'i2']) });
    const first = drawn.strokes.indexOf('#808');
    expect(drawn.strokes.slice(first, first + 4)).toEqual(['#808', '#808', colours.ground, colours.ground]);
  });

  it('leaves the focus ring whole on a line that shares its stem with a found one', () => {
    const lines = [edge('i1', [{ x: 100, y: 80 }, { x: 100, y: 190 }], { x: 100, y: 200 }), edge('i2', [{ x: 100, y: 80 }, { x: 100, y: 290 }], { x: 100, y: 300 })];
    const drawn = recorder();
    draw(drawn.context, { ...diagram, edges: lines }, at, { ...colours, focus: '#0a0' }, families, size, { selected: null, hovered: null, focus: edgeKey(lines[1]!), ...found(['i1']) });
    expect(drawn.strokes).toContain('#0a0');
    expect(drawn.strokes.indexOf('#0a0')).toBeGreaterThan(drawn.strokes.lastIndexOf('#808') + 1);
  });

  it('is not drawn while a place to move to is chosen', () => {
    expect(bands(drawing({ ...found(['G1']), move: { source: 'G1', allowed: new Set() } }))).toEqual([]);
  });

  it('leaves the focus ring and a proposal’s outline outside it', () => {
    const none = { selected: null, hovered: null, ...found(['G1']) };
    expect(ringBeyond('G1', none, false)).toBe(5);
    // Its band takes whole device rows, wider at some ratios.
    expect(ringBeyond('G1', none, false, undefined, false, 1.5)).toBe(6);
    expect(ringBeyond('G1', { ...none, requested: { nodes: new Set(['G1']), checked: new Set() } }, false)).toBe(9);
    expect(ringBeyond('G2', none, false)).toBe(0);
    expect(ringBeyond('G1', none, true)).toBe(0);
    const proposed = { added: new Set(['G1']), changed: new Set<string>() };
    expect(ringBeyond('G1', { ...none, proposed }, false)).toBe(9);
    const [with_, without] = [drawing({ ...found(['G1']), proposed }), drawing({ proposed })];
    expect(without.framed[0]!.x - with_.framed[0]!.x).toBe(3);
  });
});
