import { describe, expect, it } from 'vitest';
import type { Diagram, DiagramEdge, DiagramNode, OutlineRow } from '../core/Core';
import { activeRow, canvasRows, keyKept, lineMove, lineRow, moveRow, rowLine, rowMove, rowShape, rowsInView, shapesOf, typeahead, typedCharacter } from './rows';

const row = (id: string, level: number, more: Partial<OutlineRow> = {}): OutlineRow => ({
  id,
  level,
  kind: 'goal',
  undeveloped: false,
  identifier: id.toUpperCase(),
  name: null,
  statement: null,
  nameLanguage: null,
  statementLanguage: null,
  reference: false,
  module: null,
  defeated: false,
  supportedByContract: false,
  uninstantiated: false,
  public: false,
  away: null,
  relation: level === 1 ? null : 'supports',
  reviewable: true,
  lineDefeated: false,
  line: null,
  ...more,
});

const node = (id: string, x: number, y: number, copyUnder: string | null = null): DiagramNode => ({
  id,
  copyUnder,
  package: null,
  kind: 'goal',
  shape: { type: 'rectangle', rect: { x, y, width: 100, height: 50 } },
  text: [],
  terms: [],
  links: [],
  decorators: [],
  away: null,
  opensModule: null,
  opensArchitecture: false,
  bounds: { x, y, width: 100, height: 50 },
});

const diagram = (nodes: DiagramNode[], edges: DiagramEdge[] = []): Diagram => ({ nodes, edges, bounds: { x: 0, y: 0, width: 1000, height: 1000 } });

/** A line drawn: what the rows read of it. */
const edge = (relationship: string, from: string, to: string): DiagramEdge => ({ relationship, from, to }) as unknown as DiagramEdge;

// G1 with context C1 beside it, then S1 below it; S1 supports G2 and G3; G3
// is also under G2 (a reference row: the node again under its second parent).
const OUTLINE = [
  row('g1', 1),
  row('c1', 2, { kind: 'context', relation: 'inContextOf' }),
  row('s1', 2, { kind: 'strategy' }),
  row('g2', 3),
  row('g3', 4, { reference: true, line: { relationship: 'r9', from: 'g2', to: 'g3' } }),
  row('g3', 3),
];
const DRAWN = diagram([node('g1', 0, 0), node('c1', 200, 0), node('s1', 0, 100), node('g2', 0, 200), node('g3', 200, 300, 's1'), node('g3', 0, 300, 'g2')]);

