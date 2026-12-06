// The interactive page's viewer (X3 of docs/roadmap/diagram-export.md): the
// drawing the core made (DX11 b), read as a tree by keyboard (DX13), with
// pan and zoom by pointer, wheel and buttons, the details of the node
// selected, the outline beside it, light and dark, print, and links to a
// node (DX21). It draws nothing of its own but the focus and the selection,
// and holds no word of the core's: its words are its own (DX23).
//
// It uses no React and nothing of DATUM (DX20): the page carries only the
// colours, as `--af-*` custom properties, and the faces.

import { build } from './build';
import type { DiagramData, Unread } from './data';
import { fragmentOf, nodeOfFragment } from './links';
import { hasChildren, hiddenNodes, isTreeKey, placeOf, step, unfoldTo } from './tree';
import { fit, panBy, PAN_STEP, reveal, viewBox, zoomAt, ZOOM_STEP, type Box, type Size, type View } from './view';
import { fill, kindWords, nodeLabel, wordsFor, type Words } from './words';

const SVG = 'http://www.w3.org/2000/svg';

/** How far a press may move and still be a click, in CSS pixels. */
const CLICK_SLOP = 4;

/** An element made with its class and, for text, its text: never markup. */
function make<K extends keyof HTMLElementTagNameMap>(document: Document, tag: K, className?: string, text?: string): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  if (className) element.className = className;
  if (text !== undefined) element.textContent = text;
  return element;
}

function button(document: Document, label: string, shown: string, className: string): HTMLButtonElement {
  const made = make(document, 'button', `afv-button ${className}`, shown);
  made.type = 'button';
  made.setAttribute('aria-label', label);
  made.title = label;
  return made;
}

/** Says in `host`, in the page's language, why the data is not shown (DX22). */
export function refuse(host: HTMLElement, unread: Unread, language: string): void {
  const words = wordsFor(language);
  const said = unread.refused === 'version' ? fill(words.refusedVersion, { version: unread.version }) : words.refusedFormat;
  host.replaceChildren(make(host.ownerDocument, 'p', 'afv-refused', said));
}

/** What the viewer holds of the page it runs in. */
interface Page {
  window: Window;
  document: Document;
}

