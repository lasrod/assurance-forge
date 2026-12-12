// A location's text with each web address in it a link out (#1038, CS7 and
// CS8): DATUM's External link, whose text is the address that opens (a host
// that is not ASCII in punycode); the rest of the text as written. A text
// with no address is the text.

import { Fragment, type ReactNode } from 'react';
import { addressesIn, type Address } from './addresses';
import { ExternalLink } from './design';
import type { AddressOpener } from './openAddress';

/** The addresses of `text` that open, each once, in text order. */
export function distinctAddresses(text: string): Address[] {
  const seen = new Set<string>();
  return addressesIn(text).filter((address) => !seen.has(address.href) && seen.add(address.href));
}

/** `text`, its addresses as links. */
export function AddressText({ text, opener, mono = false }: { text: string; opener: AddressOpener; mono?: boolean }): ReactNode {
  const found = addressesIn(text);
  if (found.length === 0) return text;
  const parts: ReactNode[] = [];
  let at = 0;
  found.forEach((address, index) => {
    if (address.start > at) parts.push(<Fragment key={`text-${index}`}>{text.slice(at, address.start)}</Fragment>);
    parts.push(<ExternalLink key={`link-${index}`} href={address.href} mono={mono} breakAnywhere={false} {...opener.link(address.href)} />);
    at = address.end;
  });
  if (at < text.length) parts.push(<Fragment key="text-end">{text.slice(at)}</Fragment>);
  return <>{parts}</>;
}
