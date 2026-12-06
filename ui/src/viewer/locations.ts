// Evidence locations in an export (X7 of docs/roadmap/diagram-export.md, DX15):
// a location is the case's text, from a file the reader did not write and the
// author may not have. Only a web address is a link: an `https:`, `http:` or
// `mailto:` address, read by the browser's own URL parser, the one that
// resolves the link, so what is checked is what is followed. Anything else is
// text: a path, which would publish the author's disk layout and resolves on
// nobody else's machine; `file:`; and every scheme that runs or embeds
// something (`javascript:`, `data:`, `vbscript:`, …).

/** The schemes a location may be a link with. */
const LINKED = new Set(['https:', 'http:', 'mailto:']);

/**
 * The address `text` links to, or null when it is shown as text. It is a link
 * only as written: its scheme one of the three, in lower case, first; nothing
 * before it, and no white space, control character or backslash anywhere,
 * which the parser would drop or read as a slash where the reader would not;
 * a web address with `//` and a host, and no user or password before the host,
 * which can make one address read as another's; a mail address with someone
 * to write to.
 */
export function linkOf(text: string): string | null {
  // eslint-disable-next-line no-control-regex
  if (text === '' || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(text)) return null;
  let url: URL;
  try {
    url = new URL(text);
  } catch {
    return null;
  }
  if (!LINKED.has(url.protocol) || !text.startsWith(url.protocol)) return null;
  if (url.protocol === 'mailto:') return url.pathname !== '' ? url.href : null;
  if (!text.startsWith(`${url.protocol}//`) || url.hostname === '') return null;
  if (url.username !== '' || url.password !== '') return null;
  return url.href;
}

/** `text` as the details show it (DX15): a link, opened apart from the diagram and telling the site nothing of it, or text. */
export function locationElement(document: Document, text: string): HTMLElement {
  const href = linkOf(text);
  if (href === null) {
    const shown = document.createElement('span');
    shown.className = 'afv-location afv-reader-text';
    shown.textContent = text;
    return shown;
  }
  const link = document.createElement('a');
  link.className = 'afv-location afv-reader-text';
  link.href = href;
  link.rel = 'noopener noreferrer';
  // A web page opens beside the diagram; a mail address in the reader's mail.
  if (!href.startsWith('mailto:')) link.target = '_blank';
  link.textContent = text;
  return link;
}
