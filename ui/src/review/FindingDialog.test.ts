import { describe, expect, it } from 'vitest';
import { findingMissing, reviewRefusal } from './FindingDialog';
import { translate, type MessageKey } from '../i18n/messages';

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

describe('review refusals (FI3)', () => {
  it('words each code with what it names', () => {
    expect(reviewRefusal('AF-REVIEW-004', ['AR.3', 'AR.7', 'AR.6'], en)).toBe('AR.3 is retired: cite AR.7, AR.6 instead.');
    expect(reviewRefusal('AF-REVIEW-005', ['EV.4', 'claim_review'], en)).toBe('EV.4 is not a guideline of this node’s profile.');
    expect(reviewRefusal('AF-REVIEW-006', ['structure', 'wording'], en)).toBe('A finding cites the guidelines of one check.');
    expect(reviewRefusal('AF-REVIEW-008', [], en)).toBe('Say what is wrong.');
    expect(reviewRefusal('AF-REVIEW-078', ['F1'], en)).toBe(
      'F1 was filed when this element was of another kind. Resolve it and file it again, or edit it to cite another guideline.',
    );
    // A finding cites one guideline (D1 of the SCCG 0.12 plan).
    expect(reviewRefusal('AF-REVIEW-060', ['CL.1', 'CL.2'], en)).toBe('A finding cites one guideline.');
    // Built on one rejected, removed or stale (AU4, #976): not 'Nothing is open to review'.
    expect(reviewRefusal('AF-REVIEW-033', ['P3', 'P2'], en)).toBe('P3 is built on P2, which is rejected, removed or stale.');
    // Given without its ids, it leaves no blanks.
    expect(reviewRefusal('AF-REVIEW-031', ['P3', '2'], en)).toContain('Change 2 names a description by its number');
    expect(reviewRefusal('AF-REVIEW-056', ['F1'], en)).toBe('F1 was withdrawn by the agent that filed it.');
    expect(reviewRefusal('AF-REVIEW-033', [], en)).toBe('The proposal is built on one that is rejected, removed or stale.');
  });

  it('words an unknown code as unavailable, and never leaves a placeholder', () => {
    expect(reviewRefusal('AF-REVIEW-999', [], en)).toContain('Nothing is open to review');
    for (let code = 1; code <= 10; code += 1) {
      const id = `AF-REVIEW-${String(code).padStart(3, '0')}`;
      expect(reviewRefusal(id, ['X.1', 'Y.2'], en)).not.toContain('{');
      expect(reviewRefusal(id, ['X.1', 'Y.2'], (key, values) => translate('ja', key, values))).not.toContain('{');
    }
  });
});

// #1217: why File finding is unavailable, the first thing missing in the form's order.
describe('what a finding still needs', () => {
  it('is a guideline, then the problem, then nothing', () => {
    expect(findingMissing(null, '')).toBe('reviewRefusedNoGuideline');
    expect(findingMissing(null, 'Vague.')).toBe('reviewRefusedNoGuideline');
    expect(findingMissing('CL.1', ' ')).toBe('reviewRefusedNoProblem');
    expect(findingMissing('CL.1', 'Vague.')).toBeNull();
  });
});
