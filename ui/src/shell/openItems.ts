// The node menu's Open evidence and Open link items (#1038, CS5 of
// docs/roadmap/clickable-solutions.md): one item per distinct address, its
// address the item's note, so it is seen before it is chosen. A Solution's
// are its locations' addresses, in the fields' order, then those drawn in
// its name and statement not already listed, each "Open evidence": the note
// tells them apart, as a number would be taken for the field's. On another
// node, the addresses drawn in its text: "Open link". A Solution with a location and no web address in it,
// nor in its text, has one Open evidence, unavailable, with why.

import { addressesIn } from '../shared/addresses';
import type { DiagramNode, EvidenceRow } from '../core/Core';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface OpenItem {
  href: string;
  label: string;
}

export interface OpenItems {
  items: OpenItem[];
  /** The reason of the one unavailable item, where nothing opens though the evidence has a location. */
  none: string | null;
  /** The label of that item. */
  noneLabel: string;
}

/** What the menu of `node` offers to open; `row`, its evidence register row when it is evidence. */
export function openItems(node: DiagramNode, row: EvidenceRow | undefined, hrefOf: (address: string) => string | null, t: T): OpenItems {
  const evidence = node.kind === 'solution';
  const hrefs: string[] = [];
  const add = (href: string | null) => {
    if (href !== null && !hrefs.includes(href)) hrefs.push(href);
  };
  for (const location of row?.locations ?? []) for (const address of addressesIn(location.text)) add(address.href);
  // The drawn marks are in text order, one per line: an address once.
  for (const mark of node.links) add(hrefOf(mark.address));
  const label = t(evidence ? 'openEvidence' : 'openLink');
  const items = hrefs.map((href) => ({ href, label }));
  const none = evidence && items.length === 0 && (row?.locations.length ?? 0) > 0 ? t('openEvidenceNone') : null;
  return { items, none, noneLabel: t('openEvidence') };
}
