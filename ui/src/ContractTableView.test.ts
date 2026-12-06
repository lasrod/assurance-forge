import { describe, expect, it } from 'vitest';
import type { ContractTable, ContractTableElement } from './core/Core';
import { contractAttention } from './ContractTableView';
import { translate } from './i18n/messages';

const element = (away: string): ContractTableElement => ({
  away,
  held: 'contract',
  element: away.replace('away_', ''),
  kind: 'goal',
  identifier: 'G1',
  name: null,
  statement: null,
  module: { id: 'pkg', identifier: 'Module' },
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
    expect(translate('en', 'contractUnaddressedOne', { count: 1 })).toBe('1 goal not addressed');
    expect(translate('en', 'contractUnaddressed', { count: 2 })).toBe('2 goals not addressed');
    expect(translate('en', 'contractUnpublishedOne', { count: 1 })).toBe('1 reference not published');
    expect(translate('en', 'contractUnpublished', { count: 3 })).toBe('3 references not published');
    expect(translate('ja', 'contractUnaddressed', { count: 2 })).toBe('対応のないゴール 2 件');
  });
});
