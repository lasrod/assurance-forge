import { describe, expect, it } from 'vitest';
import { chosenNames, contractMissing } from './ContractModuleDialog';
import type { ContractParticipant } from './core/Core';

const modules: ContractParticipant[] = [
  { id: 'braking', identifier: 'Braking', refusal: null },
  { id: 'steering', identifier: 'Steering', refusal: 'AF-EDIT-083' },
  { id: 'vehicle', identifier: 'Vehicle', refusal: null },
];

describe('a new contract module (W71)', () => {
  it('cannot be made without a name, nor with fewer than two modules', () => {
    expect(contractMissing('  ', ['braking', 'vehicle'])).toBe('nameMissing');
    expect(contractMissing('Contract', [])).toBe('contractModulesMissing');
    expect(contractMissing('Contract', ['braking'])).toBe('contractModulesMissing');
    expect(contractMissing('Contract', ['braking', 'braking'])).toBe('contractModulesMissing');
    expect(contractMissing('Contract', ['braking', 'vehicle'])).toBeNull();
  });

  it('names the modules chosen in the order the dialog lists them', () => {
    expect(chosenNames(modules, ['vehicle', 'braking'])).toEqual(['Braking', 'Vehicle']);
    expect(chosenNames(modules, [])).toEqual([]);
  });
});
