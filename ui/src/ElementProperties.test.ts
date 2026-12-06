import { describe, expect, it } from 'vitest';
import type { ElementDetails } from './core/Core';
import { behindSelection, contractHint, kindLabel, markingShown, undevelopedHint, type Details, type Marking } from './ElementProperties';
import { translate } from './i18n/messages';

describe('the undeveloped checkbox while the core answers', () => {
  const asked: Marking = { id: 'g1', revision: 5, undeveloped: true, made: null };

  it('shows the mark asked for until the core answers, whatever details come meanwhile', () => {
    expect(markingShown(asked, 'g1', 5)).toBe(true);
    // A text left by the click is applied first.
    expect(markingShown(asked, 'g1', 6)).toBe(true);
    expect(markingShown(asked, 'g2', 5)).toBe(false);
  });

  it('shows the applied mark until the details are of the revision it made', () => {
    // Two texts applied first: the mark made revision 8.
    const applied = { ...asked, made: 8 };
    expect(markingShown(applied, 'g1', 5)).toBe(true);
    expect(markingShown(applied, 'g1', 6)).toBe(true);
    expect(markingShown(applied, 'g1', 7)).toBe(true);
    expect(markingShown(applied, 'g1', 8)).toBe(false);
    expect(markingShown(applied, 'g1', 9)).toBe(false);
  });

  it('does not show it over details of another case, whose revisions start again', () => {
    expect(markingShown({ ...asked, made: 6 }, 'g1', 1)).toBe(false);
  });
});

describe('details of an element no longer selected (#737)', () => {
  const of = (id: string): Details => ({ type: 'element', element: { id } as ElementDetails, revision: 1 });

  it('are behind the selection until the details of the element selected come', () => {
    expect(behindSelection(of('g1'), 'g1')).toBe(false);
    expect(behindSelection(of('g1'), 'g2')).toBe(true);
    // A line selected, or nothing: the element shown is not.
    expect(behindSelection(of('g1'), 'g1->g2')).toBe(true);
    expect(behindSelection(of('g1'), null)).toBe(true);
  });

  it('are never so for a line, which nothing in the panel changes', () => {
    const line = { type: 'relationship', relationship: {}, edge: { from: 'a', to: 'b', toRelationship: false } } as unknown as Details;
    expect(behindSelection(line, 'g1')).toBe(false);
  });
});

describe('the kind in words (R29, MX18)', () => {
  const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
  const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
  const goal = (undeveloped: boolean, supportedByContract: boolean) =>
    ({ kind: 'goal', undeveloped, supportedByContract, acpDescription: false }) as Pick<ElementDetails, 'kind' | 'undeveloped' | 'supportedByContract' | 'acpDescription'>;

  it('says a goal is to be supported by contract, undeveloped, or neither', () => {
    expect(kindLabel(goal(false, true), en)).toBe('Goal, to be supported by contract');
    expect(kindLabel(goal(false, true), ja)).toBe('ゴール（契約による支持予定）');
    expect(kindLabel(goal(true, false), en)).toBe('Goal, undeveloped');
    expect(kindLabel(goal(false, false), en)).toBe('Goal');
  });
});

describe('the hints of the two marks (W26, W70)', () => {
  const goal = (supported: boolean, supportedByContract: boolean, undevelopedRefusal: string | null) => ({ supported, supportedByContract, undevelopedRefusal });

  it('says marking undeveloped replaces the contract mark only where it may be marked', () => {
    expect(undevelopedHint(goal(false, true, null), false)).toBe('undevelopedContract');
    // Marked and supported (AF-GSN-020): the checkbox is refused, and says why.
    expect(undevelopedHint(goal(true, true, 'AF-EDIT-022'), false)).toBe('undevelopedSupported');
    expect(undevelopedHint(goal(false, false, null), false)).toBe('undevelopedHint');
    expect(undevelopedHint(goal(true, false, null), true)).toBe('undevelopedStale');
  });

  it('sends an away goal to the goal it cites to change the mark', () => {
    expect(contractHint({ away: null })).toBe('supportedByContractHint');
    expect(contractHint({ away: {} as ElementDetails['away'] })).toBe('supportedByContractAwayHint');
  });
});
