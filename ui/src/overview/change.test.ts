// What a change affects as the overview marks and lists it (#1489).

import { describe, expect, it } from 'vitest';
import { edgeKey } from '../canvas/draw';
import type { ChangeImpact, ChangeInput, ChangeReport } from '../core/Core';
import { translate } from '../i18n/messages';
import { before, changeCounts, citedFor, marksOfChange, openOf, thingsOf, toLookAt, unknownOf } from './change';
import { unknownWords } from './ChangeView';

const input = (key: string | null, compared: ChangeInput['compared'], examined: string[], now: string | null, name: string | null = key): ChangeInput => ({
  itself: false,
  key,
  name,
  nameLanguage: null,
  examined,
  unversioned: false,
  now,
  note: null,
  compared,
});
const report = (artifact: string, state: ChangeReport['state'], evidence: string[], more: Partial<ChangeReport> = {}): ChangeReport => ({
  artifact,
  name: artifact,
  nameLanguage: null,
  version: null,
  state,
  inputs: [],
  unread: false,
  evidence,
  repeats: [],
  rests: [],
  lines: [],
  question: artifact,
  decision: null,
  suggestion: null,
  ...more,
});
const impact = (reports: ChangeReport[], more: Partial<ChangeImpact> = {}): ChangeImpact => ({
  revision: 1,
  name: 'B',
  madeAt: null,
  reports,
  noReport: [],
  elsewhere: [],
  unknownRepeats: [],
  aboveUnknown: [],
  unused: [],
  ...more,
});

