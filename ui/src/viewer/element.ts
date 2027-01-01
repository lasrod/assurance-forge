// The website kit's element, `<af-diagram>` (X5 of
// docs/roadmap/diagram-export.md, DX12): the viewer of the interactive page as
// an ES module a site serves beside its pages, `af-diagram-1.js`, its major
// version in its name (DX22). It defines the element once, guarded, so a page
// that loads it twice, or loads another major after it, keeps the first.
//
// Everything it asks for is the kit's own and its page's, so a site's policy
// of `script-src 'self'; connect-src 'self'; font-src 'self'` holds it (DX14):
// its style, fetched beside it and adopted by each element's shadow root, never
// inline; its data, fetched from `src`, resolved against the page; and the faces
// the data names, loaded beside it (`import.meta.url`), so no path assumes the
// site's root. Each element's ids start with a prefix of its own, its colours
// are `--af-*` custom properties on it, and its pieces are parts. The reader's
// choice of a node is told to the page as `af-select`, and written to
// `selected`.

import { isUnread, readData, type DiagramData, type Font, type Unread } from './data';
import { namesIn } from './subset';
import { mount, refuse, type Chosen, type Options, type OutlinePlace, type Page, type Theme, type Viewer } from './viewer';

/** The tag, the same across minor versions (DX12). */
export const TAG = 'af-diagram';

/** The attributes a page sets (DX12). */
export const ATTRIBUTES = ['src', 'view', 'show', 'highlight', 'selected', 'outline', 'theme', 'lang'] as const;

/** What each attribute chooses of the viewer, but `src` and `theme`; the id names the element in links (DX21). */
const CHOOSES = { view: 'view', show: 'show', highlight: 'highlight', selected: 'selected', outline: 'outline', lang: 'language', id: 'elementId' } as const satisfies Record<string, keyof Options>;

/** The viewer's style, written by the core beside the viewer (af_export::kit). */
const STYLE = 'af-diagram-1.css';

/** Whether `file` is a face's file the kit holds beside the viewer: a name, never a path or an address. */
export function isFontFile(file: unknown): file is string {
  return typeof file === 'string' && file.length < 300 && /\.woff2$/i.test(file) && !/[/\\]/.test(file) && !file.startsWith('.');
}

/** The faces of `data` the kit holds, each with its address beside the viewer at `base`. */
export function fontsOf(data: Pick<DiagramData, 'fonts'>, base: string): (Font & { url: string })[] {
  if (!Array.isArray(data.fonts)) return [];
  return data.fonts
    .filter((font) => font && ['sans', 'sansJp', 'mono'].includes(font.family) && (font.weight === 400 || font.weight === 600) && isFontFile(font.file))
    .map((font) => ({ ...font, url: new URL(encodeURIComponent(font.file), base).href }));
}

/** The Japanese families a reader has, named as `.afv-case-text` names them, so that a text's `lang` does not choose its face. */
const JAPANESE = ["'Hiragino Sans'", "'Yu Gothic UI'", "'Noto Sans CJK JP'", "'Noto Sans JP'"];

/** The stacks of families the drawing's text and the panes' case text are set in, from the names given each family. */
export function stacks(names: { sans: string; sansJp: string; mono: string }): { sans: string; mono: string } {
  const quote = (name: string) => `'${name}'`;
  return {
    sans: [quote(names.sans), quote(names.sansJp), 'system-ui', ...JAPANESE, 'sans-serif'].join(','),
    mono: [quote(names.mono), quote(names.sans), quote(names.sansJp), 'ui-monospace', 'monospace'].join(','),
  };
}

/** Where the attribute `outline` places the Argument Navigator: beside the drawing unless it says below or none. */
export function outlinePlace(value: string | null): OutlinePlace {
  const place = (value ?? '').trim().toLowerCase();
  return place === 'below' || place === 'none' ? place : 'beside';
}

/**
 * The theme the attribute `theme` chooses: light, dark, or the reader's (auto, or anything else). Read as
 * written, as the style's `:host([theme=dark])` reads it, so the Dark button and the colours agree.
 */
export function chosenTheme(value: string | null): 'light' | 'dark' | null {
  return value === 'light' || value === 'dark' ? value : null;
}

// What every element of the page shares: the style, each data file read once, and each data file's faces.
let sheet: Promise<CSSStyleSheet> | null = null;
const loaded = new Map<string, Promise<DiagramData | Unread>>();
const faces = new Map<string, Promise<CSSStyleSheet>>();
let instances = 0;
let families = 0;