describe('the canvas rows (#1293)', () => {
  it('are the outline rows the diagram draws, each with its parent, level and place among its siblings', () => {
    const rows = canvasRows(OUTLINE, DRAWN);
    expect(rows.map((each) => [each.key, each.level, each.parent, each.position, each.siblings, each.branch])).toEqual([
      ['g1', 1, null, 1, 1, true],
      ['c1', 2, 0, 1, 2, false],
      ['s1', 2, 0, 2, 2, true],
      ['g2', 3, 2, 1, 2, true],
      [' g2 r9 g3', 4, 3, 1, 1, false],
      ['g3', 3, 2, 2, 2, false],
    ]);
  });

  it('leave out a row the diagram does not draw, and list a node no row lists', () => {
    const rows = canvasRows(OUTLINE, diagram([node('g1', 0, 0), node('c1', 200, 0), node('m1', 0, 400)]));
    expect(rows.map((each) => each.key)).toEqual(['g1', 'c1', 'm1']);
    expect(rows[2]).toMatchObject({ level: 1, parent: null, row: null });
    expect(canvasRows(OUTLINE, null)).toEqual([]);
  });

  it('keep the rows under one the diagram does not draw: a module’s diagram may draw a node without its parent, and the lines below it (#1291)', () => {
    const placed = (relationship: string, from: string, to: string) => ({ relationship, from, to });
    // G1 under G0, G3 under G1 and again under G0; G0 not drawn, as in a
    // module's diagram that draws G1 only as the end of G3's line.
    const outline = [
      row('g0', 1),
      row('g1', 2, { line: placed('i1', 'g0', 'g1') }),
      row('g3', 3, { line: placed('i3', 'g1', 'g3') }),
      row('g3', 2, { reference: true, line: placed('i4', 'g0', 'g3') }),
    ];
    const rows = canvasRows(outline, diagram([node('g1', 0, 0), node('g3', 0, 100)], [edge('i3', 'g1', 'g3')]));
    // G1 a root, with no line; G3 under it with its own, which Alt+↑ reaches;
    // G3's row under G0, there only for a line not drawn, left out.
    expect(rows.map((each) => [each.key, each.level, each.parent, each.line])).toEqual([
      ['g1', 1, null, null],
      ['g3', 2, 0, 'i3 g1 g3'],
    ]);
    expect(lineRow(rows, 'i3 g1 g3')).toBe(1);
    expect(rowLine(rows, 'g3', null)).toBe('i3 g1 g3');
    // A row not drawn between two that are: the lower is a root, not under the upper.
    const between = canvasRows([row('a', 1), row('x', 2, { line: placed('ax', 'a', 'x') }), row('d', 3, { line: placed('xd', 'x', 'd') })], diagram([node('a', 0, 0), node('d', 0, 200)]));
    expect(between.map((each) => [each.key, each.level, each.parent, each.line])).toEqual([
      ['a', 1, null, null],
      ['d', 1, null, null],
    ]);
  });

  it('keep the reference row active while its node is selected, else the node’s own row', () => {
    const rows = canvasRows(OUTLINE, DRAWN);
    expect(activeRow(rows, 'g3', ' g2 r9 g3')).toBe(4);
    expect(activeRow(rows, 'g3', null)).toBe(5);
    expect(activeRow(rows, 'g3', 'g2')).toBe(5);
    expect(activeRow(rows, null, ' g2 r9 g3')).toBeNull();
    // A line selected has no row in the base (#1291 gives it its row's).
    expect(activeRow(rows, 'rel g1 s1', null)).toBeNull();
  });

  it('move as DATUM’s Tree does: ↓ ↑ to the next and previous row, → to the first child, ← to the parent, Home and End', () => {
    const rows = canvasRows(OUTLINE, DRAWN);
    // From G1, ↓ goes to its context first, then to what is below it.
    expect(moveRow(rows, 0, 'next')).toBe(1);
    expect(moveRow(rows, 1, 'next')).toBe(2);
    expect(moveRow(rows, 5, 'next')).toBeNull();
    expect(moveRow(rows, 0, 'previous')).toBeNull();
    expect(moveRow(rows, 2, 'child')).toBe(3);
    expect(moveRow(rows, 1, 'child')).toBeNull();
    // A reference row's parent is the second parent it is listed under.
    expect(moveRow(rows, 4, 'parent')).toBe(3);
    expect(moveRow(rows, 0, 'parent')).toBeNull();
    expect(moveRow(rows, 3, 'first')).toBe(0);
    expect(moveRow(rows, 0, 'last')).toBe(5);
    // With none active, the first row; End, the last.
    expect(moveRow(rows, null, 'next')).toBe(0);
    expect(moveRow(rows, null, 'last')).toBe(5);
    expect(moveRow([], null, 'next')).toBeNull();
  });

  it('take the Tree’s keys without modifiers, so Alt and Shift with an arrow are left to others', () => {
    const key = (key: string, more: Partial<KeyboardEvent> = {}) => rowMove({ key, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false, ...more });
    expect(['ArrowDown', 'ArrowUp', 'ArrowRight', 'ArrowLeft', 'Home', 'End'].map((each) => key(each))).toEqual(['next', 'previous', 'child', 'parent', 'first', 'last']);
    expect(key('ArrowUp', { altKey: true })).toBeNull();
    expect(key('ArrowDown', { shiftKey: true })).toBeNull();
    expect(key('Enter')).toBeNull();
  });

  it('find a row by the start of its text or identifier, from the row after the active one, round to the start', () => {
    const rows = canvasRows(
      [row('g1', 1, { name: 'Braking' }), row('g2', 2, { name: 'Steering' }), row('g3', 2, { name: 'brakes' })],
      diagram([node('g1', 0, 0), node('g2', 0, 100), node('g3', 0, 200)]),
    );
    const text = (each: (typeof rows)[number]) => [each.row?.name ?? '', each.row?.identifier ?? ''];
    expect(typeahead(rows, 0, 'b', text)).toBe(2);
    expect(typeahead(rows, 2, 'b', text)).toBe(0);
    // Longer, it may stay where it is.
    expect(typeahead(rows, 0, 'bra', text)).toBe(0);
    expect(typeahead(rows, 0, 'G2', text)).toBe(1);
    expect(typeahead(rows, 0, 'x', text)).toBeNull();
  });

  it('take letters and digits for the typeahead, never + − or Space, nor with Ctrl, ⌘ or Alt', () => {
    const typed = (key: string, more: Partial<KeyboardEvent> = {}) => typedCharacter({ key, ctrlKey: false, metaKey: false, altKey: false, ...more });
    expect(['a', 'Z', '7', 'ゴ'].map((each) => typed(each))).toEqual(['a', 'Z', '7', 'ゴ']);
    expect(['+', '-', ' ', 'ArrowDown', 'Enter'].map((each) => typed(each))).toEqual([null, null, null, null, null]);
    expect(typed('a', { ctrlKey: true })).toBeNull();
    expect(typed('a', { altKey: true })).toBeNull();
  });

  it('put a row’s item over the copy under its parent, else over the node', () => {
    const rows = canvasRows(OUTLINE, DRAWN);
    const shapes = shapesOf(DRAWN);
    expect(rowShape(shapes, rows[4]!)?.copyUnder).toBe('g2');
    expect(rowShape(shapes, rows[5]!)?.copyUnder).toBe('s1');
    expect(rowShape(shapes, rows[0]!)?.id).toBe('g1');
  });

  it('put in the page the items in view and the active one; with more in view than allowed, those nearest the middle', () => {
    const rows = canvasRows(OUTLINE, DRAWN);
    const shapes = shapesOf(DRAWN);
    // 250 × 150 px at 100%: G1, C1 and S1.
    const view = { scale: 1, offsetX: 0, offsetY: 0 };
    expect(rowsInView(shapes, rows, view, { width: 250, height: 150 }, null)).toEqual([0, 1, 2]);
    expect(rowsInView(shapes, rows, view, { width: 250, height: 150 }, 5)).toEqual([0, 1, 2, 5]);
    // More in view than allowed: the two nearest the view's middle (500, 500), G3's copies, and the active one.
    expect(rowsInView(shapes, rows, view, { width: 1000, height: 1000 }, 3, 2)).toEqual([3, 4, 5]);
    // Nothing selected: still never an empty tree.
    expect(rowsInView(shapes, rows, view, { width: 1000, height: 1000 }, null, 2)).toEqual([4, 5]);
    // Nothing in view, far below: the row nearest it, G3's copy on the left.
    expect(rowsInView(shapes, rows, { scale: 1, offsetX: 0, offsetY: -2000 }, { width: 250, height: 150 }, null)).toEqual([4]);
    expect(rowsInView(shapes, rows, null, { width: 1000, height: 1000 }, null)).toEqual([]);
  });
});

