// The interactive page's viewer (X3 of docs/roadmap/diagram-export.md): the
// drawing the core made (DX11 b), with pan and zoom by pointer, wheel, keys
// and buttons, the Argument Navigator beside it, read as a tree by keyboard
// and sharing the selection with the drawing (DX13, decided by the user on
// 6 December 2026), the details of the node selected, light and dark, print,
// and links to a node (DX21). And what readers can see (X4), as the data carries it: each
// node's description, the glossary's terms as toggletips on the drawing and
// in the details with a list of them, every module a view of its own that an
// away element's compartment opens, and the SACM details. And, each only when
// the export chose it (X7): evidence locations, a link only for a web address;
// the problem list's errors and warnings, worded with the app's own words; and
// the review's open findings, without who filed them. It draws nothing of its
// own but the focus, the selection, where a click opens a term or a module,
// and the marks of problems and findings, and holds no word of the core's: its
// words are its own (DX23).
//
// It uses no React and nothing of DATUM (DX20): the page carries only the
// colours, as `--af-*` custom properties, and the faces.
//
// The website kit's element (X5, element.ts) mounts it in its shadow root with
// what the page chooses (Options): the view, a subset of the nodes shown, the
// nodes marked, the selection, where the Argument Navigator is, and the language.

import { wheelAction, wheelDevice, wheelSeen, type WheelSeen } from '../canvas/wheel';
import { wordProblem } from '../i18n/problems';
import { build } from './build';
import {
  IN_NO_LANGUAGE,
  findingsOf,
  glossaryOf,
  legendOf,
  onNode,
  problemsOf,
  shownIdentifier,
  speak,
  statementParts,
  termLabel,
  termLabelLanguage,
  titleParts,
  viewsOf,
  type Area,
  type DiagramData,
  type DiagramNode,
  type DiagramView,
  type Finding,
  type Problem,
  type Term,
  type TermUse,
  type Unread,
} from './data';
import { linksOf } from './links';
import { locationElement } from './locations';
import { focusBox, selectionMarks, type Mark } from './doubled';
import { copiesOf, nameOf, nodeNamed, shownCopy, shownEdges, shownNodes, shownRows } from './subset';
import { hasChildren, isTreeKey, placeOf, reachable, rowOfNode, step, toggle } from './tree';
import { fit, panBy, PAN_STEP, reveal, viewBox, zoomAt, ZOOM_STEP, type Box, type Size, type View } from './view';
import { fill, kindAndMarks, kindWords, languageOf, legendWords, rowLabel, wordsFor, type Words } from './words';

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

/** A term's definition in its language (#1190), or the page's words that it has none. */
function defined<K extends 'p' | 'dd'>(document: Document, tag: K, term: Term, className: string, words: Words): HTMLElementTagNameMap[K] {
  return term.definition
    ? speak(make(document, tag, `${className}afv-reader-text`, term.definition), term.definitionLanguage)
    : make(document, tag, `${className}afv-tip-none`, words.noDefinition);
}

/** Says in `host`, in the page's language, why the data is not shown (DX22). */
export function refuse(host: HTMLElement, unread: Unread, language: string): void {
  const words = wordsFor(language);
  host.lang = languageOf(language);
  const said = unread.refused === 'version' ? fill(words.refusedVersion, { version: unread.version }) : unread.refused === 'load' ? words.refusedLoad : words.refusedFormat;
  host.replaceChildren(make(host.ownerDocument, 'p', 'afv-refused', said));
}

/** Light and dark as the Dark button reads and sets them: the page's own, or the kit's element's (X5). */
export interface Theme {
  isDark(): boolean;
  toggle(): void;
  /** Calls `listener` whenever it may have changed; returns what stops it. */
  watch(listener: () => void): () => void;
}

/** What the viewer holds of the page it runs in. */
export interface Page {
  window: Window;
  document: Document;
  /** Where the focus is read: the document, or the kit's shadow root (X5). */
  root: Document | ShadowRoot;
  theme: Theme;
}

/** The interactive page's light and dark: the reader's, until the Dark button sets the root's `data-theme`. */
export function documentTheme(window: Window, document: Document): Theme {
  const root = document.documentElement;
  const query = window.matchMedia?.('(prefers-color-scheme: dark)');
  const listeners = new Set<() => void>();
  const isDark = () => (root.dataset.theme ? root.dataset.theme === 'dark' : (query?.matches ?? false));
  return {
    isDark,
    toggle: () => {
      root.dataset.theme = isDark() ? 'light' : 'dark';
      for (const listener of listeners) listener();
    },
    watch: (listener) => {
      listeners.add(listener);
      query?.addEventListener('change', listener);
      return () => {
        listeners.delete(listener);
        query?.removeEventListener('change', listener);
      };
    },
  };
}

/** The page the viewer runs in, as the interactive page is. */
export function pageOf(window: Window, document: Document): Page {
  return { window, document, root: document, theme: documentTheme(window, document) };
}

/** Where the Argument Navigator is (the kit's `outline`, DX12): beside the drawing, below it, or hidden until its button is pressed. */
export type OutlinePlace = 'beside' | 'below' | 'none';

/** A node the reader chose: its data, the name a page reads it by (`selected`), and the view it is in. */
export interface Chosen {
  node: DiagramNode;
  name: string;
  view: DiagramView;
}

/** What a page chooses of a viewer: the kit's attributes (DX12). The interactive page takes the defaults. */
export interface Options {
  /** The id a link names the diagram by (DX21): the host's, else `case`; null reads and writes no link. */
  elementId: string | null;
  /** What every id the viewer makes starts with, so two viewers on a page share none. */
  prefix: string;
  /** The language of the viewer's words; the data's when null (DX23). */
  language: string | null;
  /** The view shown first: an argument package by its module identifier or SACM id; the data's own when null. */
  view: string | null;
  /** The nodes drawn, by identifier or SACM id, at their places in the whole layout; every node when null. */
  show: readonly string[] | null;
  /** The nodes marked. */
  highlight: readonly string[];
  /** The node selected, by identifier or SACM id. */
  selected: string | null;
  outline: OutlinePlace;
  /** The width of the viewer at or below which its panes go below the drawing; null where the page's style decides. */
  narrowAt: number | null;
  /** Whether its titles are headings: the interactive page's are; the kit's are not, so the outline of a page's headings stays the page's. */
  headings: boolean;
  /** Whether the wheel zooms or pans without Ctrl or ⌘ (as the app's canvas does, #1318); in the kit it scrolls the page the diagram sits in. */
  wheelMoves: boolean;
  /** Told when the reader selects a node. */
  onSelect: ((chosen: Chosen) => void) | null;
}

/** A viewer mounted, which a page can change. */
export interface Viewer {
  /** Takes the page's new choices: a new selection moves to its node; anything else draws the view again, where it was. */
  update(options: Partial<Options>): void;
  destroy(): void;
}

/** The view of `views` an argument package's module identifier or SACM id names, its argument view before its architecture view; -1 for none. */
export function viewNamed(views: readonly DiagramView[], name: string | null): number {
  if (name === null || name.trim() === '') return -1;
  const token = name.trim();
  const named = (view: DiagramView) => view.module !== undefined && (view.module.identifier === token || view.module.id === token);
  const argument = views.findIndex((view) => named(view) && view.architecture !== true);
  return argument >= 0 ? argument : views.findIndex(named);
}

