import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import { LAYOUT } from '../canvas/outset';
import { focusBox, inset, selectionMarks } from './doubled';

const attributes = (values: Record<string, string>) => (name: string) => values[name] ?? null;

describe("the interactive page's selection (#1391)", () => {
  it('keeps 1px of ground between the drawn outline and the 1px line inside, at every zoom', () => {
    // At 100% and below, the outline is 1px or less on screen: the line's middle 2px from its middle.
    expect(inset(1)).toBe(2);
    expect(inset(0.5)).toBe(4);
    // At 200% the outline is 2px wide: 1px to its inner edge, then 1px of ground, then half the line.
    expect(inset(2) * 2).toBe(2.5);
  });

  it("doubles a rectangle's outline inside it, its rounded corners rounded as far in", () => {
    const rect = { x: '10', y: '20', width: '120', height: '60' };
    expect(selectionMarks('rect', attributes(rect), 'af-shape', 1)).toEqual([
      { tag: 'rect', attributes: rect },
      { tag: 'rect', attributes: { x: '12', y: '22', width: '116', height: '56' } },
    ]);
    const round = { ...rect, rx: '8', ry: '8' };
    expect(selectionMarks('rect', attributes(round), 'af-shape', 1)[1].attributes).toEqual({ x: '12', y: '22', width: '116', height: '56', rx: '6', ry: '6' });
    // A neutral node's line inside alone, dashed.
    expect(selectionMarks('rect', attributes(rect), 'af-shape af-neutral', 1)).toEqual([
      { tag: 'rect', attributes: { x: '12', y: '22', width: '116', height: '56' }, dashed: true },
    ]);
    // 8px or less on screen: the outline alone, 2px, as the page has no selected fill; dashed for a neutral node.
    expect(selectionMarks('rect', attributes(rect), 'af-shape', 8 / 60)).toEqual([{ tag: 'rect', attributes: rect, heavy: true }]);
    expect(selectionMarks('rect', attributes(rect), 'af-shape af-neutral', 8 / 60)).toEqual([{ tag: 'rect', attributes: rect, heavy: true, dashed: true }]);
  });

  it("doubles an ellipse, a parallelogram and af-layout's two paths", () => {
    expect(selectionMarks('ellipse', attributes({ cx: '70', cy: '50', rx: '60', ry: '30' }), 'af-shape', 1)[1].attributes).toEqual({ cx: '70', cy: '50', rx: '58', ry: '28' });
    const slanted = selectionMarks('polygon', attributes({ points: '30,20 130,20 110,80 10,80' }), 'af-shape', 1)[1];
    const points = slanted.attributes.points.split(' ').map((pair) => pair.split(',').map(Number));
    expect(points[0][1]).toBeCloseTo(22, 3);
    expect(points[2][1]).toBeCloseTo(78, 3);
    // A rounded top (an away context): its sides and radius 2 in.
    const top = selectionMarks('path', attributes({ d: 'M10,28A8,8 0 0 1 18,20L122,20A8,8 0 0 1 130,28L130,80L10,80Z' }), 'af-shape', 1)[1];
    expect(top.attributes.d).toBe('M12,28A6,6 0 0 1 18,22L122,22A6,6 0 0 1 128,28L128,78L12,78Z');
    // A dome (an away assumption): about the same centre, each radius 2 in.
    const dome = selectionMarks('path', attributes({ d: 'M10,40A60,20 0 0 1 130,40L130,80L10,80Z' }), 'af-shape', 1)[1];
    expect(dome.attributes.d).toBe('M12,40A58,18 0 0 1 128,40L128,78L12,78Z');
    // A path af-layout does not draw: the outline alone.
    expect(selectionMarks('path', attributes({ d: 'M0,0L10,10Z' }), 'af-shape', 1)).toHaveLength(1);
  });

  it("draws a choice's second line 1px outside its solid diamond (#1425)", () => {
    const [outline, ring, ...rest] = selectionMarks('polygon', attributes({ points: '100,100 136,110 100,120 64,110' }), 'af-shape af-choice', 1);
    expect(rest).toEqual([]);
    expect(outline).toEqual({ tag: 'polygon', attributes: { points: '100,100 136,110 100,120 64,110' } });
    expect(ring.heavy).toBeUndefined();
    expect(ring.ring).toBe(true);
    const [top] = ring.attributes.points.split(' ').map((pair) => pair.split(',').map(Number));
    // Its middle 0.5 + 1 + 0.5 out from the diamond's side, along the side's normal.
    const side = Math.hypot(36, 10);
    expect(((100 - top[1]) * 36) / side).toBeCloseTo(2, 2);
  });

  it("takes what af-layout keeps inside a node from af-layout's own constants, so the two do not drift apart", () => {
    const crate = (file: string) => readFileSync(resolve(__dirname, '../../../crates/af-layout/src', file), 'utf-8');
    const constant = (source: string, name: string) => Number(new RegExp(`^(?:pub\\(crate\\) )?const ${name}: f32 = ([\\d.]+);`, 'm').exec(source)?.[1]);
    const layout = crate('layout/measures.rs');
    for (const name of ['PADDING', 'CONTEXT_RADIUS', 'COMPARTMENT_PAD', 'PUBLIC_INSET', 'SYMBOL_WIDTH', 'SYMBOL_HEIGHT', 'TAB_WIDTH', 'TAB_HEIGHT'] as const) {
      expect(constant(layout, name), name).toBe(LAYOUT[name]);
    }
    expect(constant(crate('architecture.rs'), 'BAND_PAD')).toBe(LAYOUT.BAND_PAD);
  });

  it("keeps the line inside clear of an away element's compartment and a public goal's decorator, as the canvas does", () => {
    const rect = attributes({ x: '10', y: '20', width: '120', height: '60' });
    const away = { away: true, public: false, connector: false };
    // 3.5px within COMPARTMENT_PAD's 4 units: from 87.5%.
    expect(selectionMarks('rect', rect, 'af-shape', 0.875, null, away)).toHaveLength(2);
    expect(selectionMarks('rect', rect, 'af-shape', 0.87, null, away)[0].heavy).toBe(true);
    const exposed = { away: false, public: true, connector: false };
    // 3.5px within PUBLIC_INSET's 6 units: from 58.3%.
    expect(selectionMarks('rect', rect, 'af-shape', 0.584, null, exposed)).toHaveLength(2);
    expect(selectionMarks('rect', rect, 'af-shape', 0.58, null, exposed)[0].heavy).toBe(true);
    // A public Context's rounded corner comes within 3.43 units of the decorator: from 102%.
    const round = attributes({ x: '10', y: '20', width: '120', height: '60', rx: '24', ry: '24' });
    expect(selectionMarks('rect', round, 'af-shape', 1.03, null, exposed)).toHaveLength(2);
    expect(selectionMarks('rect', round, 'af-shape', 1, null, exposed)[0].heavy).toBe(true);
    // The decorator is outside a parallelogram's outline: its text's padding alone.
    expect(selectionMarks('polygon', attributes({ points: '30,20 130,20 110,80 10,80' }), 'af-shape', 0.58, null, exposed)).toHaveLength(2);
    // An away Context's rounded top: the compartment.
    const top = attributes({ d: 'M10,44A24,24 0 0 1 34,20L106,20A24,24 0 0 1 130,44L130,80L10,80Z' });
    expect(selectionMarks('path', top, 'af-shape', 0.875, null, away)).toHaveLength(2);
    expect(selectionMarks('path', top, 'af-shape', 0.87, null, away)[0].heavy).toBe(true);
  });

  it("keeps the line inside clear of the text: none once af-layout's 10 units of padding are thinner than the line and 1px", () => {
    const rect = attributes({ x: '10', y: '20', width: '120', height: '60' });
    // From the outline's middle: half the 1px outline, 1px of ground, the 1px line, then 1px before the text: 3.5px in 10 units.
    expect(selectionMarks('rect', rect, 'af-shape', 0.35)).toHaveLength(2);
    expect(selectionMarks('rect', rect, 'af-shape', 0.34)).toEqual([{ tag: 'rect', attributes: { x: '10', y: '20', width: '120', height: '60' }, heavy: true }]);
    const ellipse = attributes({ cx: '70', cy: '50', rx: '60', ry: '30' });
    expect(selectionMarks('ellipse', ellipse, 'af-shape', 0.35)).toHaveLength(2);
    expect(selectionMarks('ellipse', ellipse, 'af-shape', 0.34)[0].heavy).toBe(true);
    const dome = attributes({ d: 'M10,40A60,20 0 0 1 130,40L130,80L10,80Z' });
    expect(selectionMarks('path', dome, 'af-shape', 0.34)).toEqual([{ tag: 'path', attributes: { d: 'M10,40A60,20 0 0 1 130,40L130,80L10,80Z' }, heavy: true }]);
  });

  it("opens a choice's ring short of its label, as the canvas does, so zoomed out it does not run into it (#1353)", () => {
    const diamond = attributes({ points: '100,100 136,110 100,120 64,110' });
    // At 100%, the label at 140 is clear of the ring: the ring closed.
    expect(selectionMarks('polygon', diamond, 'af-shape af-choice', 1, 160)[1].tag).toBe('polygon');
    // At 25% the ring reaches past the label's start: it stops 2px (8 units) of ground short of it, its 1px stroke included.
    const [, ring] = selectionMarks('polygon', diamond, 'af-shape af-choice', 0.25, 140);
    expect(ring.tag).toBe('path');
    expect(ring.ring).toBe(true);
    expect(ring.attributes.d).not.toMatch(/Z/i);
    const xs = (ring.attributes.d.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number).filter((_, index) => index % 2 === 0);
    expect(Math.max(...xs)).toBeCloseTo(140 - (2 + 0.5) / 0.25, 3);
    // It still goes round the left of the diamond, and the focus ring round what is drawn.
    expect(Math.min(...xs)).toBeLessThan(64);
    const placed = focusBox([64, 100, 96, 20], [ring], 0.25);
    expect(placed[0]).toBeCloseTo(Math.min(...xs) - (0.5 + 3 + 1) / 0.25, 3);
  });

  it('keeps the focus ring 3px clear of the outline, or of a choice\'s ring, at every zoom', () => {
    const box = [10, 20, 120, 60] as const;
    // At 100%: half the 1px outline, 3px of ground, half the 2px ring.
    expect(focusBox(box, [], 1)).toEqual([5.5, 15.5, 129, 69]);
    // At 25%, as many CSS px: 4.5px is 18 units.
    expect(focusBox(box, [], 0.25)).toEqual([-8, 2, 156, 96]);
    // At 200%, the outline 2px wide: 1 + 3 + 1 = 5px, 2.5 units.
    expect(focusBox(box, [], 2)).toEqual([7.5, 17.5, 125, 65]);
    // A choice's ring reaches past its diamond's box: the ring goes round it, 3px clear of its outer edge.
    const [, ring] = selectionMarks('polygon', attributes({ points: '100,100 136,110 100,120 64,110' }), 'af-shape af-choice', 1);
    const placed = focusBox([64, 100, 72, 20], [ring], 1);
    const top = Math.min(...ring.attributes.points.split(' ').map((pair) => Number(pair.split(',')[1])));
    expect(placed[1]).toBeCloseTo(top - 0.5 - 3 - 1, 6);
  });
});