describe('a row’s line (#1291)', () => {
  const placed = (relationship: string, from: string, to: string) => ({ relationship, from, to });
  const OUTLINE_LINES = [
    row('g1', 1),
    row('s1', 2, { kind: 'strategy', line: placed('r1', 'g1', 's1') }),
    row('g2', 3, { line: placed('r2', 's1', 'g2') }),
    row('g2', 2, { reference: true, line: placed('r3', 'g1', 'g2') }),
  ];
  const DRAWN_LINES = diagram([node('g1', 0, 0), node('s1', 0, 100), node('g2', 0, 200)], [edge('r1', 'g1', 's1'), edge('r2', 's1', 'g2'), edge('r3', 'g1', 'g2')]);

  it('is each row’s, by the key the canvas selects a line by; a root has none', () => {
    const rows = canvasRows(OUTLINE_LINES, DRAWN_LINES);
    expect(rows.map((each) => each.line)).toEqual([null, 'r1 g1 s1', 'r2 s1 g2', 'r3 g1 g2']);
  });

  it('is a row’s only where the diagram draws it: a module’s diagram may draw both ends of another module’s line without it', () => {
    const rows = canvasRows(OUTLINE_LINES, diagram([node('g1', 0, 0), node('s1', 0, 100), node('g2', 0, 200)], [edge('r2', 's1', 'g2'), edge('r3', 'g1', 'g2')]));
    expect(rows.map((each) => each.line)).toEqual([null, null, 'r2 s1 g2', 'r3 g1 g2']);
    expect(lineRow(rows, 'r1 g1 s1')).toBeNull();
    expect(rowLine(rows, 's1', null)).toBeNull();
  });

  it('makes the row it places active when it is selected', () => {
    const rows = canvasRows(OUTLINE_LINES, DRAWN_LINES);
    expect(lineRow(rows, 'r3 g1 g2')).toBe(3);
    expect(lineRow(rows, 'r1 g1 s1')).toBe(1);
    expect(lineRow(rows, 'g2')).toBeNull();
    expect(lineRow(rows, null)).toBeNull();
  });

  it('is what a node’s menu offers to select: its row’s there, the active row’s or its own', () => {
    const rows = canvasRows(OUTLINE_LINES, DRAWN_LINES);
    expect(rowLine(rows, 'g2', null)).toBe('r2 s1 g2');
    expect(rowLine(rows, 'g2', rows[3]!.key)).toBe('r3 g1 g2');
    // A key of another node's row is not this node's.
    expect(rowLine(rows, 'g2', 's1')).toBe('r2 s1 g2');
    expect(rowLine(rows, 'g1', null)).toBeNull();
    expect(rowLine(rows, 'nowhere', null)).toBeNull();
    // A module's diagram that does not draw G1: S1 is a root there, with no
    // line to select, though the outline's row has one; G2 keeps its line
    // from S1, which is drawn.
    const module = canvasRows(OUTLINE_LINES, diagram([node('s1', 0, 100), node('g2', 0, 200)], [edge('r2', 's1', 'g2')]));
    expect(rowLine(module, 's1', null)).toBeNull();
    expect(rowLine(module, 'g2', null)).toBe('r2 s1 g2');
  });

  it('keeps the row the canvas chose active while its node or its line is selected, and not once nothing is', () => {
    // G2's row under G1 by r3, a line this diagram does not draw.
    const rows = canvasRows(OUTLINE_LINES, diagram([node('g1', 0, 0), node('s1', 0, 100), node('g2', 0, 200)], [edge('r1', 'g1', 's1'), edge('r2', 's1', 'g2')]));
    const reference = rows[3]!;
    expect([reference.reference, reference.line], 'setup').toEqual([true, null]);
    expect(keyKept(rows, reference.key, 'g2')).toBe(true);
    expect(keyKept(rows, 'g2', 'r2 s1 g2')).toBe(true);
    expect(keyKept(rows, reference.key, 's1')).toBe(false);
    expect(keyKept(rows, 'gone', 'g2')).toBe(false);
    // Nothing selected: a row with no line keeps nothing, so the node
    // selected again elsewhere starts at its own row.
    expect(keyKept(rows, reference.key, null)).toBe(false);
    expect(keyKept(rows, 'g1', null)).toBe(false);
  });

  it('is reached by Alt+↑ and left by Alt+↓, with no other modifier', () => {
    const key = (key: string, more: Partial<KeyboardEvent> = {}) => lineMove({ key, shiftKey: false, ctrlKey: false, metaKey: false, altKey: true, ...more });
    expect(key('ArrowUp')).toBe('line');
    expect(key('ArrowDown')).toBe('node');
    expect(key('ArrowLeft')).toBeNull();
    expect(key('ArrowUp', { altKey: false })).toBeNull();
    expect(key('ArrowUp', { shiftKey: true })).toBeNull();
    expect(key('ArrowUp', { ctrlKey: true })).toBeNull();
  });
});

describe('two rows of one node under one parent (#1291)', () => {
  it('have keys of their own, by their lines, so ↓ reaches both', () => {
    const outline = [
      row('n', 1),
      row('x', 2, { reference: true, line: { relationship: 'k2', from: 'x', to: 'n' } }),
      row('x', 2, { reference: true, line: { relationship: 'k3', from: 'x', to: 'i2' } }),
      row('x', 1),
    ];
    const rows = canvasRows(outline, diagram([node('n', 0, 0), node('x', 200, 0)]));
    expect(rows.map((each) => each.key)).toEqual(['n', ' n k2 x', ' n k3 x', 'x']);
    // ↓ from the first reference row goes to the second, which stays active while X is selected.
    const second = moveRow(rows, 1, 'next');
    expect(second).toBe(2);
    expect(activeRow(rows, 'x', rows[second!]!.key)).toBe(2);
  });
});