/**
 * The view of the argument package `id`, or with `architecture` its
 * architecture view (CA9), which a mixed module has beside its argument
 * view; -1 when the page does not show it.
 */
export function viewOf(views: readonly DiagramView[], id: string, architecture = false): number {
  return views.findIndex((view) => view.module?.id === id && (view.architecture === true) === architecture);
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

/**
 * Where a toggletip of `height` goes for a term in `box`, in a window `room` high: below the term where it
 * fits, else above it where it fits there, else as low as keeps it whole in the window, 8px from its edges.
 */
export function tipTop(box: { top: number; bottom: number }, height: number, room: number): number {
  const below = box.bottom + 6;
  if (below + height <= room - 8) return below;
  const above = box.top - height - 6;
  if (above >= 8) return above;
  return Math.max(8, Math.min(below, room - 8 - height));
}

/** Makes a title: a heading of its level, or a paragraph where the page's outline is to stay the page's (X5). */
type Heading = (level: 1 | 2 | 3, className: string, text: string) => HTMLElement;

/** How a view is opened: the node selected in it, and what has the focus after. */
interface Opening {
  select: string | null;
  focus: 'tree' | 'picker' | null;
  /** Whether the page's link is followed, as when the page opens. */
  follow: boolean;
  /** Whether the view stays where it was: the same view drawn again for a page's new choice (X5). */
  keepView?: boolean;
}

/** What stays as the reader left it when another view opens, and, when the page changes a choice, what the view was. */
interface Kept {
  /** Null until the Navigator's button is pressed: then the place chosen (`outline`) says. */
  navigatorHidden: boolean | null;
  glossaryHidden: boolean;
  /** The legend (#1320) is hidden until its button is pressed, as the app's Legend panel is off at first. */
  legendHidden: boolean;
  /** Where the view was, and whether it was fitted, kept when the same view is drawn again. */
  view: View | null;
  fitted: boolean;
  /** The SACM id of the node selected. */
  selected: string | null;
  /** The nodes whose rows were collapsed, and whether the reader closed the details, kept when the same view is drawn again. */
  folded: ReadonlySet<number>;
  detailsClosed: boolean;
  /** Whether the view was still to move to the node selected. */
  revealing: boolean;
  /** The Navigator: the node of the row the keys were on, whether it had the focus, and how far it was scrolled. */
  row: number | null;
  treeFocused: boolean;
  scrolled: number;
  /** The wheel's last judgement, so a touchpad's flick goes on panning across a redraw (#1318). */
  wheel: WheelSeen | null;
}

/** A view mounted: what tears it down, and its selection by a page. */
interface Mounted {
  teardown(): void;
  /** Selects the node the page names, telling no one and leaving the address as it is. */
  select(name: string): void;
  /** Selects nothing: the page took its `selected` away. */
  clear(): void;
}

/**
 * The viewer of `data` in `host` (DX21): its own view first, and the view of
 * each module it carries (X4), with what `chosen` chooses (the kit's
 * attributes, X5).
 */
export function mount(host: HTMLElement, data: DiagramData, page: Page = pageOf(window, document), chosen: Partial<Options> = {}): Viewer {
  const views = viewsOf(data);
  const elementId = chosen.elementId === undefined ? host.id || 'case' : chosen.elementId;
  let options: Options = {
    elementId,
    prefix: `${elementId ?? 'case'}-`,
    language: null,
    view: null,
    show: null,
    highlight: [],
    selected: null,
    outline: 'beside',
    narrowAt: null,
    headings: true,
    wheelMoves: true,
    onSelect: null,
    ...chosen,
  };
  const kept: Kept = { navigatorHidden: null, glossaryHidden: false, legendHidden: true, view: null, fitted: true, selected: null, folded: new Set(), detailsClosed: false, revealing: false, row: null, treeFocused: false, scrolled: 0, wheel: null };
  let current: Mounted = { teardown: () => {}, select: () => {}, clear: () => {} };
  let shownAt = 0;
  // A view that opens another as it mounts (a link to a node only another view holds) has the other
  // opened once it has mounted, so the first is torn down whole and nothing of it stays listening.
  let mounting = false;
  let next: [number, Opening] | null = null;
  const open = (view: number, opening: Opening) => {
    if (mounting) {
      next = [view, opening];
      return;
    }
    current.teardown();
    // Another view starts where it fits, nothing selected but what opens it.
    if (view !== shownAt) {
      kept.view = null;
      kept.folded = new Set();
    }
    if (opening.keepView !== true) {
      kept.selected = null;
      kept.revealing = false;
    }
    shownAt = view;
    mounting = true;
    try {
      current = mountView(host, data, views, view, opening, kept, page, open, options);
    } finally {
      mounting = false;
    }
    const after = next;
    next = null;
    if (after) open(...after);
  };
  const first = viewNamed(views, options.view);
  open(first >= 0 ? first : 0, { select: null, focus: null, follow: true });
  const same = (a: unknown, b: unknown) => (Array.isArray(a) && Array.isArray(b) ? a.join(' ') === b.join(' ') : a === b);
  return {
    update(next: Partial<Options>) {
      const was = options;
      options = { ...options, ...next };
      const changed = (key: keyof Options) => key in next && !same(was[key], options[key]);
      if (changed('outline')) kept.navigatorHidden = null;
      if (changed('view')) {
        const named = viewNamed(views, options.view);
        open(named >= 0 ? named : 0, { select: null, focus: null, follow: false });
        // A node the page selects as it changes the view is one of the new view (#1773).
        if ('selected' in next && options.selected !== null) current.select(options.selected);
        return;
      }
      const redraws: (keyof Options)[] = ['language', 'show', 'highlight', 'outline', 'narrowAt', 'headings', 'wheelMoves', 'elementId', 'prefix'];
      if (redraws.some(changed)) open(shownAt, { select: kept.selected, focus: null, follow: false, keepView: true });
      // The page's `selected` against what is selected now, which the reader may have changed since
      // the page last set it: setting back what it set before moves the selection back.
      if ('selected' in next) {
        if (options.selected === null) {
          if (kept.selected !== null) current.clear();
        } else {
          const { nodes } = views[shownAt];
          const index = nodeNamed(nodes, options.selected);
          if (index >= 0 && nodes[index].id !== kept.selected) current.select(options.selected);
        }
      }
    },
    destroy: () => current.teardown(),
  };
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
  options: Options,
): Mounted {
  const { document } = page;
  const words: Words = wordsFor(options.language ?? data.language);
  const { elementId, prefix } = options;
  const shown = views[viewAt];
  const nodes = shown.nodes;
  // The nodes the page shows (X5): every node, or the subset `show` names, at their places in the whole layout.
  const visible = shownNodes(nodes, options.show);
  const rows = shownRows(shown.outline, visible, nodes);
  const glossary: Term[] = glossaryOf(data);
  // The legend's symbols the views draw (#1320), each with the viewer's words for it.
  const legend = legendOf(data).flatMap((entry) => {
    const said = legendWords(words, entry.symbol, entry.group);
    return said ? [{ ...entry, said }] : [];
  });
  // The problems and findings on each node (X7), when the export chose them.
  const problems = problemsOf(data);
  const findings = findingsOf(data);
  const onNodes = nodes.map((node) => onNode(node, problems, findings));
  const language = languageOf(options.language ?? data.language);
  // The language of the viewer's words, which a site's page need not be in (WCAG 3.1.2, #1190); the case's texts each say their own.
  host.lang = language;
  // Links name a node of any view (DX21): each once, by SACM id; none where the element has no id (X5).
  const links = elementId === null ? null : linksOf(elementId, views);
  const fragmentOfNode = (index: number) => links?.write(nodes[index].id) ?? null;
  // The kit's titles are not headings, so a page's outline of headings stays the page's (X5).
  const heading: Heading = (level, className, text) => make(document, options.headings ? (`h${level}` as const) : 'p', className, text);
  const viewOfPackage = (id: string, architecture = false) => viewOf(views, id, architecture);
  const cleanups: (() => void)[] = [];
  const on = <E extends Event>(target: EventTarget, type: string, listener: (event: E) => void, options?: AddEventListenerOptions) => {
    target.addEventListener(type, listener as EventListener, options);
    cleanups.push(() => target.removeEventListener(type, listener as EventListener, options));
  };

  // The frame: the bar of buttons, the drawing, the details and the Argument Navigator.
  const bar = make(document, 'header', 'afv-bar');
  bar.setAttribute('part', 'toolbar');
  const title = heading(1, 'afv-title', '');
  title.id = `${prefix}title`;
  // The case's names in it, each in its own language (WCAG 3.1.2, #1190).
  title.append(...titleParts(shown).map((part) => (part.language === undefined ? part.text : speak(make(document, 'span', '', part.text), part.language))));
  const tools = make(document, 'div', 'afv-tools');
  tools.setAttribute('role', 'group');
  tools.setAttribute('aria-label', words.toolbar);
  const navigatorButton = button(document, words.navigator, words.navigator, 'afv-navigator-toggle');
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
  const legendButton = legend.length > 0 ? button(document, words.legend, words.legend, 'afv-legend-toggle') : null;
  tools.append(navigatorButton, ...(glossaryButton ? [glossaryButton] : []), ...(legendButton ? [legendButton] : []), zoomOutButton, zoomInButton, fitButton, zoomLevel, ...pans.map((pan) => pan.made), darkButton);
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
      // An option holds text alone, so one that is more than a name of the case says no language (#1190).
      const [name, ...more] = titleParts(view);
      if (more.length === 0) speak(option, name.language);
      option.value = String(index);
      option.selected = index === viewAt;
      picker!.append(option);
    });
    bar.append(title, label, tools);
  } else bar.append(title, tools);

  const body = make(document, 'div', 'afv-body');
  // The Argument Navigator: the argument as the app's Navigator shows it, the one tree the keys walk (DX13).
  const navigator = make(document, 'nav', 'afv-navigator');
  navigator.id = `${prefix}navigator`;
  navigator.setAttribute('part', 'outline');
  const navigatorTitle = heading(2, 'afv-navigator-title', words.navigator);
  navigatorTitle.id = `${prefix}navigator-title`;
  navigator.setAttribute('aria-labelledby', navigatorTitle.id);
  navigatorButton.setAttribute('aria-controls', navigator.id);
  navigatorButton.setAttribute('aria-pressed', 'true');
  const tree = make(document, 'ul', 'afv-tree');
  tree.setAttribute('role', 'tree');
  tree.setAttribute('aria-labelledby', navigatorTitle.id);
  navigator.append(navigatorTitle, tree);
  // The drawing: a region of its own, one tab stop, whose keys pan and zoom.
  const stage = make(document, 'div', 'afv-stage');
  stage.setAttribute('part', 'diagram');
  stage.tabIndex = 0;
  stage.setAttribute('role', 'region');
  // The title describes it and is not in its name, which could not say the case's names in their language (#1190).
  stage.setAttribute('aria-label', words.drawing);
  const details = make(document, 'aside', 'afv-details');
  details.id = `${prefix}details`;
  details.setAttribute('part', 'details');
  details.setAttribute('aria-label', words.details);
  details.setAttribute('aria-live', 'polite');
  details.hidden = true;
  const status = make(document, 'p', 'afv-status');
  status.setAttribute('role', 'status');
  const hint = make(document, 'p', 'afv-hidden-text', words.hint);
  hint.id = `${prefix}hint`;
  tree.setAttribute('aria-describedby', hint.id);
  const panHint = make(document, 'p', 'afv-hidden-text', words.panHint);
  panHint.id = `${prefix}pan-hint`;
  stage.setAttribute('aria-describedby', `${title.id} ${panHint.id}`);
  // The glossary's terms the diagrams use (X4, L5), under the Argument Navigator.
  const glossaryPane = glossary.length > 0 ? make(document, 'section', 'afv-glossary') : null;
  glossaryPane?.setAttribute('part', 'glossary');
  // The legend of the symbols the diagrams draw (#1320), a column of its own beside the Navigator.
  const legendPane = legend.length > 0 ? make(document, 'section', 'afv-legend') : null;
  legendPane?.setAttribute('part', 'legend');
  // One toggletip for every term: its definition, said as it opens (WCAG 1.4.13).
  const tip = make(document, 'div', 'afv-tip');
  tip.id = `${prefix}tip`;
  // A live region, said as it opens; the page's one status is the status line's.
  tip.setAttribute('aria-live', 'polite');
  tip.hidden = true;
  // The drawing first, then the details and the Navigator, as they are seen.
  body.append(stage, details, navigator, ...(glossaryPane ? [glossaryPane] : []), ...(legendPane ? [legendPane] : []));
  body.classList.toggle('afv-has-glossary', glossaryPane !== null);
  body.classList.toggle('afv-has-legend', legendPane !== null);
  host.replaceChildren(bar, body, status, hint, panHint, tip);

  // The drawing, as the core made it.
  const svg = build(document, shown.drawing, prefix) as SVGSVGElement | null;
  if (!svg) {
    refuse(host, { refused: 'format' }, options.language ?? data.language);
    return { teardown: () => {}, select: () => {}, clear: () => {} };
  }
  const bounds = (shown.drawing.attributes.viewBox ?? '0 0 1 1').split(/\s+/).map(Number) as unknown as Box;
  svg.setAttribute('width', '100%');
  svg.setAttribute('height', '100%');
  svg.setAttribute('preserveAspectRatio', 'xMinYMin meet');
  // The drawing is one picture, as the core made it (DX4): the Navigator is its text and its tree.
  stage.append(svg);
  const marks = document.createElementNS(SVG, 'g');
  marks.setAttribute('class', 'afv-marks');
  marks.setAttribute('aria-hidden', 'true');
  // The nodes the page marks (X5), under the selection and the focus.
  // A shared leaf named is highlighted at each copy shown (#996), as selecting it marks each.
  const highlighted = new Set(
    options.highlight.flatMap((name) => {
      const index = nodeNamed(nodes, name);
      return index < 0 ? [] : copiesOf(nodes, index).filter((at) => visible[at]);
    }),
  );
  for (const index of highlighted) {
    const mark = document.createElementNS(SVG, 'rect');
    mark.setAttribute('class', 'afv-highlight');
    const [x, y, width, height] = nodes[index].bounds;
    mark.setAttribute('x', String(x - 6));
    mark.setAttribute('y', String(y - 6));
    mark.setAttribute('width', String(width + 12));
    mark.setAttribute('height', String(height + 12));
    marks.append(mark);
  }
  // The marks of problems and findings (X7, as the app's PL4), over the nodes and under the selection.
  const problemMarks = document.createElementNS(SVG, 'g');
  problemMarks.setAttribute('class', 'afv-problem-marks');
  problemMarks.setAttribute('aria-hidden', 'true');
  nodes.forEach((node, index) => {
    const { worst } = onNodes[index];
    if (!worst || !visible[index] || !Array.isArray(node.mark)) return;
    problemMarks.append(problemMark(document, node.mark, worst));
  });
  svg.append(problemMarks);
  // A shared leaf drawn under each node that uses it (#996): selecting one
  // copy marks every copy, as the application does.
  const copyMarks = document.createElementNS(SVG, 'g');
  copyMarks.setAttribute('aria-hidden', 'true');
  marks.append(copyMarks);
  // The node selected, its outline doubled (#1391).
  const selectionMark = document.createElementNS(SVG, 'g');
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
    if (!visible[index]) return;
    if (node.opens && viewOfPackage(node.opens.package, node.opens.architecture) >= 0) {
      for (const area of node.opens.areas ?? []) hit(area, 'afv-hit-open', { open: String(index) });
    }
    (node.terms ?? []).forEach((use, k) => {
      if (glossary[use.term]) hit(use.area, 'afv-hit-term', { termOf: String(index), use: String(k) });
    });
  });
  svg.append(hits);

  /** Calls `then` before the next frame is drawn, unless the view is torn down first. */
  const frames = new Set<number>();
  const nextFrame = (then: () => void): number => {
    const frame = page.window.requestAnimationFrame(() => {
      frames.delete(frame);
      then();
    });
    frames.add(frame);
    return frame;
  };
  cleanups.push(() => frames.forEach((frame) => page.window.cancelAnimationFrame(frame)));
  /** The frame that moves the view to the node selected last. */
  let revealing = 0;
  // What the viewer shows: the view, the row the keys are on, the rows collapsed, the node selected.
  let view: View = { x: 0, y: 0, scale: 1 };
  let size: Size = { width: 1, height: 1 };
  let fitted = true;
  let at = rows.length > 0 ? 0 : -1;
  let folded: ReadonlySet<number> = new Set();
  let treeFocused = false;
  let beforePrint: View | null = null;

  // Each node's element in the drawing, which a click selects.
  const elements: (SVGGElement | null)[] = nodes.map((node) => svg.querySelector<SVGGElement>(`[id="${CSS.escape(prefix + node.element)}"]`));
  nodes.forEach((_, index) => {
    const element = elements[index];
    if (!element) return;
    element.dataset.node = String(index);
    // A node the page does not show is not drawn, nor reached (X5).
    if (!visible[index]) element.classList.add('afv-hide');
  });
  // The lines between the nodes shown (X5).
  const lines = svg.querySelector('.af-edges')?.children ?? null;
  if (lines && !visible.every(Boolean)) {
    const drawn = shownEdges(shown.edges, lines.length, nodes, visible);
    [...lines].forEach((line, index) => {
      if (!drawn[index]) line.classList.add('afv-hide');
    });
  }

  // The Navigator's rows (DX13): each node by its name, or its statement where it has none, with its
  // identifier after it, as the app's are; a node under a second parent again, as a reference (SP8).
  const items: HTMLLIElement[] = rows.map((row, index) => {
    const node = nodes[row.node];
    const item = make(document, 'li', row.reference ? 'afv-row afv-reference' : 'afv-row');
    item.setAttribute('role', 'treeitem');
    item.tabIndex = -1;
    item.dataset.row = String(index);
    item.dataset.node = String(row.node);
    const place = placeOf(rows, index);
    item.setAttribute('aria-level', String(row.level));
    item.setAttribute('aria-posinset', String(place.position));
    item.setAttribute('aria-setsize', String(place.size));
    item.setAttribute('aria-selected', 'false');
    // Indented through the CSSOM, which the page's policy allows where a style attribute it would not.
    item.style.setProperty('--afv-level', String(row.level));
    const chevron = make(document, 'span', 'afv-row-toggle');
    chevron.setAttribute('aria-hidden', 'true');
    const said = rowLabel(node);
    // In its own language, the words beside it in the page's (WCAG 3.1.2, #1190).
    const spoken = speak(make(document, 'span', '', said), node.labelLanguage);
    const label = make(document, 'span', 'afv-row-label afv-case-text');
    if (said) label.title = said;
    label.append(make(document, 'span', 'afv-hidden-text', `${kindAndMarks(words, node, onNodes[row.node].worst)} `));
    if (row.reference) {
      const arrow = make(document, 'span', '', '↪ ');
      arrow.setAttribute('aria-hidden', 'true');
      label.append(arrow, spoken, make(document, 'span', 'afv-hidden-text', ` (${words.reference})`));
    } else label.append(spoken);
    item.append(chevron, label, make(document, 'span', 'afv-row-meta af-mono', shownIdentifier(node)));
    return item;
  });
  tree.append(...items);
  /** Whether the row `index` is a branch, which collapses. */
  const canFold = (index: number) => !rows[index].reference && hasChildren(rows, index);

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
    markSelection();
    zoomLevel.textContent = fill(words.zoomLevel, { percent: Math.round(view.scale * 100) });
  };
  const moveTo = (next: View, keepFit = false) => {
    view = next;
    fitted = keepFit;
    kept.view = view;
    kept.fitted = fitted;
    apply();
  };
  const boxOf = (index: number): Box => nodes[index].bounds;
  /** The node selected, whose other copies shown are marked as it is (#996); null for none. */
  let marked: number | null = null;
  /** The selection's marks on the node at `index` at the zoom now: its outline doubled, a choice's second line outside it (#1391, #1425). */
  const marksOf = (index: number): Mark[] => {
    const shape = elements[index]?.querySelector('.af-shape');
    if (!shape) return [];
    // A choice's label beside its diamond, "1 of 3", which its ring stays clear of (#1353).
    const label = shape.classList.contains('af-choice') ? Number(elements[index]?.querySelector('text.af-meta')?.getAttribute('x') ?? 'NaN') : NaN;
    // What the node holds inside its outline besides its text, which the line inside keeps clear of.
    const element = elements[index];
    const holds = { away: nodes[index].away !== undefined, public: element?.querySelector('.af-public') != null, connector: element?.querySelector('.af-connector') != null };
    return selectionMarks(shape.tagName.toLowerCase(), (name) => shape.getAttribute(name), shape.getAttribute('class') ?? '', view.scale, Number.isFinite(label) ? label : null, holds);
  };
  /** The selection's marks on the node at `index`, into `into`. */
  const markNode = (into: SVGGElement, index: number) => {
    for (const mark of marksOf(index)) {
      const element = document.createElementNS(SVG, mark.tag);
      for (const [name, value] of Object.entries(mark.attributes)) element.setAttribute(name, value);
      const kinds = [mark.heavy ? 'afv-selection-heavy' : null, mark.dashed ? 'afv-selection-dashed' : null].filter(Boolean);
      element.setAttribute('class', ['afv-selection', ...kinds].join(' '));
      into.append(element);
    }
  };
  /**
   * The selection's marks again: after a selection or its clearing, and as the zoom changes, since its lines
   * are 1px on the screen; then the focus ring, which is placed outside a choice's ring.
   */
  const markSelection = () => {
    selectionMark.replaceChildren();
    copyMarks.replaceChildren();
    if (marked !== null) {
      const index = marked;
      markNode(selectionMark, index);
      nodes.forEach((node, other) => {
        if (other !== index && node.id === nodes[index].id && visible[other]) markNode(copyMarks, other);
      });
    }
    placeRing();
  };

  /** The rows as they are: those under a collapsed row hidden, each branch saying whether it is expanded, the tab stop on `at`, and the ring in the drawing round its node while the tree has the focus. */
  const showTree = () => {
    const shownRows = new Set(reachable(rows, folded));
    items.forEach((item, index) => {
      item.hidden = !shownRows.has(index);
      if (hasChildren(rows, index)) item.setAttribute('aria-expanded', String(!folded.has(index)));
      item.tabIndex = index === at ? 0 : -1;
    });
    placeRing();
  };
  /**
   * The ring in the drawing round the row's node while the tree has the focus: 3px clear of the node's outline,
   * or of its selection's ring, at every zoom (#1391).
   */
  function placeRing() {
    if (!treeFocused || at < 0) {
      setRect(ring, null, 0);
      return;
    }
    const node = rows[at].node;
    const marks = nodes[node].id === (marked === null ? null : nodes[marked].id) ? marksOf(node) : [];
    setRect(ring, focusBox(boxOf(node), marks, view.scale), 0);
  }
  /** The row `row` scrolled into the Navigator's view, the page left where it is. */
  const scrollToRow = (row: number) => {
    const item = items[row];
    if (!item || navigator.hidden) return;
    const pane = navigator.getBoundingClientRect();
    const box = item.getBoundingClientRect();
    if (box.top < pane.top) navigator.scrollTop -= pane.top - box.top + 4;
    else if (box.bottom > pane.bottom) navigator.scrollTop += box.bottom - pane.bottom + 4;
  };

  const term = (list: HTMLDListElement, label: string, value: string, className = '', language?: string | null) => {
    list.append(make(document, 'dt', '', label), speak(make(document, 'dd', className, value), language));
  };
  const showDetails = (index: number) => {
    const node = nodes[index];
    const head = make(document, 'div', 'afv-details-head');
    const title = heading(2, 'afv-details-title', [kindWords(words, node), shownIdentifier(node)].filter(Boolean).join(' '));
    const close = button(document, words.close, '×', 'afv-close');
    // Not through on(): the button goes with the next selection, and its listener with it.
    close.addEventListener('click', () => closeDetails(true));
    head.append(title, close);
    const list = make(document, 'dl', 'afv-details-list');
    term(list, words.kind, kindWords(words, node));
    if (node.identifier) term(list, words.identifier, node.identifier, 'afv-case-text af-mono');
    if (node.name) term(list, words.name, node.name, 'afv-case-text', node.nameLanguage);
    if (node.statement) {
      // The terms it uses, each a toggletip of its definition (L5, WCAG 1.4.13).
      const description = speak(make(document, 'dd', 'afv-case-text afv-description'), node.statementLanguage);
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
      node.defeated === true && words.defeated,
      node.undeveloped && words.undeveloped,
      node.supportedByContract && words.supportedByContract,
      node.uninstantiated && words.uninstantiated,
      node.public && words.public,
    ].filter(
      (each): each is string => typeof each === 'string',
    );
    if (marked.length > 0) term(list, words.marks, marked.join(words.listSeparator));
    // Its evidence locations (X7, DX15): a web address a link, anything else text.
    const languages = Array.isArray(node.locationLanguages) ? node.locationLanguages : [];
    const locations = (Array.isArray(node.locations) ? node.locations : []).map((text, at) => ({ text, language: languages[at] })).filter(({ text }) => typeof text === 'string');
    if (locations.length > 0) list.append(make(document, 'dt', '', words.location));
    for (const { text, language } of locations) {
      const value = make(document, 'dd', 'afv-location-value');
      value.append(speak(locationElement(document, text), language));
      list.append(value);
    }
    const parts: HTMLElement[] = [head, list];
    // Its problems and findings (X7, DX16), each in the app's words.
    const on = onNodes[index];
    if (on.problems.length > 0) parts.push(problemSection(document, heading, words, language, on.problems));
    if (on.findings.length > 0) parts.push(findingSection(document, heading, words, on.findings));
    // What a click on its compartment opens (X4), by keyboard too.
    const target = node.opens ? viewOfPackage(node.opens.package, node.opens.architecture) : -1;
    if (node.opens && target >= 0) {
      const opener = button(document, fill(words.openModule, { module: views[target].module?.identifier ?? '' }), fill(words.openModule, { module: views[target].module?.identifier ?? '' }), 'afv-open-module');
      const select = node.opens.select ?? null;
      opener.addEventListener('click', () => open(target, { select, focus: 'tree', follow: false }));
      parts.push(opener);
    }
    details.replaceChildren(...parts);
    details.hidden = false;
    kept.detailsClosed = false;
  };
  const closeDetails = (focusTree: boolean) => {
    if (details.hidden) return;
    closeTip(false);
    details.hidden = true;
    kept.detailsClosed = true;
    if (focusTree && at >= 0) items[at].focus({ preventScroll: true });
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
  // A view torn down leaves no definition waiting to show or go.
  cleanups.push(clearTipTimer);
  const openTip = (shownTerm: Term, anchor: Element, owner: Element, hovered = false) => {
    clearTipTimer();
    if (tipFor && tipFor !== owner && tipFor instanceof HTMLElement) tipFor.setAttribute('aria-expanded', 'false');
    tipFor = owner;
    tipHovered = hovered;
    const label = termLabel(shownTerm);
    // The glossary's text is not drawn, so the page's faces do not carry it: in the reader's own.
    const head = speak(make(document, 'p', 'afv-tip-term afv-reader-text', label), termLabelLanguage(shownTerm));
    const said: HTMLElement[] = [head];
    if (label !== shownTerm.value) said.push(speak(make(document, 'p', 'afv-tip-value afv-reader-text', shownTerm.value), IN_NO_LANGUAGE));
    said.push(defined(document, 'p', shownTerm, 'afv-tip-definition ', words));
    tip.replaceChildren(...said);
    tip.hidden = false;
    if (owner instanceof HTMLElement) owner.setAttribute('aria-expanded', 'true');
    // Below the term, or above where only that fits, kept in the window: a definition taller than it scrolls (the style).
    const box = anchor.getBoundingClientRect();
    const width = tip.offsetWidth;
    const height = tip.offsetHeight;
    const room = page.window.innerWidth;
    const left = Math.max(8, Math.min(box.left, room - width - 8));
    const top = tipTop(box, height, page.window.innerHeight);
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
    closeTip(tipFor instanceof HTMLElement && page.root.activeElement === tipFor);
  });
  on<PointerEvent>(page.document, 'pointerdown', (event) => {
    if (!tipFor) return;
    // Where it was pressed, inside the kit's shadow root too (X5), not the element the page sees.
    const target = (event.composedPath()[0] ?? event.target) as Node;
    if (tip.contains(target) || target === tipFor || (tipFor instanceof HTMLElement && tipFor.contains(target))) return;
    closeTip(false);
  });

  /**
   * Selects `index`, from the drawing, the Navigator or a link: its row in the Navigator selected, the rows
   * above it expanded and it scrolled into view, and the keys on it unless `keepRow` (a reference row chosen
   * stays where it is); its details shown, its link written in place of the page's (DX21), and the view moved
   * to show it. The page is told of a node the reader chose (`af-select`, X5); a node it does not show is not
   * selected. A node the page selects (`quiet`: its `selected`, or the selection kept as it redraws) leaves
   * the address as it is, which may name the page's own anchor or another diagram's node (X5).
   */
  const select = (index: number, keepRow = false, byReader = false, quiet = false) => {
    if (!visible[index]) return;
    kept.selected = nodes[index].id;
    // A copy's row is its element's: the first copy shown's.
    const own = rowOfNode(rows, folded, shownCopy(nodes, index, visible));
    if (own) {
      folded = own.folded;
      if (!keepRow) at = own.row;
    }
    items.forEach((item, row) => item.setAttribute('aria-selected', String(row === own?.row)));
    showTree();
    if (own) scrollToRow(own.row);
    marked = index;
    markSelection();
    showDetails(index);
    status.textContent = '';
    // A node no link names alone leaves the address naming none, not another.
    if (links && !quiet) {
      const location = page.window.location;
      const fragment = fragmentOfNode(index) ?? '';
      if (location.hash !== fragment) page.window.history.replaceState(page.window.history.state, '', fragment || `${location.pathname}${location.search}`);
    }
    // The details take room from the drawing: shown once it is laid out again, the latest node selected alone.
    showNode(index);
    // Told last: the page may draw the view again at once.
    if (byReader) options.onSelect?.({ node: nodes[index], name: nameOf(nodes, index), view: shown });
  };
  /** The view moved to show the node at `index`, at the next frame. */
  function showNode(index: number) {
    page.window.cancelAnimationFrame(revealing);
    kept.revealing = true;
    revealing = nextFrame(() => {
      kept.revealing = false;
      measure();
      moveTo(reveal(view, boxOf(index), size));
    });
  }
  /**
   * The node at `index` selected as it was before the same view was drawn again for a page's new choice (X5):
   * the view, the rows collapsed and the details closed stay as the reader left them (#1773), but a view still
   * to move to the node moves.
   */
  const selectAgain = (index: number) => {
    if (!visible[index]) return;
    const own = rowOfNode(rows, folded, shownCopy(nodes, index, visible));
    items.forEach((item, row) => item.setAttribute('aria-selected', String(row === own?.row)));
    marked = index;
    markSelection();
    if (!kept.detailsClosed) showDetails(index);
    if (kept.revealing) showNode(index);
    else nextFrame(() => measure());
  };

  /** The keys on the row `row`: it focused, and its node ringed and moved into view (DX13). */
  const focusRow = (row: number) => {
    at = row;
    showTree();
    items[row].focus({ preventScroll: true });
    scrollToRow(row);
    moveTo(reveal(view, boxOf(rows[row].node), size));
  };

  // The Navigator, by keyboard (DX13): the APG's tree, Enter or Space selecting.
  on<KeyboardEvent>(tree, 'keydown', (event) => {
    if (at < 0) return;
    if (isTreeKey(event.key)) {
      event.preventDefault();
      const next = step(rows, folded, at, event.key);
      folded = next.folded;
      focusRow(next.at);
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      select(rows[at].node, true, true);
    } else if (event.key === 'Escape') {
      if (tipFor) closeTip(false);
      else closeDetails(true);
    }
  });
  // By the pointer: a chevron expands or collapses its row; anywhere else on a row selects its node.
  on<MouseEvent>(tree, 'click', (event) => {
    const item = (event.target as Element).closest?.('[role=treeitem]') as HTMLLIElement | null;
    if (!item) return;
    const row = Number(item.dataset.row);
    if ((event.target as Element).closest('.afv-row-toggle') && hasChildren(rows, row)) {
      const next = toggle(rows, folded, row, at);
      folded = next.folded;
      at = next.at;
      showTree();
      return;
    }
    at = row;
    item.focus({ preventScroll: true });
    select(rows[row].node, true, true);
  });
  on<FocusEvent>(tree, 'focusin', (event) => {
    treeFocused = true;
    const item = (event.target as Element).closest?.('[role=treeitem]') as HTMLLIElement | null;
    if (item) at = Number(item.dataset.row);
    showTree();
  });
  on<FocusEvent>(tree, 'focusout', () => {
    treeFocused = false;
    setRect(ring, null, 0);
  });

  // The drawing, by keyboard: the arrows pan, + and - zoom, Escape closes the definition or the details.
  on<KeyboardEvent>(stage, 'keydown', (event) => {
    if (event.target !== stage) return;
    const pans: Record<string, [number, number]> = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] };
    const pan = pans[event.key];
    if (pan) {
      event.preventDefault();
      moveTo(panBy(view, pan[0] * size.width * PAN_STEP, pan[1] * size.height * PAN_STEP));
    } else if (event.key === '+' || event.key === '=') {
      moveTo(zoomAt(view, ZOOM_STEP, { x: size.width / 2, y: size.height / 2 }));
    } else if (event.key === '-') {
      moveTo(zoomAt(view, 1 / ZOOM_STEP, { x: size.width / 2, y: size.height / 2 }));
    } else if (event.key === 'Escape') {
      if (tipFor) closeTip(false);
      else closeDetails(false);
    }
  });
  on<KeyboardEvent>(details, 'keydown', (event) => {
    if (event.key === 'Escape' && !tipFor) closeDetails(true);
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
      const view = opens ? viewOfPackage(opens.package, opens.architecture) : -1;
      if (opens && view >= 0) {
        open(view, { select: opens.select ?? null, focus: 'tree', follow: false });
        return;
      }
    }
    // A term selects its node, as on the canvas (L5), and its definition stays until closed.
    const termHit = target.closest?.('.afv-hit-term') as SVGElement | null;
    const named = termHit ? termOfHit(termHit) : null;
    if (termHit && named) {
      // Pressed again, it closes; one the pointer alone opened stays instead.
      const again = tipFor === termHit && !tipHovered;
      select(named.node, false, true);
      if (again) closeTip(false);
      else openTip(named.term, termHit, termHit);
      return;
    }
    const element = target.closest?.('[data-node]');
    if (!element) return;
    select(Number((element as SVGElement).dataset.node), false, true);
  };
  on<PointerEvent>(stage, 'pointerup', release);
  on<PointerEvent>(stage, 'pointercancel', release);
  // The wheel as on the app's canvas (#1318; the canvas's wheel.ts says how the
  // device is judged), where the page does not scroll: a mouse's wheel zooms
  // about the pointer, a touchpad's scroll pans, Shift and the wheel pan
  // sideways, and Ctrl or ⌘ with the wheel (and a touchpad's pinch) zoom
  // about the pointer.
  on<WheelEvent>(
    stage,
    'wheel',
    (event) => {
      const zooming = event.ctrlKey || event.metaKey;
      // Where the panes are below the drawing (a narrow screen), the wheel scrolls to them; in the kit, the page (X5).
      if (!zooming && (!options.wheelMoves || body.scrollHeight > body.clientHeight)) return;
      event.preventDefault();
      const rect = stage.getBoundingClientRect();
      const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? size.height : 1;
      const device = wheelDevice(event, kept.wheel, event.timeStamp);
      kept.wheel = wheelSeen(event, device, event.timeStamp, kept.wheel);
      const action = wheelAction(event, device, unit);
      moveTo(
        action.kind === 'zoom'
          ? zoomAt(view, action.factor, { x: event.clientX - rect.left, y: event.clientY - rect.top })
          : panBy(view, action.dx, action.dy),
      );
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
  on(navigatorButton, 'click', () => {
    navigator.hidden = !navigator.hidden;
    kept.navigatorHidden = navigator.hidden;
    navigatorButton.setAttribute('aria-pressed', String(!navigator.hidden));
    nextFrame(() => measure());
  });
  // Hidden where the page places it nowhere (X5), until its button is pressed.
  navigator.hidden = kept.navigatorHidden ?? options.outline === 'none';
  navigatorButton.setAttribute('aria-pressed', String(!navigator.hidden));
  if (glossaryButton && glossaryPane) {
    glossaryPane.id = `${prefix}glossary`;
    glossaryButton.setAttribute('aria-controls', glossaryPane.id);
    glossaryPane.hidden = kept.glossaryHidden;
    glossaryButton.setAttribute('aria-pressed', String(!glossaryPane.hidden));
    on(glossaryButton, 'click', () => {
      glossaryPane.hidden = !glossaryPane.hidden;
      kept.glossaryHidden = glossaryPane.hidden;
      glossaryButton.setAttribute('aria-pressed', String(!glossaryPane.hidden));
      nextFrame(() => measure());
    });
  }
  if (legendButton && legendPane) {
    legendPane.id = `${prefix}legend`;
    legendButton.setAttribute('aria-controls', legendPane.id);
    legendPane.hidden = kept.legendHidden;
    legendButton.setAttribute('aria-pressed', String(!legendPane.hidden));
    on(legendButton, 'click', () => {
      legendPane.hidden = !legendPane.hidden;
      kept.legendHidden = legendPane.hidden;
      legendButton.setAttribute('aria-pressed', String(!legendPane.hidden));
      nextFrame(() => measure());
    });
  }
  if (picker) {
    const chosen = picker;
    on(chosen, 'change', () => {
      const next = Number(chosen.value);
      if (next === viewAt || !views[next]) return;
      open(next, { select: null, focus: 'picker', follow: false });
    });
  }

  // Light and dark: the reader's by default, the button's once pressed; in the kit, the element's `theme` (X5).
  const showTheme = () => darkButton.setAttribute('aria-pressed', String(page.theme.isDark()));
  on(darkButton, 'click', () => {
    page.theme.toggle();
    showTheme();
  });
  cleanups.push(page.theme.watch(showTheme));
  showTheme();

  // The glossary (X4): each term the diagrams use, with its definition.
  if (glossaryPane) {
    const title = heading(2, 'afv-glossary-title', words.glossary);
    title.id = `${prefix}glossary-title`;
    glossaryPane.setAttribute('aria-labelledby', title.id);
    const list = make(document, 'dl', 'afv-glossary-list');
    for (const each of glossary) {
      const label = termLabel(each);
      const name = make(document, 'dt', 'afv-glossary-term afv-reader-text');
      name.append(speak(make(document, 'span', '', label), termLabelLanguage(each)));
      // Its text is in no language (LG7).
      if (label !== each.value) name.append(' ', speak(make(document, 'span', 'afv-glossary-value', `(${each.value})`), IN_NO_LANGUAGE));
      list.append(name, defined(document, 'dd', each, '', words));
    }
    glossaryPane.append(title, list);
  }

  // The legend (#1320): each symbol as the drawing draws it, its name and its meaning, under its group.
  if (legendPane) {
    const title = heading(2, 'afv-legend-title', words.legend);
    title.id = `${prefix}legend-title`;
    legendPane.setAttribute('aria-labelledby', title.id);
    // A tab stop, so its list scrolls by keys where a browser does not make a scrolling pane one (WCAG 2.1.1).
    legendPane.tabIndex = 0;
    legendPane.append(title);
    let list: HTMLUListElement | null = null;
    let group = '';
    for (const entry of legend) {
      if (!list || entry.group !== group) {
        group = entry.group;
        list = make(document, 'ul', 'afv-legend-list');
        legendPane.append(heading(3, 'afv-legend-group', entry.said.group), list);
      }
      const item = make(document, 'li', 'afv-legend-entry');
      item.dataset.symbol = entry.symbol;
      const picture = make(document, 'div', 'afv-legend-picture');
      const drawn = build(document, entry.drawing, `${prefix}legend-`);
      if (drawn) picture.append(drawn);
      const said = make(document, 'div', 'afv-legend-words');
      // The name and its meaning, said apart as they are seen apart.
      said.append(make(document, 'span', 'afv-legend-name', entry.said.name), make(document, 'span', 'afv-hidden-text', ': '), make(document, 'span', 'afv-legend-meaning', entry.said.meaning));
      item.append(picture, said);
      list.append(item);
    }
  }

  // Links to a node (DX21): opening one selects it and shows it, in the view that holds it (X4).
  const follow = () => {
    if (!links) return;
    const id = links.read(page.window.location.hash);
    if (id === null) return;
    if (typeof id !== 'string') {
      status.textContent = fill(words.noSuchNode, { name: id.missing });
      return;
    }
    // Of a shared leaf's copies (#996), the first shown.
    const first = nodes.findIndex((node) => node.id === id);
    const here = first < 0 ? first : shownCopy(nodes, first, visible);
    // A node the page does not show is none to the reader (X5).
    if (here >= 0 && !visible[here]) {
      status.textContent = fill(words.noSuchNode, { name: page.window.location.hash.slice(1) });
      return;
    }
    if (here < 0) {
      const there = viewHolding(views, id);
      if (there >= 0 && there !== viewAt) open(there, { select: id, focus: null, follow: false });
      return;
    }
    select(here);
  };
  if (links) on(page.window, 'hashchange', follow);

  // The panes below the drawing where the page places them there, or the viewer is narrow (X5).
  const place = () => host.classList.toggle('afv-below', options.outline === 'below' || (options.narrowAt !== null && host.clientWidth <= options.narrowAt));
  // The viewport's size, and the view kept across a change of it.
  const measure = () => {
    place();
    const next = { width: Math.max(1, stage.clientWidth), height: Math.max(1, stage.clientHeight) };
    if (next.width === size.width && next.height === size.height) return;
    size = next;
    if (fitted) {
      view = fit(bounds, size);
      kept.view = view;
    }
    // While printing, the whole drawing stays drawn (beforeprint): the view is put back after.
    if (!beforePrint) apply();
  };
  const observer = new ResizeObserver(() => measure());
  observer.observe(stage);
  observer.observe(host);
  cleanups.push(() => observer.disconnect());

  // Print the whole drawing, and the Navigator after it, every row shown (in the style).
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

  place();
  size = { width: Math.max(1, stage.clientWidth), height: Math.max(1, stage.clientHeight) };
  // The same view drawn again for a page's new choice stays where it was (X5), and fitted if it was.
  const again = opening.keepView === true ? kept.view : null;
  fitted = again === null || kept.fitted;
  view = fitted ? fit(bounds, size) : again!;
  kept.view = view;
  kept.fitted = fitted;
  apply();
  if (opening.keepView === true) {
    folded = new Set(rows.flatMap((row, index) => (canFold(index) && kept.folded.has(row.node) ? [index] : [])));
    // The keys on the row they were on, or on the collapsed one it is under.
    const row = rows.findIndex((each) => each.node === kept.row);
    const shownRows = new Set(reachable(rows, folded));
    if (row >= 0) at = row;
    while (at > 0 && !shownRows.has(at)) at -= 1;
  }
  showTree();
  // The page's selection (X5), unless a link names a node.
  const selectNamed = (name: string) => {
    const named = nodeNamed(nodes, name);
    const index = named < 0 ? named : shownCopy(nodes, named, visible);
    if (index >= 0) select(index, false, false, true);
  };
  const hash = links ? page.window.location.hash : '';
  if (opening.follow && links && links.read(hash) !== null) follow();
  else if (opening.select !== null) {
    const first = nodes.findIndex((node) => node.id === opening.select);
    const index = first < 0 ? first : shownCopy(nodes, first, visible);
    if (index >= 0) {
      if (opening.keepView === true) selectAgain(index);
      else select(index);
    }
  } else if (opening.follow && options.selected !== null) selectNamed(options.selected);
  else if (!opening.follow) {
    // A view opened with nothing selected (the picker, a module's reference): the address names no node of it.
    status.textContent = '';
    const location = page.window.location;
    if (links && location.hash.startsWith(`#${elementId}.`)) page.window.history.replaceState(page.window.history.state, '', `${location.pathname}${location.search}`);
  }
  if (opening.keepView === true) {
    navigator.scrollTop = kept.scrolled;
    if (kept.treeFocused && at >= 0) items[at].focus({ preventScroll: true });
  }
  if (opening.focus === 'picker') picker?.focus();
  else if (opening.focus === 'tree' && at >= 0) items[at].focus({ preventScroll: true });
  return {
    teardown: () => {
      // A node collapsed whose row is not among these, in a subset without it, stays so for when it is.
      const here = new Set(rows.flatMap((row, index) => (canFold(index) ? [row.node] : [])));
      kept.folded = new Set([...[...kept.folded].filter((node) => !here.has(node)), ...[...folded].map((row) => rows[row].node)]);
      kept.row = at >= 0 ? rows[at].node : null;
      kept.treeFocused = treeFocused;
      kept.scrolled = navigator.scrollTop;
      for (const cleanup of cleanups.splice(0)) cleanup();
      host.replaceChildren();
    },
    select: selectNamed,
    clear: () => {
      kept.selected = null;
      page.window.cancelAnimationFrame(revealing);
      kept.revealing = false;
      items.forEach((item) => item.setAttribute('aria-selected', 'false'));
      marked = null;
      markSelection();
      closeDetails(false);
    },
  };
}

/** A problem mark (X7, as the app's PL4) centred at `at`: an error a circle with a cross, a warning a triangle with a bar and a dot, 16 units across. */
function problemMark(document: Document, at: [number, number], severity: 'error' | 'warning'): SVGGElement {
  const [x, y] = at.map((each) => (Number.isFinite(each) ? each : 0));
  const group = document.createElementNS(SVG, 'g');
  group.setAttribute('class', `afv-problem-mark afv-${severity}`);
  const shape = (name: string, attributes: Record<string, string | number>) => {
    const made = document.createElementNS(SVG, name);
    for (const [key, value] of Object.entries(attributes)) made.setAttribute(key, String(value));
    group.append(made);
  };
  if (severity === 'error') {
    shape('circle', { class: 'afv-mark-ground', cx: x, cy: y, r: 8 });
    shape('path', { class: 'afv-mark-glyph', d: `M${x - 3.2} ${y - 3.2}L${x + 3.2} ${y + 3.2}M${x + 3.2} ${y - 3.2}L${x - 3.2} ${y + 3.2}` });
  } else {
    shape('path', { class: 'afv-mark-ground', d: `M${x} ${y - 8}L${x + 8.5} ${y + 7}L${x - 8.5} ${y + 7}Z` });
    shape('path', { class: 'afv-mark-glyph', d: `M${x} ${y - 3}L${x} ${y + 1.5}M${x} ${y + 4.2}L${x} ${y + 4.3}` });
  }
  return group;
}

/** A node's problems (X7, DX16): each its severity, the app's words for it, and its code and requirement. */
function problemSection(document: Document, heading: Heading, words: Words, language: 'en' | 'ja', problems: readonly Problem[]): HTMLElement {
  const section = make(document, 'section', 'afv-problems');
  const list = make(document, 'ul', 'afv-issue-list');
  for (const problem of problems) {
    const item = make(document, 'li', `afv-problem afv-${problem.severity}`);
    const worded = wordProblem(
      {
        code: problem.code,
        arguments: problem.arguments,
        elements: problem.elements.map((element) => ({ id: String(element.id), identifier: element.identifier ?? null, kind: element.kind ?? null })),
      },
      language,
    );
    item.append(
      make(document, 'span', 'afv-severity', problem.severity === 'error' ? words.error : words.warning),
      make(document, 'span', 'afv-issue-text afv-reader-text', worded),
      make(document, 'span', 'afv-issue-meta afv-literal', [problem.code, problem.requirement].filter(Boolean).join(' · ')),
    );
    list.append(item);
  }
  section.append(heading(3, 'afv-section-title', words.problems), list);
  return section;
}

/** A node's open findings (X7, DX16): each its id, the guidelines it cites, what is wrong and how to repair it; never who filed it. */
function findingSection(document: Document, heading: Heading, words: Words, findings: readonly Finding[]): HTMLElement {
  const section = make(document, 'section', 'afv-findings');
  const list = make(document, 'ul', 'afv-issue-list');
  for (const finding of findings) {
    const item = make(document, 'li', 'afv-finding');
    const head = make(document, 'p', 'afv-finding-head', fill(words.finding, { id: finding.id }));
    if (finding.stale === true) head.append(' ', make(document, 'span', 'afv-finding-stale', `(${words.stale})`));
    const guidelines = make(document, 'ul', 'afv-guidelines');
    for (const guideline of finding.guidelines) {
      if (typeof guideline?.id !== 'string') continue;
      const each = make(document, 'li', '');
      each.append(make(document, 'span', 'afv-literal', guideline.id));
      if (typeof guideline.title === 'string' && guideline.title !== '') each.append(' ', make(document, 'span', 'afv-reader-text', guideline.title));
      guidelines.append(each);
    }
    item.append(head, guidelines, make(document, 'p', 'afv-issue-text afv-reader-text', finding.problem));
    if (typeof finding.repair === 'string' && finding.repair !== '') {
      const repair = make(document, 'dl', 'afv-finding-repair');
      repair.append(make(document, 'dt', '', words.repair), make(document, 'dd', 'afv-reader-text', finding.repair));
      item.append(repair);
    }
    list.append(item);
  }
  section.append(heading(3, 'afv-section-title', words.findings), list);
  return section;
}
