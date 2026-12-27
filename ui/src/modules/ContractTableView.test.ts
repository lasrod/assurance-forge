import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { ContractTable, ContractTableElement } from '../core/Core';
import { ContractTableView, contractAttention, ElementCell } from './ContractTableView';
import { translate } from '../i18n/messages';

const element = (away: string): ContractTableElement => ({
  away,
  held: 'contract',
  element: away.replace('away_', ''),
  kind: 'goal',
  identifier: 'G1',
  name: null,
  statement: null,
  nameLanguage: null,
  statementLanguage: null,
  module: { id: 'pkg', identifier: 'Through' },
  declared: { id: 'pkg_inner', identifier: 'Declaring' },
});

const table = (fields: Partial<ContractTable>): ContractTable => ({
  revision: 1,
  contract: 'contract',
  identifier: 'Contract',
  participants: [],
  matched: [],
  consistent: [],
  references: [],
  ...fields,
});

describe('the contract table', () => {
  it('names in Declared in the module that declares the element, and in Required by the one cited through', () => {
    const t = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
    const markup = (fields: Partial<ContractTable>) => renderToStaticMarkup(createElement(ContractTableView, { table: table(fields), t, onShow: () => {} }));
    const held = markup({ consistent: [{ element: element('away_c'), of: [] }] });
    expect(held).toContain('Declaring');
    expect(held).not.toContain('>Through<');
    const crossed = markup({ references: [{ element: element('away_r'), referencedFrom: { id: 'pkg_r', identifier: 'Referring' }, published: true }] });
    expect(crossed).toContain('Declaring');
    expect(crossed).not.toContain('>Through<');
    expect(markup({ matched: [{ required: element('away_g'), addressed: null }] })).toContain('>Through<');
  });

  it('counts the goals nothing addresses and the references no interface publishes', () => {
    expect(contractAttention(table({}))).toEqual({ unaddressed: 0, unpublished: 0 });
    expect(
      contractAttention(
        table({
          matched: [
            { required: element('away_a'), addressed: element('away_b') },
            { required: element('away_c'), addressed: null },
            { required: element('away_d'), addressed: null },
          ],
          references: [
            { element: element('away_e'), referencedFrom: { id: 'pkg_f', identifier: 'F' }, published: true },
            { element: element('away_g'), referencedFrom: { id: 'pkg_f', identifier: 'F' }, published: false },
          ],
        }),
      ),
    ).toEqual({ unaddressed: 2, unpublished: 1 });
  });

  it('says a count in words that agree with it', () => {
    expect(translate('en', 'contractUnaddressed', { count: 1 })).toBe('1 goal not addressed');
    expect(translate('en', 'contractUnaddressed', { count: 2 })).toBe('2 goals not addressed');
    expect(translate('en', 'contractUnpublished', { count: 1 })).toBe('1 reference not published');
    expect(translate('en', 'contractUnpublished', { count: 3 })).toBe('3 references not published');
    expect(translate('ja', 'contractUnaddressed', { count: 2 })).toBe('対応のないゴール 2 件');
  });
});

// #1190 (WCAG 3.1.2): what an element says is in its own language; the identifier keeps the interface's.
describe("the language of an element's text", () => {
  const html = (element: ContractTableElement) => renderToStaticMarkup(createElement(ElementCell, { element }));
  it('gives the statement, else the name, its language', () => {
    expect(html({ ...element('away_G1'), name: 'Safe', nameLanguage: 'en', statement: 'Sicher', statementLanguage: 'de' })).toBe(
      '<span class="af-contract-element"><span class="datum-mono">G1</span> <span lang="de">Sicher</span></span>',
    );
    expect(html({ ...element('away_G1'), name: 'Safe', nameLanguage: null })).toBe('<span class="af-contract-element"><span class="datum-mono">G1</span> <span lang="en">Safe</span></span>');
  });
});
