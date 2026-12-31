// The web addresses a field's text holds, as short links under it (#1038,
// CS7; #1950): the field shows the address, so the link does not write it
// out again. Each is DATUM's External link, whose tooltip shows the address
// that opens, and whose name carries it for a screen reader.

import type { ComponentPropsWithoutRef } from 'react';
import { ExternalLink } from '../design';
import type { MessageKey } from '../i18n/messages';
import type { Address } from './addresses';
import type { AddressOpener } from './openAddress';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The links' words, in order: "Open link" for one; several by their hosts, or by number where two share one. */
export function linkWords(hrefs: readonly string[], t: T): string[] {
  if (hrefs.length < 2) return hrefs.map(() => t('openLink'));
  const hosts = hrefs.map((href) => new URL(href).host);
  if (new Set(hosts).size === hosts.length) return hosts.map((host) => t('addressLinkHost', { host }));
  return hrefs.map((_, index) => t('addressLinkNumbered', { n: index + 1 }));
}

export function AddressLinks({ links, opener, t, ...list }: { links: readonly Address[]; opener: AddressOpener; t: T; 'data-under'?: 'prose'; 'data-testid': string } & ComponentPropsWithoutRef<'ul'>) {
  const words = linkWords(
    links.map((link) => link.href),
    t,
  );
  return (
    <ul className="af-location-links" {...list}>
      {links.map(({ href }, index) => {
        const { opensLabel, ...opens } = opener.link(href);
        return (
          <li key={href}>
            {/* DATUM reads `opensLabel` after the words and does not show it: the address goes with it. A long host breaks rather than leave the panel. */}
            <ExternalLink href={href} breakAnywhere {...opens} opensLabel={`${href} ${opensLabel}`}>
              {words[index]}
            </ExternalLink>
          </li>
        );
      })}
    </ul>
  );
}
