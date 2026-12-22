import { describe, expect, it } from 'vitest';
import type { AwayChoices } from '../core/Core';
import { referenceJoin, referenceModuleOptions, referenceOffered } from './ReferenceDialog';
import { translate } from '../i18n/messages';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);

const choices = (refusal: string | null, contextRefusal: string | null, referable = [true, false]): AwayChoices => ({
  revision: 4,
  kinds: [],
  modules: [
    { id: 'pkg_braking', identifier: 'Braking', elements: [], interface: false, referable: referable[0]!, holdsModules: false, file: null },
    { id: 'pkg_vehicle', identifier: 'Vehicle', elements: [], interface: false, referable: referable[1]!, holdsModules: false, file: null },
  ],
  reference: { refusal, contextRefusal },
});

describe('a module reference added (W68)', () => {
  it('is offered where it can be joined either way and some module may be named', () => {
    expect(referenceOffered(choices(null, null))).toBe(true);
    expect(referenceOffered(choices('AF-EDIT-003', null))).toBe(true);
    expect(referenceOffered(choices('AF-EDIT-074', 'AF-EDIT-074'))).toBe(false);
    expect(referenceOffered(choices(null, null, [false, false]))).toBe(false);
    expect(referenceOffered(null)).toBe(false);
  });
  it('is joined in support under a goal, as the user chooses, and as context only under a strategy', () => {
    expect(referenceJoin(choices(null, null))).toEqual({ join: 'support', choosable: true });
    expect(referenceJoin(choices('AF-EDIT-003', null))).toEqual({ join: 'context', choosable: false });
  });
  it('lists every module, one that holds the node saying why it cannot be named', () => {
    const options = referenceModuleOptions(choices(null, null), en);
    expect(options).toEqual([
      { value: 'pkg_braking', label: 'Braking' },
      { value: 'pkg_vehicle', label: 'Vehicle', unavailable: en('referenceHoldsParent') },
    ]);
  });
  it("never lists a linked file's module, which a module reference cannot name (module files plan SF4)", () => {
    const linked = choices(null, null);
    linked.modules.push({ id: 'steering.sacm#pkg', identifier: 'Steering', elements: [], interface: true, referable: false, holdsModules: false, file: 'steering.sacm' });
    expect(referenceModuleOptions(linked, en).map((option) => ('value' in option ? option.value : null))).toEqual(['pkg_braking', 'pkg_vehicle']);
  });
});
