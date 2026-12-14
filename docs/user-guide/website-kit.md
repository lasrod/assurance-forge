# A diagram on a website

**File ▸ Export ▸ Diagram for a Website…** makes the website kit: the case's
diagram as files a documentation site serves beside its pages. On the page,
the reader pans and zooms the diagram, selects an element to read its
details, and finds it in the Argument Navigator, as in the interactive page
that **Interactive Diagram…** makes. The kit needs no inline script or style,
so it works on a site whose Content-Security-Policy forbids them.

This page shows a sample case through the kit:

<div class="af-sample" markdown="0">
<af-diagram id="sample" src="../../af/sacm_example_core_argument.diagram.json"></af-diagram>
</div>

## Making the kit

The dialog asks what readers can see, as **Interactive Diagram…** does:
descriptions, the glossary, the SACM details and, for a case of more than one
argument package, its modules; and, each off until you turn it on, evidence
locations, the problems and the open review findings. A location is a link
only when it is an `https:`, `http:` or `mailto:` address; a path is shown as
text, which still tells readers how your disk is laid out. A finding carries
its guidelines and its text, never who filed it. The browser downloads
`<case>.zip`; the desktop asks where to save it. The kit holds every
element's text, as the case does: publish it only where the case may go.

| File | What it is |
|---|---|
| `af-diagram-1.js` | The viewer, which defines the `<af-diagram>` element. The `1` is the data's major version |
| `af-diagram-1.css` | Its style, which it loads itself |
| `<case>.diagram.json` | The diagram's data |
| `<case>.*.woff2` | The fonts: subsets of IBM Plex, holding only the characters the diagram draws |
| `OFL.txt` | The fonts' licence |
| `<case>.svg` | The diagram as a picture, for where scripts do not run |
| `index.html` | A preview, to open from a web server |
| `README.txt` | What this page says, in the interface's language, with the case's file names filled in |
| `layouts/shortcodes/af-diagram.html` | Hugo's shortcode |

To preview the kit, unpack the whole `.zip`, run this command in its folder
(it needs Python; on macOS and Linux, write `python3` for `python`), then
open `http://127.0.0.1:8000/`:

```
python -m http.server --bind 127.0.0.1
```

Any web server does; `--bind 127.0.0.1` keeps Python's to your own computer.
`index.html` opened from disk, by a double-click, shows no diagram, since a
browser does not load the viewer or the data there; it says so in the
diagram's place. For a diagram in one file, to open with a double-click or
send to someone, use **Interactive Diagram…** instead.

## Putting it on a site

Put the files in one folder of the site. The snippets below put them in
`af/`, with the page one folder below the site's root. Every path starts at
the page, never at the site's root, so a site served under a prefix (as
GitHub Pages serves a project's site) works. The viewer finds its style and
fonts beside itself.

Several diagrams share one `af-diagram-1.js`, from one export or several:
each element draws with its own data and fonts.

**Any HTML page**

```html
<script type="module" src="../af/af-diagram-1.js"></script>
<af-diagram id="case" src="../af/case.diagram.json"></af-diagram>
```

**MkDocs (Material)**: in `mkdocs.yml`, then in a page such as
`docs/guide/case.md`, which is served at `guide/case/`:

```yaml
extra_javascript:
  - path: af/af-diagram-1.js
    type: module
```

```html
<af-diagram src="../../af/case.diagram.json"></af-diagram>
```

