// The web addresses a case's text holds (#1038, CS2 and CS3 of
// docs/roadmap/clickable-solutions.md): where a location, a name or a
// statement holds an http or https address, and the address that opens.
// The rule is af-weblink's (crates/af-weblink), in TypeScript; both are held
// to testdata/links/corpus.json. A candidate opens only if DATUM's
// `externalHref`, the one rule for what an External link opens, reads it:
// the address it gives is the browser's parser's, with a host that is not
// ASCII in punycode, and is what every place shows and opens.

import { externalHref } from '../design';
import { exposeAddresses } from '../testHook';

/** The longest address that opens, in characters (af-weblink's ADDRESS_MAX). */
export const ADDRESS_MAX = 8192;

const STARTS = ['https://', 'http://'] as const;

/** A character no address holds as written: DATUM's `REFUSED`. */
// eslint-disable-next-line no-misleading-character-class
const REFUSED = /[\p{Cc}\p{Cf}\p{Cs}\p{Z}\\\u034F\u115F\u1160\u180B-\u180F\u3164\uFE00-\uFE0F\uFFA0]/u;

/** Where an address in prose ends: before this character. */
function ends(c: string): boolean {
  if (REFUSED.test(c) || c === '<' || c === '>' || c === '"' || c === '`') return true;
  const code = c.codePointAt(0)!;
  return (
    (code >= 0x3000 && code <= 0x303f) ||
    [0xff01, 0xff08, 0xff09, 0xff0c, 0xff0e, 0xff1a, 0xff1b, 0xff1f, 0xff3b, 0xff3d, 0xff5b, 0xff5d].includes(code) ||
    (code >= 0xff5f && code <= 0xff65)
  );
}

const length = (text: string) => Array.from(text).length;

/** A stretch of a text that may be an address: UTF-16 offsets, and the text as written. */
export interface Candidate {
  start: number;
  end: number;
  text: string;
}

/** The stretches of `text` that may be addresses, in text order (af-weblink's `candidates`). */
export function candidates(text: string): Candidate[] {
  if (STARTS.some((start) => text.length > start.length && text.startsWith(start)) && !REFUSED.test(text)) {
    return length(text) <= ADDRESS_MAX ? [{ start: 0, end: text.length, text }] : [];
  }
  const found: Candidate[] = [];
  let from = 0;
  // Where each start is next, looked for again only once passed: one the text
  // does not hold is not looked for in all the rest of it for every address.
  const next = STARTS.map((start) => text.indexOf(start));
  while (from < text.length) {
    let at = -1;
    let start = '';
    for (const [i, each] of STARTS.entries()) {
      if (next[i]! >= 0 && next[i]! < from) next[i] = text.indexOf(each, from);
      const index = next[i]!;
      if (index >= 0 && (at < 0 || index < at)) {
        at = index;
        start = each;
      }
    }
    if (at < 0) break;
    if (at > 0 && /^[A-Za-z0-9+.-]$/.test(text[at - 1]!)) {
      from = at + start.length;
      continue;
    }
    const end = trim(text, at, scan(text, at + start.length));
    if (end > at + start.length && length(text.slice(at, end)) <= ADDRESS_MAX) found.push({ start: at, end, text: text.slice(at, end) });
    from = Math.max(end, at + start.length);
  }
  return found;
}

/** Where an address whose host starts at `host` ends: its host may be international, the rest only ASCII. */
function scan(text: string, host: number): number {
  let inHost = true;
  let offset = host;
  for (const c of text.slice(host)) {
    if (ends(c) || (!inHost && c.codePointAt(0)! > 0x7f)) return offset;
    if (c === '/' || c === '?' || c === '#') inHost = false;
    offset += c.length;
  }
  return text.length;
}

const BRACKETS = { ')': '(', ']': '[', '}': '{' } as const;

/** The end of `text.slice(start, end)` without a sentence's punctuation or a bracket the address did not open. */
function trim(text: string, start: number, end: number): number {
  // How many of each bracket there are, counted once and not for each dropped.
  const counts = new Map<string, number>();
  for (let at = start; at < end; at++) {
    if ('()[]{}'.includes(text[at]!)) counts.set(text[at]!, (counts.get(text[at]!) ?? 0) + 1);
  }
  for (; end > start; end--) {
    const last = text[end - 1]!;
    if (last in BRACKETS) {
      const closed = counts.get(last)!;
      if (closed <= (counts.get(BRACKETS[last as keyof typeof BRACKETS]) ?? 0)) return end;
      counts.set(last, closed - 1);
    } else if (!".,;:!?'".includes(last)) return end;
  }
  return end;
}

/** An address a text holds: where, as written, and the address that opens. */
export interface Address extends Candidate {
  href: string;
}

/** The addresses `text` holds that open, in text order. */
export function addressesIn(text: string): Address[] {
  return candidates(text).flatMap((candidate) => {
    const href = externalHref(candidate.text);
    return href === null ? [] : [{ ...candidate, href }];
  });
}

/** The address a candidate written as `text` opens, or null. */
export function hrefOf(text: string): string | null {
  return externalHref(text);
}

// The browser tests run the rule over the corpus in each engine (#1086).
exposeAddresses(addressesIn);