/** The style beside the viewer, as a sheet every element adopts. */
function style(): Promise<CSSStyleSheet> {
  sheet ??= fetch(new URL(STYLE, import.meta.url))
    .then((response) => {
      if (!response.ok) throw new Error(String(response.status));
      return response.text();
    })
    .then((text) => {
      const made = new CSSStyleSheet();
      made.replaceSync(text);
      return made;
    })
    .catch((error: unknown) => {
      sheet = null;
      throw error;
    });
  return sheet;
}

/** The data at `url`, read once for every element that shows it. */
function data(url: string): Promise<DiagramData | Unread> {
  let read = loaded.get(url);
  if (!read) {
    read = fetch(url, { credentials: 'same-origin' })
      .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
      .then((text) => readData(text));
    read.catch(() => loaded.delete(url));
    loaded.set(url, read);
  }
  return read;
}

/**
 * The faces of `data`, loaded beside the viewer and named for it alone, so two
 * diagrams on a page, each with its own subsets, never draw with each other's:
 * a sheet setting `--afv-sans` and `--afv-mono` on the element.
 */
function facesFor(document: Document, read: DiagramData): Promise<CSSStyleSheet> {
  const fonts = fontsOf(read, import.meta.url);
  const key = fonts.map((font) => `${font.family} ${font.weight} ${font.url}`).join('\n');
  let made = faces.get(key);
  if (!made) {
    families += 1;
    const names = { sans: `af-diagram-${families}-sans`, sansJp: `af-diagram-${families}-sans-jp`, mono: `af-diagram-${families}-mono` };
    const loads = fonts.map((font) => {
      const face = new FontFace(names[font.family as keyof typeof names], `url("${font.url}") format("woff2")`, { weight: String(font.weight), style: 'normal' });
      document.fonts.add(face);
      // A face that does not load leaves the reader's own.
      return face.load().catch(() => null);
    });
    made = Promise.all(loads).then(() => {
      const { sans, mono } = stacks(names);
      const sheet = new CSSStyleSheet();
      sheet.replaceSync(`:host{--afv-sans:${sans};--afv-mono:${mono}}`);
      return sheet;
    });
    faces.set(key, made);
  }
  return made;
}

