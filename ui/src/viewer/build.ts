// The drawing the core made, built as SVG elements (DX11 b of
// docs/roadmap/diagram-export.md): with createElementNS and text nodes,
// never by parsing markup, so a case's text is never markup and a site's
// Trusted Types need no policy. The viewer has no drawing code: it builds
// what the data holds, and only elements and attributes a drawing has, so
// data that holds a script, an event attribute or a link builds none.

import type { TreeElement } from './data';

const SVG = 'http://www.w3.org/2000/svg';
const XML = 'http://www.w3.org/XML/1998/namespace';

/** The elements a drawing is made of. */
const ELEMENTS = new Set(['svg', 'g', 'title', 'desc', 'rect', 'circle', 'ellipse', 'line', 'polyline', 'polygon', 'path', 'text', 'tspan']);

/** Whether the attribute `name` is built: no event handler, style, link or namespace declaration. */
export function builds(name: string): boolean {
  const lower = name.toLowerCase();
  if (lower.startsWith('on') || lower === 'style' || lower === 'href' || lower === 'xmlns') return false;
  if (lower.includes(':')) return lower === 'xml:lang' || lower === 'xml:space';
  return /^[a-z][a-z0-9-]*$/.test(lower);
}

/** Whether the element `name` is built. */
export function buildsElement(name: string): boolean {
  return ELEMENTS.has(name);
}

/** The ids and the references to them that the drawing holds, which `prefix` keeps apart from any other diagram on the page. */
const REFERENCES = new Set(['aria-labelledby', 'aria-describedby']);

/** `tree` as SVG elements in `document`, every id given `prefix` first; null for an element a drawing does not hold. */
export function build(document: Document, tree: TreeElement, prefix: string): SVGElement | null {
  if (!buildsElement(tree.name)) return null;
  const element = document.createElementNS(SVG, tree.name) as SVGElement;
  for (const [name, value] of Object.entries(tree.attributes)) {
    if (!builds(name)) continue;
    if (name === 'id') element.setAttribute('id', prefix + value);
    else if (REFERENCES.has(name)) element.setAttribute(name, value.split(/\s+/).filter(Boolean).map((id) => prefix + id).join(' '));
    else if (name.startsWith('xml:')) element.setAttributeNS(XML, name, value);
    else element.setAttribute(name, value);
  }
  for (const child of tree.children) {
    if (typeof child === 'string') element.append(document.createTextNode(child));
    else {
      const built = build(document, child, prefix);
      if (built) element.append(built);
    }
  }
  return element;
}
