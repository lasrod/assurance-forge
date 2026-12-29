import { describe, expect, it } from 'vitest';
import { folderOf, openedOn } from './Welcome';

// A desktop's recent file shows its folder under its name, not its whole
// path, which would say the name twice (#1079).
describe('folderOf', () => {
  it('takes the name off a Windows path, and a POSIX one', () => {
    expect(folderOf('C:\\Users\\reviewer\\cases\\brakes.sacm', 'brakes.sacm')).toBe('C:\\Users\\reviewer\\cases');
    expect(folderOf('/home/reviewer/cases/brakes.sacm', 'brakes.sacm')).toBe('/home/reviewer/cases');
    expect(folderOf('\\\\server\\share\\brakes.sacm', 'brakes.sacm')).toBe('\\\\server\\share');
  });

  it('keeps a root its separator', () => {
    expect(folderOf('C:\\brakes.sacm', 'brakes.sacm')).toBe('C:\\');
    expect(folderOf('/brakes.sacm', 'brakes.sacm')).toBe('/');
    // The desktop keeps the verbatim prefix on a path it cannot shorten.
    expect(folderOf('\\\\?\\D:\\brakes.sacm', 'brakes.sacm')).toBe('\\\\?\\D:\\');
    expect(folderOf('\\\\?\\D:\\cases\\brakes.sacm', 'brakes.sacm')).toBe('\\\\?\\D:\\cases');
  });

  it('shows a path whole that does not end in the name as a file of its own', () => {
    expect(folderOf('C:\\cases\\old-brakes.sacm', 'brakes.sacm')).toBe('C:\\cases\\old-brakes.sacm');
    expect(folderOf('C:\\cases\\other.sacm', 'brakes.sacm')).toBe('C:\\cases\\other.sacm');
    expect(folderOf('brakes.sacm', 'brakes.sacm')).toBe('brakes.sacm');
    expect(folderOf('C:\\cases\\brakes.sacm', '')).toBe('C:\\cases\\brakes.sacm');
  });
});

describe('openedOn', () => {
  it('keeps the start page usable when a stored time is outside the calendar', () => {
    for (const language of ['en', 'ja'] as const) {
      expect(openedOn(Number.MAX_SAFE_INTEGER, language)).toBeNull();
      expect(openedOn(Number.NaN, language)).toBeNull();
      expect(openedOn(0, language)).toMatch(/1969|1970/);
    }
  });
});
