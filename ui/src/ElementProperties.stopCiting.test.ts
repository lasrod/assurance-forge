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

  it('names the field menu and its item in both languages', () => {
    expect(translate('en', 'citedMenu', { field: 'Artifact name' })).toBe('Actions for Artifact name');
    expect(translate('ja', 'citedMenu', { field: '成果物名' })).toBe('成果物名の操作');
    expect(translate('en', 'stopCiting')).toBe('Stop citing');
    expect(translate('ja', 'stopCiting')).toBe('引用をやめる');
  });

  it('moves the focus to the next element cited, else the one before, else none', () => {
    const order = ['RES_named', 'RES_path', 'ART_report'];
    expect(nextCited(order, 'RES_named')).toBe('RES_path');
    expect(nextCited(order, 'RES_path')).toBe('ART_report');
    expect(nextCited(order, 'ART_report')).toBe('RES_path');
    expect(nextCited(['RES_named'], 'RES_named')).toBeNull();
    expect(nextCited(order, 'gone')).toBeNull();
  });
});
