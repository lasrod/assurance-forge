// The interactive page's viewer (X3 of docs/roadmap/diagram-export.md): the
// drawing the core made (DX11 b), read as a tree by keyboard (DX13), with
// pan and zoom by pointer, wheel and buttons, the details of the node
// selected, the outline beside it, light and dark, print, and links to a
// node (DX21). And what readers can see (X4), as the data carries it: each
// node's description, the glossary's terms as toggletips on the drawing and
// in the details with a list of them, every module a view of its own that an
// away element's compartment opens, and the SACM details. It draws nothing of
// its own but the focus, the selection and where a click opens a term or a
// module, and holds no word of the core's: its words are its own (DX23).
//
// It uses no React and nothing of DATUM (DX20): the page carries only the
// colours, as `--af-*` custom properties, and the faces.

import { build } from './build';
import { distinctNodes, glossaryOf, statementParts, termLabel, viewsOf, type Area, type DiagramData, type DiagramView, type Term, type TermUse, type Unread } from './data';
import { fragmentOf, nodeOfFragment } from './links';
import { hasChildren, hiddenNodes, isTreeKey, placeOf, step, unfoldTo } from './tree';
import { fit, panBy, PAN_STEP, reveal, viewBox, zoomAt, ZOOM_STEP, type Box, type Size, type View } from './view';
import { fill, kindWords, nodeLabel, wordsFor, type Words } from './words';

const SVG = 'http://www.w3.org/2000/svg';

/** How far a press may move and still be a click, in CSS pixels. */
const CLICK_SLOP = 4;

/** How long the pointer rests on a term before its definition shows, as on the canvas (L5), and how long it may be off the term and the definition before it goes. */
const TIP_SHOW = 300;
const TIP_HIDE = 300;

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

/**
 * The view a link opens to the node `id` when the view shown does not hold it
 * (DX21, X4): its own module's, where it is not drawn as another package's
 * node (A6); else any module's that holds it; else the page's own view.
 * -1 when none holds it.
 */
export function viewHolding(views: readonly DiagramView[], id: string): number {
  const holding = views.map((view, index) => ({ view, index })).filter(({ view }) => view.nodes.some((node) => node.id === id));
  const own = holding.find(({ view }) => view.module && view.nodes.some((node) => node.id === id && node.opens?.select !== id));
  return (own ?? holding.find(({ view }) => view.module) ?? holding[0])?.index ?? -1;
}

/** How a view is opened: the node selected in it, and what has the focus after. */
interface Opening {
  select: string | null;
  focus: 'tree' | 'picker' | null;
  /** Whether the page's link is followed, as when the page opens. */
  follow: boolean;
}

/** What stays as the reader left it when another view opens. */
interface Kept {
  outlineHidden: boolean;
  glossaryHidden: boolean;
}

/** The viewer of `data` in `host`, whose `id` names it in links (DX21): its own view first, and the view of each module it carries (X4). Returns what tears it down. */
export function mount(host: HTMLElement, data: DiagramData, page: Page = { window, document }): () => void {
  const views = viewsOf(data);
  const kept: Kept = { outlineHidden: false, glossaryHidden: false };
  let teardown: () => void = () => {};
  const open = (view: number, opening: Opening) => {
    teardown();
    teardown = mountView(host, data, views, view, opening, kept, page, open);
  };
  open(0, { select: null, focus: null, follow: true });
  return () => teardown();
}