/** The viewer of `data` in `host`, whose `id` names it in links (DX21). Returns what tears it down. */
export function mount(host: HTMLElement, data: DiagramData, page: Page = { window, document }): () => void {
  const { document } = page;
  const words: Words = wordsFor(data.language);
  const nodes = data.nodes;
  const rows = data.outline;
  const elementId = host.id || 'case';
  const prefix = `${elementId}-`;
  const cleanups: (() => void)[] = [];
  const on = <E extends Event>(target: EventTarget, type: string, listener: (event: E) => void, options?: AddEventListenerOptions) => {
    target.addEventListener(type, listener as EventListener, options);
    cleanups.push(() => target.removeEventListener(type, listener as EventListener, options));
  };

  // The frame: the bar of buttons, the outline, the drawing and the details.
  const bar = make(document, 'header', 'afv-bar');
  const heading = make(document, 'h1', 'afv-title', data.title);
  const tools = make(document, 'div', 'afv-tools');
  tools.setAttribute('role', 'group');
  tools.setAttribute('aria-label', words.toolbar);
  const outlineButton = button(document, words.outline, words.outline, 'afv-outline-toggle');
  const zoomOutButton = button(document, words.zoomOut, '−', 'afv-zoom-out');
  const zoomInButton = button(document, words.zoomIn, '+', 'afv-zoom-in');
  const fitButton = button(document, words.fit, words.fit, 'afv-fit');
  const zoomLevel = make(document, 'output', 'afv-zoom-level');
  const pans = (
    [
      [words.panLeft, '←', 'afv-pan-left', 1, 0],
      [words.panUp, '↑', 'afv-pan-up', 0, 1],
      [words.panDown, '↓', 'afv-pan-down', 0, -1],
      [words.panRight, '→', 'afv-pan-right', -1, 0],
    ] as const
  ).map(([label, shown, className, dx, dy]) => ({ made: button(document, label, shown, className), dx, dy }));
  const darkButton = button(document, words.dark, words.dark, 'afv-dark');
  tools.append(outlineButton, zoomOutButton, zoomInButton, fitButton, zoomLevel, ...pans.map((pan) => pan.made), darkButton);
  bar.append(heading, tools);

  const body = make(document, 'div', 'afv-body');
  const outline = make(document, 'nav', 'afv-outline');
  outline.id = `${prefix}outline`;
  outline.setAttribute('aria-label', words.outline);
  outlineButton.setAttribute('aria-controls', outline.id);
  outlineButton.setAttribute('aria-pressed', 'true');
  const stage = make(document, 'div', 'afv-stage');
  const details = make(document, 'aside', 'afv-details');
  details.id = `${prefix}details`;
  details.setAttribute('aria-label', words.details);
  details.setAttribute('aria-live', 'polite');
  details.hidden = true;
  const status = make(document, 'p', 'afv-status');
  status.setAttribute('role', 'status');
  const hint = make(document, 'p', 'afv-hidden-text', words.hint);
  hint.id = `${prefix}hint`;
  // The drawing first, so the tree is the first stop after the buttons.
  body.append(stage, details, outline);
  host.replaceChildren(bar, body, status, hint);

  // The drawing, as the core made it.
  const svg = build(document, data.drawing, prefix) as SVGSVGElement | null;
  if (!svg) {
    refuse(host, { refused: 'format' }, data.language);
    return () => {};
  }
  const bounds = (data.drawing.attributes.viewBox ?? '0 0 1 1').split(/\s+/).map(Number) as unknown as Box;
  svg.setAttribute('width', '100%');
  svg.setAttribute('height', '100%');
  svg.setAttribute('preserveAspectRatio', 'xMinYMin meet');
  // An interactive drawing is not one picture: its nodes are reached (DX13).
  svg.removeAttribute('role');
  stage.append(svg);
  for (const group of svg.querySelectorAll('.af-edges, .af-ground')) group.setAttribute('aria-hidden', 'true');
  const tree = svg.querySelector('.af-nodes');
  tree?.setAttribute('role', 'tree');
  tree?.setAttribute('aria-label', data.title);
  tree?.setAttribute('aria-describedby', hint.id);
  const marks = document.createElementNS(SVG, 'g');
  marks.setAttribute('class', 'afv-marks');
  marks.setAttribute('aria-hidden', 'true');
  const selectionMark = document.createElementNS(SVG, 'rect');
  selectionMark.setAttribute('class', 'afv-selection afv-hide');
  const ring = document.createElementNS(SVG, 'rect');
  ring.setAttribute('class', 'afv-ring afv-hide');
  marks.append(selectionMark, ring);
  svg.append(marks);

  // What the viewer shows: the view, the row the keys are on, the rows folded.
  let view: View = { x: 0, y: 0, scale: 1 };
  let size: Size = { width: 1, height: 1 };
  let fitted = true;
  let at = rows.length > 0 ? 0 : -1;
  let folded: ReadonlySet<number> = new Set();
  let treeFocused = false;
  let beforePrint: View | null = null;

  // Each node's element, and the first row that lists it.
  const elements: (SVGGElement | null)[] = nodes.map((node) => svg.querySelector<SVGGElement>(`[id="${CSS.escape(prefix + node.element)}"]`));
  const firstRow = nodes.map((_, index) => rows.findIndex((row) => row.node === index && !row.reference));
  nodes.forEach((node, index) => {
    const element = elements[index];
    if (!element) return;
    element.dataset.node = String(index);
    element.setAttribute('role', 'treeitem');
    element.setAttribute('tabindex', '-1');
    element.setAttribute('aria-label', nodeLabel(words, node));
    const at = firstRow[index];
    if (at >= 0) describeRow(element, at);
  });


  function describeRow(element: Element, row: number) {
    const place = placeOf(rows, row);
    element.setAttribute('aria-level', String(rows[row].level));
    element.setAttribute('aria-posinset', String(place.position));
    element.setAttribute('aria-setsize', String(place.size));
    if (hasChildren(rows, row)) element.setAttribute('aria-expanded', String(!folded.has(row)));
    else element.removeAttribute('aria-expanded');
    const node = nodes[rows[row].node];
    element.setAttribute('aria-label', rows[row].reference ? `${nodeLabel(words, node)} (${words.repeated})` : nodeLabel(words, node));
  }

  const setRect = (rect: SVGRectElement, box: Box | null, pad: number) => {
    if (!box) {
      rect.classList.add('afv-hide');
      return;
    }
    const [x, y, width, height] = box;
    rect.setAttribute('x', String(x - pad));
    rect.setAttribute('y', String(y - pad));
    rect.setAttribute('width', String(width + 2 * pad));
    rect.setAttribute('height', String(height + 2 * pad));
    rect.classList.remove('afv-hide');
  };

  const apply = () => {
    svg.setAttribute('viewBox', viewBox(view, size));
    zoomLevel.textContent = fill(words.zoomLevel, { percent: Math.round(view.scale * 100) });
  };
  const moveTo = (next: View, keepFit = false) => {
    view = next;
    fitted = keepFit;
    apply();
  };
  const boxOf = (index: number): Box => nodes[index].bounds;

  /** The roving tab stop on the row `row`'s node, and the ring on it while the tree has the focus. */
  const showRow = (row: number) => {
    for (const element of elements) element?.setAttribute('tabindex', '-1');
    if (row < 0) return;
    const element = elements[rows[row].node];
    if (!element) return;
    element.setAttribute('tabindex', '0');
    describeRow(element, row);
    setRect(ring, treeFocused ? boxOf(rows[row].node) : null, 5);
  };
  /** The nodes folding hides shown faint, and each row's node saying whether it is folded. */
  const faint = () => {
    const hidden = hiddenNodes(rows, folded);
    elements.forEach((element, index) => {
      if (!element) return;
      element.classList.toggle('afv-faint', hidden.has(index));
      const row = at >= 0 && rows[at].node === index ? at : firstRow[index];
      if (row >= 0 && hasChildren(rows, row)) element.setAttribute('aria-expanded', String(!folded.has(row)));
    });
  };
  /** The keys on the row `row`, every row above it unfolded so they reach it. */
  const goTo = (row: number) => {
    at = row;
    const next = unfoldTo(rows, folded, row);
    if (next !== folded) {
      folded = next;
      faint();
    }
    showRow(row);
  };

  const term = (list: HTMLDListElement, label: string, value: string, className = '') => {
    list.append(make(document, 'dt', '', label), make(document, 'dd', className, value));
  };
  const showDetails = (index: number) => {
    const node = nodes[index];
    const head = make(document, 'div', 'afv-details-head');
    const title = make(document, 'h2', 'afv-details-title', [kindWords(words, node), node.identifier].filter(Boolean).join(' '));
    const close = button(document, words.close, '×', 'afv-close');
    // Not through on(): the button goes with the next selection, and its listener with it.
    close.addEventListener('click', () => closeDetails(true));
    head.append(title, close);
    const list = make(document, 'dl', 'afv-details-list');
    term(list, words.kind, kindWords(words, node));
    if (node.identifier) term(list, words.identifier, node.identifier, 'afv-case-text af-mono');
    if (node.name) term(list, words.name, node.name, 'afv-case-text');
    if (node.statement) term(list, words.statement, node.statement, 'afv-case-text');
    if (node.away) term(list, words.module, node.away.module, 'afv-case-text');
    const marked = [
      node.undeveloped && words.undeveloped,
      node.supportedByContract && words.supportedByContract,
      node.uninstantiated && words.uninstantiated,
      node.public && words.public,
    ].filter(
      (each): each is string => typeof each === 'string',
    );
    if (marked.length > 0) term(list, words.marks, marked.join(', '));
    details.replaceChildren(head, list);
    details.hidden = false;
  };
  const closeDetails = (focusTree: boolean) => {
    if (details.hidden) return;
    details.hidden = true;
    if (focusTree && at >= 0) elements[rows[at].node]?.focus({ preventScroll: true });
  };

  /** Selects `index`: its details shown, its link written in place of the page's (DX21), and the view moved to show it. */
  const select = (index: number) => {
    elements.forEach((element, each) => {
      if (element) element.setAttribute('aria-selected', String(each === index));
    });
    setRect(selectionMark, boxOf(index), 3);
    showDetails(index);
    status.textContent = '';
    // A node no link names alone leaves the address naming none, not another.
    const location = page.window.location;
    const fragment = fragmentOf(elementId, nodes, index) ?? '';
    if (location.hash !== fragment) page.window.history.replaceState(null, '', fragment || `${location.pathname}${location.search}`);
    // The details take room from the drawing: shown once it is laid out again.
    page.window.requestAnimationFrame(() => {
      measure();
      moveTo(reveal(view, boxOf(index), size));
    });
  };

  const focusRow = (row: number) => {
    goTo(row);
    const index = rows[row].node;
    elements[index]?.focus({ preventScroll: true });
    moveTo(reveal(view, boxOf(index), size));
  };

  // The tree, by keyboard (DX13).
  on<KeyboardEvent>(svg, 'keydown', (event) => {
    if (at < 0) return;
    if (isTreeKey(event.key)) {
      event.preventDefault();
      const next = step(rows, folded, at, event.key);
      const refold = next.folded !== folded;
      folded = next.folded;
      if (refold) faint();
      focusRow(next.at);
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      select(rows[at].node);
    } else if (event.key === 'Escape') {
      closeDetails(true);
    } else if (event.key === '+' || event.key === '=') {
      moveTo(zoomAt(view, ZOOM_STEP, { x: size.width / 2, y: size.height / 2 }));
    } else if (event.key === '-') {
      moveTo(zoomAt(view, 1 / ZOOM_STEP, { x: size.width / 2, y: size.height / 2 }));
    }
  });
  on<KeyboardEvent>(details, 'keydown', (event) => {
    if (event.key === 'Escape') closeDetails(true);
  });
  on<FocusEvent>(svg, 'focusin', (event) => {
    const element = (event.target as Element).closest?.('[data-node]');
    if (!element) return;
    treeFocused = true;
    const index = Number((element as SVGElement).dataset.node);
    if (at < 0 || rows[at].node !== index) {
      const row = firstRow[index];
      if (row >= 0) goTo(row);
      else showRow(at);
    } else showRow(at);
  });
  on<FocusEvent>(svg, 'focusout', () => {
    treeFocused = false;
    setRect(ring, null, 0);
  });

  // Pan by dragging, select by clicking (DX13; the buttons do both without dragging, 2.5.7).
  let press: { id: number; x: number; y: number; dragging: boolean } | null = null;
  on<PointerEvent>(stage, 'pointerdown', (event) => {
    if (event.button !== 0) return;
    press = { id: event.pointerId, x: event.clientX, y: event.clientY, dragging: false };
  });
  on<PointerEvent>(stage, 'pointermove', (event) => {
    if (!press || press.id !== event.pointerId) return;
    const dx = event.clientX - press.x;
    const dy = event.clientY - press.y;
    if (!press.dragging && Math.hypot(dx, dy) < CLICK_SLOP) return;
    if (!press.dragging) {
      press.dragging = true;
      stage.setPointerCapture?.(event.pointerId);
      stage.classList.add('afv-dragging');
    }
    moveTo(panBy(view, dx, dy));
    press.x = event.clientX;
    press.y = event.clientY;
  });
  const release = (event: PointerEvent) => {
    if (!press || press.id !== event.pointerId) return;
    const dragged = press.dragging;
    press = null;
    stage.classList.remove('afv-dragging');
    if (dragged || event.type === 'pointercancel') return;
    const element = (event.target as Element).closest?.('[data-node]');
    if (!element) return;
    const index = Number((element as SVGElement).dataset.node);
    const row = firstRow[index];
    if (row >= 0) goTo(row);
    (element as SVGElement).focus({ preventScroll: true });
    select(index);
  };
  on<PointerEvent>(stage, 'pointerup', release);
  on<PointerEvent>(stage, 'pointercancel', release);
  // The wheel pans, where the page does not scroll; with Ctrl or ⌘ (and a trackpad's pinch) it zooms about the pointer.
  on<WheelEvent>(
    stage,
    'wheel',
    (event) => {
      const zooming = event.ctrlKey || event.metaKey;
      // Where the panes are below the drawing (a narrow screen), the wheel scrolls to them.
      if (!zooming && body.scrollHeight > body.clientHeight) return;
      event.preventDefault();
      const rect = stage.getBoundingClientRect();
      const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? size.height : 1;
      if (zooming) {
        moveTo(zoomAt(view, Math.exp(-event.deltaY * unit * 0.002), { x: event.clientX - rect.left, y: event.clientY - rect.top }));
      } else {
        moveTo(panBy(view, -event.deltaX * unit, -event.deltaY * unit));
      }
    },
    { passive: false },
  );

  // The buttons.
  const centre = () => ({ x: size.width / 2, y: size.height / 2 });
  on(zoomInButton, 'click', () => moveTo(zoomAt(view, ZOOM_STEP, centre())));
  on(zoomOutButton, 'click', () => moveTo(zoomAt(view, 1 / ZOOM_STEP, centre())));
  on(fitButton, 'click', () => moveTo(fit(bounds, size), true));
  for (const pan of pans) {
    on(pan.made, 'click', () => moveTo(panBy(view, pan.dx * size.width * PAN_STEP, pan.dy * size.height * PAN_STEP)));
  }
  on(outlineButton, 'click', () => {
    outline.hidden = !outline.hidden;
    outlineButton.setAttribute('aria-pressed', String(!outline.hidden));
    page.window.requestAnimationFrame(() => measure());
  });

  // Light and dark: the reader's by default, the button's once pressed.
  const root = document.documentElement;
  const darkQuery = page.window.matchMedia?.('(prefers-color-scheme: dark)');
  const isDark = () => (root.dataset.theme ? root.dataset.theme === 'dark' : (darkQuery?.matches ?? false));
  const showTheme = () => darkButton.setAttribute('aria-pressed', String(isDark()));
  on(darkButton, 'click', () => {
    root.dataset.theme = isDark() ? 'light' : 'dark';
    showTheme();
  });
  if (darkQuery) on(darkQuery, 'change', showTheme);
  showTheme();

  // The outline: the argument as a nested list, the text alternative and what prints (DX13).
  const lists: HTMLUListElement[] = [make(document, 'ul', 'afv-outline-list')];
  outline.append(make(document, 'h2', 'afv-outline-title', words.outline), lists[0]);
  let lastItem: HTMLLIElement | null = null;
  for (const row of rows) {
    while (lists.length > row.level) lists.pop();
    while (lists.length < row.level && lastItem) {
      const nested = make(document, 'ul', 'afv-outline-list');
      lastItem.append(nested);
      lists.push(nested);
    }
    const node = nodes[row.node];
    const item = make(document, 'li', row.reference ? 'afv-outline-item afv-reference' : 'afv-outline-item');
    const link = make(document, 'a', 'afv-outline-link');
    link.href = fragmentOf(elementId, nodes, row.node) ?? `#${elementId}`;
    link.dataset.node = String(row.node);
    const kind = make(document, 'span', 'afv-outline-kind', kindWords(words, node));
    const identifier = make(document, 'span', 'afv-outline-identifier af-mono', node.identifier);
    link.append(kind, ' ', identifier);
    if (node.name) link.append(' ', make(document, 'span', 'afv-case-text', node.name));
    item.append(link);
    if (row.reference) item.append(' ', make(document, 'span', 'afv-outline-repeated', `(${words.repeated})`));
    else if (node.statement) item.append(make(document, 'p', 'afv-outline-statement afv-case-text', node.statement));
    lists[lists.length - 1].append(item);
    lastItem = item;
  }
  on<MouseEvent>(outline, 'click', (event) => {
    const link = (event.target as Element).closest?.('a[data-node]');
    if (!link || event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    const index = Number((link as HTMLElement).dataset.node);
    const row = firstRow[index];
    if (row >= 0) goTo(row);
    select(index);
  });

  // Links to a node (DX21): opening one selects it and shows it.
  const follow = () => {
    const named = nodeOfFragment(page.window.location.hash, elementId, nodes);
    if (named === null) return;
    if (typeof named !== 'number') {
      status.textContent = fill(words.noSuchNode, { name: named.missing });
      return;
    }
    const row = firstRow[named];
    if (row >= 0) goTo(row);
    select(named);
  };
  on(page.window, 'hashchange', follow);

  // The viewport's size, and the view kept across a change of it.
  const measure = () => {
    const next = { width: Math.max(1, stage.clientWidth), height: Math.max(1, stage.clientHeight) };
    if (next.width === size.width && next.height === size.height) return;
    size = next;
    if (fitted) view = fit(bounds, size);
    // While printing, the whole drawing stays drawn (beforeprint): the view is put back after.
    if (!beforePrint) apply();
  };
  const observer = new ResizeObserver(() => measure());
  observer.observe(stage);
  cleanups.push(() => observer.disconnect());

  // Print the whole drawing, and the outline after it.
  on(page.window, 'beforeprint', () => {
    beforePrint = view;
    const [x, y, width, height] = bounds;
    svg.setAttribute('viewBox', `${x} ${y} ${width} ${height}`);
  });
  on(page.window, 'afterprint', () => {
    if (beforePrint) view = beforePrint;
    beforePrint = null;
    apply();
  });

  size = { width: Math.max(1, stage.clientWidth), height: Math.max(1, stage.clientHeight) };
  view = fit(bounds, size);
  apply();
  showRow(at);
  follow();
  return () => {
    for (const cleanup of cleanups.splice(0)) cleanup();
    host.replaceChildren();
  };
}
