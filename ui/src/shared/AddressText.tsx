// A location's text with each web address in it a link out (#1038, CS7 and
// CS8): DATUM's External link, whose text is the address that opens (a host
// that is not ASCII in punycode); the rest of the text as written. A text
// with no address is the text. With `lang` (#1171), the text written takes
// it, in spans of its own; an address is in no language, and its link, with
// the words DATUM reads after it, keeps the interface's.

import { Fragment, type ReactNode } from 'react';
import { addressesIn, type Address } from './addresses';
import { ExternalLink } from '../design';
import type { AddressOpener } from './openAddress';

/** The addresses of `text` that open, each once, in text order. */
export function distinctAddresses(text: string): Address[] {
  const seen = new Set<string>();
  return addressesIn(text).filter((address) => !seen.has(address.href) && seen.add(address.href));
}

/** `text`, its addresses as links; the rest in `lang`, when given. */
export function AddressText({ text, opener, mono = false, lang }: { text: string; opener: AddressOpener; mono?: boolean; lang?: string }): ReactNode {
  const written = (piece: string, key: string) => (lang === undefined ? <Fragment key={key}>{piece}</Fragment> : <span key={key} lang={lang}>{piece}</span>);
  const found = addressesIn(text);
  if (found.length === 0) return written(text, 'text');
  const parts: ReactNode[] = [];
  let at = 0;
  found.forEach((address, index) => {
    if (address.start > at) parts.push(written(text.slice(at, address.start), `text-${index}`));
    parts.push(<ExternalLink key={`link-${index}`} href={address.href} mono={mono} breakAnywhere={false} {...opener.link(address.href)} />);
    at = address.end;
  });
  if (at < text.length) parts.push(written(text.slice(at), 'text-end'));
  return <>{parts}</>;
}
