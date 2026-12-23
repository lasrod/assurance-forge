// The node menu's Open evidence and Open link items (#1038, CS5).

import { describe, expect, it } from 'vitest';
import type { DiagramNode, EvidenceRow } from '../core/Core';
import { openItems } from './openItems';

const t = (key: string, values?: Record<string, string | number>) => (values ? `${key} ${Object.values(values).join(' ')}` : key);
const hrefOf = (address: string) => (address.startsWith('https://') ? address : null);
const node = (kind: DiagramNode['kind'], addresses: string[] = []) =>
  ({ id: 'N', kind, links: addresses.map((address, occurrence) => ({ address, occurrence, x: 0, baseline: 0, width: 1, size: 14 })) }) as unknown as DiagramNode;
const row = (...texts: string[]) => ({ locations: texts.map((text, index) => ({ resource: `R${index}`, text, sharedWith: [] })) }) as unknown as EvidenceRow;

describe('the items that open an address', () => {
  it('are one Open evidence for a Solution with one address, its address the note', () => {
    expect(openItems(node('solution'), row('https://ex.org/a'), hrefOf, t)).toEqual({ items: [{ href: 'https://ex.org/a', label: 'openEvidence' }], none: null, noneLabel: 'openEvidence' });
  });

  it('are not numbered, the locations first, then the drawn text, each address once', () => {
    const items = openItems(node('solution', ['https://ex.org/b', 'https://ex.org/b', 'https://ex.org/c']), row('see https://ex.org/a and https://ex.org/b', 'C:\\x.pdf'), hrefOf, t).items;
    expect(items).toEqual([
      { href: 'https://ex.org/a', label: 'openEvidence' },
      { href: 'https://ex.org/b', label: 'openEvidence' },
      { href: 'https://ex.org/c', label: 'openEvidence' },
    ]);
  });

  it('are Open link on another node', () => {
    expect(openItems(node('context', ['https://ex.org/a']), undefined, hrefOf, t).items).toEqual([{ href: 'https://ex.org/a', label: 'openLink' }]);
  });

  it('are one unavailable Open evidence where a Solution has locations and none opens, and nothing where it has none', () => {
    expect(openItems(node('solution', ['javascript:x']), row('C:\\x.pdf', 'javascript:alert(1)'), hrefOf, t)).toEqual({ items: [], none: 'openEvidenceNone', noneLabel: 'openEvidence' });
    expect(openItems(node('solution'), row(), hrefOf, t).none).toBeNull();
    expect(openItems(node('goal'), undefined, hrefOf, t)).toEqual({ items: [], none: null, noneLabel: 'openEvidence' });
  });
});
