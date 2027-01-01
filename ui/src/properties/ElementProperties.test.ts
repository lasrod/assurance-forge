import { describe, expect, it } from 'vitest';
import type { ElementDetails } from '../core/Core';
import {
  instancePattern,
  behindSelection,
  consequenceShown,
  confidenceFor,
  contractReason,
  kindLabel,
  markingShown,
  supportOf,
  supportReasons,
  supportShown,
  supportStale,
  supportTip,
  undevelopedReason,
  type Details,
  type Marking,
  type Support,
} from './ElementProperties';
import { translate } from '../i18n/messages';

describe('a mark while the core answers', () => {
  const asked: Marking<Support> = { id: 'g1', revision: 5, value: 'undeveloped', made: null };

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

  it('are so for a line too, whose ball’s label is typed there (#1579)', () => {
    const line = { type: 'relationship', relationship: {}, edge: { relationship: 'i1', from: 'a', to: 'b', toRelationship: false } } as unknown as Details;
    expect(behindSelection(line, 'i1 a b')).toBe(false);
    expect(behindSelection(line, 'i1 a c')).toBe(true);
    expect(behindSelection(line, 'g1')).toBe(true);
  });
});

describe('the kind in words (R29, MX18)', () => {
  const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
  const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
  const goal = (undeveloped: boolean, supportedByContract: boolean) =>
    ({ kind: 'goal', undeveloped, supportedByContract, acpDescription: false, away: null, counter: false }) as Pick<ElementDetails, 'kind' | 'undeveloped' | 'supportedByContract' | 'acpDescription' | 'away' | 'counter'>;

  it('says a goal is to be supported by contract, undeveloped, or neither', () => {
    expect(kindLabel(goal(false, true), en)).toBe('Goal, to be supported by contract');
    expect(kindLabel(goal(false, true), ja)).toBe('ゴール（契約による支持予定）');
    expect(kindLabel(goal(true, false), en)).toBe('Goal, undeveloped');
    expect(kindLabel(goal(false, false), en)).toBe('Goal');
  });

  it('says an away element, a counter goal and counter evidence as such (#2018)', () => {
    const away = { cites: 'G9' } as unknown as ElementDetails['away'];
    const words = (kind: ElementDetails['kind'], more: Partial<ElementDetails>) => [en, ja].map((t) => kindLabel({ ...goal(false, false), kind, ...more }, t));
    expect(words('goal', { away })).toEqual(['Away Goal', '外部ゴール']);
    expect(words('solution', { away })).toEqual(['Away Solution', '外部ソリューション']);
    expect(words('context', { away })).toEqual(['Away Context', '外部コンテキスト']);
    expect(words('assumption', { away })).toEqual(['Away Assumption', '外部仮定']);
    expect(words('justification', { away })).toEqual(['Away Justification', '外部正当化']);
    expect(words('goal', { counter: true })).toEqual(['Counter Goal', '反論ゴール']);
    expect(words('solution', { counter: true })).toEqual(['Counter Evidence', '反証']);
    expect(words('goal', { counter: true, undeveloped: true })[0]).toBe('Counter Goal, undeveloped');
  });
});