describe('what a change affects, in the overview (#1489)', () => {
  it('names what the reports cover once, what changed first', () => {
    const things = thingsOf(
      impact([
        report('A', 'notAffected', ['s1'], { inputs: [input('hyd', 'same', ['1'], '1'), input('new', 'notKnown', ['1'], null)] }),
        report('B', 'notAffected', ['s2'], { inputs: [input('unit', 'same', ['2'], '2')] }),
        report('C', 'lookAgain', ['s3'], { inputs: [input('unit', 'changed', ['1'], '2')] }),
      ]),
    );
    expect(things.map((thing) => thing.key)).toEqual(['unit', 'new', 'hyd']);
    // One report has examined the new version already: what is left behind is the other's.
    expect(things[0]!.examined).toEqual(['2', '1']);
    expect(before(things[0]!)).toEqual(['1']);
    expect(before(things[2]!)).toEqual(['1']);
  });

  it('keeps two things without a key apart by their names', () => {
    const inputs = [input(null, 'notKnown', [], null, 'Bench'), input(null, 'notKnown', [], null, 'Rig')];
    expect(thingsOf(impact([report('A', 'notKnown', ['s1'], { inputs })]))).toHaveLength(2);
  });

  it('marks a node with the most it is: to look at again, resting on it, not known', () => {
    const line = { relationship: 'r', from: 'g1', to: 's1' };
    const marks = marksOfChange(
      impact(
        [
          // Not known, and cited by the same evidence as one to look at again.
          report('A', 'notKnown', ['s1', 's2'], { rests: ['g2'], lines: [{ relationship: 'q', from: 'g2', to: 's2' }] }),
          report('B', 'lookAgain', ['s1'], { rests: ['g1'], lines: [line] }),
          report('C', 'notAffected', ['s3'], { rests: ['g3'] }),
        ],
        { noReport: ['s4'], elsewhere: ['g1', 'g5'], unknownRepeats: ['s5'], aboveUnknown: ['g1', 'g6'] },
      ),
    );
    expect(Object.fromEntries(marks.nodes)).toEqual({ s1: 'again', g1: 'rests', s2: 'unknown', s4: 'unknown', s5: 'unknown', g5: 'unknown', g2: 'aboveUnknown', g6: 'aboveUnknown' });
    expect([...marks.lines]).toEqual([edgeKey(line)]);
    expect(changeCounts(marks, ['s1', 'g1', 's2', 's3', 'g3'])).toEqual({ again: 1, rests: 1, unknown: 1, aboveUnknown: 0 });
  });

  it('marks an away Solution as the evidence it repeats, and says the goal over it', () => {
    const lines = [{ relationship: 'r', from: 'g1', to: 'away' }];
    const marks = marksOfChange(impact([report('A', 'lookAgain', ['s1'], { repeats: ['away'], rests: ['g1'], lines }), report('B', 'notKnown', ['s2'], { repeats: ['away2'] })]));
    expect(marks.nodes.get('away')).toBe('again');
    expect(marks.nodes.get('away2')).toBe('unknown');
    expect(citedFor(report('A', 'lookAgain', ['s1'], { repeats: ['away'], lines }))).toEqual(['g1']);
  });

  it('puts no module first for what only rests on what is not known', () => {
    const marks = marksOfChange(impact([], { noReport: ['s1'], aboveUnknown: ['g1'] }));
    expect(toLookAt(marks, ['g0', 'g1'])).toBe(false);
    expect(toLookAt(marks, ['g1', 's1'])).toBe(true);
  });

  it('never says 0 reports while something else is not known', () => {
    const said = (of: ChangeImpact) => unknownWords(unknownOf(of), (key, values) => translate('en', key, values));
    expect(said(impact([], { noReport: ['s1', 's2'], elsewhere: ['g1'] }))).toBe('3 other elements');
    expect(said(impact([report('A', 'notKnown', ['s1'])], { noReport: ['s2'] }))).toBe('1 report, 1 other element');
    expect(said(impact([]))).toBe('0 reports');
  });

  it('says what a report is cited for: what is right above its evidence, and what it answers', () => {
    const lines = [
      { relationship: 'r', from: 'g1', to: 's1' },
      { relationship: 't', from: 'top', to: 'g1' },
      { relationship: 'answer', from: 's2', to: 'g2' },
    ];
    expect(citedFor(report('A', 'lookAgain', ['s1', 's2'], { lines }))).toEqual(['g1', 'g2']);
  });

  it('marks nothing for a report still valid, and all of one that needs new evidence (WC8)', () => {
    const decided = (verdict: 'stillValid' | 'needsNewEvidence') => ({ decision: { verdict, reason: 'Why.', by: null, at: 1, suggestedBy: null } });
    const line = { relationship: 'r', from: 'g1', to: 's1' };
    const held = impact([report('A', 'lookAgain', ['s1'], { rests: ['g1'], lines: [line], ...decided('stillValid') }), report('B', 'lookAgain', ['s2'], { rests: ['g1'], ...decided('needsNewEvidence') })]);
    const marks = marksOfChange(held);
    expect([...marks.nodes]).toEqual([
      ['s2', 'again'],
      ['g1', 'rests'],
    ]);
    expect(marks.lines.has(edgeKey(line))).toBe(false);
    expect(openOf(held).map((each) => each.artifact)).toEqual(['B']);
  });

  it('says a report still valid is not known while something it covers is not', () => {
    const decision = { verdict: 'stillValid' as const, reason: 'Why.', by: null, at: 1, suggestedBy: null };
    const inputs = [input('unit', 'changed', ['1'], '2'), input('bench', 'notKnown', ['1'], null)];
    const held = impact([
      report('A', 'lookAgain', ['s1'], { rests: ['g1'], inputs, decision }),
      report('B', 'lookAgain', ['s2'], { unread: true, decision }),
      report('C', 'lookAgain', ['s3'], { inputs: [inputs[0]!], decision }),
      // Not decided yet: to look at again, which is said first.
      report('D', 'lookAgain', ['s4'], { inputs }),
    ]);
    expect([...marksOfChange(held).nodes]).toEqual([
      ['s4', 'again'],
      ['s1', 'unknown'],
      ['s2', 'unknown'],
      ['g1', 'aboveUnknown'],
    ]);
    expect(unknownOf(held).reports).toBe(2);
    expect(openOf(held).map((each) => each.artifact)).toEqual(['D']);
  });
});
