import { describe, expect, it } from 'vitest';
import type { CaseInputs } from '../core/Core';
import { inputFilter, inputOrder, keyFor } from '../panels/AddCoveredDialog';
import { coveredRows } from './Covers';

const covered = (input: string, key: string | null, version: string | null, name: string | null = null) => ({ input, key, name, nameLanguage: name === null ? null : 'en', version });

describe('what a report covers (#1489)', () => {
  it('is one row for each key, with every version, and one for each thing with no key', () => {
    const rows = coveredRows([covered('A', 'unit', '4.1', 'Unit'), covered('B', 'unit', '4.2', 'Unit'), covered('C', null, null), covered('D', null, '1', 'Rig'), covered('E', 'pump', '2'), covered('F', 'pump', null)]);
    expect(rows.map((row) => [row.id, row.name, row.versions, row.unknown])).toEqual([
      ['key:unit', 'Unit', ['4.1', '4.2'], false],
      ['id:C', 'C', [], true],
      ['id:D', 'Rig', ['1'], false],
      ['key:pump', 'pump', ['2'], true],
    ]);
    // An id or a key in a name's place is no text of the case's.
    expect(rows[1].language).toBeUndefined();
  });

  it('makes a key of a name, keeping letters of every script', () => {
    expect(keyFor('  Brake control unit (BCU) ')).toBe('brake-control-unit-bcu');
    expect(keyFor('制動制御ユニット\u3000\uFF21')).toBe('制動制御ユニット-a');
    expect(keyFor('ガード')).toBe('ガード');
    expect(keyFor('—')).toBe('');
  });

  it('lists what is covered already last, and finds by name, key or version', () => {
    const inputs = [
      { key: 'unit', name: 'Brake unit', nameLanguage: 'en', versions: ['4.2'] },
      { key: 'rig', name: null, nameLanguage: null, versions: ['7'] },
    ] satisfies CaseInputs['inputs'];
    const ordered = inputOrder(inputs, coveredRows([covered('A', 'unit', '4.2')]));
    expect(ordered.map((each) => each.key)).toEqual(['rig', 'unit']);
    expect(inputFilter(inputs, 'BRAKE').map((each) => each.key)).toEqual(['unit']);
    expect(inputFilter(inputs, '7').map((each) => each.key)).toEqual(['rig']);
  });
});
