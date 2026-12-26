import { describe, expect, it } from 'vitest';
import type { CitableRow } from '../core/Core';
import { citableName, citableOrder, citedBy, citedByText, citeFilter } from './CiteEvidenceDialog';
import { translate, type MessageKey } from '../i18n/messages';

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

const row = (id: string, fields: Partial<CitableRow> = {}): CitableRow => ({
  id,
  class: 'Artifact',
  name: null,
  nameLanguage: null,
  location: null,
  version: null,
  date: null,
  owner: null,
  status: null,
  citedBy: [],
  ...fields,
});

const rows = [
  row('ART_13', { name: 'Independent Assessment 13', nameLanguage: 'en', version: '2.1', date: '2026-11-30', citedBy: [{ id: 'Sn4', identifier: 'Sn4' }] }),
  row('ART_14', { name: '独立評価14', nameLanguage: 'ja' }),
  row('RES_13', { class: 'Resource', location: 'reports/assessment-13.pdf', citedBy: [{ id: 'Sn9', identifier: 'Sn9' }] }),
];

describe('what Cite existing evidence… lists (#1380, W101)', () => {
  it('filters by name, location, version, date, id and citer, full-width folded', () => {
    expect(citeFilter(rows, '').map((each) => each.id)).toEqual(['ART_13', 'ART_14', 'RES_13']);
    expect(citeFilter(rows, 'assess').map((each) => each.id)).toEqual(['ART_13', 'RES_13']);
    expect(citeFilter(rows, '2.1').map((each) => each.id)).toEqual(['ART_13']);
    const told = [row('A', { owner: 'Test team', status: 'Draft' }), row('B', { owner: 'Test team', status: 'Approved' })];
    expect(citeFilter(told, 'test team').map((each) => each.id)).toEqual(['A', 'B']);
    expect(citeFilter(told, 'approved').map((each) => each.id)).toEqual(['B']);
    expect(citeFilter(rows, '2026-11').map((each) => each.id)).toEqual(['ART_13']);
    expect(citeFilter(rows, 'sn9').map((each) => each.id)).toEqual(['RES_13']);
    expect(citeFilter(rows, '\uFF21\uFF32\uFF34\uFF3F\uFF11\uFF14').map((each) => each.id)).toEqual(['ART_14']);
    expect(citeFilter(rows, '評価').map((each) => each.id)).toEqual(['ART_14']);
  });

  it('marks what the Solution cites already', () => {
    expect(citedBy(rows[0]!, 'Sn4')).toBe(true);
    expect(citedBy(rows[0]!, 'Sn1')).toBe(false);
  });

  it('lists what the Solution cites already last, the rest in the file\'s order', () => {
    expect(citableOrder(rows, 'Sn4').map((each) => each.id)).toEqual(['ART_14', 'RES_13', 'ART_13']);
    expect(citableOrder(rows, 'Sn1').map((each) => each.id)).toEqual(['ART_13', 'ART_14', 'RES_13']);
  });

  it('names three citers, then how many more, never "and 1 more"', () => {
    const citers = (count: number) => Array.from({ length: count }, (_, index) => ({ id: `Sn${index + 1}`, identifier: `Sn${index + 1}` }));
    expect(citedByText(row('A', { citedBy: citers(4) }), en)).toBe('Sn1, Sn2, Sn3, Sn4');
    expect(citedByText(row('A', { citedBy: citers(8) }), en)).toBe('Sn1, Sn2, Sn3 and 5 more');
  });

  it('names a row by its name in its language, else its location, else its id', () => {
    expect(citableName(rows[1]!)).toEqual({ text: '独立評価14', language: 'ja', location: false });
    expect(citableName(rows[2]!)).toEqual({ text: 'reports/assessment-13.pdf', language: undefined, location: true });
    expect(citableName(row('ART_X', { name: '  ' }))).toEqual({ text: 'ART_X', language: undefined, location: false });
  });
});
