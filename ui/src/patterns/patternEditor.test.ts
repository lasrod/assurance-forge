import { describe, expect, it } from 'vitest';
import type { MultiplicityChoices } from '../core/Core';
import { patternFileName, patternIdentifier } from './PatternDialog';
import { ballsOffered, choiceLabelShown, choiceOffered, choiceRemovalOffered, labelShown, markOffered } from './patternEditor';

const choices = (refusal: string | null, removable: boolean, current: MultiplicityChoices['current'] = null): MultiplicityChoices => ({
  revision: 3,
  element: 'g2',
  identifier: 'G2',
  current,
  choices: [
    { kind: null, refusal: null },
    { kind: 'many', refusal },
    { kind: 'optional', refusal },
  ],
  marks: false,
  labelled: false,
  removable,
  choice: null,
  unmarks: false,
});

describe('the pattern editor and the case editor (TP19, TP20, W65)', () => {
  it('offers the uninstantiated mark in a pattern, and in a case only to clear it', () => {
    expect(markOffered({ uninstantiated: false, uninstantiatedRefusal: null, identifier: 'G1' })).toEqual({ marked: false, identifier: 'G1' });
    // A case refuses setting it: nothing is offered.
    expect(markOffered({ uninstantiated: false, uninstantiatedRefusal: 'AF-EDIT-069', identifier: 'G1' })).toBeNull();
    // A case clears one another tool set.
    expect(markOffered({ uninstantiated: true, uninstantiatedRefusal: null, identifier: 'G1' })).toEqual({ marked: true, identifier: 'G1' });
    // Neutral nodes and none, as before.
    expect(markOffered({ uninstantiated: false, uninstantiatedRefusal: 'AF-EDIT-011', identifier: 'X' })).toBeNull();
    expect(markOffered(null)).toBeNull();
  });

  it('offers every ball in a pattern, and in a case None alone where there is a ball to remove', () => {
    const pattern = choices(null, false);
    expect(ballsOffered(pattern, true)).toBe(pattern);
    // A pattern's own refusals (several parents, an instance) stay, disabled with their note.
    const several = choices('AF-EDIT-054', false);
    expect(ballsOffered(several, true)).toBe(several);
    expect(ballsOffered(choices('AF-EDIT-069', false), false)).toBeNull();
    // In a case a line the core refuses outright offers nothing either.
    expect(ballsOffered(several, false)).toBeNull();
    const removable = ballsOffered(choices('AF-EDIT-069', true, 'many'), false);
    expect(removable?.choices).toEqual([{ kind: null, refusal: null }]);
    expect(removable?.current).toBe('many');
  });

  it('types a label in a pattern, and in a case only removes one', () => {
    expect(labelShown({ multiplicity: 'many', multiplicityLabel: null, multiplicityLabelRefusal: null })).toBe('edit');
    expect(labelShown({ multiplicity: 'many', multiplicityLabel: 'one per hazard', multiplicityLabelRefusal: 'AF-EDIT-069' })).toBe('remove');
    expect(labelShown({ multiplicity: 'many', multiplicityLabel: null, multiplicityLabelRefusal: 'AF-EDIT-069' })).toBeNull();
    expect(labelShown({ multiplicity: 'optional', multiplicityLabel: null, multiplicityLabelRefusal: null })).toBeNull();
    expect(labelShown({ multiplicity: null, multiplicityLabel: null, multiplicityLabelRefusal: null })).toBeNull();
  });
});

describe('a choice in the pattern editor (W83 to W85)', () => {
  it('offers Add choice on a Goal in a pattern, refused with why, and nothing in a case', () => {
    expect(choiceOffered({ kind: 'goal', choiceRefusal: null })).toEqual({ refusal: null });
    // Too few lines, or a line to a Strategy (G5-Q2): shown, unavailable.
    expect(choiceOffered({ kind: 'goal', choiceRefusal: 'AF-EDIT-110' })).toEqual({ refusal: 'AF-EDIT-110' });
    expect(choiceOffered({ kind: 'goal', choiceRefusal: 'AF-EDIT-112' })).toEqual({ refusal: 'AF-EDIT-112' });
    expect(choiceOffered({ kind: 'goal', choiceRefusal: 'AF-EDIT-069' })).toBeNull();
    expect(choiceOffered({ kind: 'goal', choiceRefusal: 'AF-EDIT-066' })).toBeNull();
    expect(choiceOffered({ kind: 'strategy', choiceRefusal: 'AF-EDIT-112' })).toBeNull();
    expect(choiceOffered(null)).toBeNull();
  });

  it('offers no uninstantiated mark on a choice', () => {
    expect(markOffered({ uninstantiated: false, uninstantiatedRefusal: 'AF-EDIT-114', identifier: '' })).toBeNull();
  });

  it('offers Remove choice on a choice alone, in a case too', () => {
    expect(choiceRemovalOffered({ kind: 'choice', choiceRemovalRefusal: null })).toEqual({ refusal: null });
    expect(choiceRemovalOffered({ kind: 'choice', choiceRemovalRefusal: 'AF-EDIT-015' })).toEqual({ refusal: 'AF-EDIT-015' });
    expect(choiceRemovalOffered({ kind: 'goal', choiceRemovalRefusal: null })).toBeNull();
  });

  it('types a choice label in a pattern, and in a case only removes one', () => {
    expect(choiceLabelShown({ kind: 'choice', statement: null, choiceLabelRefusal: null })).toBe('edit');
    expect(choiceLabelShown({ kind: 'choice', statement: '1 of 3', choiceLabelRefusal: 'AF-EDIT-069' })).toBe('remove');
    expect(choiceLabelShown({ kind: 'choice', statement: null, choiceLabelRefusal: 'AF-EDIT-069' })).toBeNull();
    expect(choiceLabelShown({ kind: 'goal', statement: 'x', choiceLabelRefusal: null })).toBeNull();
  });
});

describe('a new pattern’s identifier and file (W64)', () => {
  it('makes the identifier from the name: lower case, a hyphen for each run of anything else', () => {
    expect(patternIdentifier('New pattern')).toBe('new-pattern');
    expect(patternIdentifier('  Argument over each Hazard (v2)! ')).toBe('argument-over-each-hazard-v2');
    expect(patternIdentifier('新しいパターン')).toBe('新しいパターン');
    // NFKC: full-width letters and digits are the plain ones.
    expect(patternIdentifier('\uFF21\uFF22\uFF23\uFF11\uFF12')).toBe('abc12');
    expect(patternIdentifier('—')).toBe('');
  });

  it('names the file after the pattern, or the fallback when nothing is left', () => {
    expect(patternFileName('New pattern', 'fallback.sacm')).toBe('New pattern.sacm');
    expect(patternFileName('a/b:c', 'fallback.sacm')).toBe('a-b-c.sacm');
    expect(patternFileName('..hidden', 'fallback.sacm')).toBe('hidden.sacm');
    expect(patternFileName('  ', 'fallback.sacm')).toBe('fallback.sacm');
  });
});
