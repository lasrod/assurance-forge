// What readers can see (X4), kept per user: its defaults, a stored choice
// checked, and modules asked only of a case with more than one.

import { describe, expect, it } from 'vitest';

import { asked, DEFAULT_READING, readReading } from './exportReading';

describe('what readers can see, kept', () => {
  it('is descriptions, glossary and modules on and SACM details off, unless chosen otherwise', () => {
    expect(DEFAULT_READING).toEqual({ descriptions: true, glossary: true, modules: true, sacm: false });
    expect(readReading(null)).toEqual(DEFAULT_READING);
    expect(readReading({ sacm: true, glossary: 'yes', modules: false })).toEqual({ descriptions: true, glossary: true, modules: false, sacm: true });
  });

  it('asks for modules only of a case with more than one', () => {
    expect(asked(DEFAULT_READING, 1).modules).toBe(false);
    expect(asked(DEFAULT_READING, 3).modules).toBe(true);
    expect(asked({ ...DEFAULT_READING, modules: false }, 3).modules).toBe(false);
  });
});
