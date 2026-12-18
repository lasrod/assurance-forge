import { describe, expect, it } from 'vitest';
import type { CitableRow } from './core/Core';
import { citableName, citedBy, citeFilter } from './CiteEvidenceDialog';

const row = (id: string, fields: Partial<CitableRow> = {}): CitableRow => ({
  id,
  class: 'Artifact',
  name: null,
  nameLanguage: null,
  location: null,
  version: null,
  date: null,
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
    expect(citeFilter(rows, '2026-11').map((each) => each.id)).toEqual(['ART_13']);
    expect(citeFilter(rows, 'sn9').map((each) => each.id)).toEqual(['RES_13']);
    expect(citeFilter(rows, 'ＡＲＴ＿１４').map((each) => each.id)).toEqual(['ART_14']);
    expect(citeFilter(rows, '評価').map((each) => each.id)).toEqual(['ART_14']);
  });

  it('marks what the Solution cites already', () => {
    expect(citedBy(rows[0]!, 'Sn4')).toBe(true);
    expect(citedBy(rows[0]!, 'Sn1')).toBe(false);
  });

  it('names a row by its name in its language, else its location, else its id', () => {
    expect(citableName(rows[1]!)).toEqual({ text: '独立評価14', language: 'ja', location: false });
    expect(citableName(rows[2]!)).toEqual({ text: 'reports/assessment-13.pdf', language: undefined, location: true });
    expect(citableName(row('ART_X', { name: '  ' }))).toEqual({ text: 'ART_X', language: undefined, location: false });
  });
});
