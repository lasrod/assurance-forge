# Diagram export: SVG, and an interactive diagram for the web

**Authority: plan, decided.** This page says how Assurance Forge exports a
case's diagram, in two kinds: a static SVG, drawn with the canvas's own
geometry and split across files with GSN's off-diagram decorator where the
user asks; and an interactive diagram that a reader opens in a browser or
finds in a documentation site, with the glossary, descriptions and modules a
click away. Each decision below gives the options, the recommended answer
and the reasons, and says whether it is **settled** (by an earlier decision,
the standard or the rules of this repository), **proposed** (recommended
here, waiting for the user's word) or a **question for the user** (no answer
is obvious), and, once the user has answered, **decided**. The user decided
DX7, DX8, DX15, DX16, DX18 and DX24 on 5 December 2026, DX24 against the
recommendation, and the same day accepted every other proposed decision as
a set, DX20 with them as recommended. X1 to X7 are built. On 7 December
2026 the user accepted the choices of X5, X6 and X7 as proposed. What is decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
when the goals are done.

Tracked in issue #564 (the interactive export). The SVG export and its split
have no issue of their own; the off-diagram decision is #454. Written on
5 December 2026 against `main` at `6e0f0926`, from the code, the plans named
below, GSN v3 and the sources cited under
[what was learned](#what-was-learned).

## The need

In the user's words (5 December 2026): "SVG export with off-diagram decorator
should be done, but we should also support an export of an interactive
diagram where users can see glossary information etc. Here I am thinking that
such export should ask the user what to show and then different types of
exports are provided for the purpose of integrating it directly into
websites. It is intended to be in documentation websites or reports that are
web driven and not for old Word reports or PDFs. That export type we need to
plan out properly and do research on how to do. It needs to be easy to use
and follow best practices."

- **Milestone 1 named an SVG export** ([its plan](milestone-1-diagram.md),
  "SVG export from the render model"; the
  [Phase 0 plan](rust-rebuild-phase-0.md): "Layout runs in Rust and the
  frontend only draws, so the canvas and the SVG export share one
  geometry"). It was never built: the application has no export of the
  diagram at all.
- **The off-diagram decorator waits only for it.** #454 decided on
  19 September 2026 that the decorator is "an SVG export concern, not model
  data": when an export is split across several SVG files, it marks where
  each piece continues ([mapping record](../standards/sacm-gsn-mapping.md),
  "Off-diagram — an export split, not model data"; gap row 14 of the
  [gap report](../standards/sacm-gsn-metamodel-gaps.md)). The
  [coverage inventory](gsn-coverage.md) puts "SVG export, with the
  off-diagram decorator" fourth in its order of work.
- **Issue #564 asks for an interactive HTML diagram**, which the website also
  uses "in place of screenshots, so what the website shows is what the tool
  draws": one viewer, packaged as one file for File ▸ Export and as a script
  and a data file for a website whose Content-Security-Policy allows no
  inline script or style.
- **Plans already wait on the export.** The terminology plan underlines a
  term "in the diagram and the SVG export" (L5); the evidence plan leaves
  "the link in the SVG export" to EV12; the problem plan keeps problem marks
  out of it (PL6); the modular plan wants "one geometry for the canvas and
  the SVG export" (MX14).

## What exists

- **The render model** (`crates/af-layout/src/model.rs`): "positioned
  geometry that the canvas, hit testing and the SVG export all draw from", in
  CSS pixels at 100%. Nodes with their shape, text lines (each with its
  role, measured width, size and weight), term marks, decorators and an away
  element's compartment; edges with their points, arrowhead, ACPs and
  multiplicity ball; the bounds.
- **An SVG writer for looking at layouts**
  (`crates/af-layout/examples/common/svg.rs`), used by the gallery and the
  preview. Its own header says it "is not the SVG export, which is a later
  step and will be written from the same render model with the faces
  embedded. It draws only enough to judge the geometry." It names the faces
  by URL, not embedded. (Replaced by the export in X1.)
- **The canvas** (`ui/src/canvas/draw.ts`) draws the same model with
  Canvas2D and DATUM's colour tokens. A canvas is one bitmap: nothing in it
  is a node a screen reader or a search can find.
- **The faces.** The layout measures with DATUM's measured faces, which are
  IBM Plex Sans, Sans JP and Mono, unchanged (`testdata/fonts/README.md`),
  under the SIL Open Font License 1.1 with the Reserved Font Name "Plex".
  The Japanese faces are about 5.7 MB each. The test subsets are already
  renamed "AF Test Sans JP", because "a subset is a modified version under
  the SIL Open Font License, and 'Plex' is a Reserved Font Name".
- **A file the interface writes**: the review's Markdown export
  (`ui/src/review/reviewMarkdown.ts`, RR10) is made by the interface, written by the
  desktop and downloaded by the browser. An export of the diagram can follow
  the same path.
- **The C++ application** (`cpp` branch, `src/export/`,
  `docs/user-guide/export-a-diagram.md`) had File → Export → GSN SVG: the
  canvas's layout, the decorators, `gsn-*` CSS classes "so an exported
  diagram can be restyled for a report", and an evidence node wrapped in an
  `<a href>` to its location. It warned that an absolute location "carries
  your local directory layout into a document you are about to hand over",
  and emitted only `http`, `https`, `file` and `mailto` links. Its canvas and
  exporter were "separate renderers", kept in step by hand. It had no split,
  no embedded fonts (Arial named), and no interactive export.

## What the standard says about the off-diagram decorator

GSN Community Standard v3, §1:2.2.20 (p. 24), read from SCSC's copy on
5 December 2026: "GSN structures can become large and it is often convenient
to illustrate fragments of the argument structure in separate diagrams. To be
able to convey that the argument continues in, or is a continuation from, a
separate diagram an optional 'off diagram' decorator may be applied to
elements at the top or bottom of each diagram. Typically these will be goal
or strategy elements, and where used the element at the bottom of a diagram
should be repeated as an exact copy at the top of the related diagram. The
preferred off-diagram decorator is a shaded triangle spanning nominally
one-third of the edge in the direction of the off-diagram link."

Figure 1:2-12 (p. 25) draws goal G5 twice: as the bottom element of
"diagram y", with a shaded triangle on the right of its bottom edge, pointing
down and labelled "Diag. x"; and as the top element of "diagram x", with the
triangle on the left of its top edge, pointing up and labelled "Diag. y".

## What was learned

Researched on 5 December 2026. Each claim cites its source; a vendor's claim
that could not be checked is marked so.

### How other tools deliver diagrams to the web

| Tool | What it gives | What it needs | Learned |
|---|---|---|---|
| Mermaid | Text rendered to SVG in the reader's browser by `mermaid.js`, usually loaded from a CDN ([usage](https://mermaid.js.org/config/usage.html)) | The script; `securityLevel` decides whether clicks and HTML are allowed, `sandbox` renders in an iframe and loses tooltips and clicks | `accTitle` and `accDescr` become `<title>` and `<desc>` with `aria-labelledby` ([accessibility](https://mermaid.js.org/config/accessibility.html)): one name for the whole diagram, nothing per node. Its generated ids and page-wide styles have collided between diagrams on one page ([CVE-2026-50159](https://advisories.gitlab.com/npm/mermaid/CVE-2026-50159/)) |
| draw.io | PNG, SVG, PDF with the diagram's XML inside; an HTML export with zoom, pages, layers and tooltips ([export](https://www.drawio.com/doc/faq/export-diagram)) | The HTML export "requires JavaScript and an internet connection": its viewer is on draw.io's servers, self-hosted only by configuration ([embed options](https://www.drawio.com/doc/faq/embed-html-options)) | A viewer script plus a data attribute (`data-mxgraph`) is the pattern; a file that needs a vendor's server is not self-contained |
| Structurizr | A static site of the diagrams, "included into your website or hosted from a simple web server", with zoom, tooltips and navigation between views ([static site](https://docs.structurizr.com/export/static-site)); an iframe of its server ([iframe](https://docs.structurizr.com/server/diagrams/iframe-embed)) | A web server; the iframe needs a public or shared link | Navigation between views (here, modules) is expected |
| PlantUML | SVG with links and tooltips, `svgTitle` and `svgDesc` ([svg](https://plantuml.com/svg)) | Links work only when the SVG is inline in the page, not through `<img>` | A static SVG's links are dead in the most common embedding |
| Excalidraw | SVG or PNG with the scene inside, to be opened again ([export](https://docs.excalidraw.com/docs/@excalidraw/excalidraw/api/utils/export)); a read-only mode of the whole editor component | The editor bundle | The model inside a picture gives the model to everyone the picture reaches |
| Kroki | Images rendered by a server from text sent to it ([kroki.io](https://kroki.io/)) | A server: kroki.io unless self-hosted, which its Asciidoctor extension recommends for privacy ([self-hosted](https://docs.asciidoctor.org/kroki-extension/latest/self-hosted/)) | A safety case must not go to a third party to be drawn |
| bpmn-js | A viewer script, plain or navigable, and the standard XML file it imports ([walkthrough](https://bpmn.io/toolkit/bpmn-js/walkthrough/)) | The script; its licence requires its watermark to stay visible ([licence](https://bpmn.io/license/)) | The closest model: one renderer, a read-only viewer build, a data file. A licence travels into the reader's page |
| vega-embed | A viewer script and a JSON spec, with an interpreter for sites whose CSP forbids `eval` ([vega-embed](https://github.com/vega/vega-embed)) | The script | A versioned JSON spec and a CSP-aware viewer |
| gsn2x | GSN from YAML to SVG: a view per module, an architecture view linking to them, a complete view ([gsn2x](https://jonasthewolf.github.io/gsn2x/)) | Nothing at reading time | Linked SVGs between modules; no pan, zoom or details |
| AdvoCATE | Diagrams as JPG, PNG, SVG or PDF; tables as XLS, CSV or PDF ([user guide 1.4](https://ntrs.nasa.gov/citations/20220009664), pp. 310–312) | — | No HTML export |
| ASCE | Reports "in Word, PDF, or interactive HTML formats" ([product page](https://www.adelard.com/asce/); vendor's claim, not checked) | — | What its HTML does could not be read |
| NOR-STA, Socrates | Web applications where the case is edited and read ([SCSC tools list](https://scsc.uk/tools)) | An account on the service | No embeddable export found |

No GSN or assurance case tool found offers an embeddable, offline,
read-only viewer with details and keyboard access. Accessibility in the
diagram tools found stops at a title and description for the whole picture.

### Where the diagram goes

Every documentation system copies arbitrary files into the built site, so
each can host each form. They differ in how markup reaches a page, and
whether raw HTML is allowed.

| System | One HTML file in an iframe | SVG | Script and data (a custom element) | Plugin route |
|---|---|---|---|---|
| Docusaurus | File in `static/`, `<iframe>` in MDX ([static assets](https://docusaurus.io/docs/static-assets)) | `![]()` gives an inert `<img>`; an SVG import is inline | Lowercase tags pass through MDX ([MDX](https://docusaurus.io/docs/markdown-features/react)); the script through `scripts` with `type: 'module'` ([config](https://docusaurus.io/docs/api/docusaurus-config)) | A small React component |
| MkDocs (Material) | Files under `docs/` are copied; raw HTML passes through | `<img>`, or `<object>` in raw HTML | `extra_javascript` with `type: module` ([configuration](https://www.mkdocs.org/user-guide/configuration/)), the tag in the page | A `pymdownx.superfences` custom fence, as Material does Mermaid ([diagrams](https://squidfunk.github.io/mkdocs-material/reference/diagrams/)) |
| Sphinx, Read the Docs | `html_extra_path`, `.. raw:: html` ([configuration](https://www.sphinx-doc.org/en/master/usage/configuration.html)) | `.. image::` is an `<img>` | `html_js_files` with `{"type": "module"}`, the tag in `.. raw:: html` | A directive, as `sphinxcontrib-mermaid` ([repository](https://github.com/mgaitan/sphinxcontrib-mermaid)). Read the Docs sets no CSP by default ([security](https://docs.readthedocs.com/platform/stable/security-implications.html)) |
| Hugo | `static/` or a page bundle; raw HTML in Markdown is dropped by default (`unsafe = false`, [markup](https://gohugo.io/configuration/markup/)) | `<img>`; anything else through a shortcode | A shortcode emits the tag ([shortcodes](https://gohugo.io/content-management/shortcodes/)) | A shortcode or a code-block render hook, Hugo's own Mermaid recipe ([diagrams](https://gohugo.io/content-management/diagrams/)) |
| Antora, AsciiDoc | A `++++` passthrough ([pass block](https://docs.asciidoctor.org/asciidoc/latest/pass/pass-block/)) | `image::` is an `<img>`; `opts=interactive` an `<object>` ([SVG](https://docs.asciidoctor.org/asciidoc/latest/macros/image-svg/)) | Passthrough for the tag; the script through the UI's supplemental files ([playbook](https://docs.antora.org/antora/latest/playbook/ui-supplemental-files/)) | An Asciidoctor.js extension, as asciidoctor-kroki |
| GitHub Pages (Jekyll) | Works | Works | A `<script type="module">` in a layout or include | Includes; no HTTP headers can be set |
| A GitHub README | Not possible: iframes are stripped | Only as `<img>`, static ([markup](https://github.com/github/markup)) | Not possible: scripts, classes and ids are stripped | None |
| Confluence Cloud, SharePoint, Notion | An embed of a hosted page, from domains an administrator allows | An image, static | Not possible | Marketplace apps or administrator-deployed parts |
| Plain static hosting | Works | Works | Works | — |

How an SVG behaves depends on how the page includes it (MDN,
[SVG as an image](https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/SVG_as_an_image)):
through `<img>` or a CSS background, scripts do not run, external resources
(fonts included) do not load, and links and `<title>` tooltips do nothing;
through `<object>`, `<iframe>` or inline, they work. So a static SVG must
carry its fonts inside it, and its links are a bonus, not a feature to rely
on.

### What best practice asks

- **Accessibility (WCAG 2.2).** Draw with SVG elements, not a canvas, so each
  node can have a role, a name and the focus
  ([MDN, canvas accessibility](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API/Tutorial/Hit_regions_and_accessibility)).
  A static SVG takes `role="img"` with `<title>` and `<desc>` through
  `aria-labelledby` ([Scott O'Hara](https://www.scottohara.me/blog/2019/05/22/contextual-images-svgs-and-a11y.html));
  an interactive one must not, since `img` hides its children
  ([MDN, img role](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/img_role)).
  A goal structure is a tree, which the APG's tree view pattern serves: one
  tab stop, arrow keys within ([APG keyboard](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/),
  [tree view](https://www.w3.org/WAI/ARIA/apg/patterns/treeview/)). The
  focused node must not be hidden by a panel (2.4.11,
  [Focus Not Obscured](https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html));
  panning by dragging needs buttons too (2.5.7,
  [Dragging Movements](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements.html));
  buttons at least 24 px (2.5.8,
  [Target Size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html));
  a definition shown on pointing or focus must be dismissible with Escape,
  hoverable and persistent (1.4.13,
  [Content on Hover or Focus](https://www.w3.org/WAI/WCAG22/Understanding/content-on-hover-or-focus)).
  Diagrams are excepted from reflow (1.4.10,
  [Reflow](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html)), so an
  outline of the argument beside them is the text alternative. Motion
  follows `prefers-reduced-motion`; colours follow `forced-colors` with
  system colours ([Adrian Roselli](https://adrianroselli.com/2021/02/whcm-and-system-colors.html)).
- **Content Security Policy.** A strict policy blocks inline `<script>`,
  inline `<style>` and `style=""` attributes
  ([MDN, style-src](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/style-src);
  [web.dev, strict CSP](https://web.dev/articles/strict-csp)). A component
  meets it with a script file, styles in a constructed stylesheet adopted by
  its shadow root (as Lit does, [Lit styles](https://lit.dev/docs/api/styles/)),
  classes and presentation attributes in the SVG, never `style=""`. One HTML
  file can carry its own `<meta>` policy allowing only the hashes of its one
  script and one style, which also makes "no network" checkable. A `<meta>`
  policy can only add to the policy a server sends with the file: every
  policy must allow a resource, so a header that forbids inline script still
  blocks the hashed one
  ([CSP 3, multiple policies](https://www.w3.org/TR/CSP3/#multiple-policies)).
  A file opened from disk cannot `fetch` a JSON beside it
  ([MDN, CORS from file](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS/Errors/CORSRequestNotHttp)),
  so one file carries its data in a `<script type="application/json">`
  block, which is never run. The block ends at the first `</script` in it,
  whatever the JSON means
  ([HTML, restrictions for contents of script elements](https://html.spec.whatwg.org/multipage/scripting.html#restrictions-for-contents-of-script-elements)),
  so a case's text holding `</script>` or `<!--` would end or change it:
  the JSON is written with every `<` escaped as `\u003c`, which JSON reads
  back as the same character.
- **Isolation.** A shadow root keeps the host page's styles out and the
  diagram's in; custom properties cross it, so they are the theming API, and
  `::part` exposes chosen pieces ([MDN, ::part](https://developer.mozilla.org/en-US/docs/Web/CSS/::part)).
  Ids inside an SVG (markers, clip paths) are prefixed per instance. A custom
  element is defined once, guarded by `customElements.get`
  ([web.dev, custom elements](https://web.dev/articles/custom-elements-best-practices)).
- **Privacy and safety.** No CDN, font service or analytics. Text is set
  with `textContent`, never `innerHTML`
  ([OWASP DOM XSS](https://cheatsheetseries.owasp.org/cheatsheets/DOM_based_XSS_Prevention_Cheat_Sheet.html)),
  so a case's text cannot become script in a reader's page. A link from a
  case is allowed only with `https:`, `http:` or `mailto:`. A static SVG
  holds no `<script>`, no `on*` attribute and no `foreignObject`.
- **Fonts.** The OFL FAQ counts a subset web font as a modified version,
  "permitted by the OFL but would not normally allow the use of RFNs"
  (items 2.5 and 2.6, [OFL FAQ](https://openfontlicense.org/ofl-faq/)), and
  IBM Plex reserves "Plex" ([licence](https://github.com/IBM/plex/blob/master/LICENSE.txt)).
  A subset must be renamed and carry the copyright and the licence, as
  `testdata/fonts` already does.
- **Dark mode and print.** `color-scheme: light dark` with `light-dark()`
  ([web.dev](https://web.dev/articles/light-dark)); a print style that hides
  the controls and prints the whole diagram and the outline.
- **Links and versions.** A node is reached by a URL fragment, kept with
  `history.replaceState` so selection does not fill the back button
  ([MDN](https://developer.mozilla.org/en-US/docs/Web/API/History/replaceState));
  a fragment does not reach into a shadow root, so the element reads
  `location.hash` itself. The data carries a format version, with a JSON
  Schema ([2020-12](https://json-schema.org/draft/2020-12)); the viewer is
  versioned by SemVer and refuses a format it does not know.

## The export types

Three exports, all from one drawing (DX1, DX11):

| Export | What the user gets | For | Works offline, opened from disk | Strict CSP site | Interactive | Where it does not work |
|---|---|---|---|---|---|---|
| **Picture (SVG)** | `<case>.svg`, or one file per fragment when split (DX7) | A static figure: a README, a page that takes only images, a split for print | Yes | Yes, as `<img>` | No: links only when inline or in `<object>` | — |
| **Interactive page (HTML)** | `<case>.html`: the viewer, its styles, the subset fonts and the data in one file | Sending to a reviewer, attaching to a record, an `<iframe>` in a site, a hosted page that Confluence, SharePoint or Notion embeds by URL | Yes | Only where the server sends the `.html` with no CSP header or one that allows its hashes (an iframe does not escape the header served with the file; its own `<meta>` policy can only add to it), and the embedding page's `frame-src` allows it; otherwise the kit | Yes | A README; a site whose CSP header forbids inline script for every page |
| **Website kit (folder or .zip)** | `af-diagram-1.js` (the viewer as a module), `<case>.diagram.json`, the subset fonts, `<case>.svg` as the fallback, `index.html` to preview it, and `README.txt` with the snippet for each documentation system | Documentation sites: Docusaurus, MkDocs, Sphinx, Hugo, Antora, Jekyll, plain hosting; the website (#564); several diagrams on a page sharing one viewer | The preview needs a local server, as any page that fetches its data | Yes: `script-src 'self'`, `connect-src 'self'`, `font-src 'self'` and no inline style | Yes | A README; services without scripts |

**Recommended**: all three, in this order: the picture first (X1), then the
interactive page (X3), then the kit (X5). The interactive page is the one
most people need: it opens from disk, and in an iframe on any site that
serves it without a CSP header or with one that allows its hashes; the
common documentation hosts send none by default (Read the Docs sets none;
GitHub Pages cannot set one). A site that sends a strict CSP header with every file,
such as the website (#564), uses the kit, which needs no inline script or
style at all. The kit is also for sites that want the diagram in the page
itself. Plugins for each documentation
system (a MkDocs fence, a Sphinx directive, a Hugo shortcode, a Docusaurus
component) only emit the element and load the script; the kit's README gives
the snippet for each instead, and the Hugo shortcode as a file, since Hugo
drops raw HTML (DX18).

## The user's flow

**File ▸ Export ▸ Diagram as SVG…** and **File ▸ Export ▸ Interactive
Diagram…**, in the desktop and the browser. The desktop asks where to save;
the browser downloads. A split SVG and the kit are a `.zip` in the browser,
and a folder or a `.zip` in the desktop (DX17).

**Diagram as SVG…** asks:

1. **What to draw**: the diagram shown (the whole case, or the argument
   package shown), or every module as its own file.
2. **Split** (X2): none, or the nodes where the diagram continues in a
   diagram of its own (DX7), each fragment named (DX9).
3. **Look**: light or dark (DX5).

**Interactive Diagram…** asks two things, purpose first and then content:

1. **Where will it go?**
   - *A file to send or open* (the interactive page);
   - *A documentation site* (the kit), with the site's system chosen from a
     list so the dialog shows the right snippet, with Copy;
   - *A picture* (hands over to Diagram as SVG…).
2. **What readers can see**, each a checkbox with its default, remembered per
   user (not in the file) as the panels are:

| Shown | Default | What the reader gets |
|---|---|---|
| The argument as drawn | Always | Shapes, identifiers, names, statements, decorators, ACPs, balls, away compartments: what the canvas draws (DX2) |
| Element details | On | A panel on selection: identifier, name, statement, kind in GSN words, the undeveloped and uninstantiated marks |
| Descriptions | On | The element's description in the details panel |
| Glossary | On | Terms underlined (L5); a definition on focus or click, as a toggletip; a Glossary list under the Argument Navigator |
| Modules | On when the case has more than one argument package | Each package as a view of its own; an away element's compartment opens its module (M1); a view picker |
| Argument Navigator | On, the toolbar's button hiding it | The argument as the app's Argument Navigator shows it, beside or below the diagram: each node by its name and identifier, a chevron on each branch to collapse and expand it, the selection shared with the drawing both ways; the tree the keys walk (DX13), the text alternative, and what prints, every row shown. It replaces the outline, a nested list with each statement: decided by the user on 6 December 2026 ("It is easier to navigate and the details about elements exists anyway") |
| Evidence locations | Off | A Solution's location as a link, web addresses only (DX15) |
| SACM details | Off | Each element's SACM class and declaration beside its GSN kind, which the website's GSN/SACM switch needs (#564) |
| Problems | Off (DX16) | The problem list's errors and warnings on their nodes, as at the revision exported |
| Review findings | Off (DX16) | Open findings on their nodes, without reviewers' or agents' names |

The dialog shows the file's size before it is written (the fonts dominate,
DX3), and a line saying what it holds: "The export holds the case's text
shown above. It makes no network request." (in the interface's words, both
languages).

## Putting it on a site

The kit's `README.txt` carries these; the dialog shows the one chosen.

**No path starts at the site's root.** A site is often served under a
prefix (this repository's documentation lives under `/assurance-forge/`, a
Read the Docs site under `/en/latest/`), and a root-relative `/af/…` misses
it. So the viewer loads its fonts relative to its own file
(`import.meta.url`), and resolves `src` against the page, as a browser
resolves any relative URL. Each snippet then uses the system's own base-URL
helper where it has one (Docusaurus, Hugo, Jekyll); elsewhere the dialog
asks where the page sits in the site (`guide/case.md`) and writes a path
relative to the page, with as many `../` as the page is deep, counting the
extra level that directory URLs add (MkDocs' default `use_directory_urls`,
Sphinx's `dirhtml` builder). The examples below are for a page one folder
below the root.

- **Any site, or a page that takes an iframe** (one HTML file, put beside
  the page):
  `<iframe src="case.html" title="Safety case: <name>" loading="lazy" style="width:100%;height:70vh;border:0"></iframe>`.
  Confluence, SharePoint and Notion embed the same file by URL once it is
  hosted on a domain their administrator allows. The server must send it
  without a CSP header, or with one that allows its hashes (DX14).
- **MkDocs (Material)**: unpack into `docs/af/`; add
  `extra_javascript: [{path: af/af-diagram-1.js, type: module}]` to
  `mkdocs.yml`, which MkDocs makes relative for each page; in
  `docs/guide/case.md`, served at `guide/case/`, put
  `<af-diagram src="../../af/case.diagram.json"></af-diagram>`.
- **Docusaurus**: unpack into `static/af/`; add
  `scripts: [{src: baseUrl + 'af/af-diagram-1.js', type: 'module'}]` to
  `docusaurus.config.js`, with `baseUrl` the config's own; in the MDX page,
  `import useBaseUrl from '@docusaurus/useBaseUrl';` and
  `<af-diagram src={useBaseUrl('/af/case.diagram.json')}></af-diagram>`
  (to be tried in X5).
- **Sphinx and Read the Docs**: unpack into a folder of
  `html_static_path` (`_static/af/`), which Sphinx copies to `_static/` at
  the output's root; add
  `html_js_files = [("af/af-diagram-1.js", {"type": "module"})]` to
  `conf.py`, which Sphinx links relative to each page; in `guide/case.rst`,
  `.. raw:: html` with
  `<af-diagram src="../_static/af/case.diagram.json"></af-diagram>`, and
  `_static/af/case.diagram.json` in a page at the root (one more `../` with
  `dirhtml`).
- **Hugo**: unpack into `static/af/`; copy the kit's
  `layouts/shortcodes/af-diagram.html`, which loads the viewer and passes
  `src` through `relURL`, so the site's `baseURL` path applies; write
  `{{< af-diagram src="af/case.diagram.json" >}}` in the page.
- **Antora**: the viewer as a UI supplemental file, loaded from a head
  partial; the data as an attachment of the page's module, published under
  `_attachments/` beside its pages; the tag in a `++++` passthrough with
  `src="_attachments/case.diagram.json"` for a page at the module's root.
- **GitHub Pages (Jekyll)**: the files under `af/`; in the layout,
  `<script type="module" src="{{ '/af/af-diagram-1.js' | relative_url }}"></script>`;
  in the page,
  `<af-diagram src="{{ '/af/case.diagram.json' | relative_url }}"></af-diagram>`,
  so the repository's path applies.
- **Plain hosting**: the files under `af/`, and both paths relative to the
  page: `<script type="module" src="../af/af-diagram-1.js"></script>` and
  `<af-diagram src="../af/case.diagram.json"></af-diagram>`.
- **A GitHub README**: `[![The argument](docs/case.svg)](https://…/case.html)`,
  the picture linking to the interactive page.

## What stays out

Nothing leaves the machine: an export is a file the user chose to write
(ARCHITECTURE, Goal 2). What goes into that file is the user's choice, and
the defaults are for a file that will be published.

- **Never in an export**: the file's path and name on disk (the export is
  named from the case's name, which the dialog shows); the user's name for
  reviews; review packets, their JSON and anything else behind View ▸
  Development mode (DL18, "not shown to users"); proposals; the recovery
  copy; agents and their activity; the selection, review request marks and
  other editor state; tagged values other than those the view reads; any
  element the diagram does not draw (the SACM file is not embedded, unlike
  draw.io's and Excalidraw's model inside the picture).
- **Off unless chosen**: evidence locations, which can carry a local
  directory layout (the C++ application's warning) and point at documents a
  reader should not reach; problems and review findings (DX16), which are the
  editor's state at a revision (PL6) and the review's, kept in the review
  report and never in the case (ARCHITECTURE, Files); SACM details.
- **Stamped in**: the generator's version, the data format's version and the
  case's name; not the date or the user.

## How the website uses it

Issue #564's website builds three things on the viewer: a diagram a visitor
explores, a walk-through that grows an argument a step at a time, and a
switch between an element's GSN view and the SACM element beneath it. The
kit's element answers each (DX12):

- `src` names the data; several elements share one copy of the viewer.
- `show="G1 S1 G2"` (identifiers) draws only those elements and the lines
  between them, at their places in the whole layout, so moving from one
  subset to the next adds elements without moving the others ("without
  jumping").
- `highlight="G2"` marks elements; `selected` reads and sets the selection;
  an `af-select` event tells the page.
- The colours are custom properties, so the website's theme applies.
- With SACM details in the data, each element carries its SACM class and
  declaration, which the page shows beside the GSN view.

The website's build must not depend on DATUM, which never enters CI. The
measured faces are IBM's own files, unchanged, so the build takes them from
IBM's published packages and checks them against the SHA-256 recorded in
`testdata/fonts/README.md` (DX19). The example cases' files are made by a
command that CI runs and checks against what is committed in `docs/af/`,
where the website copies them (X6).

## Decisions

| | Question | Options | Recommended | Why | Status |
|---|---|---|---|---|---|
| DX1 | **Where the SVG is drawn** | (a) in Rust, from the render model, in `af-layout`; (b) in the interface, from the render model; (c) from the canvas | (a): a drawing of the render model as an SVG tree, written as XML; the gallery's writer replaced by it | "The canvas and the SVG export share one geometry" (Phase 0); "SVG export in `af-layout`" (ARCHITECTURE, planned additions). The C++ application's two renderers drifted. Rust also makes it testable without a browser and usable by a command (X6) | Settled |
| DX2 | **What the SVG draws** | Everything the canvas draws of the argument: shapes, texts, decorators, lines, arrowheads, ACPs, balls and labels, away compartments, term underlines (L5); not problem marks (PL6), selection, hover, review request marks or proposal outlines | As listed | L5 and PL6 decided it: the export is the argument, not the editor's state | Settled |
| DX3 | **Text and fonts** | (a) text as text, with the measured faces subset to the characters used, renamed ("AF Export Sans", "AF Export Sans JP", "AF Export Mono"), embedded as WOFF2 `data:` URLs, the copyright and the OFL in the file; (b) the whole faces embedded; (c) text as outlines; (d) the faces named, not embedded | (a). Decided by the user on 5 December 2026 (accepted as a set) | The layout measured with these faces, so any other face overflows its box. Through `<img>` no external font loads (MDN). The Japanese faces are 5.7 MB each, so whole faces are out (b). Outlines (c) lose search, selection, copying and screen readers. A subset is a modified version and "Plex" is reserved (OFL FAQ 2.5, 2.6), as `testdata/fonts` already does. The subsetting runs in the pure core: a crate that builds for `wasm32-unknown-unknown`, chosen in X1. In the browser it is loaded only on export: decided by the user on 6 December 2026. WOFF2's Brotli encoder, the subsetter and the `.zip` added 0.9 MB (0.45 MB gzipped) to the module the web application starts with, so they are a WebAssembly module of their own, `af-export-wasm`, which the worker fetches the first time someone exports; the core draws the file and the module embeds its faces. One implementation, `af-export`, behind its `pack` feature; the desktop is native and packs at once | Decided |
| DX4 | **Accessible SVG** | `role="img"`, `<title>` (the case's name and the view's), `<desc>` (counts: goals, strategies, solutions, undeveloped goals), `aria-labelledby`; each node a `<g>` with a stable id and its own `<title>` (identifier and name); `lang` from the export's language | As listed. Decided by the user on 5 December 2026 (accepted as a set) | The static form is a picture (O'Hara); per-node titles serve the forms where it is inline or in `<object>` | Decided |
| DX5 | **The SVG's look** | (a) light, with each colour a class whose rule is `var(--af-…, <value>)` inside the file; a dark export chosen in the dialog; (b) follows the reader's `prefers-color-scheme` | (a). Decided by the user on 5 December 2026 (accepted as a set) | A figure in a report or README keeps the look it was given. A page that inlines the SVG can still set the custom properties. The values come from DX20 | Decided |
| DX6 | **What one export draws** | (a) the diagram shown: the whole case, or the argument package shown; (b) every argument package, a file (SVG) or a view (interactive) each | (a), and (b) as a choice; the interactive export carries every view when Modules is on. Decided by the user on 5 December 2026 (accepted as a set) | What the user sees is what they export; a modular case read on the web needs its modules, which the canvas opens from an away element's compartment (M1) | Decided |
| DX7 | **How a split is chosen** | (a) the user picks, in the dialog, the nodes where the argument continues in a diagram of its own (a goal or a strategy, §1:2.2.20 "typically"); each fragment holds a chosen node and what is under it down to the next chosen node; (b) automatically, to fit a page size; (c) at a depth the user gives; (d) at each argument package | (a), with the diagram drawn in the dialog and the nodes clicked; (b) later if wanted. Decided by the user on 5 December 2026 | (a) is what §1:2.2.20 describes and what an author does by hand; it keeps each cut meaningful. (b) is an algorithm of its own and cuts mid-argument. (c) is crude. (d) is excluded by #454: a package is a module, reached by an away goal | Decided |
| DX8 | **Whether the split is remembered** | (a) not kept: chosen at each export; (b) kept per user and per case in the application's storage, as panel layout is, never in the file; (c) kept in the SACM file | (b). Decided by the user on 5 December 2026, with DX7 | #454: "nothing is stored in SACM or the project", and "an export split is regenerated rather than exchanged". A report made again after an edit should not need the cuts chosen again. A cut whose node is gone is dropped and said so | Decided |
| DX9 | **How the decorator is drawn** | As §1:2.2.20 and Figure 1:2-12: the bottom element of a fragment gets a shaded triangle a third of its bottom edge wide, at its right, pointing down, labelled with the name of the fragment it continues in; that element is repeated as an exact copy at the top of that fragment, with the triangle a third of its top edge wide, at its left, pointing up, labelled with the fragment it comes from. Fragment names are given by the dialog in the interface's language ("Diagram 2"), editable, and sent to the core as text, as New Case sends its names; files are `<case>-<n>.svg`. A new `Decorator::OffDiagram` in the render model, laid out and checked by `af_layout::check` (the triangle and its label on no other node or line); the canvas never asks for it | As listed. Decided by the user on 5 December 2026 (accepted as a set) | The standard's preferred symbol, placed as its figure places it. The core sends no sentences: the label is text the interface gave | Decided |
| DX10 | **What a fragment holds when the argument is not a tree** | A context, assumption or justification of the cut node goes with it into its fragment; a node with a second parent in another fragment is drawn where its first parent is and repeated, with the decorator, under the other; a challenge goes with what it challenges | As listed, checked on the gallery's `shared-support` and `attachments` fixtures. Decided by the user on 5 December 2026 (accepted as a set) | §1:2.2.20 repeats the element at the cut, and §1:2.2.2 allows several parents. Each element is drawn whole in exactly one fragment | Decided |
| DX11 | **How the interactive viewer draws** | (a) the viewer builds SVG from the render model in TypeScript, a second renderer; (b) the data carries the drawing of DX1 as an SVG tree (element, attributes, children) and the viewer builds it with `createElementNS`, adding behaviour: pan, zoom, focus, selection, details, toggletips; (c) the viewer reuses the canvas's `draw.ts` | (b). Decided by the user on 5 December 2026 (accepted as a set) | One drawing for both exports, made where the geometry is. The viewer stays small and has no drawing code to drift. Building with `createElementNS` and `textContent` passes a site's Trusted Types without a policy, which parsing an SVG string does not. A canvas (c) is one bitmap to a screen reader. #564 said the data is "the diagram the core already lays out"; (b) is that, drawn | Decided |
| DX12 | **The element** | `<af-diagram>`, an ES module defining it once (guarded); attributes `src`, `view` (an argument package), `show`, `highlight`, `selected`, `outline` (`beside`, `below`, `none`), `theme` (`auto`, `light`, `dark`), `lang`; `src` resolved against the page and the fonts against the viewer's own URL (`import.meta.url`), so no path assumes the site's root; the event `af-select`; colours as `--af-*` custom properties; parts for the toolbar, details and outline; a shadow root with its styles adopted, not inlined; ids prefixed per instance | As listed; the attribute list is #564's. Decided by the user on 5 December 2026 (accepted as a set) | #564's list, and the isolation and theming the research found missing in Mermaid. The tag name stays `af-diagram` across minor versions; a second major would be `af-diagram-2` only if two must share a page | Decided |
| DX13 | **Reading the argument without a mouse** | The Argument Navigator beside the diagram is one tab stop, a tree (`tree`, `treeitem`, `aria-level`, `aria-expanded`, `aria-selected`) in the argument's order, as the app's Navigator nests it (a second parent's child a reference, SP8), its rows the app's, every branch expanded at first; Up, Down, Home and End move, Left and Right collapse and expand or go to the parent or the first child, Enter or Space select, Escape closes a toggletip; the row's node is ringed in the drawing and panned into view clear of the details; the selection is shared with the drawing both ways, a node selected there or by a link (DX21) expanding the rows above its row and scrolling it into view; collapsing a row changes nothing in the drawing; the drawing is a region of its own, one tab stop, whose arrows pan and whose `+` and `-` zoom; buttons for zoom in, out, fit and pan; focus visible at 2 px with 3:1 contrast; motion off under `prefers-reduced-motion`; system colours under `forced-colors` | As listed. Decided by the user on 5 December 2026 (accepted as a set), with the tree in the drawing and an outline beside it; the tree moved to the Argument Navigator, which replaces the outline, decided by the user on 6 December 2026 | WCAG 2.2 AA (2.1.1, 2.4.7, 2.4.11, 2.5.7, 2.5.8, 1.4.13), and #564: "reach every element by keyboard, and read the argument as an outline" | Decided |
| DX14 | **CSP and no network** | The interactive page carries `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'sha256-…'; style-src 'sha256-…'; font-src data:; img-src data:">` and its data as a JSON data block. That data is written with every `<` as `\u003c`, every `>` as `\u003e` and every `&` as `\u0026`, and U+2028 and U+2029 as `\u2028` and `\u2029`, so no text of the case can end the block (`</script>`), open a comment in it (`<!--`) or break a reader that treats it as script; the viewer reads it with `JSON.parse` of the block's text. The `<meta>` policy only adds to a CSP header the server sends with the file, so the page works where the server sends none or one that allows its hashes; a site that sends a strict header for every file uses the kit. The kit needs only `script-src 'self'`, `connect-src 'self'` and `font-src 'self'`: no inline script, style or `style=""`, fonts loaded from files beside the viewer, the data fetched from `src` and nothing else | As listed; that adopted stylesheets need no `'unsafe-inline'` is checked in Chromium, Firefox and WebKit in X3. Decided by the user on 5 December 2026 (accepted as a set) | #564: "it loads nothing from the network", and the website's CSP. A policy in the file makes the promise enforced, not only kept | Decided |
| DX15 | **Evidence locations** | (a) never; (b) offered, off by default: a location that is an `https:`, `http:` or `mailto:` address is a link with `rel="noopener noreferrer"`; a path is shown as text, never a link; (c) on by default | (b). Decided by the user on 5 December 2026 | EV12 kept opening a location in the application for a step of its own, because a location arrives in a file the user may not have written. A reader's browser following a web address is not the application opening it, but a path would publish the author's disk layout, and a `file:` link resolves on nobody else's machine | Decided |
| DX16 | **Problems and review findings** | (a) never in an export; (b) offered, off by default, from the revision exported: problems on their nodes with their codes' meanings, open findings with their guidelines, without reviewers' or agents' names; (c) problems only | (b), in a late step (X7). Decided by the user on 5 December 2026 | A published diagram usually shows the argument, not its work in progress (PL6 kept marks out of the SVG). An internal review site may want both. Names are personal data and stay out. Review packets and agent data never go (DL18) | Decided |
| DX17 | **Files the export writes** | Desktop: one file, or a folder or a `.zip` for a split or a kit, chosen in the save dialog; browser: one file, or a `.zip`. Bytes made by the core and the interface; written by the shell (`af-files` `write_whole` in the desktop, a download in the browser) | As listed. A folder on the desktop: `.zip` only for now, decided by the user on 6 December 2026 | Pure crates do no I/O; the review's Markdown already goes this way | Settled |
| DX18 | **Plugins for documentation systems** | (a) none: the kit's README gives each system's snippet, and the Hugo shortcode as a file; (b) the viewer published to npm as well, at versioned URLs; (c) plugins published for MkDocs and Sphinx (PyPI) and Docusaurus (npm) | (a) now; (b) and (c) only when users ask. Decided by the user on 5 December 2026 | Each plugin only emits the tag and loads the script, so it adds little to a snippet, and each is a package to publish, version and keep working | Decided |
| DX19 | **The website's diagrams** | (a) made by a command in CI from the example cases, with IBM's own Plex files checked by hash; (b) exported by hand from the application and committed to the website | (a). Decided by the user on 5 December 2026 (accepted as a set) | #564: "the build also gives the viewer script and, for the example cases, their data files". DATUM never enters CI; the faces are IBM's, unchanged | Decided |
| DX20 | **What of DATUM an export carries** | (a) the colour values the diagram uses (a handful of fills, strokes and text colours, light and dark) copied as the defaults of the `--af-*` properties, and the Plex subsets (OFL); no DATUM code, stylesheet, component or token file; (b) a neutral palette of the viewer's own, not DATUM's; (c) no colours: everything from the host page | (a). Decided by the user on 5 December 2026 (accepted as a set) | #564: "an exported file is given away. The viewer should need only token values and the fonts." An export goes to third-party sites, and DATUM's licence is tied to Assurance Forge, so the export stays free of DATUM: only the values the diagram draws with, which a host page can override. The faces are IBM's, under the OFL. A test fails if the viewer bundle imports anything of DATUM's | Decided |
| DX21 | **Links to a node** | `#<element id>.<GSN identifier>` (the element's `id` attribute, default `case`), else the SACM id where there is no identifier or it is shared; selection writes it with `replaceState`; opening a link selects and pans to the node, opening its module | As listed. Decided by the user on 5 December 2026 (accepted as a set) | Readers cite identifiers, and a page may hold several diagrams. An identifier can be renumbered, but the SACM id is meaningless to a reader | Decided |
| DX22 | **The data's version** | `{"format": "af-diagram", "version": 1, …}`, with a JSON Schema in `docs/reference/`; the viewer's file names its major version (`af-diagram-1.js`), reads every minor of its major, ignores fields it does not know, and refuses another major with a message in the diagram's place | As listed. Decided by the user on 5 December 2026 (accepted as a set) | #564: "the data's shape gets a version number, since the website and saved exports both depend on it" | Decided |
| DX23 | **The viewer's words** | The viewer's own labels (Fit, Zoom in, Outline, Details, the GSN kinds) are its frontend's, in English and Japanese, in the export's language unless the element's `lang` says otherwise; the data carries codes (kinds, marks) and the case's text, never sentences from the core | As listed | The core sends codes, not sentences | Settled |
| DX24 | **Where it comes in the order of work** | (a) X1 and X2 next, after the performance fixes in hand, ahead of modular M4; then X3 to X5; (b) after modular M4 to M6, as the coverage inventory's order says; (c) the interactive export first | (b): X1 and X2 after modular M4 to M6, then X3 to X7. Decided by the user on 5 December 2026; this page had recommended (a) | The coverage inventory's order stands: modules first. The interactive export builds on the SVG's drawing, so it follows X1 | Decided |

## The pieces

| Piece | Where |
|---|---|
| The SVG tree of a render model (DX1, DX2, DX4, DX5), replacing the gallery's writer; `Decorator::OffDiagram` and the layout of fragments (DX9, DX10), with their checks | `af-layout` (`svg`, `model`, `check`) |
| A new crate: the export options, the fragments of a split, the font subsets (DX3), the SVG file, the viewer's data (the drawing, each element's details from the GSN view, the glossary, the evidence register, the modules) and its JSON Schema (DX22). Pure, built for `wasm32-unknown-unknown`, tested alone | `af-export` (new) |
| `Core::export_svg` and `Core::export_diagram`, returning bytes and file names; TypeScript bindings | `af-api` |
| Pass-through | `af-wasm`, `af-desktop` |
| The viewer: the element, pan and zoom, the Argument Navigator, details, toggletips, modules, deep links, print and themes. TypeScript with no dependency on React or DATUM, built as one ES module; MIT, the repository's licence | `viewer/` (new, a package of its own) |
| The dialogs, the assembly of the interactive page (the viewer, its hashes, the data block) and of the kit and its `.zip`, the snippets | `ui/src/export/` |
| The command that makes the website's files (DX19) | `ui/website/files.mjs`, with the core's half an example of `af-api` (X6, decided by the user on 7 December 2026, accepted as proposed; the pieces had it an example of `af-export`) |
| The mapping record's off-diagram section, the conformance and capability matrices' rows (GSN3-CORE-012, AF-GSN-013), the coverage inventory, a user guide page "Put a diagram on your documentation site" | `docs/` |

## How it is tested

- **The SVG** (`af-layout`, `af-export`): every gallery fixture written and
  read back as XML; every node's id present once; no `<script>`, `on*`,
  `foreignObject` or external reference; every character drawn present in an
  embedded face; `af_layout::check` on every fragment. The gallery's
  `index.html` shows the exported SVGs beside its own, and `pnpm verify`
  compares the exported SVG in an `<img>` with the canvas's screenshot.
- **The split**: on the gallery's fixtures with cuts chosen by the test,
  every element drawn whole in exactly one fragment, each cut repeated at the
  top of its fragment, each decorator naming a fragment that exists.
- **The viewer** (`viewer/`, unit tests and Playwright in Chromium, Firefox
  and WebKit): the interactive page opened from `file://` and from a server
  that sends a strict CSP header; two diagrams on one page; the request log
  holds nothing but the page (one file) or the viewer, the data and the
  fonts (kit); keyboard-only walks of the tree; an axe-core scan with no
  violations; `prefers-reduced-motion`, dark and forced colours; a case text
  holding `<script>` and a `javascript:` location shown as text. In the one
  file, a case whose texts hold `</script>`, `</SCRIPT >`, `<!--`, `&`,
  U+2028 and U+2029 opens, draws every node and shows each text exactly as
  written; the data block holds no raw `<`. The kit is served under a path
  prefix (`/prefix/guide/case/`), and the snippets of each system are tried
  there, so a path that assumes the site's root fails.
- **DATUM stays out**: a test fails when the viewer's bundle imports from
  `@datum-ui` or `ui/src/design`.
- **The website's files** (X6): CI makes them again and compares them with
  `docs/af/`, byte for byte; a face fetched, kept or handed in that is not
  the one pinned is refused; the build installs nothing of DATUM.
- **Size and speed**: the interactive page of the 2,000-node and 5,000-node
  cases of the responsiveness plan opened, fitted and walked by keyboard
  within budgets added to `ui/scripts/budgets.mjs`.
- **Interface**: the dialogs in both shells and both languages, checked in
  the running application as interface changes are.

## The goals

As decided:

- [x] **X1. Diagram as SVG.** The diagram shown, light or dark, with the
      faces subset and embedded (DX1 to DX6, DX17); File ▸ Export ▸ Diagram
      as SVG… in both shells; the gallery writes through it. Every module as
      a file of its own.
      **Built on** 5 December 2026: `af-layout`'s `svg` draws the render
      model as the canvas does, and the new crate `af-export` subsets the
      faces to the characters drawn (with the ligatures and kerning pairs
      shaping used, so a subset measures every line as the layout did),
      writes them as WOFF2 with the OFL in the file's `<metadata>`, and
      zips several files; `Core::export_svg` names the file after the
      case's file (`brake.svg`, or `brake.zip` of `<module>.svg`), fills the
      title and description from the interface's words, and refuses while a
      proposal is shown (AF-EXPORT-002). The ground is drawn as the canvas's
      ground colour, without its dots. The desktop writes a `.zip` for every
      module; a folder is not offered yet (`.zip` only for now, DX17). In
      the browser the faces are embedded by `af-export-wasm`, fetched on the
      first export (DX3, 6 December 2026): the module the application
      starts with is main's and the drawing's, without Brotli, the
      subsetter or the `.zip`.
- [x] **X2. The split, with the off-diagram decorator** (DX7 to DX10): the
      dialog's cuts, kept per user and case; a fragment per file; GSN3-CORE-012
      to supported in render.
      **Built on** 6 December 2026: `af_export::split` makes the fragments
      of the diagram shown from the cuts, each node drawn whole in its home
      fragment; `af-layout` draws `Decorator::OffDiagram` (a shaded
      triangle a third of the edge on the straight part of the shape, its
      label below a down triangle, right-aligned, and above an up one,
      left-aligned), lays the fragment out around it, and `check` reports a
      triangle or label on another node or line (`off_diagram_overlaps`).
      `Core::export_svg` takes `split` (the first fragment's name, then each
      cut's node and name) and writes `<case>.zip` of `<case>-<n>.svg`, the
      title `{title} ({fragment})` in the interface's words. It refuses a
      node that cannot be cut at (AF-EXPORT-009) and a split with every
      module (AF-EXPORT-010). The dialog draws the diagram with the nodes it
      may be cut at, clicked to cut, beside a filtered list of them, and the
      files with their names; the cuts are kept in the browser's or the
      webview's storage by the case's file name and its
      AssuranceCasePackage id, then by the package shown, for the latest 50
      cases, and a cut whose node is gone is dropped and said so. Cuts are
      at goals and strategies another node of the diagram supports, not
      away elements; fragments are numbered in the argument's order. A
      context, assumption or justification shared with another fragment
      is drawn there plainly, without the decorator: it does not continue
      anywhere.
- [x] **X3. The interactive page** (DX11, DX13, DX14, DX21 to DX23): one
      file, the argument as drawn, details, the Argument Navigator (an
      outline when X3 was built), keyboard, pan and zoom,
      light and dark, print; File ▸ Export ▸ Interactive Diagram… with "A
      file to send or open". The data block escaped as DX14 says, with the
      closing-tag test under [how it is tested](#how-it-is-tested).
      **Built on** 6 December 2026: `af_export::page` makes the page of the
      diagram shown, `<case>.html`: the data
      (`{"format": "af-diagram", "version": 1, …}`, its schema in
      [`docs/reference/af-diagram-1.schema.json`](../reference/af-diagram-1.schema.json))
      holds the drawing of X1 as an SVG tree, each node's identifier, texts,
      kind as a code, marks, module and bounds, and the outline the Argument
      Navigator nests; the data block is escaped as DX14 says; the style
      holds the faces as WOFF2 `data:` URLs, the colours of light and dark as
      `--af-*` properties (system colours under `forced-colors`), the
      drawing's class rules and the viewer's; and the policy is DX14's, with
      the SHA-256 of the one script and the one style. `Core::export_page`
      draws it, refused as an SVG is (AF-EXPORT-001, 002, 006) and for a
      viewer that could end its own element or open a comment
      (AF-EXPORT-011); `af_export::pack` embeds the faces and writes it, in
      the desktop at once and in the browser in `af-export-wasm`. The viewer
      (`ui/src/viewer/`, no React and nothing of DATUM) builds the drawing
      with `createElementNS` and text nodes, and only the elements and
      attributes a drawing has; the Argument Navigator beside it is one tab
      stop, a tree of the outline's rows (`treeitem`, `aria-level`,
      `aria-posinset`, `aria-setsize`, `aria-expanded`, `aria-selected`),
      each a node's name and identifier as the app's Navigator shows it,
      sharing the selection with the drawing both ways (as amended on
      6 December 2026: X3 built the tree in the drawing, with an outline of
      links and statements beside it); Enter shows the details, Escape
      closes them; the focused node is moved into view; the buttons zoom,
      fit and pan, the pointer drags, the wheel zooms and pans as on the
      canvas (#1318: a mouse's wheel zooms about the pointer, a touchpad's
      scroll pans, Shift and the wheel pan sideways, Ctrl or ⌘ with the
      wheel zooms; the rule imported from `ui/src/canvas/wheel.ts`, which
      imports nothing, as `ui/src/i18n/problems.ts` is imported, so a test
      fails if it does), and the drawing's own arrows pan; Dark follows the reader's choice
      until pressed; print hides the controls and prints the whole drawing
      and the Navigator, every row shown; `#case.G1` selects and shows its
      node, expanding the rows above it, and selection writes it
      with `replaceState`. Its words are English and Japanese. The browser
      tests open the file from disk in Chromium, Firefox and WebKit: the
      policy holds and refuses a style, a script and an image put in later,
      nothing is requested but the file, and a stylesheet adopted by a shadow
      root applies without `'unsafe-inline'` (the open question of DX14,
      answered for the kit).
      Choices of this step that no decision above makes, **proposed**: the
      page is put together in the core (`af_export::page`), the interface
      handing in the viewer built as one classic script and its style, where
      [the pieces](#the-pieces) put it in `ui/src/export/`, so the hashes and
      the escaping are tested in Rust and the desktop writes the page without
      sending the faces back to the page; the viewer lives in `ui/src/viewer/`,
      built by a Vite plugin and loaded on the first export, not yet a
      `viewer/` package, which the kit (X5) can make it; the page mounts the
      viewer on `<div id="case">` with the page's own style, no custom
      element or shadow root, which are the kit's (DX12); the faces' licence
      is an HTML comment in the head; ids in the drawing are prefixed with
      the element's id; the focus ring and the selection are rectangles the
      viewer draws round the node's bounds; Left collapses a row and Right
      expands it (that a collapsed row's nodes went faint in the drawing
      was replaced on 6 December 2026: collapsing changes nothing there, as
      in the app); Enter and Space select; `+` and `-` zoom; nothing moves
      by animation, so reduced motion holds; the look is the reader's with
      a Dark button, not chosen in the dialog; the drawing comes first,
      then the details and the Argument Navigator on the right, below on a
      narrow screen, the order they are seen in, so the details are one
      stop back from the tree; where the panes are below the drawing, the wheel scrolls
      the page and Ctrl or ⌘ with it zooms; a node whose SACM id is
      another node's identifier has no link of its own, since the identifier
      is read first; the dialog offers "A file to send or open" and "A
      picture", which opens Diagram as SVG…, and neither the documentation
      site (X5) nor what readers can see (X4) nor the file's size; a link to
      no node is said in a status line; the viewer, when it could not be
      loaded, is refused as the export module is (AF-EXPORT-007). The
      choice of a file or a picture went with U6 of the UI text plan
      (UT9, decided by the user on 6 December 2026): the dialog keeps only
      what readers can see, and the status line says what was written.
- [x] **X4. What readers can see**: descriptions, the glossary's toggletips
      and list, modules as views with the compartment opening its module,
      SACM details; each a checkbox of the dialog.
      **Built on** 6 December 2026: the dialog's "A file to send or open"
      has a checkbox for each, a short label and no sentence beside it, and
      no paragraph under the choice of where it will go either (the user's
      rule of 6 December 2026); the line saying what the file holds stays,
      as this page decides it. Each has the default of the table above,
      kept per user in the browser's storage, never in the file;
      Modules is offered only for a case of more than one argument package.
      `Core::export_page` takes them as `PageReading` and the data carries
      each only when chosen (DX22, the schema updated): a node's `statement`
      for Descriptions; for the Glossary, the glossary's terms the views use,
      in its order (`glossary`: id, kind, name, value, definition in the
      export's language), and on each node the `terms` it uses, with the
      statement's UTF-16 range and the area the drawing underlines; for the
      SACM details, `sacm` with the class and the declaration (none for an
      element that has none); for Modules, `modules`, each other argument
      package as a view of its own (`module`, `title`, `drawing`, `nodes`,
      `outline`), the view shown first carrying its `module` when it is one,
      and on a node `opens`, the package it opens, the element it selects
      there and the areas that open it. The faces hold the characters of
      every view. The viewer shows a picker, "Diagram", when there is more
      than one view; the away compartment opens its module with the cited
      element selected, a module reference's tab and identifier open its
      module, and the details of either have an "Open module" button; a
      link to a node another view holds opens that view (DX21). A term is a
      button in the details' description and an area over the drawing; its
      definition is one toggletip, said as it opens (`aria-live`), shown on
      hover after 300 ms, kept while the pointer is on the term or on it,
      pinned by a click or Enter, closed by Escape without moving the focus
      or by a click elsewhere (WCAG 1.4.13); the Glossary list is a pane
      under the Argument Navigator with a button that hides it, and prints. Words in
      English and Japanese. The browser tests open the files from disk in
      Chromium, Firefox and WebKit: each option on and off, the toggletip by
      keyboard and pointer, a module opened by its compartment, the picker,
      the button and a link, and no request and no breach of the policy.
      Since #1190 the data says the language (WCAG 3.1.2) of a node's name,
      statement, row label and evidence locations, of a term's name and
      definition, and of the case's and a module's name in a title
      (`titleParts`, which make the title); the viewer marks each with it,
      and its own words with theirs. Data written before says none of
      these, and the viewer claims none.
      Choices of this step that no decision above makes, **proposed**:
      Descriptions is the element's description as the view draws it (T3,
      the app's "Description"), shown in the details, now labelled
      Description; off, the data carries no statement and the drawing still
      shows it, since the argument as drawn is always there, and a row of the
      Navigator of a node with no name says nothing beside its identifier;
      the Element details and the Argument Navigator are not checkboxes,
      they are always on; the glossary lists only the terms the views use; a
      term is reached by keyboard in the details' description, and read in
      the Glossary list, not in the tree; a contract reference opens nothing (R15); a node drawn as
      another package's element (A6) opens that package with itself
      selected; the picker clears the page's link; a link names an element
      whose identifier away elements share (they repeat it, Table 1:4-1),
      where X3 left it without one, and an identifier modules share names
      the one of the view the page shows, else none; the SACM details are the class, the
      declaration and the SACM id, in the reader's monospace, and the
      glossary's names and definitions in the reader's own face, since the
      faces carry only what is drawn; Modules is on by default when offered,
      and a module whose text shapes beyond what a subset carries refuses
      the page as it refuses Diagram as SVG… of every module (AF-EXPORT-006).
      **The Argument Navigator**, decided by the user on 6 December 2026:
      the page's outline is replaced by the Argument Navigator, the toolbar's
      Outline button its toggle, named in the app's words ("Argument
      Navigator", 論証ナビゲーター). Its rows are the app's: the outline's
      rows in the argument's order, a node by its name, or its statement
      where it has no name (the data's `label`, written whatever is
      chosen, since Descriptions is the details'), with its identifier after it, a second parent's
      child a reference (↪, SP8), a chevron on each branch, every branch
      expanded at first; no statement under a row, which the details show.
      It is the one tree: X3's tree moved out of the drawing, which is a
      region of its own whose arrows pan and whose `+` and `-` zoom, the
      drawing one picture again (its role and title, DX4). Choosing a row
      selects its node and pans it into view; a node selected in the drawing
      or by a link selects its own row, expands the rows above it and
      scrolls it into the Navigator's view; collapsing changes nothing in
      the drawing. It looks like the app's tree, indent, chevrons and the
      row selected, in the viewer's own style and `--af-*` colours, and
      prints after the drawing with every row shown. The glossary is under
      it. Choices of this part, **proposed**: a row's kind and marks are
      said to a screen reader before its text, which the app's rows do not
      show; a reference row chosen selects its node and keeps the keys
      where they are; the drawing's region is named "Diagram" and described
      by the view's title (#1190); the data's `outline` keeps its name and meaning.
- [x] **X5. The website kit** (DX12): the element and its attributes for
      #564, the `.zip`, the snippets and the Hugo shortcode, the user guide
      page. This repository's own documentation site (MkDocs) shows a sample
      case through it, as the first site to use it.
      **Built on** 7 December 2026: **File ▸ Export ▸ Diagram for a
      Website…** opens the dialog of what readers can see, titled "Export a
      diagram for a website", and the browser downloads `<case>.zip` (the
      desktop asks where to save it): `af-diagram-1.js`, the viewer of X3
      and X4 as one ES module that defines `<af-diagram>` once, guarded;
      `af-diagram-1.css`, which it fetches beside itself and adopts in each
      element's shadow root; `<case>.diagram.json`; the faces as WOFF2
      files beside it, subset as the page's are, and `OFL.txt`;
      `<case>.svg`, light; `index.html`, a preview under the kit's policy;
      `README.txt`, in the interface's language, with each system's snippet
      (any HTML page, MkDocs, Docusaurus, Sphinx, Hugo, Antora, Jekyll); and
      `layouts/shortcodes/af-diagram.html`, Hugo's shortcode (DX18 a).
      `af_export::kit` makes it, `Core::export_page` with `kit` asks for it,
      and the viewer is built from `ui/src/viewer/element.ts` with nothing of
      DATUM or React (a test fails otherwise). Every attribute of DX12
      works and can change after the diagram is drawn; `src` is resolved
      against the page and the style and faces against `import.meta.url`;
      each element's ids start `af-diagram-<n>-`; `af-select` bubbles out of
      the shadow root with `id`, `identifier`, `name`, `kind`, `selected`,
      `view` and `sacm`. The data adds, as minor additions of version 1
      (DX22, the schema updated), `edges`, each line's relationship and ends,
      so `show` draws the lines between the nodes shown, and `fonts`, each
      face's family, weight and file. The user guide page,
      [A diagram on a website](../user-guide/website-kit.md), shows the
      sample case through the kit, committed in `docs/af/` (X6 makes it in
      CI), with a script of the site's own giving each diagram the theme
      Material shows. The browser tests serve the kit under a path prefix
      with the policy as a header in Chromium, Firefox and WebKit: each
      attribute, `af-select`, three elements on one page with no shared id
      and faces of their own, a second copy of the viewer, another major
      refused, nothing asked for but the kit's files and no breach of the
      policy. Choices of this step that no decision above makes,
      **decided by the user on 7 December 2026** (accepted as proposed): the
      kit is a menu item of its own beside Interactive
      Diagram…, with the same dialog and no choice of system or snippet in
      it (UT9 removed the dialog's chooser; the README carries every
      snippet); the style is a file the viewer fetches, not text in the
      script; each kit's faces are families of the element's own
      (`af-diagram-<n>-sans`), so two kits on one page each draw with their
      own subsets; `show` keeps the whole diagram's fit and places, so a
      larger `show` moves nothing already drawn, and a row of the Navigator
      is under the nearest node shown above it; an element without an `id`
      is `case` in links, as DX21 says, so a page of several diagrams gives
      each its own; `af-select` is sent for the reader's choice only, not
      for a `selected` the page sets, which leaves the address as it is and
      which the page can set back after the reader has chosen, or take away
      to select nothing; a `theme` is read as written, as the style reads
      it; `outline="none"` hides the Navigator
      and keeps its button; `below`, or an element narrower than 760 px,
      puts the details and the Navigator under the drawing; in a page, the
      wheel scrolls the page and the buttons and keys zoom, and the
      diagram's titles are not headings, so the page's outline stays its
      own; the Dark button sets `theme`; the element is 70% of the window
      high unless the page sets its height; `highlight` draws a frame in
      `--af-highlight`, the text colour unless set; the viewer's sizes are
      in px, since a rem in a shadow root is the host page's.
      **Each snippet built** (issue #791), 7 December 2026: the Website kit
      workflow builds a minimal site of each system with its own tool at a
      pinned version (MkDocs with Material, Docusaurus, Sphinx, Hugo,
      Antora with the default UI, Jekyll, and a plain page), with the
      sample kit and the README's snippet as written, serves it under a
      path prefix with the kit's policy and the hashes of the system's own
      inline scripts, and opens it in Chromium: every node drawn, the faces
      loaded, nothing refused, missing or logged as an error, and an inline
      script the check adds refused (`ui/kit-sites/sites.mjs`). Every
      snippet drew as written; Antora's named no file or code, and now
      names the playbook's `supplemental_files`, the folder and the head
      partial (`partials/head-meta.hbs`) with its script. The README's
      snippets are data the README renders, and a unit test finds each in
      the user guide.
      **The preview opened from disk** (issue #1226), 14 December 2026: a
      browser loads neither the module nor the data there, and
      `index.html` was an empty page. Its `<af-diagram>` now holds, as plain
      HTML in the interface's language, that the diagram needs a web server
      and JavaScript, the command the README gives, and **Interactive
      Diagram…** as the export to open from disk or send. Once the viewer runs, the element's
      shadow root, which has no slot, keeps that text from being drawn or
      read, and `blocking="render"` on the script keeps the page from being
      drawn before then, where the browser knows it (Chromium and WebKit;
      Firefox draws the text for a frame or two). A viewer that runs and
      cannot read its data says so as before (DX22). The snippets for a
      site's own pages hold no such text. The export's dialog says behind a
      (?) by its title that the kit's page needs a web server and which
      export does not. The command binds to 127.0.0.1, since Python's server
      otherwise answers the whole network with the case's text.
- [x] **X6. The website's files** (DX19): the command, run in CI on the
      example cases with IBM's Plex checked by hash.
      **Built on** 7 December 2026: `node ui/website/files.mjs` makes the
      website kit of each example case and writes, to `docs/af/`, what a
      site serves: `af-diagram-1.js` and `af-diagram-1.css` once, each case's
      `<case>.diagram.json` and faces, and `OFL.txt`. It takes IBM Plex from
      IBM's npm packages (`@ibm/plex-sans` 1.1.0, `@ibm/plex-sans-jp`
      3.0.0, `@ibm/plex-mono` 1.1.0), each checked by its npm integrity;
      decodes each complete face from its WOFF 1 file to the TrueType file
      IBM built, as DATUM does, and checks it against the SHA-256 that
      `testdata/fonts/README.md` records (`ui/website/plex.json` pins both,
      and a test holds the pins and the README equal); builds the viewer as
      the application's export builds it (`ui/website/viewer.mjs`, which the
      application's Vite plugin now calls); takes the export's English words
      from the interface (`ui/src/export/exportWords.ts`, which File ▸ Export
      uses too); and runs the core's half, `cargo run -p af-api --example
      website`, which opens each case in a `Core` and asks
      `Core::export_page` for the kit, as Diagram for a Website… does. A face
      not as pinned, fetched, kept or handed in with `--fonts`, is refused.
      With `--check` it makes them apart and fails when `docs/af/` differs
      from them, byte for byte, naming each file. CI's **Website files** job
      runs the command's tests and then the command with `--check` on every
      change to the core, the interface, the samples or `docs/af/`, with
      Rust, Node and the Vite of `ui/website/` only: nothing of DATUM is
      installed, and a test fails if that folder's lockfile names it. The
      viewer it builds is the bytes the application exported for X5's
      sample; the faces and the user guide's sample are too, the sample's
      data now with the SACM details.
      Choices of this step that no decision above makes, **decided by the
      user on 7 December 2026** (accepted as proposed): **where it lives**: a Node script in `ui/website/` with the core's half
      an example of `af-api`, where [the pieces](#the-pieces) put the
      command in an example of `af-export`, since the kit is made from an
      open case (its view, glossary, modules and SACM details), which
      `af-export` alone does not hold, and the viewer and the words are the
      interface's TypeScript; **the cases**: the user guide's sample
      (`sacm_example_core_argument`) and the welcome page's example
      of then (`assurance-forge-example`, every element and mark the editor draws, in
      two modules), in English, with everything the kit can show: the
      descriptions, the glossary, the SACM details, which #564's switch
      between GSN and SACM needs, and the modules where a case has more than
      one; **the files**: what a site serves, not the kit's preview, README,
      picture or Hugo shortcode, which are for a person who downloads a kit;
      **committed and checked**: `docs/af/` stays committed, the
      documentation site deploys it as before and the website (#564) copies
      it from the repository, and CI fails while it is not what the command
      makes, rather than committing it (CI does not commit to `main`) or
      publishing it as an artifact (the site's deploy would need Rust and
      Node); a change to the viewer, the drawing, the words, the samples or
      the version is committed with its `docs/af/`, made again by the
      command; **the faces**: IBM's npm packages, which DATUM's measured
      faces come from, not the TrueType files of IBM's GitHub releases, which
      carry two tables more (DSIG and meta) and so are other files with the
      same glyphs; fetched into `target/plex/` and kept; **the pins**:
      `ui/website/plex.json`, each package's address, version, licence and
      npm integrity, and each face's path in it and SHA-256; **DATUM out**:
      `ui/website/` is a package of its own with a lockfile of its own, Vite
      with Rollup and esbuild at the interface's versions (a test holds them
      equal, so the viewer is the application's bytes), installed with
      `--ignore-workspace`, since a filter on the interface's workspace still
      installs everything its shared lockfile holds; its tests run with
      Node's own runner, and the capability file cites them (`.mjs`, read as
      an interface test is).
- [x] **X7. Evidence links, problems and review findings**, as DX15 and DX16
      decided: each offered, off by default; a link only for a web address;
      no reviewer's or agent's name.
      **Built on** 7 December 2026: the dialog of what readers can see, for
      Interactive Diagram… and Diagram for a Website… alike, has three more
      checkboxes, Evidence locations, Problems and Review findings, each off
      by default and kept per user in the browser's storage as the others
      are (`PageReading.evidence`, `problems`, `findings`). The data adds,
      as minor additions of version 1 (DX22, the schema updated), a node's
      `locations`, as the case writes them; the top level's `problems`,
      each a code, its severity, its requirement, its arguments and the
      elements it names, and `findings`, each an id, its node, its
      guidelines with their titles, its problem, its repair and whether its
      node or the catalogue changed since it was filed (`stale`); and on each node, the indices of those
      that name it and `mark`, where its mark is drawn. A finding carries
      nothing of who filed it, when, with what client or against which
      revision. The viewer shows a node's locations in its details, a link
      with `rel="noopener noreferrer"` only for an `https:`, `http:` or
      `mailto:` address, and anything else as text, among it `javascript:`,
      `data:`, `vbscript:`, `file:`, a relative path, a Windows or UNC path
      and a scheme in another case or padded with spaces; its problems,
      under the severity's word, in the app's own words for the code, with
      the code and the requirement; and its open findings, each with its
      guidelines, its problem and its suggested fix. A node with either is
      marked at its top right corner as the app marks it (PL4, clear of a
      public decorator and of a defeated cross), the worse of
      the two, and its row in the Argument Navigator says so to a screen
      reader. The browser tests open the exported files from disk in
      Chromium, Firefox and WebKit: each option on and off, the links and
      the text, the problems and findings in English and Japanese with no
      name in the file or on the page, and nothing requested and no breach
      of the page's policy. Choices of this step that no decision above
      makes, **decided by the user on 7 December 2026** (accepted as
      proposed): the viewer words a problem with the app's own
      `wordProblem` (`ui/src/i18n/problems.ts`), which it imports, since
      that file imports only types and nothing of React or DATUM (a test
      fails otherwise): the words stay one source in both languages, at the
      cost of about 21 KB of the viewer's script (6 KB compressed), where a
      table of the export's own would have to be kept in step by hand; the
      viewer decides what is a link with the browser's own URL parser and
      takes it only when the address is the text written, from its first
      character, with no space, control character or backslash, a host for
      the web and no user or password in it, so what is linked is what the
      reader sees; the core sends the location as written and decides
      nothing of it; a web link opens in a new tab and a mail link does
      not; problems are the problem list's errors and warnings whatever the
      Problems panel's filters, without its information and without the
      Review source, whose findings are the third option, and with the CSE
      register's problems only while the user has that register's tab on,
      as the list holds them (PL2); a problem is on
      each drawn node it names and is dropped when it names none; an open
      finding whose node is gone is dropped and one whose node or guidelines
      changed is shown, "Changed since it was filed", as the app heads it; a finding counts as a warning in the mark,
      as the app marks open findings; a guideline's title is the
      catalogue's, in English, as the app shows it, since the titles are the
      guideline catalogue's own text.

X1 is shippable alone; X2 needs X1; X3 needs X1's drawing; X4 and X5 need
X3; X6 needs X5. X1 starts after modular M4 to M6 (DX24).

## Out of scope

| Left out | Why |
|---|---|
| PDF and Word reports | The user: "not for old Word reports or PDFs". A browser prints the SVG and the interactive page |
| Editing in an export | Read-only, as #564 says; the case is edited in the application |
| The SACM file inside an export | It would publish everything the diagram does not show; the case is shared as the case |
| An export from an agent over MCP | An agent reads the case; writing a published file is the user's act. A tool of its own, later, if asked |
| Server rendering and hosting | Nothing leaves the machine; a site hosts the files |
| The off-diagram decorator on the canvas | #454: "the canvas does not draw the decorator" |
| PNG | A browser or any viewer turns the SVG into one; it can be added if users ask |

## Questions for the user

All answered by the user on 5 December 2026, as recorded in the decisions:
DX7 (a), with DX8 as proposed; DX15 (b); DX16 (b); DX18 (a); DX24 (b),
against this page's recommendation; and DX20 (a), with the other proposed
decisions, accepted as a set.

## Open questions

- **A subset of the argument in the viewer, with the decorator.** `show`
  draws a subset at its places in the whole layout (DX12). Whether a subset's
  edge should carry the off-diagram decorator where the argument continues,
  which would need the subset laid out as a fragment (DX9).
- **A second parent across fragments** (DX10) on real cases: split in X2
  at CLM_005 and CLM_015, the large sanitized case has no second supporting
  parent, only a justification (CLM_013) shared by strategies in two
  fragments, which is repeated plainly and reads well. The gallery's
  `shared-support` has second parents, each repeated with the decorator.
  A real case with many is still to be seen.
- **The font subsetting crate** (DX3): it must build for
  `wasm32-unknown-unknown`, keep advances and kerning, and write WOFF2 or a
  compact TrueType; and pass `cargo deny`.
- **Constructed stylesheets under a strict `style-src`** (DX14): shown in
  X3 not to need `'unsafe-inline'` in Chromium, Firefox and WebKit, under
  the page's own policy (`ui/e2e/interactive-export.spec.ts`).
