import { describe, expect, it } from 'vitest';
import type { AwayChoices } from '../core/Core';
import { referenceJoin, referenceModuleOptions, referenceOffered } from './ReferenceDialog';
import { translate } from '../i18n/messages';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);

const choices = (refusal: string | null, contextRefusal: string | null, modules: [string | null, string | null][] = [[null, null], ['AF-EDIT-076', 'AF-EDIT-076']]): AwayChoices => ({
  revision: 4,
  kinds: [],
  modules: [
    { id: 'pkg_braking', identifier: 'Braking', elements: [], interface: false, referenceRefusal: modules[0]![0], referenceContextRefusal: modules[0]![1], holdsModules: false, file: null },
    { id: 'pkg_vehicle', identifier: 'Vehicle', elements: [], interface: false, referenceRefusal: modules[1]![0], referenceContextRefusal: modules[1]![1], holdsModules: false, file: null },
  ],
  reference: { refusal, contextRefusal },
});

describe('a module reference added (W68)', () => {
  it('is offered where it can be joined either way and some module may be named', () => {
    expect(referenceOffered(choices(null, null))).toBe(true);
    expect(referenceOffered(choices('AF-EDIT-003', null))).toBe(true);
    expect(referenceOffered(choices('AF-EDIT-074', 'AF-EDIT-074'))).toBe(false);
    expect(referenceOffered(choices(null, null, [['AF-EDIT-076', 'AF-EDIT-076'], ['AF-EDIT-018', 'AF-EDIT-122']]))).toBe(false);
    expect(referenceOffered(null)).toBe(false);
  });
  it('is offered where a module may be named by the join the node allows, and not by the other alone', () => {
    // Under a strategy, as context: a module that rests on it may be named so.
    expect(referenceOffered(choices('AF-EDIT-003', null, [['AF-EDIT-018', null], ['AF-EDIT-076', 'AF-EDIT-076']]))).toBe(true);
    expect(referenceOffered(choices(null, 'AF-EDIT-122', [['AF-EDIT-018', null], ['AF-EDIT-076', 'AF-EDIT-076']]))).toBe(false);
  });
  it('is joined in support under a goal, as the user chooses, and as context only under a strategy', () => {
    const goal = choices(null, null);
    const free = { support: null, context: null };
    expect(referenceJoin(goal, goal.modules[0]!, 'support')).toEqual({ join: 'support', refusals: free });
    expect(referenceJoin(goal, goal.modules[0]!, 'context')).toEqual({ join: 'context', refusals: free });
    const strategy = choices('AF-EDIT-003', null);
    expect(referenceJoin(strategy, strategy.modules[0]!, 'support')).toEqual({ join: 'context', refusals: { support: 'AF-EDIT-003', context: null } });
  });
  it('is joined as context alone where the module rests on the goal (AF-GSN-025)', () => {
    const rests = choices(null, null, [['AF-EDIT-018', null], [null, null]]);
    expect(referenceJoin(rests, rests.modules[0]!, 'support')).toEqual({ join: 'context', refusals: { support: 'AF-EDIT-018', context: null } });
    // The join asked for comes back with a module that allows it.
    expect(referenceJoin(rests, rests.modules[1]!, 'support').join).toBe('support');
  });
  it('says of a module that would close a circle which it is', () => {
    const [entry] = referenceModuleOptions(choices(null, null, [['AF-EDIT-122', 'AF-EDIT-122'], [null, null]]), 'goal', en);
    expect(entry).toEqual({ value: 'pkg_braking', label: 'Braking', unavailable: en('AF-EDIT-122') });
  });
  it('lists every module, one that holds the node saying why it cannot be named', () => {
    const options = referenceModuleOptions(choices(null, null), 'goal', en);
    expect(options).toEqual([
      { value: 'pkg_braking', label: 'Braking' },
      { value: 'pkg_vehicle', label: 'Vehicle', unavailable: en('referenceHoldsParent') },
    ]);
  });
  it('says why each module cannot be named, not what refuses them together', () => {
    // B may be context alone; C holds the node. Together, support is a circle.
    const options = referenceModuleOptions(choices('AF-EDIT-018', null, [['AF-EDIT-018', null], ['AF-EDIT-076', 'AF-EDIT-076']]), 'goal', en);
    expect(options.map((option) => ('unavailable' in option ? option.unavailable : null))).toEqual([null, en('referenceHoldsParent')]);
  });
  it("never lists a linked file's module, which a module reference cannot name (module files plan SF4)", () => {
    const linked = choices(null, null);
    linked.modules.push({ id: 'steering.sacm#pkg', identifier: 'Steering', elements: [], interface: true, referenceRefusal: 'AF-EDIT-076', referenceContextRefusal: 'AF-EDIT-076', holdsModules: false, file: 'steering.sacm' });
    expect(referenceModuleOptions(linked, 'goal', en).map((option) => ('value' in option ? option.value : null))).toEqual(['pkg_braking', 'pkg_vehicle']);
  });
});