Material's light and dark switch is not the reader's system setting. This
site follows it with a script of its own,
[`docs/javascripts/af-theme.js`](https://github.com/lasrod/assurance-forge/blob/main/docs/javascripts/af-theme.js),
which sets each diagram's `theme`.

**Docusaurus**: the kit in `static/af/`; in `docusaurus.config.js`, with
the site's own `baseUrl`, then in a page (`.mdx`):

```js
const baseUrl = '/';

export default {
  baseUrl,
  scripts: [{src: baseUrl + 'af/af-diagram-1.js', type: 'module'}],
  // the rest of the configuration
};
```

```jsx
import useBaseUrl from '@docusaurus/useBaseUrl';

<af-diagram src={useBaseUrl('/af/case.diagram.json')}></af-diagram>
```

**Sphinx, Read the Docs**: the kit in `_static/af/`; in `conf.py`, then in
`guide/case.rst`:

```python
html_static_path = ["_static"]
html_js_files = [("af/af-diagram-1.js", {"type": "module"})]
```

```rst
.. raw:: html

   <af-diagram src="../_static/af/case.diagram.json"></af-diagram>
```

**Hugo** drops raw HTML, so the kit carries a shortcode. Copy
`layouts/shortcodes/af-diagram.html` into the site's `layouts/shortcodes/`
and the rest into `static/af/`; `relURL` adds the site's path. It takes the
element's attributes, and `kit`, the kit's folder (`af` unless given):

```text
{{< af-diagram src="af/case.diagram.json" >}}
```

**Antora**: the viewer as supplemental UI. Name a folder of it in the
playbook; put `af-diagram-1.js`, `af-diagram-1.css`, the `.woff2` files
and `OFL.txt`, the fonts' licence, in its `af/`, and load the script from a head partial,
`partials/head-meta.hbs`, which the default UI leaves for a site's own
lines. Put the data in the module's `attachments/`, and the element in a
page of its `pages/` (not in a folder below it):

```yaml
ui:
  supplemental_files: ./supplemental-ui
```

```handlebars
<script type="module" src="{{{uiRootPath}}}/af/af-diagram-1.js"></script>
```

```text
++++
<af-diagram src="_attachments/case.diagram.json"></af-diagram>
++++
```

**GitHub Pages (Jekyll)**: in a layout, then in a page:

```html
<script type="module" src="{{ '/af/af-diagram-1.js' | relative_url }}"></script>
<af-diagram src="{{ '/af/case.diagram.json' | relative_url }}"></af-diagram>
```

## Content-Security-Policy

The kit loads its script, style, data and fonts from the site, and nothing
else; nothing it draws is an inline script, style or `style=""` attribute.
A policy needs to allow only:

```text
script-src 'self'; connect-src 'self'; font-src 'self'
```

The style is fetched (`connect-src`) and adopted in each element's shadow
root, which no `style-src` governs.

## The element

| Attribute | What it does |
|---|---|
| `src` | The data, relative to the page |
| `id` | Names the diagram in links (`page.html#case.G1` selects G1); `case` if not set. Give each diagram of a page its own |
| `view` | A module to show first, by its identifier or SACM id, when the kit holds the case's modules |
| `show` | Only these elements, by identifier, separated by spaces, each at its place in the whole diagram, with the lines between them |
| `highlight` | Elements to mark, by identifier |
| `selected` | The element selected. The reader's choice sets it too |
| `outline` | Where the Argument Navigator is: `beside` (the default), `below` or `none` (hidden, with its button to show it) |
| `theme` | `auto` (the reader's light or dark, the default), `light` or `dark`. The viewer's Dark button sets it |
| `lang` | The language of the viewer's own words: `en` or `ja`. The case's text is the case's |

The page can change any attribute after the diagram is drawn: a larger
`show` adds elements without moving those already drawn.

When the reader selects an element, the element sends `af-select`, which
bubbles. Its `detail` holds `id` (the element's), `identifier`, `name`,
`kind`, `selected` (the name `selected` now holds), `view`, and `sacm` when
the kit holds the SACM details. A change the page makes to `selected` sends
nothing.

```js
document.addEventListener('af-select', (event) => console.log(event.detail.identifier));
```

The element is 70% of the window high unless the page sets its height. Its
colours are custom properties set on it, light and dark: `--af-ground`,
`--af-fill`, `--af-line`, `--af-text`, `--af-secondary`, `--af-module` and
`--af-highlight`. Its pieces are parts, for the page's own rules: `toolbar`,
`diagram`, `details`, `outline` and `glossary`.

```css
af-diagram { height: 40rem; --af-highlight: #d97706; }
af-diagram::part(toolbar) { font-size: 14px; }
```

A kit of another major version (`af-diagram-2.js`) is refused by this viewer
with a message in the diagram's place: export the case again.
