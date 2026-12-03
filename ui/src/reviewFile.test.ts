import { describe, expect, it } from 'vitest';
import { reviewName } from './reviewFile';

describe('reviewName', () => {
  it('names a report after its case, as the desktop does', () => {
    expect(reviewName('brake.sacm.xmi', 'json')).toBe('brake.review.json');
    expect(reviewName('brake.xmi', 'md')).toBe('brake.review.md');
    expect(reviewName('brake', 'json')).toBe('brake.review.json');
    expect(reviewName('.sacm.xmi', 'json')).toBe('.sacm.xmi.review.json');
    expect(reviewName('Brake.SACM.XMI', 'json')).toBe('Brake.review.json');
    expect(reviewName('brake.sacm.xml', 'json')).toBe('brake.review.json');
    // A new case's extension (NC6).
    expect(reviewName('brake.sacm', 'json')).toBe('brake.review.json');
    expect(reviewName('brake.sacm', 'md')).toBe('brake.review.md');
    expect(reviewName('Brake.SACM', 'json')).toBe('Brake.review.json');
    expect(reviewName('.sacm', 'json')).toBe('.sacm.review.json');
    expect(reviewName('brake.xml', 'json')).toBe('brake.review.json');
  });
});
