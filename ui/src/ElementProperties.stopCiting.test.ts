// Stop citing (W104, #1380): how the button and the status name what is no
// longer cited, and where the focus goes once it is gone.

import { describe, expect, it } from 'vitest';
import type { EvidenceRow } from './core/Core';
import { translate } from './i18n/messages';
import { citedName, nextCited } from './ElementProperties';

const row = {
  id: 'Sn1',
  identifier: 'Sn1',
  cites: [
    { id: 'RES_named', class: 'Resource', name: 'Field data', nameLanguage: 'en' },
    { id: 'RES_path', class: 'Resource', name: null, nameLanguage: null },
    { id: 'RES_bare', class: 'Resource', name: null, nameLanguage: null },
    { id: 'ART_report', class: 'Artifact', name: '試験報告書', nameLanguage: 'ja' },
    { id: 'ART_bare', class: 'Artifact', name: null, nameLanguage: null },
  ],
  locations: [
    { resource: 'RES_named', text: 'data/field.csv' },
    { resource: 'RES_path', text: 'reports/run.pdf' },
  ],
  artifacts: [
    { artifact: 'ART_report', name: '試験報告書', nameLanguage: 'ja', version: null, date: null },
    { artifact: 'ART_bare', name: null, nameLanguage: null, version: '2', date: null },
  ],
} as unknown as EvidenceRow;

describe('Stop citing (W104, #1380)', () => {
  it('names a Resource by its name, else its location, else its id', () => {
    expect(citedName(row, 'RES_named', true)).toEqual({ text: 'Field data', language: 'en' });
    expect(citedName(row, 'RES_path', true)).toEqual({ text: 'reports/run.pdf', language: undefined });
    expect(citedName(row, 'RES_bare', true)).toEqual({ text: 'RES_bare', language: undefined });
  });

  it('names an Artifact by its name in its language, else its id', () => {
    expect(citedName(row, 'ART_report', false)).toEqual({ text: '試験報告書', language: 'ja' });
    expect(citedName(row, 'ART_bare', false)).toEqual({ text: 'ART_bare', language: undefined });
  });

  it('gives the button its name in both languages', () => {
    expect(translate('en', 'stopCitingArtifact', { name: 'Brake test report' })).toBe('Stop citing artifact “Brake test report”');
    expect(translate('ja', 'stopCitingResource', { name: 'data/field.csv' })).toBe('リソース「data/field.csv」の引用をやめる');
  });

  it('moves the focus to the next element cited, none after the last', () => {
    const order = ['RES_named', 'RES_path', 'ART_report'];
    expect(nextCited(order, 'RES_named')).toBe('RES_path');
    expect(nextCited(order, 'RES_path')).toBe('ART_report');
    expect(nextCited(order, 'ART_report')).toBeNull();
    expect(nextCited(order, 'gone')).toBeNull();
  });
});
