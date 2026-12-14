import { describe, expect, it } from 'vitest';
import { chosenNames, createRefusal } from './ContractModuleDialog';
import type { ContractParticipant } from './core/Core';

const modules: ContractParticipant[] = [
  { id: 'braking', identifier: 'Braking', refusal: null },
  { id: 'steering', identifier: 'Steering', refusal: 'AF-EDIT-083' },
  { id: 'vehicle', identifier: 'Vehicle', refusal: null },
];

describe('a new contract module (W71)', () => {
  it('cannot be made without a name, nor with fewer than two modules', () => {
    expect(createRefusal('  ', ['braking', 'vehicle'])).toBe('AF-EDIT-058');
    expect(createRefusal('Contract', [])).toBe('AF-EDIT-084');
    expect(createRefusal('Contract', ['braking'])).toBe('AF-EDIT-084');
    expect(createRefusal('Contract', ['braking', 'braking'])).toBe('AF-EDIT-084');
    expect(createRefusal('Contract', ['braking', 'vehicle'])).toBeNull();
  });

  it('names the modules chosen in the order the dialog lists them', () => {
    expect(chosenNames(modules, ['vehicle', 'braking'])).toEqual(['Braking', 'Vehicle']);
    expect(chosenNames(modules, [])).toEqual([]);
  });
});
