import { memo, useCallback, useEffect, useId, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from 'react';
import { flushSync } from 'react-dom';
import type {
  AcpMark, DiagramAt, DiagramEdge, DiagramNode, OutlineRow, TextStyle } from '../core/Core';
import type { ContextMenuSource } from '../design';
import { measuredFamilies, watchCanvasStyle, type CanvasStyle } from '../design';
import { hrefOf } from '../shared/addresses';
import { langOf } from '../shared/caseText';
import { bareIdentifier, drawnName, drawnText, saidBeside, saidBesideLanguage } from '../shared/nodeNames';
import { report } from '../testHook';
import { badgeLabel, comesWith, edgePan, HOLD_MS, readableAt, type DragEnd } from './drag';
import { wheelAction, wheelDevice, wheelSeen, type WheelSeen } from './wheel';
import { ariaKeys, commandOf } from './keys';
import {
  activeRow,
  canvasRows,
  isRowMove,
  keyKept,
  lineRow,
  moveRow,
  rowLine,
  rowShape,
  rowsInView,
  shapesOf,
  typeahead,
  typedCharacter,
  TYPEAHEAD_MS,
  type CanvasRow,
} from './rows';
import {
  boundsOf,
  copyToShow,
  drawnKey,
  draw,
  edgeKey,
  findEdge,
  fit,
  hitAcp,
  hitId,
  hitOneEdge,
  hitAway,
  hitModuleReference,
  hitPackage,
  hitProblemMark,
  hitTerm,
  TOUCH_REACH_PX,
  hitTest,
  overlaps,
  pan,
  reveal,
  type ProblemPlace,
  problemMarkSize,
  termBox,
  zoomAbout,
  type Badge,
  type MoveMarks,
  type Palette,
  type ProblemMarkSeverity,
  type ProposedMarks,
  type RequestedMarks,
  type FoundMarks,
  type TermHit,
  type Viewport,
  hitLink,
  openLinks,
  type LinkHit,
  type OpenLink,
  visibleArea,
} from './draw';

/** A use of a term the pointer is on (L5), with its stretch of the line in client px. */
export interface TermPointed {
  node: string;
  term: string;
  occurrence: number;
  box: { x: number; y: number; width: number; height: number };
}

/** A web address drawn in a node's text under the pointer (#1038): the drawn node (`drawnKey`), the address that opens, and where it is on the page. */
export interface LinkPointed {
  node: string;
  occurrence: number;
  href: string;
  box: { x: number; y: number; width: number; height: number };
}

/** A node's problem mark under the pointer (PL5): the node, and where the mark is on the page. */
export interface ProblemPointed {
  node: string;
  box: { x: number; y: number; width: number; height: number };
}

/**
 * The diagram's colours, as app.css gives them to the canvas for the theme it
 * is in (`--af-diagram-*`). `style` is read again when the theme changes, and
 * the palette with it.
 */
export function palette(element: Element, style: CanvasStyle): Palette {
  const declared = getComputedStyle(element);
  // Forced colours: the system's, as DATUM's canvas rule says.
  const color = (name: string, system: string) =>
    style.forced ? system : declared.getPropertyValue(`--af-diagram-${name}`).trim() || system;
  return {
    ground: color('ground', 'Canvas'),
    grid: color('grid', 'CanvasText'),
    fill: color('fill', 'Canvas'),
    line: color('line', 'CanvasText'),
    text: color('text', 'CanvasText'),
    secondary: color('secondary', 'CanvasText'),
    module: color('module', 'Canvas'),
    hover: color('hover', 'Canvas'),
    selectedFill: color('selected-fill', 'Canvas'),
    selectedLine: color('selected-line', 'Highlight'),
    forced: style.forced,
    error: color('error', 'Mark'),
    onError: color('on-error', 'MarkText'),
    warning: color('warning', 'Mark'),
    onWarning: color('on-warning', 'MarkText'),
    proposed: color('proposed', 'Highlight'),
    requested: color('requested', 'Highlight'),
    found: color('found', 'Highlight'),
    focus: color('focus', 'CanvasText'),
  };
}

/** The diagram's text sizes, as DATUM's type tokens resolve here. */
function textStyle(style: CanvasStyle): TextStyle {
  return {
    textSize: style.px('type.control.size'),
    textLineHeight: style.px('type.control.line-height'),
    identifierSize: style.px('type.metadata.size'),
    identifierLineHeight: style.px('type.metadata.line-height'),
  };
}

/** A press that moves less than this, in CSS px, is a click. */
const DRAG_SLOP = 4;
/** How long after the menu key a contextmenu event is taken as the key's own, in milliseconds. */
const MENU_KEY_EVENT_MS = 1000;
/** One press of + or −. */
export const ZOOM_STEP = 1.25;
/**
 * How long after the last key that moved the selection, once no such key is
 * down, the selection counts as rested (#1293): what is read for it, as
 * Element Properties, is read then. Quick presses one after another make
 * one read. Without a key's release, as when the focus left while it was
 * down, `HELD_MS` after its last repeat.
 */
export const REST_MS = 100;
export const HELD_MS = 600;
const EMPTY_OUTLINE: readonly OutlineRow[] = [];

/**
 * `value`, except while `hold` is on: then the value it had when `hold` came
 * on. What is read for the selection follows it once a key that moves the
 * selection has rested (#1293).
 */
export function useKept<T>(value: T, hold: boolean): T {
  const kept = useRef(value);
  if (!hold) kept.current = value;
  return kept.current;
}

/**
 * The last kind of input anywhere in the page: a focus that comes to the
 * canvas after a key shows the ring, after a press none. `:focus-visible`
 * does not tell it the same in every browser for a focus moved by script:
 * Firefox leaves it off after a menu item chosen by Enter, and Chromium
 * keeps it on after a press that follows a key.
 */
let lastInput: 'key' | 'pointer' = 'pointer';
if (typeof window !== 'undefined') {
  window.addEventListener('keydown', () => (lastInput = 'key'), true);
  window.addEventListener('pointerdown', () => (lastInput = 'pointer'), true);
}

/** The text a row shows, which the typeahead matches, with its identifier. */
const rowText = (row: OutlineRow) => (row.kind === 'choice' ? (row.statement ?? '') : saidBeside(bareIdentifier(row), row.name, row.statement));

/** The canvas's keys, for `aria-keyshortcuts`. */
const KEYS = ariaKeys();

/**
 * One row's item (#1293): a treeitem over its node, or the copy under the
 * row's parent, in diagram coordinates, drawing nothing. A screen reader
 * reads it; a magnifier follows it. A `text` its name begins with that is in
 * another language than the interface's is read in its own `language` (#1690,
 * WCAG 3.1.2), which a name in an attribute cannot say of a part.
 */
const Item = memo(function Item({
  id,
  row,
  shape,
  name,
  text,
  language,
  active,
  line = false,
}: {
  id: string;
  row: CanvasRow;
  shape: DiagramNode['bounds'];
  name: string;
  text?: string;
  language?: string;
  active: boolean;
  /** The item stands for the row's line, not its node (#1291). */
  line?: boolean;
}) {
  const apart = Boolean(text) && language !== undefined && language !== document.documentElement.lang && name.startsWith(text!);
  return (
    <div
      id={id}
      role="treeitem"
      className="af-canvas-item"
      aria-label={apart ? undefined : name}
      aria-level={row.level}
      aria-posinset={row.position}
      aria-setsize={row.siblings}
      aria-selected={active}
      aria-expanded={row.branch && !line ? true : undefined}
      data-key={row.key}
      data-line={line ? '' : undefined}
      style={{ left: shape.x, top: shape.y, width: shape.width, height: shape.height }}
    >
      {apart && (
        <span className="af-visually-hidden">
          <span lang={language}>{text}</span>
          {name.slice(text!.length)}
        </span>
      )}
    </div>
  );
});

type Gesture = {
  start: { x: number; y: number };
  view: Viewport;
  panning: boolean;
  pinch?: { distance: number; middle: { x: number; y: number } };
  /** The view the pinch has made so far, from which what follows it goes on. */
  pinched?: Viewport;
  /** The node the press began on, when a drag of it would move it. */
  node?: string;
  /** The drag would move it: at once with a mouse or a pen, once held with a touch. */
  armed?: boolean;
  /** The node is being dragged. */
  dragging?: boolean;
  /** The timer of a touch being held. */
  hold?: number;
  /** The drag was given up, or refused: the rest of the press does nothing. */
  over?: boolean;
};

/**
 * The diagram on a canvas that fills the workspace's centre surface, `size`
 * CSS px. The viewport and the selection are the application's: the canvas
 * asks to change them. `onTextStyle` hears the text sizes DATUM's tokens
 * resolve to, for the layout. `onContextMenu` asks for the add menu of a
 * node, or of the empty canvas (`null`), at a point in client coordinates:
 * from a right-click, or from the context-menu key or Shift+F10 on the
 * selected node, with the line of the node's row there, which its Select
 * Line selects (#1291), null for a root. `onRemove` asks to remove the
 * selected node, the ACP whose description is selected, or the selected
 * support or context line, by its `edgeKey`: Delete, or Backspace, which is
 * the key macOS calls delete. A right-click on an ACP opens its line's menu.
 *
 * While a move is being chosen (`move`), the canvas draws where the node may
 * go; a click on a node says so (`onMoveTo`) in place of selecting it, and
 * Escape gives the move up (`onMoveCancel`).
 *
 * A drag that begins on a node moves it (`onDragStart`, which answers
 * whether the node can be moved, then `onDragEnd` with where it was
 * dropped); a drag that begins anywhere else pans. A touch moves a node only
 * once it has been held, since a touch on a node is also how the view is
 * panned. Zoomed out too far to read a node, a drag on it pans.
 */
export function DiagramCanvas({
  diagram,
  label,
  describedBy,
  covered = false,
  size,
  viewport,
  onViewport,
  selected,
  chosenRow = null,
  onSelect,
  onTextStyle,
  onContextMenu,
  onLineMenu,
  onRemove,
  move = null,
  onMoveTo,
  onMoveToLine,
  onOpenPackage,
  onOpenSymbol,
  onOpenAway,
  onAcp,
  onMoveCancel,
  onDragStart,
  onDragEnd,
  onTermHover,
  onTermClick,
  onLinkHover,
  onLinkOpen,
  problems = null,
  proposed = null,
  requested = null,
  chosen = null,
  found = null,
  onProblemHover,
  onProblemClick,
  outline = EMPTY_OUTLINE,
  nameOf,
  nameOfNode,
  nameOfLine,
  onDetails,
  onKeysMoving,
}: {
  diagram: DiagramAt | null;
  label: string;
  /** The id of what describes it: the name of the pattern shown, say, which its name leaves out (#1190). */
  describedBy?: string;
  /** Something covers it, such as the contract table: it takes no focus, and a screen reader does not meet it. */
  covered?: boolean;
  size: { width: number; height: number };
  viewport: Viewport | null;
  onViewport: (next: Viewport) => void;
  /** The selected node's SACM id, or the selected edge's key (`edgeKey`). */
  selected: string | null;
  /**
   * The row last chosen elsewhere (the Navigator), by its key: a new object
   * for each choice, so that one of the node already selected, as its own
   * row after a copy of it, still becomes the active row.
   */
  chosenRow?: { key: string } | null;
  onSelect: (id: string | null) => void;
  onTextStyle: (style: TextStyle) => void;
  onContextMenu: (id: string | null, at: { x: number; y: number }, source: ContextMenuSource, line: string | null) => void;
  /** The menu of a line: it is selected, and the menu asked for at `at`. */
  onLineMenu?: (edge: DiagramEdge, at: { x: number; y: number }, source: ContextMenuSource) => void;
  onRemove: (id: string, under: string | null) => void;
  move?: MoveMarks | null;
  /** A node was clicked while a move is chosen: one it may go under, or not. */
  onMoveTo?: (id: string) => void;
  /** An assurance claim point was clicked: its argument is to be shown. */
  onAcp?: (acp: AcpMark) => void;
  /** The name of another package was clicked, on a node of it: that package is to be shown. */
  onOpenPackage?: (id: string) => void;
  /** A symbol of the architecture view was clicked, anywhere on it: what it opens is to be shown (CA13). */
  onOpenSymbol?: (node: DiagramNode) => void;
  /**
   * The module of an away element was clicked: the package that holds the
   * element it repeats is to be shown, with that element selected.
   */
  onOpenAway?: (cites: string, pkg: string) => void;
  /** A line was clicked while a challenge's move is chosen. */
  onMoveToLine?: (edge: DiagramEdge) => void;
  onMoveCancel?: () => void;
  /** A drag of a node began: answers whether the node can be moved, having asked where. */
  onDragStart?: (id: string) => Promise<boolean>;
  onDragEnd?: (end: DragEnd) => void;
  /** The pointer came onto a use of a term, or left the one it was on. */
  onTermHover?: (pointed: TermPointed | null) => void;
  /** A click on a use of a term, which takes the click from the node's selection. */
  onTermClick?: (pointed: TermPointed) => void;
  /** The pointer came onto a web address drawn in a node's text, or left it (#1038, CS6). */
  onLinkHover?: (pointed: LinkPointed | null) => void;
  /**
   * A plain click with a mouse on a web address drawn in a node's text: it
   * is opened, inside the click. Ctrl or ⌘ click selects, and a tap or a
   * pen selects too, since nothing showed the address first (CS6).
   */
  onLinkOpen?: (href: string) => void;
  /** The nodes with an error or a warning, each with its worst: marked (PL4). */
  problems?: ReadonlyMap<string, ProblemMarkSeverity> | null;
  /** What the proposal open adds and changes: marked (PP4). */
  proposed?: ProposedMarks | null;
  /** The nodes of the user's review request, and those checked: marked (DL16). */
  requested?: RequestedMarks | null;
  /** The nodes the Case Explorer's selected row names, drawn in full and the rest faint (#1309): an interface's public elements. */
  chosen?: ReadonlySet<string> | null;
  /** What Find found (FN14). */
  found?: FoundMarks | null;
  /** The pointer came onto a node's problem mark, or left the one it was on. */
  onProblemHover?: (pointed: ProblemPointed | null) => void;
  /** A click on a node's problem mark (PL5). */
  onProblemClick?: (node: string) => void;
  /**
   * The argument's rows, as the Navigator lists them: the canvas's items
   * for the keyboard and a screen reader, in their order (#1293).
   */
  outline?: readonly OutlineRow[];
  /** What a screen reader is told of a row: the Navigator's words (`rowName`). */
  nameOf?: (row: OutlineRow) => string;
  /** What a screen reader is told of a node the outline does not list, as the architecture view's symbols: `drawnName`. */
  nameOfNode?: (node: DiagramNode) => string;
  /** What a screen reader is told of a line the canvas has active (#1291): `lineName`'s words; `row` is the row it places. */
  nameOfLine?: (edge: DiagramEdge, row: OutlineRow | null) => string;
  /** Enter: the active node's details are to take the focus. */
  onDetails?: () => void;
  /**
   * A key that moves the selection is down, or has rested (#1293): the
   * selection follows each press, and what is read for it waits for rest.
   */
  onKeysMoving?: (moving: boolean) => void;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const host = useRef<HTMLDivElement>(null);
  const itemId = useId();
  // The canvas's items: the outline's rows the diagram draws (#1293).
  const rows = useMemo(() => canvasRows(outline, diagram?.diagram ?? null), [outline, diagram]);
  const shapes = useMemo(() => (diagram ? shapesOf(diagram.diagram) : new Map<string, DiagramNode[]>()), [diagram]);
  // Which of the selected node's rows is active, where it has two (SP8):
  // the row's key, while that node stays selected.
  const [activeKey, setActiveKey] = useState<string | null>(null);
  // A selection made elsewhere (the Navigator, Problems) ends the row the
  // canvas chose: a later selection of that node starts at its own row, not
  // at a copy chosen before. The canvas sets its key with its selection, so
  // its own choice is kept, as is the row whose line is now selected (#1291).
  const [keyFor, setKeyFor] = useState(selected);
  if (keyFor !== selected) {
    setKeyFor(selected);
    if (activeKey !== null && !keyKept(rows, activeKey, selected)) setActiveKey(null);
  }
  // A row chosen in the Navigator is the active row, even when its node is
  // the one selected already: its own row after a copy, or a copy after it.
  const [chosenFor, setChosenFor] = useState(chosenRow);
  if (chosenFor !== chosenRow) {
    setChosenFor(chosenRow);
    if (chosenRow) setActiveKey(rows.some((row) => row.key === chosenRow.key) ? chosenRow.key : null);
  }
  // A node's row, or, with a line selected, the row it places (#1291).
  const nodeActive = activeRow(rows, selected, activeKey);
  const lineActive = nodeActive === null ? lineRow(rows, selected) : null;
  const active = nodeActive ?? lineActive;
  const activeLine = lineActive !== null && diagram && selected ? findEdge(diagram.diagram, selected) : null;
  // The focus ring shows while the host has the focus and the last input
  // was a key; a click alone does not show it.
  const [keyboard, setKeyboard] = useState(false);
  // The active node's shape; none while a line is active.
  const activeShape = nodeActive !== null && diagram ? rowShape(shapes, rows[nodeActive]!) : undefined;
  const focus = !keyboard ? null : activeLine ? edgeKey(activeLine) : activeShape ? drawnKey(activeShape) : null;
  // Where the ring shows: around the active node or line while it is in
  // view, else at the canvas's edge, so the focus is never unseen (WCAG
  // 2.4.7); none after a click.
  const focusBounds = activeLine ? activeLine.bounds : activeShape?.bounds;
  const ringed = focus !== null && focusBounds && viewport ? overlaps(focusBounds, visibleArea(viewport, size.width, size.height)) : false;
  const ring = !keyboard ? undefined : ringed ? 'item' : 'edge';
  const [style, setStyle] = useState<CanvasStyle | null>(null);
  // Read once for each style: a new one comes with each change of theme.
  // The canvas is there by the time a style is: the style is read from it.
  const colours = useMemo(() => (canvas.current && style ? palette(canvas.current, style) : null), [style]);
  const [hovered, setHovered] = useState<string | null>(null);
  // An ACP under the pointer, which a click opens (#2022).
  const [acpHover, setAcpHover] = useState(false);
  const [termHover, setTermHover] = useState<TermHit | null>(null);
  const [linkHover, setLinkHover] = useState<LinkHit | null>(null);
  // The addresses drawn that open, read once a diagram (#1038).
  const openAddresses = useMemo(() => (diagram ? openLinks(diagram.diagram, hrefOf) : new Map<string, readonly OpenLink[]>()), [diagram]);
  const [panning, setPanning] = useState(false);
  // The node being dragged, and where the pointer is (CSS px of the canvas).
  const [drag, setDrag] = useState<{ id: string; pointer: { x: number; y: number } } | null>(null);
  // What follows the pointer: the node's identifier, and how many come with
  // it. Worked out once a drag, not at each move of the pointer.
  const dragId = drag?.id ?? null;
  const dragLabel = useMemo(() => {
    const node = dragId && diagram ? diagram.diagram.nodes.find((candidate) => candidate.id === dragId) : undefined;
    return node && diagram ? badgeLabel(node, comesWith(diagram.diagram, node.id)) : null;
  }, [diagram, dragId]);
  const [armed, setArmed] = useState(false);
  const dragPointer = useRef<{ x: number; y: number } | null>(null);

  useEffect(() => {
    const element = canvas.current;
    if (!element) return;
    const watch = watchCanvasStyle(element, (next) => {
      setStyle(next);
      onTextStyle(textStyle(next));
    });
    setStyle(watch.style);
    onTextStyle(textStyle(watch.style));
    return () => watch.dispose();
  }, [onTextStyle]);

  // What is gone, after a new file, is no longer under the pointer.
  const shownHover = diagram && hovered && boundsOf(diagram.diagram, hovered) ? hovered : null;

  useEffect(() => {
    const element = canvas.current;
    const context = element?.getContext('2d');
    if (!element || !context || !style || !colours || size.width === 0 || size.height === 0) return;
    const dpr = style.dpr;
    element.width = Math.round(size.width * dpr);
    element.height = Math.round(size.height * dpr);
    if (!diagram || !viewport) {
      context.setTransform(1, 0, 0, 1, 0, 0);
      context.fillStyle = colours.ground;
      context.fillRect(0, 0, element.width, element.height);
      report({ revision: null, drawn: { nodes: 0, edges: 0 }, diagram: null, viewport: null, selected, hovered: null });
      return;
    }
    const badge: Badge | null = drag && dragLabel ? { pointer: drag.pointer, label: dragLabel } : null;
    const drawn = draw(context, diagram.diagram, viewport, colours, measuredFamilies, { ...size, dpr }, {
      selected,
      hovered: shownHover,
      move,
      badge,
      terms: { hovered: termHover ? { node: termHover.node, occurrence: termHover.mark.occurrence } : null },
      links: { open: openAddresses, hovered: linkHover ? { node: linkHover.node, occurrence: linkHover.link.mark.occurrence } : null },
      problems,
      proposed,
      requested,
      chosen,
      found,
      focus,
    });
    report({
      revision: diagram.revision,
      drawn,
      diagram,
      viewport,
      selected,
      hovered: shownHover,
      dragging: drag?.id ?? null,
      proposed: proposed ? { added: [...proposed.added], changed: [...proposed.changed], theirs: [...(proposed.theirs ?? [])] } : null,
      // As drawn: none while a proposal's marks are.
      requested: requested && !proposed ? { nodes: [...requested.nodes], checked: [...requested.checked], being: [...(requested.being ?? [])] } : null,
      chosen: chosen ? [...chosen] : [],
      found: found && !move ? { whole: [...found.whole], part: [...found.part] } : null,
      active: active !== null ? rows[active]!.key : null,
      focus,
    });
  }, [diagram, size, style, colours, viewport, selected, shownHover, move, drag, dragLabel, termHover, linkHover, openAddresses, problems, proposed, requested, chosen, found, active, rows, focus]);

  // The problem mark under the pointer, told once each time it changes; the
  // view or the diagram changing takes the pointer off it, as for a term.
  // Its node's id, and the copy's key (#996): each copy of a shared leaf has
  // its mark, and the tip is at the one pointed at.
  const problemHovered = useRef<string | null>(null);
  const problemHoveredCopy = useRef<string | null>(null);
  const pointProblem = (shape: ProblemPlace | null) => {
    const key = shape?.key ?? null;
    if (problemHoveredCopy.current === key) return;
    problemHoveredCopy.current = key;
    problemHovered.current = shape?.id ?? null;
    if (!shape || !diagram || !viewport) {
      onProblemHover?.(null);
      return;
    }
    const rect = canvas.current?.getBoundingClientRect();
    const mark = problemMarkSize(viewport.scale);
    const half = mark / 2;
    onProblemHover?.({ node: shape.id, box: { x: shape.at.x - half + (rect?.left ?? 0), y: shape.at.y - half + (rect?.top ?? 0), width: mark, height: mark } });
  };
  useEffect(() => {
    if (problemHovered.current === null) return;
    problemHovered.current = null;
    problemHoveredCopy.current = null;
    onProblemHover?.(null);
  }, [viewport, diagram]); // eslint-disable-line react-hooks/exhaustive-deps
  // A filter turned off takes a mark away from under the pointer: its tip goes too.
  useEffect(() => {
    const pointed = problemHovered.current;
    if (pointed === null || problems?.has(pointed)) return;
    problemHovered.current = null;
    problemHoveredCopy.current = null;
    onProblemHover?.(null);
  }, [problems]); // eslint-disable-line react-hooks/exhaustive-deps

  // The use of a term under the pointer, told once each time it changes. The
  // view or the diagram changing under it takes the pointer off it, and
  // what is under the pointer is then not known: the next move tells it,
  // even when it is nothing.
  const termHovered = useRef<TermHit | null | undefined>(null);
  const pointTerm = (hit: TermHit | null) => {
    const before = termHovered.current;
    const same = before && hit && before.node === hit.node && before.mark.occurrence === hit.mark.occurrence;
    if (before !== undefined && (same || (!before && !hit))) return;
    termHovered.current = hit;
    setTermHover(hit);
    onTermHover?.(hit ? pointedOf(hit) : null);
  };
  useEffect(() => {
    const had = termHovered.current;
    termHovered.current = undefined;
    if (!had) return;
    setTermHover(null);
    onTermHover?.(null);
  }, [viewport, diagram]); // eslint-disable-line react-hooks/exhaustive-deps
  // The web address under the pointer, told as a term's use is.
  const linkHovered = useRef<LinkHit | null | undefined>(null);
  const pointLink = (hit: LinkHit | null) => {
    const before = linkHovered.current;
    const same = before && hit && before.node === hit.node && before.link.mark.occurrence === hit.link.mark.occurrence;
    if (before !== undefined && (same || (!before && !hit))) return;
    linkHovered.current = hit;
    setLinkHover(hit);
    if (!onLinkHover) return;
    if (!hit || !viewport) return onLinkHover(null);
    const rect = canvas.current?.getBoundingClientRect();
    // The box of every line the address is drawn on, so the tooltip covers none of it.
    const lines = (openAddresses.get(hit.node) ?? []).filter(({ mark }) => mark.occurrence === hit.link.mark.occurrence);
    const boxes = (lines.length > 0 ? lines : [hit.link]).map(({ mark }) => termBox(mark, viewport));
    const left = Math.min(...boxes.map((each) => each.x));
    const top = Math.min(...boxes.map((each) => each.y));
    const box = {
      x: left,
      y: top,
      width: Math.max(...boxes.map((each) => each.x + each.width)) - left,
      height: Math.max(...boxes.map((each) => each.y + each.height)) - top,
    };
    onLinkHover({ node: hit.node, occurrence: hit.link.mark.occurrence, href: hit.link.href, box: { ...box, x: box.x + (rect?.left ?? 0), y: box.y + (rect?.top ?? 0) } });
  };
  useEffect(() => {
    const had = linkHovered.current;
    linkHovered.current = undefined;
    setAcpHover(false);
    if (!had) return;
    setLinkHover(null);
    onLinkHover?.(null);
  }, [viewport, diagram]); // eslint-disable-line react-hooks/exhaustive-deps
  const pointedOf = (hit: TermHit): TermPointed => {
    const rect = canvas.current?.getBoundingClientRect();
    const box = viewport ? termBox(hit.mark, viewport) : { x: 0, y: 0, width: 0, height: 0 };
    return { node: hit.node, term: hit.mark.term, occurrence: hit.mark.occurrence, box: { ...box, x: box.x + (rect?.left ?? 0), y: box.y + (rect?.top ?? 0) } };
  };

  // While a node is dragged, the view pans when the pointer nears an edge,
  // and the place under the pointer follows the view.
  const isDragging = drag !== null;
  useEffect(() => {
    if (!isDragging) return;
    let frame = 0;
    const tick = () => {
      const { diagram: shown, viewport: view, size: area, onViewport: change } = latest.current;
      const point = dragPointer.current;
      if (shown && view && point) {
        const { dx, dy } = edgePan(point, area);
        if (dx !== 0 || dy !== 0) {
          const next = pan(view, dx, dy);
          change(next);
          setHovered(hitTest(shown.diagram, next, point.x, point.y)?.id ?? null);
        }
      }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [isDragging]);

  // The latest values, for the handlers below, which outlive a render.
  const latest = useRef({ diagram, viewport, size, onViewport });
  latest.current = { diagram, viewport, size, onViewport };

  // A mouse's wheel zooms about the pointer, a touchpad's scroll pans on
  // both axes, and Ctrl or ⌘ with the wheel, and a touchpad's pinch (which
  // the browser sends as Ctrl and the wheel), zoom about the pointer (#1303;
  // `wheel.ts` says how the device is judged). Not passive, so the page
  // neither scrolls nor zooms.
  const lastWheel = useRef<WheelSeen | null>(null);
  const pointers = useRef(new Map<number, { x: number; y: number }>());
  const gesture = useRef<Gesture | null>(null);
  useEffect(() => {
    const element = canvas.current;
    if (!element) return;
    const onWheel = (event: WheelEvent) => {
      const { viewport: view, onViewport: change } = latest.current;
      if (!view) return;
      event.preventDefault();
      const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? element.clientHeight : 1;
      const rect = element.getBoundingClientRect();
      const device = wheelDevice(event, lastWheel.current, event.timeStamp);
      lastWheel.current = wheelSeen(event, device, event.timeStamp, lastWheel.current);
      const action = wheelAction(event, device, unit);
      const next =
        action.kind === 'zoom'
          ? zoomAbout(view, action.factor, event.clientX - rect.left, event.clientY - rect.top)
          : pan(view, action.dx, action.dy);
      change(next);
      // A press under way goes on from the view the wheel made, so its next
      // move does not undo it.
      const held = gesture.current;
      const point = [...pointers.current.values()][0];
      if (held && !held.pinch && point) {
        held.view = next;
        held.start = point;
      }
    };
    element.addEventListener('wheel', onWheel, { passive: false });
    return () => element.removeEventListener('wheel', onWheel);
  }, []);

  // When the menu key (or Shift+F10) last asked for a menu: Windows sends
  // the key's own contextmenu event after it, on its release. The core
  // answers in its worker (P5), so that event can come before the key's menu
  // has opened and taken focus; it must not ask for a pointer's menu in its
  // place. Only the first such event within a second is the key's: a press
  // of a pointer, or a later one (a screen reader's), asks as it should.
  const menuKeyed = useRef<number | null>(null);
  // Of a shared leaf's copies (#996), the parent of the one last clicked:
  // the menu key opens the menu there.
  const pointedCopy = useRef<string | null>(null);
  const local = (event: PointerEvent<HTMLCanvasElement> | MouseEvent<HTMLCanvasElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  };
  const twoPointers = () => {
    const [a, b] = [...pointers.current.values()];
    return { distance: Math.hypot(a.x - b.x, a.y - b.y), middle: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 } };
  };

  const onPointerDown = (event: PointerEvent<HTMLCanvasElement>) => {
    menuKeyed.current = null;
    setKeyboard(false);
    if (!viewport || (event.button !== 0 && event.button !== 1)) return;
    // The middle button would start the browser's autoscroll.
    if (event.button === 1) event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    const point = local(event);
    pointers.current.set(event.pointerId, point);
    pointTerm(null);
    pointProblem(null);
    if (pointers.current.size >= 2) {
      // A second finger makes a pinch of the press: a drag under way is
      // given up, as a cancelled pointer gives it up.
      const before = gesture.current;
      endPress(before);
      if (before?.dragging) onDragEnd?.({ on: 'cancel' });
      gesture.current = { start: point, view: before?.pinched ?? viewport, panning: true, pinch: twoPointers() };
    } else {
      gesture.current = { start: point, view: viewport, panning: event.button === 1 };
      // A press on a node may move it. Not while a move is being chosen
      // from the menu, and not on a node too small to read.
      const wanted = event.button === 0 && !move && onDragStart !== undefined;
      const node = wanted && diagram ? hitTest(diagram.diagram, viewport, point.x, point.y) : null;
      if (node && readableAt(node, viewport.scale)) {
        const current = gesture.current;
        current.node = node.id;
        // A touch on a node pans, as a touch anywhere does, unless it is held first.
        const held = event.pointerType === 'touch';
        current.armed = !held;
        if (held) {
          current.hold = window.setTimeout(() => {
            if (gesture.current === current && !current.panning) {
              current.armed = true;
              setArmed(true);
            }
          }, HOLD_MS);
        }
      }
    }
    setPanning(gesture.current.panning);
  };

  /** Ends a press that might have moved a node. */
  const endPress = (current: Gesture | null) => {
    if (current?.hold !== undefined) window.clearTimeout(current.hold);
    setArmed(false);
    setDrag(null);
    dragPointer.current = null;
  };

  const onPointerMove = (event: PointerEvent<HTMLCanvasElement>) => {
    const point = local(event);
    const current = gesture.current;
    if (!current) {
      if (diagram && viewport) {
        // While a challenge's move is chosen, the line marked is the one a
        // click would take: none on a trunk several relationships share.
        const node = move?.lines ? hitTest(diagram.diagram, viewport, point.x, point.y) : null;
        const line = move?.lines && !node ? hitOneEdge(diagram.diagram, viewport, point.x, point.y).edge : null;
        // A problem mark is over its node, and over a use of a term there.
        const mark = move ? null : hitProblemMark(diagram.diagram, viewport, point.x, point.y, problems);
        pointProblem(mark);
        const id = mark ? mark.id : move?.lines ? (node?.id ?? (line ? edgeKey(line) : null)) : hitId(diagram.diagram, viewport, point.x, point.y);
        // An address is a link, and a term inside it is not marked (CS6).
        const link = onLinkOpen && !move && !mark ? hitLink(diagram.diagram, viewport, openAddresses, point.x, point.y) : null;
        const term = onTermHover && !move && !mark && !link ? hitTerm(diagram.diagram, viewport, point.x, point.y) : null;
        if (id !== hovered) {
          // Drawn in the frame the pointer moved in (#701), all of it at
          // once: React leaves what a pointer's move sets to a task after it.
          flushSync(() => {
            setHovered(id);
            setLinkHover(link);
            setTermHover(term);
          });
        }
        pointLink(link);
        pointTerm(term);
        setAcpHover(!!onAcp && !move && !mark && !hitTest(diagram.diagram, viewport, point.x, point.y) && hitAcp(diagram.diagram, viewport, point.x, point.y) !== null);
      }
      return;
    }
    pointers.current.set(event.pointerId, point);
    if (current.over) return;
    if (current.pinch && pointers.current.size >= 2) {
      const now = twoPointers();
      const zoomed = zoomAbout(current.view, now.distance / current.pinch.distance, current.pinch.middle.x, current.pinch.middle.y);
      current.pinched = pan(zoomed, now.middle.x - current.pinch.middle.x, now.middle.y - current.pinch.middle.y);
      onViewport(current.pinched);
      return;
    }
    if (current.dragging) {
      // The badge follows the pointer, and the place under it is marked.
      dragPointer.current = point;
      setDrag((held) => (held ? { ...held, pointer: point } : held));
      if (diagram && viewport) {
        const node = hitTest(diagram.diagram, viewport, point.x, point.y);
        // A line, for a challenge that may be dropped on one.
        // Only one line: on a trunk several share, none is marked.
        const line = !node && move?.lines ? hitOneEdge(diagram.diagram, viewport, point.x, point.y).edge : null;
        setHovered(node?.id ?? (line ? edgeKey(line) : null));
      }
      return;
    }
    if (!current.panning && Math.hypot(point.x - current.start.x, point.y - current.start.y) > DRAG_SLOP) {
      const node = current.node && current.armed ? diagram?.diagram.nodes.find((candidate) => candidate.id === current.node) : undefined;
      if (node) {
        current.dragging = true;
        dragPointer.current = point;
        setDrag({ id: node.id, pointer: point });
        // A node that cannot be moved: the drag is over at once, and the
        // status says why. The rest of the press pans, as a press on the
        // canvas does, so a view a node fills can still be moved.
        void onDragStart?.(node.id).then((movable) => {
          if (movable || gesture.current !== current || !current.dragging) return;
          current.dragging = false;
          current.panning = true;
          current.view = latest.current.viewport ?? current.view;
          current.start = dragPointer.current ?? current.start;
          endPress(current);
          setPanning(true);
          setHovered(null);
        });
        return;
      }
      if (current.hold !== undefined) window.clearTimeout(current.hold);
      current.panning = true;
      setPanning(true);
      setHovered(null);
    }
    if (current.panning) onViewport(pan(current.view, point.x - current.start.x, point.y - current.start.y));
  };

  /**
   * A finger lifted from a pinch: the fingers still down go on from the view
   * the pinch made, one panning and two pinching, rather than from the view
   * before it, which would undo the zoom at their next move.
   */
  const afterPinch = (current: Gesture | null) => {
    if (!current?.pinch || pointers.current.size === 0) return;
    const view = current.pinched ?? current.view;
    gesture.current =
      pointers.current.size >= 2
        ? { start: current.start, view, panning: true, pinch: twoPointers() }
        : { start: [...pointers.current.values()][0], view, panning: true };
  };

  const onPointerUp = (event: PointerEvent<HTMLCanvasElement>) => {
    // WebKit starts Tab and Shift+Tab from the node pressed, the <canvas>,
    // before which the next focus back is its own host: Shift+Tab went
    // nowhere. Focused again, the host is where they start.
    const element = host.current;
    if (element && document.activeElement === element) {
      element.blur();
      element.focus({ preventScroll: true });
    }
    const current = gesture.current;
    pointers.current.delete(event.pointerId);
    afterPinch(current);
    if (pointers.current.size > 0) return;
    gesture.current = null;
    setPanning(false);
    endPress(current);
    if (current?.dragging) {
      // Dropped on a node, on itself (given up), or on nothing.
      const point = local(event);
      const node = diagram && viewport ? hitTest(diagram.diagram, viewport, point.x, point.y) : null;
      // A line, for a challenge, or before the core has said what is moved:
      // the places it answers decide then.
      const line = !node && (move === null || move.lines) && diagram && viewport ? hitOneEdge(diagram.diagram, viewport, point.x, point.y).edge : null;
      onDragEnd?.(
        node ? (node.id === current.node ? { on: 'cancel' } : { on: 'node', id: node.id }) : line ? { on: 'line', edge: line } : { on: 'canvas' },
      );
      return;
    }
    if (!current || current.over || current.panning || current.pinch || event.button !== 0 || !diagram || !viewport) return;
    // A press that did not move is a click: it selects the node under it, or
    // the line under it, or clears the selection on empty canvas.
    const point = local(event);
    if (move) {
      // A move is being chosen: a click on a node is where it goes, and a
      // click on a line or on the empty canvas changes nothing.
      const node = hitTest(diagram.diagram, viewport, point.x, point.y);
      if (node && node.id !== move.source) onMoveTo?.(node.id);
      const line = !node && move.lines ? hitOneEdge(diagram.diagram, viewport, point.x, point.y).edge : null;
      if (line) onMoveToLine?.(line);
      return;
    }
    // A problem mark: its problem is chosen in the Problems panel (PL5).
    const mark = hitProblemMark(diagram.diagram, viewport, point.x, point.y, problems);
    if (mark && onProblemClick) {
      pointProblem(null);
      onProblemClick(mark.id);
      return;
    }
    // An ACP: its argument is shown.
    const acp = hitTest(diagram.diagram, viewport, point.x, point.y) ? null : hitAcp(diagram.diagram, viewport, point.x, point.y);
    if (acp && onAcp) {
      onAcp(acp);
      return;
    }
    // A use of a term opens it (L5), on a module's symbol too (#1586); with
    // Ctrl or ⌘ the click is the node's.
    const term = onTermClick && !event.ctrlKey && !event.metaKey ? hitTerm(diagram.diagram, viewport, point.x, point.y) : null;
    // A symbol of the architecture view opens its module (CA13).
    const symbol = onOpenSymbol && !term ? hitTest(diagram.diagram, viewport, point.x, point.y) : null;
    if (symbol && onOpenSymbol && (symbol.kind === 'module' || symbol.kind === 'contract')) {
      onOpenSymbol(symbol);
      return;
    }
    // An away element's module opens it, at the element it repeats.
    const away = onOpenAway ? hitAway(diagram.diagram, viewport, point.x, point.y) : null;
    if (away && onOpenAway) {
      onOpenAway(away.cites, away.package);
      return;
    }
    // A module reference's tab or module identifier opens its module (R27).
    const module = onOpenPackage ? hitModuleReference(diagram.diagram, viewport, point.x, point.y) : null;
    if (module && onOpenPackage) {
      onOpenPackage(module);
      return;
    }
    // A node of another package: its name opens that package.
    const elsewhere = hitPackage(diagram.diagram, viewport, point.x, point.y);
    if (elsewhere && onOpenPackage) {
      onOpenPackage(elsewhere);
      return;
    }
    // A web address drawn in the text opens (#1038, CS6): a plain click with
    // a mouse, never a tap or a pen, which select; with Ctrl or ⌘ the click
    // is the node's.
    const address =
      onLinkOpen && !event.ctrlKey && !event.metaKey && event.pointerType === 'mouse' ? hitLink(diagram.diagram, viewport, openAddresses, point.x, point.y) : null;
    if (address && onLinkOpen) {
      onLinkOpen(address.link.href);
      return;
    }
    // A finger beside a term is the term's (#1587), once nothing else under it opens.
    const beside = term ?? (onTermClick && event.pointerType === 'touch' ? hitTerm(diagram.diagram, viewport, point.x, point.y, TOUCH_REACH_PX) : null);
    if (beside && onTermClick) {
      onTermClick(pointedOf(beside));
      return;
    }
    const clicked = hitTest(diagram.diagram, viewport, point.x, point.y);
    pointedCopy.current = clicked?.copyUnder ?? null;
    // The row of the copy clicked is active: a reference row for a copy under a second parent.
    setActiveKey(clicked ? (rows.find((row) => row.node === clicked.id && row.under === clicked.copyUnder && clicked.copyUnder !== null)?.key ?? null) : null);
    onSelect(hitId(diagram.diagram, viewport, point.x, point.y));
  };

  const onPointerCancel = (event: PointerEvent<HTMLCanvasElement>) => {
    pointers.current.delete(event.pointerId);
    afterPinch(gesture.current);
    if (pointers.current.size === 0) {
      const current = gesture.current;
      gesture.current = null;
      setPanning(false);
      endPress(current);
      if (current?.dragging) onDragEnd?.({ on: 'cancel' });
    }
  };

  const fitTo = useCallback(
    (id: string | null) => {
      const { diagram: shown, viewport: view, size: area, onViewport: change } = latest.current;
      if (!shown) return;
      // Of a shared leaf's copies (#996), the one last clicked while it is in view, else one in view.
      const copy = id === null ? undefined : copyToShow(shown.diagram, id, view, area.width, area.height, pointedCopy.current);
      const bounds = id === null ? shown.diagram.bounds : (copy?.bounds ?? boundsOf(shown.diagram, id));
      if (!bounds) return;
      change(fit(bounds, area.width, area.height));
    },
    [],
  );

  // A right-click on a node, on a line, or on the empty canvas. A line's
  // menu challenges it, or, while a challenge's move is chosen, holds the
  // move.
  const onContext = (event: MouseEvent<HTMLCanvasElement>) => {
    event.preventDefault();
    // The menu key's own event: its menu is on its way.
    const keyed = menuKeyed.current;
    menuKeyed.current = null;
    if (keyed !== null && event.timeStamp - keyed < MENU_KEY_EVENT_MS) return;
    if (!diagram || !viewport) return;
    // A touch held on a node arms its drag before the browser's long press
    // opens a menu. While the node is dragged no menu opens; held still, the
    // menu opens and the press is over, so no drag follows it.
    const press = gesture.current;
    if (press?.dragging) return;
    if (press?.node) {
      press.over = true;
      endPress(press);
    }
    // The canvas takes focus, so closing the menu returns it here.
    host.current?.focus();
    const point = local(event);
    const node = hitTest(diagram.diagram, viewport, point.x, point.y);
    // The row of the copy pointed at, else the node's own.
    const key = node ? (rows.find((row) => row.node === node.id && row.under === node.copyUnder && node.copyUnder !== null)?.key ?? null) : null;
    if (node) {
      pointedCopy.current = node.copyUnder;
      setActiveKey(key);
    }
    // A line's menu challenges it: on a trunk several lines share, it is not
    // said which, and no menu opens.
    // An ACP, square or label, is of its line: the line's menu opens.
    const acp = node ? null : hitAcp(diagram.diagram, viewport, point.x, point.y);
    const carrier = acp ? diagram.diagram.edges.find((edge) => edge.acps.includes(acp)) : undefined;
    const hit = node || carrier ? null : hitOneEdge(diagram.diagram, viewport, point.x, point.y);
    if (hit?.ambiguous) return;
    const line = carrier ?? hit?.edge ?? null;
    if (line) {
      onLineMenu?.(line, { x: event.clientX, y: event.clientY }, 'pointer');
      return;
    }
    onContextMenu(node?.id ?? null, { x: event.clientX, y: event.clientY }, 'pointer', node ? rowLine(rows, node.id, key) : null);
  };

  // A key that moves the selection is down; the timer that ends it without its release.
  const moving = useRef<{ keys: Set<string>; held: number | null; rest: number | null }>({ keys: new Set(), held: null, rest: null });
  const tellMoving = useRef(onKeysMoving);
  tellMoving.current = onKeysMoving;
  const rested = useCallback(() => {
    const state = moving.current;
    if (state.held !== null) window.clearTimeout(state.held);
    if (state.rest !== null) window.clearTimeout(state.rest);
    state.held = null;
    state.rest = null;
    state.keys.clear();
    tellMoving.current?.(false);
  }, []);
  const moved = (key: string) => {
    const state = moving.current;
    state.keys.add(key);
    if (state.rest !== null) window.clearTimeout(state.rest);
    state.rest = null;
    if (state.held !== null) window.clearTimeout(state.held);
    state.held = window.setTimeout(rested, HELD_MS);
    tellMoving.current?.(true);
  };
  const released = (key: string) => {
    const state = moving.current;
    if (!state.keys.delete(key) || state.keys.size > 0) return;
    if (state.rest !== null) window.clearTimeout(state.rest);
    state.rest = window.setTimeout(rested, REST_MS);
  };
  useEffect(() => rested, [rested]);

  // What was typed for the typeahead, and when.
  const typed = useRef<{ text: string; at: number }>({ text: '', at: 0 });

  /** Makes row `index` active: its node selected, and its node, or copy, brought into view. */
  const goTo = (index: number) => {
    const row = rows[index];
    if (!row || !diagram || !viewport) return;
    const shape = rowShape(shapes, row);
    setActiveKey(row.key);
    if (shape) {
      pointedCopy.current = shape.copyUnder;
      const shown = reveal(viewport, shape.bounds, size.width, size.height);
      if (shown !== viewport) onViewport(shown);
    }
    if (row.node !== selected) onSelect(row.node);
  };

  const onKeyUp = (event: KeyboardEvent<HTMLDivElement>) => released(event.code || event.key);

  // With no active row but a line, or an ACP's description, selected: the
  // row that line places (its child, listed under its parent), which the
  // keys act from, as from a line's own row (#1291), so a key goes on from
  // where the user is, not from the case's first row. Null for anything else.
  const lineFrom = (): number | null => {
    if (active !== null || !diagram || !selected) return null;
    const edge = findEdge(diagram.diagram, selected) ?? diagram.diagram.edges.find((each) => each.acps.some((acp) => acp.claim === selected)) ?? null;
    if (!edge) return null;
    const placed = rows.findIndex((row) => row.node === edge.to && row.under === edge.from);
    const child = placed >= 0 ? placed : rows.findIndex((row) => row.node === edge.to);
    if (child >= 0) return child;
    const parent = rows.findIndex((row) => row.node === edge.from);
    return parent >= 0 ? parent : null;
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    setKeyboard(true);
    // Escape gives a drag up: the rest of the press does nothing.
    if (event.key === 'Escape' && gesture.current?.dragging) {
      event.preventDefault();
      const current = gesture.current;
      current.dragging = false;
      current.over = true;
      endPress(current);
      setHovered(null);
      onDragEnd?.({ on: 'cancel' });
      return;
    }
    // What the key does, by the table Keyboard Shortcuts lists (`keys.ts`).
    const command = commandOf(event);
    if (command === 'menu' && diagram && viewport && !event.nativeEvent.isComposing) {
      event.preventDefault();
      menuKeyed.current = event.timeStamp;
      // The selected node's menu at its centre, or the selected line's at
      // the middle of its bounds; with nothing selected, the canvas's at the
      // canvas's centre.
      const rect = event.currentTarget.getBoundingClientRect();
      // The active row's node, where the keyboard moved; else, of a shared
      // leaf's copies (#996), the one last clicked while it is in view, else one in view.
      const node = selected
        ? keyboard && activeShape
          ? activeShape
          : copyToShow(diagram.diagram, selected, viewport, rect.width, rect.height, pointedCopy.current)
        : undefined;
      const line = selected && !node ? findEdge(diagram.diagram, selected) : null;
      if (line) {
        const middle = {
          x: (line.bounds.x + line.bounds.width / 2) * viewport.scale + viewport.offsetX,
          y: (line.bounds.y + line.bounds.height / 2) * viewport.scale + viewport.offsetY,
        };
        onLineMenu?.(line, { x: rect.left + middle.x, y: rect.top + middle.y }, 'keyboard');
        return;
      }
      if (selected && !node) return;
      const centre = node
        ? {
            x: (node.bounds.x + node.bounds.width / 2) * viewport.scale + viewport.offsetX,
            y: (node.bounds.y + node.bounds.height / 2) * viewport.scale + viewport.offsetY,
          }
        : { x: size.width / 2, y: size.height / 2 };
      onContextMenu(node?.id ?? null, { x: rect.left + centre.x, y: rect.top + centre.y }, 'keyboard', node ? rowLine(rows, node.id, activeKey) : null);
      return;
    }
    // Enter: the active node's details take the focus; with nothing
    // selected, those of the module, contract module or case open (#1358).
    if (command === 'details' && !event.nativeEvent.isComposing) {
      if (!move && onDetails) {
        event.preventDefault();
        rested();
        onDetails();
      }
      return;
    }
    if (command === 'remove' && !event.nativeEvent.isComposing) {
      // A node is removed, the ACP whose description is selected, or a
      // support or context line. Not while a move is chosen, and once a
      // press: a held key removes nothing more.
      if (event.repeat) {
        event.preventDefault();
        return;
      }
      const line = diagram && selected ? findEdge(diagram.diagram, selected) : null;
      const removable =
        diagram?.diagram.nodes.some((node) => node.id === selected) ||
        diagram?.diagram.edges.some((edge) => edge.acps.some((acp) => acp.claim === selected)) ||
        (line !== null && (line.kind === 'supportedBy' || line.kind === 'inContextOf'));
      if (!move && selected && removable) {
        event.preventDefault();
        // From a reference row, the second parent it is listed under,
        // selected after, where the user was.
        const row = active !== null ? rows[active]! : null;
        onRemove(selected, row && row.node === selected && row.reference ? row.under : null);
      }
      return;
    }
    if (event.nativeEvent.isComposing) return;
    // Alt+↑ from the active node to the line that places its row, Alt+↓
    // back (#1291). A root has no line.
    const toLine = !move && (command === 'line' || command === 'node') ? command : null;
    if (toLine && diagram && viewport) {
      event.preventDefault();
      const row = active !== null ? rows[active]! : null;
      if (toLine === 'line' && row && nodeActive !== null && row.line) {
        const edge = findEdge(diagram.diagram, row.line);
        if (edge) {
          setActiveKey(row.key);
          const shown = reveal(viewport, edge.bounds, size.width, size.height);
          if (shown !== viewport) onViewport(shown);
          onSelect(row.line);
        }
      } else if (toLine === 'node' && lineActive !== null) {
        goTo(lineActive);
      }
      return;
    }
    // The Tree's keys over the rows (DATUM decision 0023, point 7). Not
    // while a move is being chosen, which a click or Escape ends.
    const step = !move && isRowMove(command) ? command : null;
    if (step && diagram && viewport) {
      event.preventDefault();
      const to = moveRow(rows, active ?? lineFrom(), step);
      if (to !== null) {
        moved(event.code || event.key);
        goTo(to);
      }
      return;
    }
    if (!command) {
      // Typeahead: the next row whose text or identifier begins with what was typed.
      const letter = move ? null : typedCharacter(event);
      if (letter === null || !diagram || !viewport) return;
      event.preventDefault();
      const now = event.timeStamp;
      const text = now - typed.current.at > TYPEAHEAD_MS ? letter : typed.current.text + letter;
      typed.current = { text, at: now };
      // A node the outline does not list, by the text it is drawn with.
      const to = typeahead(rows, active ?? lineFrom(), text, (row) => {
        if (row.row) return [rowText(row.row), row.row.identifier];
        const shape = rowShape(shapes, row);
        return shape ? [drawnText(shape)] : [];
      });
      if (to !== null) {
        moved(event.code || event.key);
        goTo(to);
      }
      return;
    }
    if (!viewport) return;
    event.preventDefault();
    const centre = { x: size.width / 2, y: size.height / 2 };
    switch (command) {
      case 'fit':
        fitTo(null);
        break;
      case 'fitSelection':
        // With nothing selected, nothing happens.
        if (selected) fitTo(selected);
        break;
      case 'actualSize':
        onViewport(zoomAbout(viewport, 1 / viewport.scale, centre.x, centre.y));
        break;
      case 'zoomIn':
        onViewport(zoomAbout(viewport, ZOOM_STEP, centre.x, centre.y));
        break;
      case 'zoomOut':
        onViewport(zoomAbout(viewport, 1 / ZOOM_STEP, centre.x, centre.y));
        break;
      case 'clear':
        if (move) onMoveCancel?.();
        else onSelect(null);
        break;
    }
  };

  // The items in the page: those in view, and the active one (windowing).
  const inView = useMemo(
    () => (diagram ? rowsInView(shapes, rows, viewport, size, active) : []),
    [diagram, shapes, rows, viewport, size, active],
  );
  const tree = rows.length > 0;
  const activeId = active !== null ? `${itemId}-${active}${activeLine ? '-line' : ''}` : undefined;

  return (
    <div
      ref={host}
      className="af-canvas-host"
      inert={covered}
      // The canvas's focus is its host's, which is the tree of the rows
      // (DATUM decision 0023, point 8): an element inside a canvas has no box
      // a magnifier could follow. With nothing drawn, it is one picture.
      role={tree ? 'tree' : 'img'}
      aria-label={label}
      aria-describedby={describedBy}
      aria-activedescendant={tree ? activeId : undefined}
      aria-keyshortcuts={KEYS}
      tabIndex={0}
      data-ring={ring}
      onKeyDown={onKeyDown}
      onKeyUp={onKeyUp}
      onFocus={(event) => {
        if (event.target === event.currentTarget && lastInput === 'key') setKeyboard(true);
      }}
      onBlur={(event) => {
        if (event.target !== event.currentTarget) return;
        setKeyboard(false);
        rested();
      }}
    >
      <canvas
        ref={canvas}
        className="af-canvas"
        aria-hidden="true"
        style={{
          cursor:
            panning || (drag && (!shownHover || !move || move.allowed.has(shownHover) || move.lines?.has(shownHover)))
              ? 'grabbing'
              : armed
                ? 'grab'
                : !shownHover
                  ? (acpHover ? 'pointer' : 'default')
                  : !move || move.allowed.has(shownHover) || move.lines?.has(shownHover)
                    ? 'pointer'
                    : 'not-allowed',
        }}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerCancel}
        onPointerLeave={() => {
          setHovered(null);
          setAcpHover(false);
          pointTerm(null);
          pointProblem(null);
          pointLink(null);
        }}
        // Double-click on a node does what Enter does: its details take the
        // focus, to edit it (#1449). The first click selected it; not while
        // a move is being chosen, and the empty canvas does nothing.
        onDoubleClick={(event) => {
          if (!viewport || !diagram || move || !onDetails || event.button !== 0) return;
          const point = local(event);
          const node = hitTest(diagram.diagram, viewport, point.x, point.y);
          if (!node || node.id !== selected) return;
          event.preventDefault();
          rested();
          onDetails();
        }}
        onAuxClick={(event) => event.preventDefault()}
        onContextMenu={onContext}
      />
      {tree && viewport && (
        <div
          className="af-canvas-items"
          style={{ transform: `translate(${viewport.offsetX}px, ${viewport.offsetY}px) scale(${viewport.scale})` }}
        >
          {inView.map((index) => {
            const row = rows[index]!;
            // The active line is a part of its row: its item takes the
            // row's place, level and count, over the line (#1291).
            if (index === active && activeLine) {
              return (
                <Item
                  key={`${row.key} line`}
                  // Its own id, so the active descendant changes on Alt+↑ and a
                  // screen reader is told the line.
                  id={`${itemId}-${index}-line`}
                  row={row}
                  shape={activeLine.bounds}
                  name={nameOfLine ? nameOfLine(activeLine, row.row) : edgeKey(activeLine)}
                  active
                  line
                />
              );
            }
            const shape = rowShape(shapes, row);
            if (!shape) return null;
            return (
              <Item
                key={row.key}
                id={`${itemId}-${index}`}
                row={row}
                shape={shape.bounds}
                name={row.row ? (nameOf ? nameOf(row.row) : row.row.identifier) : nameOfNode ? nameOfNode(shape) : drawnName(shape)}
                text={row.row ? rowText(row.row) : undefined}
                language={row.row ? langOf(saidBesideLanguage(bareIdentifier(row.row), row.row)) : undefined}
                active={index === active}
              />
            );
          })}
        </div>
      )}
    </div>
  );
}
