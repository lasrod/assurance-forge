import { describe, expect, it } from 'vitest';
import { markingShown, type Marking } from './ElementProperties';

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