/** The view `views[at]` of `data` in `host`, opened as `opening` says; `open` opens another. Returns what tears it down. */
function mountView(
  host: HTMLElement,
  data: DiagramData,
  views: readonly DiagramView[],
  viewAt: number,
  opening: Opening,
  kept: Kept,
  page: Page,
  open: (view: number, opening: Opening) => void,
): () => void {
  const { document } = page;
  const words: Words = wordsFor(data.language);
  const elementId = host.id || 'case';
  const prefix = `${elementId}-`;
  const shown = views[viewAt];
  const nodes = shown.nodes;
  const rows = shown.outline;
  const glossary: Term[] = glossaryOf(data);
  // Links name a node of any view (DX21): each once, by SACM id.
  const linked = distinctNodes(views);
  const linkedAt = new Map(linked.map((node, index) => [node.id, index]));
  const fragmentOfNode = (index: number) => fragmentOf(elementId, linked, linkedAt.get(nodes[index].id) ?? -1);
  /** The view of the argument package `id`, -1 when the page does not show it. */
  const viewOfPackage = (id: string) => views.findIndex((view) => view.module?.id === id);
  const cleanups: (() => void)[] = [];
  const on = <E extends Event>(target: EventTarget, type: string, listener: (event: E) => void, options?: AddEventListenerOptions) => {
    target.addEventListener(type, listener as EventListener, options);
    cleanups.push(() => target.removeEventListener(type, listener as EventListener, options));
  };

  // The frame: the bar of buttons, the outline, the drawing and the details.
  const bar = make(document, 'header', 'afv-bar');
  const heading = make(document, 'h1', 'afv-title', shown.title);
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
  const glossaryButton = glossary.length > 0 ? button(document, words.glossary, words.glossary, 'afv-glossary-toggle') : null;
  tools.append(outlineButton, ...(glossaryButton ? [glossaryButton] : []), zoomOutButton, zoomInButton, fitButton, zoomLevel, ...pans.map((pan) => pan.made), darkButton);
  // The views of the modules (X4): a picker, when there is more than one.
  let picker: HTMLSelectElement | null = null;
  if (views.length > 1) {
    const label = make(document, 'label', 'afv-view');
    picker = make(document, 'select', 'afv-view-picker');
    picker.id = `${prefix}view`;
    label.htmlFor = picker.id;
    label.append(make(document, 'span', 'afv-view-label', words.view), picker);
    views.forEach((view, index) => {
      const option = make(document, 'option', '', view.title);
      option.value = String(index);
      option.selected = index === viewAt;
      picker!.append(option);
    });
    bar.append(heading, label, tools);
  } else bar.append(heading, tools);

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
  // The glossary's terms the diagrams use (X4, L5), beside the outline.
  const glossaryPane = glossary.length > 0 ? make(document, 'section', 'afv-glossary') : null;
  // One toggletip for every term: its definition, said as it opens (WCAG 1.4.13).
  const tip = make(document, 'div', 'afv-tip');
  tip.id = `${prefix}tip`;
  // A live region, said as it opens; the page's one status is the status line's.
  tip.setAttribute('aria-live', 'polite');
  tip.hidden = true;
  // The drawing first, so the tree is the first stop after the buttons.
  body.append(stage, details, outline, ...(glossaryPane ? [glossaryPane] : []));
  body.classList.toggle('afv-has-glossary', glossaryPane !== null);
  host.replaceChildren(bar, body, status, hint, tip);

  // The drawing, as the core made it.
  const svg = build(document, shown.drawing, prefix) as SVGSVGElement | null;
  if (!svg) {
    refuse(host, { refused: 'format' }, data.language);
    return () => {};
  }
  const bounds = (shown.drawing.attributes.viewBox ?? '0 0 1 1').split(/\s+/).map(Number) as unknown as Box;
  svg.setAttribute('width', '100%');
  svg.setAttribute('height', '100%');
  svg.setAttribute('preserveAspectRatio', 'xMinYMin meet');
  // An interactive drawing is not one picture: its nodes are reached (DX13).
  svg.removeAttribute('role');
  stage.append(svg);
  for (const group of svg.querySelectorAll('.af-edges, .af-ground')) group.setAttribute('aria-hidden', 'true');
  const tree = svg.querySelector('.af-nodes');
  tree?.setAttribute('role', 'tree');
  tree?.setAttribute('aria-label', shown.title);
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
  // Where a click opens a term's definition or a module's view (X4): over the drawing, drawing nothing.
  const hits = document.createElementNS(SVG, 'g');
  hits.setAttribute('class', 'afv-hits');
  hits.setAttribute('aria-hidden', 'true');
  const hit = (area: Area, className: string, data: Record<string, string>) => {
    const rect = document.createElementNS(SVG, 'rect');
    rect.setAttribute('class', `afv-hit ${className}`);
    const [x, y, width, height] = area;
    rect.setAttribute('x', String(x));
    rect.setAttribute('y', String(y));
    rect.setAttribute('width', String(Math.max(0, width)));
    rect.setAttribute('height', String(Math.max(0, height)));
    Object.assign(rect.dataset, data);
    hits.append(rect);
  };
  nodes.forEach((node, index) => {
    if (node.opens && viewOfPackage(node.opens.package) >= 0) {
      for (const area of node.opens.areas ?? []) hit(area, 'afv-hit-open', { open: String(index) });
    }
    (node.terms ?? []).forEach((use, k) => {
      if (glossary[use.term]) hit(use.area, 'afv-hit-term', { termOf: String(index), use: String(k) });
    });
  });
  svg.append(hits);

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
    if (node.statement) {
      // The terms it uses, each a toggletip of its definition (L5, WCAG 1.4.13).
      const description = make(document, 'dd', 'afv-case-text afv-description');
      for (const part of statementParts(node.statement, node.terms)) {
        const known = typeof part === 'string' ? undefined : glossary[part.use.term];
        if (typeof part === 'string' || !known) {
          description.append(typeof part === 'string' ? part : part.text);
          continue;
        }
        const toggle = make(document, 'button', 'afv-term', part.text);
        toggle.type = 'button';
        toggle.setAttribute('aria-expanded', 'false');
        toggle.setAttribute('aria-controls', tip.id);
        toggle.addEventListener('click', () => (tipFor === toggle ? closeTip(false) : openTip(known, toggle, toggle)));
        toggle.addEventListener('keydown', (event) => {
          if (event.key === 'Escape' && tipFor === toggle) {
            event.stopPropagation();
            closeTip(true);
          }
        });
        description.append(toggle);
      }
      list.append(make(document, 'dt', '', words.statement), description);
    }
    if (node.away) term(list, words.module, node.away.module, 'afv-case-text');
    if (node.sacm) {
      term(list, words.sacmClass, node.sacm.class, 'afv-literal');
      if (node.sacm.declaration) term(list, words.declaration, node.sacm.declaration, 'afv-literal');
      term(list, words.sacmId, node.id, 'afv-literal');
    }
    const marked = [
      node.undeveloped && words.undeveloped,
      node.supportedByContract && words.supportedByContract,
      node.uninstantiated && words.uninstantiated,
      node.public && words.public,
    ].filter(
      (each): each is string => typeof each === 'string',
    );
    if (marked.length > 0) term(list, words.marks, marked.join(', '));
    const parts: HTMLElement[] = [head, list];
    // What a click on its compartment opens (X4), by keyboard too.
    const target = node.opens ? viewOfPackage(node.opens.package) : -1;
    if (node.opens && target >= 0) {
      const opener = button(document, fill(words.openModule, { module: views[target].module?.identifier ?? '' }), fill(words.openModule, { module: views[target].module?.identifier ?? '' }), 'afv-open-module');
      const select = node.opens.select ?? null;
      opener.addEventListener('click', () => open(target, { select, focus: 'tree', follow: false }));
      parts.push(opener);
    }
    details.replaceChildren(...parts);
    details.hidden = false;
  };
  const closeDetails = (focusTree: boolean) => {
    if (details.hidden) return;
    closeTip(false);
    details.hidden = true;
    if (focusTree && at >= 0) elements[rows[at].node]?.focus({ preventScroll: true });
  };

  // The toggletip (WCAG 1.4.13): shown by a click or a press, or by the pointer resting on a term in the
  // drawing; it stays while the pointer is on the term or on it, until Escape, a click elsewhere, or the
  // term pressed again.
  /** What the tip is open for: a term's button in the details, a term in the drawing, or nothing. */
  let tipFor: Element | null = null;
  /** Whether the pointer alone opened it, so taking the pointer away closes it. */
  let tipHovered = false;
  let tipTimer = 0;
  const clearTipTimer = () => {
    page.window.clearTimeout(tipTimer);
    tipTimer = 0;
  };
  const openTip = (shownTerm: Term, anchor: Element, owner: Element, hovered = false) => {
    clearTipTimer();
    if (tipFor && tipFor !== owner && tipFor instanceof HTMLElement) tipFor.setAttribute('aria-expanded', 'false');
    tipFor = owner;
    tipHovered = hovered;
    const label = termLabel(shownTerm);
    const head = make(document, 'p', 'afv-tip-term afv-case-text', label);
    const said: HTMLElement[] = [head];
    if (label !== shownTerm.value) said.push(make(document, 'p', 'afv-tip-value afv-case-text', shownTerm.value));
    said.push(make(document, 'p', shownTerm.definition ? 'afv-tip-definition afv-case-text' : 'afv-tip-definition afv-tip-none', shownTerm.definition ?? words.noDefinition));
    tip.replaceChildren(...said);
    tip.hidden = false;
    if (owner instanceof HTMLElement) owner.setAttribute('aria-expanded', 'true');
    // Below the term, kept in the window.
    const box = anchor.getBoundingClientRect();
    const width = tip.offsetWidth;
    const height = tip.offsetHeight;
    const room = page.window.innerWidth;
    const left = Math.max(8, Math.min(box.left, room - width - 8));
    const below = box.bottom + 6;
    const top = below + height > page.window.innerHeight - 8 && box.top - height - 6 > 8 ? box.top - height - 6 : below;
    tip.style.left = `${Math.round(left)}px`;
    tip.style.top = `${Math.round(top)}px`;
  };
  const closeTip = (focusOwner: boolean) => {
    clearTipTimer();
    if (!tipFor) return;
    const owner = tipFor;
    tipFor = null;
    tipHovered = false;
    tip.hidden = true;
    tip.replaceChildren();
    if (owner instanceof HTMLElement) {
      owner.setAttribute('aria-expanded', 'false');
      if (focusOwner) owner.focus();
    }
  };
  /** The term a hit in the drawing names, and the node it is in. */
  const termOfHit = (target: Element): { term: Term; node: number } | null => {
    const node = Number((target as SVGElement).dataset.termOf);
    const use: TermUse | undefined = nodes[node]?.terms?.[Number((target as SVGElement).dataset.use)];
    const named = use ? glossary[use.term] : undefined;
    return named ? { term: named, node } : null;
  };
  on<PointerEvent>(hits, 'pointerover', (event) => {
    const target = (event.target as Element).closest?.('.afv-hit-term');
    if (!target || event.pointerType === 'touch') return;
    if (tipFor === target) {
      clearTipTimer();
      return;
    }
    // A tip opened by a click or a press stays until it is closed.
    if (tipFor && !tipHovered) return;
    const named = termOfHit(target);
    if (!named) return;
    clearTipTimer();
    tipTimer = page.window.setTimeout(() => openTip(named.term, target, target, true), TIP_SHOW);
  });
  const leaveSoon = () => {
    if (!tipHovered) {
      clearTipTimer();
      return;
    }
    clearTipTimer();
    tipTimer = page.window.setTimeout(() => closeTip(false), TIP_HIDE);
  };
  on<PointerEvent>(hits, 'pointerout', (event) => {
    if ((event.target as Element).closest?.('.afv-hit-term')) leaveSoon();
  });
  // Hoverable: the pointer may move onto the definition without it going.
  on(tip, 'pointerenter', () => {
    if (tipHovered) clearTipTimer();
  });
  on(tip, 'pointerleave', leaveSoon);
  // Dismissable without moving the pointer or the focus.
  on<KeyboardEvent>(page.document, 'keydown', (event) => {
    if (event.key !== 'Escape' || !tipFor) return;
    event.stopPropagation();
    closeTip(tipFor instanceof HTMLElement && page.document.activeElement === tipFor);
  });
  on<PointerEvent>(page.document, 'pointerdown', (event) => {
    if (!tipFor) return;
    const target = event.target as Node;
    if (tip.contains(target) || target === tipFor || (tipFor instanceof HTMLElement && tipFor.contains(target))) return;
    closeTip(false);
  });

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
    const fragment = fragmentOfNode(index) ?? '';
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
      if (tipFor) closeTip(false);
      else closeDetails(true);
    } else if (event.key === '+' || event.key === '=') {
      moveTo(zoomAt(view, ZOOM_STEP, { x: size.width / 2, y: size.height / 2 }));
    } else if (event.key === '-') {
      moveTo(zoomAt(view, 1 / ZOOM_STEP, { x: size.width / 2, y: size.height / 2 }));
    }
  });
  on<KeyboardEvent>(details, 'keydown', (event) => {
    if (event.key === 'Escape' && !tipFor) closeDetails(true);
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
    const target = event.target as Element;
    // A compartment, a module reference's tab or another package's name opens its module's view (X4).
    const opener = target.closest?.('.afv-hit-open') as SVGElement | null;
    if (opener) {
      const opens = nodes[Number(opener.dataset.open)]?.opens;
      const view = opens ? viewOfPackage(opens.package) : -1;
      if (opens && view >= 0) {
        open(view, { select: opens.select ?? null, focus: 'tree', follow: false });
        return;
      }
    }
    // A term selects its node, as on the canvas (L5), and its definition stays until closed.
    const termHit = target.closest?.('.afv-hit-term') as SVGElement | null;
    const named = termHit ? termOfHit(termHit) : null;
    if (termHit && named) {
      const row = firstRow[named.node];
      if (row >= 0) goTo(row);
      elements[named.node]?.focus({ preventScroll: true });
      select(named.node);
      openTip(named.term, termHit, termHit);
      return;
    }
    const element = target.closest?.('[data-node]');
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
    kept.outlineHidden = outline.hidden;
    outlineButton.setAttribute('aria-pressed', String(!outline.hidden));
    page.window.requestAnimationFrame(() => measure());
  });
  outline.hidden = kept.outlineHidden;
  outlineButton.setAttribute('aria-pressed', String(!outline.hidden));
  if (glossaryButton && glossaryPane) {
    glossaryPane.id = `${prefix}glossary`;
    glossaryButton.setAttribute('aria-controls', glossaryPane.id);
    glossaryPane.hidden = kept.glossaryHidden;
    glossaryButton.setAttribute('aria-pressed', String(!glossaryPane.hidden));
    on(glossaryButton, 'click', () => {
      glossaryPane.hidden = !glossaryPane.hidden;
      kept.glossaryHidden = glossaryPane.hidden;
      glossaryButton.setAttribute('aria-pressed', String(!glossaryPane.hidden));
      page.window.requestAnimationFrame(() => measure());
    });
  }
  if (picker) {
    const chosen = picker;
    on(chosen, 'change', () => {
      const next = Number(chosen.value);
      if (next === viewAt || !views[next]) return;
      // The link named a node of this view: the next names none until one is chosen there.
      const location = page.window.location;
      if (location.hash.startsWith(`#${elementId}.`)) page.window.history.replaceState(null, '', `${location.pathname}${location.search}`);
      open(next, { select: null, focus: 'picker', follow: false });
    });
  }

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
    link.href = fragmentOfNode(row.node) ?? `#${elementId}`;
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

  // The glossary (X4): each term the diagrams use, with its definition.
  if (glossaryPane) {
    const title = make(document, 'h2', 'afv-glossary-title', words.glossary);
    title.id = `${prefix}glossary-title`;
    glossaryPane.setAttribute('aria-labelledby', title.id);
    const list = make(document, 'dl', 'afv-glossary-list');
    for (const each of glossary) {
      const label = termLabel(each);
      const name = make(document, 'dt', 'afv-glossary-term afv-case-text', label);
      if (label !== each.value) name.append(' ', make(document, 'span', 'afv-glossary-value', `(${each.value})`));
      list.append(name, make(document, 'dd', each.definition ? 'afv-case-text' : 'afv-tip-none', each.definition ?? words.noDefinition));
    }
    glossaryPane.append(title, list);
  }

  // Links to a node (DX21): opening one selects it and shows it, in the view that holds it (X4).
  const follow = () => {
    const named = nodeOfFragment(page.window.location.hash, elementId, linked);
    if (named === null) return;
    if (typeof named !== 'number') {
      status.textContent = fill(words.noSuchNode, { name: named.missing });
      return;
    }
    const id = linked[named].id;
    const here = nodes.findIndex((node) => node.id === id);
    if (here < 0) {
      const there = viewHolding(views, id);
      if (there >= 0 && there !== viewAt) open(there, { select: id, focus: null, follow: false });
      return;
    }
    const row = firstRow[here];
    if (row >= 0) goTo(row);
    select(here);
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
  if (opening.follow) follow();
  else if (opening.select !== null) {
    const index = nodes.findIndex((node) => node.id === opening.select);
    if (index >= 0) {
      const row = firstRow[index];
      if (row >= 0) goTo(row);
      select(index);
    }
  } else {
    // A view opened with nothing selected: the address names no node of it.
    status.textContent = '';
  }
  if (opening.focus === 'picker') picker?.focus();
  else if (opening.focus === 'tree' && at >= 0) elements[rows[at].node]?.focus({ preventScroll: true });
  return () => {
    for (const cleanup of cleanups.splice(0)) cleanup();
    host.replaceChildren();
  };
}
