// What readers can see (X4), kept per user: its defaults, a stored choice
// checked, and modules asked only of a case with more than one.

import { describe, expect, it } from 'vitest';

import { asked, DEFAULT_READING, readReading } from './exportReading';

describe('what readers can see, kept', () => {
  it('is descriptions, glossary and modules on and SACM details off, unless chosen otherwise', () => {
    expect(DEFAULT_READING).toEqual({ descriptions: true, glossary: true, modules: true, sacm: false, evidence: false, problems: false, findings: false });
    expect(readReading(null)).toEqual(DEFAULT_READING);
    expect(readReading({ sacm: true, glossary: 'yes', modules: false })).toEqual({ ...DEFAULT_READING, modules: false, sacm: true });
  });

  it('has evidence locations, problems and review findings off unless turned on (X7, DX15, DX16)', () => {
    for (const key of ['evidence', 'problems', 'findings'] as const) {
      expect(DEFAULT_READING[key], key).toBe(false);
      // A choice kept before X7 has none of them: off.
      expect(readReading({ descriptions: false, glossary: true, modules: true, sacm: true })[key], key).toBe(false);
      expect(readReading({ [key]: 'on' })[key], key).toBe(false);
      expect(readReading({ [key]: true })[key], key).toBe(true);
    }
  });

  it('asks for modules only of a case with more than one', () => {
    expect(asked(DEFAULT_READING, 1).modules).toBe(false);
    expect(asked(DEFAULT_READING, 3).modules).toBe(true);
    expect(asked({ ...DEFAULT_READING, modules: false }, 3).modules).toBe(false);
  });
});
