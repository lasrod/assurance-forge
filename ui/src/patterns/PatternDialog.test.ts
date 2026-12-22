import { describe, expect, it } from 'vitest';
import { patternMissing } from './PatternDialog';

// #1217: why Create is unavailable, the first blank field in their order.
describe('what a new pattern still needs', () => {
  it('is its name, then its identifier, then its version', () => {
    expect(patternMissing({ name: ' ', identifier: '', version: '' })).toBe('nameMissing');
    expect(patternMissing({ name: 'Hazards', identifier: ' ', version: '' })).toBe('patternIdentifierMissing');
    expect(patternMissing({ name: 'Hazards', identifier: 'hazards', version: ' ' })).toBe('patternVersionMissing');
    expect(patternMissing({ name: 'Hazards', identifier: 'hazards', version: '1.0' })).toBeNull();
  });
});