/** `<af-diagram>`: the diagram at `src`, as the page chooses it. */
export class AfDiagram extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static readonly observedAttributes = [...ATTRIBUTES, 'id'];

  readonly #root: ShadowRoot;
  readonly #frame: HTMLDivElement;
  readonly #prefix: string;
  #viewer: Viewer | null = null;
  /** Which load is the latest: one that ends after another began is dropped. */
  #loading = 0;
  /** Set while the element writes `selected` itself, which is the reader's choice, not the page's. */
  #reflecting = false;
  /** The attributes the page changed since the viewer was last told, which it is once the page's script is done. */
  readonly #changed = new Set<keyof typeof CHOOSES>();
  readonly #themeListeners = new Set<() => void>();
  #darkQuery: MediaQueryList | null = null;

  constructor() {
    super();
    this.#root = this.attachShadow({ mode: 'open' });
    instances += 1;
    this.#prefix = `af-diagram-${instances}-`;
    this.#frame = this.ownerDocument.createElement('div');
    this.#frame.className = 'af-viewer';
    this.#root.append(this.#frame);
  }

  /** The node selected, by identifier or SACM id. */
  get selected(): string | null {
    return this.getAttribute('selected');
  }

  set selected(name: string | null) {
    if (name === null) this.removeAttribute('selected');
    else this.setAttribute('selected', name);
  }

  connectedCallback(): void {
    const view = this.ownerDocument.defaultView;
    if (view && !this.#darkQuery) {
      this.#darkQuery = view.matchMedia?.('(prefers-color-scheme: dark)') ?? null;
      this.#darkQuery?.addEventListener('change', this.#themeChanged);
    }
    if (!this.#viewer) void this.#load();
  }

  disconnectedCallback(): void {
    this.#loading += 1;
    this.#viewer?.destroy();
    this.#viewer = null;
    this.#darkQuery?.removeEventListener('change', this.#themeChanged);
    this.#darkQuery = null;
  }

  attributeChangedCallback(name: string, was: string | null, value: string | null): void {
    // `selected` set to what it holds is asked for again: the view may have changed since (#1773).
    if ((was === value && name !== 'selected') || !this.isConnected) return;
    if (name === 'src') void this.#load();
    else if (name === 'theme') this.#themeChanged();
    else if (name === 'selected') {
      if (!this.#reflecting) this.#change('selected');
    } else if (name in CHOOSES) this.#change(name as keyof typeof CHOOSES);
  }

  /**
   * The page changed `name`: the viewer is told of it with what else the page changes at once, so a view and
   * the node selected in it come together whichever is set first, and of nothing else, so what the reader
   * chose stays (#1773).
   */
  #change(name: keyof typeof CHOOSES): void {
    this.#changed.add(name);
    if (this.#changed.size > 1) return;
    queueMicrotask(() => {
      const options = this.#options();
      const next = Object.fromEntries([...this.#changed].map((each) => [CHOOSES[each], options[CHOOSES[each]]]));
      this.#changed.clear();
      this.#viewer?.update(next);
    });
  }

  readonly #themeChanged = () => {
    for (const listener of this.#themeListeners) listener();
  };

  /** What the attributes choose. */
  #options(): Partial<Options> {
    return {
      // Links name the element by its id, `case` when it has none (DX21).
      elementId: this.id || 'case',
      prefix: this.#prefix,
      language: this.getAttribute('lang'),
      view: this.getAttribute('view'),
      show: this.hasAttribute('show') ? namesIn(this.getAttribute('show')) : null,
      highlight: namesIn(this.getAttribute('highlight')),
      selected: this.getAttribute('selected'),
      outline: outlinePlace(this.getAttribute('outline')),
      narrowAt: 760,
      headings: false,
      wheelMoves: false,
      onSelect: (chosen) => this.#chosen(chosen),
    };
  }

  /** The reader chose a node: written to `selected`, and told to the page. */
  #chosen({ node, name, view }: Chosen): void {
    this.#reflecting = true;
    try {
      this.setAttribute('selected', name);
    } finally {
      this.#reflecting = false;
    }
    const detail: Record<string, unknown> = { id: node.id, identifier: node.identifier, name: node.name ?? null, kind: node.kind, selected: name, view: view.module?.id ?? null };
    if (node.sacm) detail.sacm = { ...node.sacm };
    this.dispatchEvent(new CustomEvent('af-select', { detail, bubbles: true, composed: true }));
  }

  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #page(): Page {
    const document = this.ownerDocument;
    const theme: Theme = {
      isDark: () => {
        const chosen = chosenTheme(this.getAttribute('theme'));
        return chosen === null ? (this.#darkQuery?.matches ?? false) : chosen === 'dark';
      },
      toggle: () => this.setAttribute('theme', theme.isDark() ? 'light' : 'dark'),
      watch: (listener) => {
        this.#themeListeners.add(listener);
        return () => this.#themeListeners.delete(listener);
      },
    };
    return { window: document.defaultView ?? window, document, root: this.#root, theme };
  }

  async #load(): Promise<void> {
    const loading = ++this.#loading;
    this.#viewer?.destroy();
    this.#viewer = null;
    const language = () => this.getAttribute('lang') ?? (this.ownerDocument.documentElement.lang || 'en');
    const src = this.getAttribute('src');
    if (src === null || src.trim() === '') {
      this.#frame.replaceChildren();
      return;
    }
    const document = this.ownerDocument;
    try {
      const url = new URL(src, document.baseURI).href;
      const [shared, read] = await Promise.all([style(), data(url)]);
      if (loading !== this.#loading) return;
      this.#root.adoptedStyleSheets = [shared];
      if (isUnread(read)) {
        refuse(this.#frame, read, language());
        return;
      }
      const named = await facesFor(document, read);
      if (loading !== this.#loading) return;
      this.#root.adoptedStyleSheets = [shared, named];
      this.#viewer = mount(this.#frame, read, this.#page(), this.#options());
    } catch {
      if (loading !== this.#loading) return;
      refuse(this.#frame, { refused: 'load' }, language());
    }
  }
}

/** Defines `<af-diagram>` unless the page has it already (DX12): another copy, or another major, keeps the first. */
export function define(registry: CustomElementRegistry = customElements): boolean {
  if (registry.get(TAG)) return false;
  registry.define(TAG, AfDiagram);
  return true;
}

define();
