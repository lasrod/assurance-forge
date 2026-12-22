import { describe, expect, it } from 'vitest';
import { chosenNames, contractMenuReason, contractMissing, missingModules, tooFewModules } from './ContractModuleDialog';
import type { ContractParticipant } from '../core/Core';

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

  it('says beside the list that two modules are needed, until two are chosen (#1308)', () => {
    expect(tooFewModules([])).toBe(true);
    expect(tooFewModules(['braking', 'braking'])).toBe(true);
    expect(tooFewModules(['braking', 'vehicle'])).toBe(false);
  });

  it('says that it cannot be done where fewer than two modules can take part (#1308)', () => {
    expect(missingModules(modules)).toBe('contractModulesMissing');
    expect(missingModules(modules.slice(0, 2))).toBe('contractModulesTooFew');
    expect(contractMissing('Contract', ['braking'], modules.slice(0, 2))).toBe('contractModulesTooFew');
    expect(contractMissing('Contract', ['braking'], modules)).toBe('contractModulesMissing');
  });

  it('is unavailable from the menu in a case of fewer than two modules (#1308)', () => {
    expect(contractMenuReason(0)).toBe('contractModuleTwoModules');
    expect(contractMenuReason(1)).toBe('contractModuleTwoModules');
    expect(contractMenuReason(2)).toBeNull();
  });

  it('names the modules chosen in the order the dialog lists them', () => {
    expect(chosenNames(modules, ['vehicle', 'braking'])).toEqual(['Braking', 'Vehicle']);
    expect(chosenNames(modules, [])).toEqual([]);
  });
});