describe('the Support choice (UT7, R1)', () => {
  const en = (key: Parameters<typeof translate>[1]) => translate('en', key);
  const ja = (key: Parameters<typeof translate>[1]) => translate('ja', key);
  type Goal = Parameters<typeof supportShown>[0];
  const goal = (over: Partial<Goal> = {}): Goal => ({
    kind: 'goal',
    acpDescription: false,
    away: null,
    supported: false,
    undeveloped: false,
    undevelopedRefusal: null,
    supportedByContract: false,
    supportedByContractRefusal: null,
    ...over,
  });

  it('is one of three: none, undeveloped, by contract', () => {
    expect(supportOf(goal())).toBe('none');
    expect(supportOf(goal({ undeveloped: true }))).toBe('undeveloped');
    expect(supportOf(goal({ supportedByContract: true }))).toBe('contract');
  });

  it('is shown on a goal of the module with no support of its own', () => {
    expect(supportShown(goal())).toBe(true);
    expect(supportShown(goal({ undeveloped: true }))).toBe(true);
    expect(supportShown(goal({ supportedByContract: true }))).toBe(true);
    // On a strategy too; not on another kind, an ACP's description, an away goal, or a goal whose declaration is something else.
    expect(supportShown(goal({ kind: 'strategy' }))).toBe(true);
    expect(supportShown(goal({ kind: 'strategy', supported: true }))).toBe(false);
    expect(supportShown(goal({ kind: 'solution' }))).toBe(false);
    expect(supportShown(goal({ acpDescription: true }))).toBe(false);
    expect(supportShown(goal({ away: {} as Goal['away'] }))).toBe(false);
    expect(supportShown(goal({ undevelopedRefusal: 'AF-EDIT-021' }))).toBe(false);
  });

  it('is hidden on a supported goal, unless its mark is out of date, which it then clears', () => {
    expect(supportShown(goal({ supported: true, undevelopedRefusal: 'AF-EDIT-022', supportedByContractRefusal: 'AF-EDIT-077' }))).toBe(false);
    expect(supportStale(goal({ supported: true }))).toBe(false);
    const staleUndeveloped = goal({ supported: true, undeveloped: true, supportedByContractRefusal: 'AF-EDIT-077' });
    expect(supportShown(staleUndeveloped)).toBe(true);
    expect(supportStale(staleUndeveloped)).toBe(true);
    const staleContract = goal({ supported: true, supportedByContract: true, undevelopedRefusal: 'AF-EDIT-022' });
    expect(supportShown(staleContract)).toBe(true);
    expect(supportStale(staleContract)).toBe(true);
    // None clears either mark; the other mark is not offered on a supported goal.
    expect(supportReasons(staleUndeveloped, en)).toEqual({ none: undefined, undeveloped: undefined, contract: 'A supported Goal is not to be supported by contract.' });
    expect(supportReasons(staleContract, en)).toEqual({ none: undefined, undeveloped: 'A supported element is not undeveloped.', contract: undefined });
  });

  it('makes By contract unavailable on a counter goal and in a contract module, saying why', () => {
    expect(supportReasons(goal({ supportedByContractRefusal: 'AF-EDIT-078' }), en).contract).toBe('A counter goal is not supported by contract.');
    expect(supportReasons(goal({ supportedByContractRefusal: 'AF-EDIT-078' }), ja).contract).toBe('反論ゴールは契約による支持予定にできません。');
    expect(supportReasons(goal({ supportedByContractRefusal: 'AF-EDIT-082' }), en)).toEqual({ none: undefined, undeveloped: undefined, contract: 'Not in a contract module.' });
    expect(supportReasons(goal({ supportedByContractRefusal: 'AF-EDIT-082' }), ja).contract).toBe('契約モジュールではできません。');
    expect(supportReasons(goal(), en)).toEqual({ none: undefined, undeveloped: undefined, contract: undefined });
  });

  it('makes None unavailable on an undeveloped mark a contract module holds, which is not cleared there', () => {
    const held = goal({ undeveloped: true, undevelopedRefusal: 'AF-EDIT-079', supportedByContractRefusal: 'AF-EDIT-082' });
    expect(supportReasons(held, en)).toEqual({ none: 'Not in a contract module.', undeveloped: undefined, contract: 'Not in a contract module.' });
    // A supported goal's stale undeveloped mark is cleared: AF-EDIT-022 refuses setting it only.
    expect(supportReasons(goal({ supported: true, undeveloped: true }), en).none).toBeUndefined();
  });

  it('says what the marks mean behind the (?), and warns of a mark out of date', () => {
    expect(supportTip(false)).toEqual({ tone: 'info', label: 'supportAbout', text: 'supportTip' });
    expect(supportTip(false, true).text).toBe('supportTipStrategy');
    expect(supportTip(true)).toEqual({ tone: 'warning', label: 'supportWarningLabel', text: 'undevelopedStale' });
    expect(en('supportTip')).toBe('Undeveloped: support is still to come. By contract: it comes from another module.');
  });

  it('gives each refusal its reason, short, and another in its own words', () => {
    expect(undevelopedReason('AF-EDIT-022', en)).toBe('A supported element is not undeveloped.');
    expect(undevelopedReason('AF-EDIT-022', ja)).toBe('支持されている要素は未展開ではありません。');
    expect(undevelopedReason('AF-EDIT-020', en)).toBe(en('AF-EDIT-020'));
    expect(undevelopedReason('AF-EDIT-999', en)).toBe('AF-EDIT-999');
    expect(contractReason('AF-EDIT-077', en)).toBe('A supported Goal is not to be supported by contract.');
    expect(contractReason('AF-EDIT-067', en)).toBe(en('AF-EDIT-067'));
  });

  it('says what a mark changed besides from the details of the revision it made until the next change', () => {
    const said = { id: 'g1', made: 4 };
    expect(consequenceShown(said, 'g1', 3)).toBe(false);
    expect(consequenceShown(said, 'g1', 4)).toBe(true);
    expect(consequenceShown(said, 'g1', 5)).toBe(false);
    expect(consequenceShown(said, 'g2', 4)).toBe(false);
  });

  it('keeps each tip and reason to one short sentence, in English and Japanese', () => {
    for (const key of ['undevelopedStale', 'undevelopedSupported', 'supportContractSupported', 'supportContractCounter', 'supportContractInContract', 'publicTip', 'multiplicityLabelCaseHint', 'previewingReason'] as const) {
      expect(en(key).split(' ').length, key).toBeLessThanOrEqual(12);
      expect(en(key).match(/[.:;]/g), key).toHaveLength(1);
      expect(ja(key).match(/。/g), key).toHaveLength(1);
    }
  });
});

describe('the pattern an instance names (T5, R36)', () => {
  const instance = { package: 'pattern_commands', name: 'Argument over each command', identifier: 'argument-over-each-command', version: '1.1', element: 'G2', elementIdentifier: 'G2' };
  const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
  const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
  it('is its name and version, else its identifier or its copy', () => {
    expect(instancePattern(instance, en)).toBe('Argument over each command (version 1.1)');
    expect(instancePattern(instance, ja)).toBe('Argument over each command（バージョン 1.1）');
    expect(instancePattern({ ...instance, name: null, version: null }, en)).toBe('argument-over-each-command');
    expect(instancePattern({ ...instance, name: null, identifier: null }, en)).toBe('pattern_commands (version 1.1)');
  });
});

describe('a confidence argument (A11)', () => {
  const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
  const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);

  it('names the ACPs it argues confidence for, labelled as drawn, in both languages', () => {
    expect(confidenceFor(['ACP1'], en)).toBe('Confidence argument for ACP1');
    expect(confidenceFor(['ACP1', 'ACP2[Confidence]'], en)).toBe('Confidence argument for ACP1, ACP2[Confidence]');
    expect(confidenceFor(['ACP1'], ja)).toBe('ACP1 の確信論証');
  });
});
