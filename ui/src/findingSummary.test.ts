import { describe, expect, it } from 'vitest';
import { SUMMARY_LIMIT, alsoNames, findingSummary, problemParts } from './findingSummary';

describe('a finding’s summary: its problem’s first sentence (#1031)', () => {
  it('is the first sentence of an English problem', () => {
    expect(findingSummary('The claim is vague. It names no hazard, and no evidence is cited.')).toBe('The claim is vague.');
    expect(findingSummary('Is the claim true? Nothing says.')).toBe('Is the claim true?');
  });

  it('is the first sentence of a Japanese problem', () => {
    expect(findingSummary('主張が曖昧です。危険源が示されていません。')).toBe('主張が曖昧です。');
  });

  it('does not end at an abbreviation followed by a lower-case word, nor inside a version', () => {
    expect(findingSummary('The evidence, e.g. the test report, does not cover the hazard. More follows.')).toBe('The evidence, e.g. the test report, does not cover the hazard.');
    expect(findingSummary('Version v1.2 of the plan is cited, not v1.3. It is out of date.')).toBe('Version v1.2 of the plan is cited, not v1.3.');
  });

  it('does not end at an abbreviation or a list number before a capital, as a node identifier is written', () => {
    expect(findingSummary('The claim, e.g. G3, is vague. More.')).toBe('The claim, e.g. G3, is vague.');
    expect(findingSummary('1. The claim is vague. 2. No hazard.')).toBe('1. The claim is vague.');
    expect(findingSummary('Sn2 cites Rev. B of the plan. It is old.')).toBe('Sn2 cites Rev. B of the plan.');
    expect(findingSummary('Cf. Sn4, which says the same. More.')).toBe('Cf. Sn4, which says the same.');
    // A sentence that ends in a word is a sentence.
    expect(findingSummary('The claim is vague. G3 says more.')).toBe('The claim is vague.');
    expect(findingSummary('The tests number 12. The plan says 14.')).toBe('The tests number 12.');
    expect(findingSummary('It cites plan A. That plan is old.')).toBe('It cites plan A.');
    // A unit or a word that ends real sentences ends one here too.
    expect(findingSummary('The watchdog timeout is 100 ms. The claim cites no test.')).toBe('The watchdog timeout is 100 ms.');
    expect(findingSummary('The plan is listed in the see ref. The claim cites no test.')).toBe('The plan is listed in the see ref.');
    expect(findingSummary('It is in the second vol. The claim cites no test.')).toBe('It is in the second vol.');
    expect(findingSummary('Its period is 2 sec. The claim cites no test.')).toBe('Its period is 2 sec.');
    // A title abbreviation only as one is written, capitalised.
    expect(findingSummary('Reviewed by Dr. Smith in May. More.')).toBe('Reviewed by Dr. Smith in May.');
  });

  it('is the whole first line of a problem with no full stop', () => {
    expect(findingSummary('No evidence for G3')).toBe('No evidence for G3');
    expect(findingSummary('No evidence for G3\nThe solution cites nothing.')).toBe('No evidence for G3');
  });

  it('starts at the first line with text, and is the same from the whole problem as from that line', () => {
    const problem = '\n\n  The claim is vague. It names no hazard.\nSecond line.';
    expect(findingSummary(problem)).toBe('The claim is vague.');
    expect(findingSummary('The claim is vague. It names no hazard.')).toBe(findingSummary(problem));
    expect(findingSummary('   ')).toBe('');
  });

  it('is cut with an ellipsis at a word, about 160 characters at most', () => {
    const long = `${'The argument relies on a single assumption '.repeat(6)}that is never stated. Then more.`;
    const summary = findingSummary(long);
    expect(summary.endsWith('…')).toBe(true);
    expect([...summary].length).toBeLessThanOrEqual(SUMMARY_LIMIT);
    expect([...summary].length).toBeGreaterThan(120);
    // At a word: what comes before the ellipsis is a whole word of the problem.
    expect(long.startsWith(summary.slice(0, -1))).toBe(true);
    expect(long[summary.length - 1]).toBe(' ');
  });

  it('cuts a long sentence with no spaces, as Japanese is written, at a character', () => {
    const long = `${'主張が曖昧'.repeat(40)}です。次の文。`;
    const summary = findingSummary(long);
    expect(summary.endsWith('…')).toBe(true);
    expect([...summary].length).toBe(SUMMARY_LIMIT);
  });
});

describe('a finding’s problem in the detail (#1031)', () => {
  it('leads with the first sentence, whole, then the rest', () => {
    expect(problemParts('The claim is vague. It names no hazard.\nSee G3.')).toEqual({ lead: 'The claim is vague.', rest: ' It names no hazard.\nSee G3.' });
    // Together, the problem as written, but for white space around it.
    const problem = '\n  Vague.\nAnd unbounded.\n';
    const { lead, rest } = problemParts(problem);
    expect(lead + rest).toBe(problem.trim());
    expect(problemParts('No full stop')).toEqual({ lead: 'No full stop', rest: '' });
    const long = `${'word '.repeat(60)}end. Next.`;
    expect(problemParts(long).lead).toBe(`${'word '.repeat(60)}end.`);
  });
});

describe('the case’s identifiers a finding also names (#1031)', () => {
  const ids = new Map([
    ['G1', 'id-g1'],
    ['G3', 'id-g3'],
    ['Sn2', 'id-sn2'],
    ['C1.2', 'id-c12'],
  ]);

  it('names each identifier of the case in the texts once, in the order they come, not the finding’s own', () => {
    expect(alsoNames(['G1 relies on Sn2, as G3 does; see Sn2.', null], 'id-g1', ids)).toEqual([
      { identifier: 'Sn2', id: 'id-sn2' },
      { identifier: 'G3', id: 'id-g3' },
    ]);
  });

  it('names only whole identifiers: not inside a longer one, nor a guideline id or a word that is not the case’s', () => {
    expect(alsoNames(['SG3, G30 and G3x are not G3.1; CL.3 and EV.4 are guidelines.'], null, ids)).toEqual([]);
    expect(alsoNames(['C1.2 is the context.'], null, ids)).toEqual([{ identifier: 'C1.2', id: 'id-c12' }]);
  });

  it('names both ends of a range', () => {
    expect(alsoNames(['Goals G1-G3 lack context.'], null, ids)).toEqual([
      { identifier: 'G1', id: 'id-g1' },
      { identifier: 'G3', id: 'id-g3' },
    ]);
  });

  it('does not name an identifier of another module’s reference', () => {
    expect(alsoNames(['It cites [Brakes]G3, not G1.'], null, ids)).toEqual([{ identifier: 'G1', id: 'id-g1' }]);
  });

  it('finds them in Japanese text, beside kana', () => {
    expect(alsoNames(['G3を支える証拠Sn2がありません。'], null, ids)).toEqual([
      { identifier: 'G3', id: 'id-g3' },
      { identifier: 'Sn2', id: 'id-sn2' },
    ]);
  });
});
