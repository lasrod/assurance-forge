import { describe, expect, it } from 'vitest';
import { DEFAULT_FILTERS, DEFAULT_LAYOUT, DEFAULT_OPTIONAL, readDevelopment, readLayout, readOptional, readProblemFilters } from './layout';

// The earlier version's `{ layout }` wrapper is unwrapped by loadLayout, by its key.

describe('readLayout', () => {
  it('reads a stored layout, hidden views and their sizes included', () => {
    const layout = {
      open: { start: true, end: false, bottom: true },
      size: { start: 20, end: null },
      hidden: ['caseExplorer'],
      viewSize: { argumentNavigator: 12 },
    };
    // No size is the default's: the bottom dock's height.
    expect(readLayout(layout)).toEqual({ ...layout, size: { start: 20, bottom: 18 } });
  });

  it('gives the bottom dock its default height until the user sets one', () => {
    expect(DEFAULT_LAYOUT.size).toEqual({ bottom: 18 });
    expect(readLayout({ open: { bottom: true }, size: {} }).size).toEqual({ bottom: 18 });
    expect(readLayout({ open: { bottom: true }, size: { bottom: null } }).size).toEqual({ bottom: 18 });
    expect(readLayout({ open: { bottom: true }, size: { bottom: 12 } }).size).toEqual({ bottom: 12 });
  });

  it('drops what is not a size, and is the default for what is not a layout', () => {
    const read = readLayout({ open: { start: 'yes' }, size: { start: 'abc', end: -3, bottom: 9 }, viewSize: { a: {} } });
    expect(read.open).toEqual(DEFAULT_LAYOUT.open);
    expect(read.size).toEqual({ bottom: 9 });
    expect(read.viewSize).toEqual({});
    expect(readLayout('nonsense')).toEqual(DEFAULT_LAYOUT);
    expect(readLayout(null)).toEqual(DEFAULT_LAYOUT);
  });
});

describe('readOptional (CS11)', () => {
  it('is off unless the user turned it on', () => {
    expect(DEFAULT_OPTIONAL).toEqual({ cse: false });
    expect(readOptional({ cse: true })).toEqual({ cse: true });
    expect(readOptional({ cse: 'yes' })).toEqual({ cse: false });
    expect(readOptional({})).toEqual({ cse: false });
    expect(readOptional(null)).toEqual({ cse: false });
    expect(readOptional('nonsense')).toEqual({ cse: false });
  });
});

describe('readProblemFilters (PL8)', () => {
  it('keeps what is turned off, and drops what is no filter', () => {
    expect(DEFAULT_FILTERS).toEqual({ severities: [], sources: [] });
    expect(readProblemFilters({ severities: ['info', 'nonsense'], sources: ['glossary', 3] })).toEqual({ severities: ['info'], sources: ['glossary'] });
    expect(readProblemFilters({ severities: 'info' })).toEqual({ severities: [], sources: [] });
    expect(readProblemFilters(null)).toEqual(DEFAULT_FILTERS);
  });
});

describe('readDevelopment (DL18)', () => {
  it('is on only when the stored choice is true', () => {
    expect(readDevelopment(true)).toBe(true);
    expect(readDevelopment('true')).toBe(false);
    expect(readDevelopment({ on: true })).toBe(false);
    expect(readDevelopment(null)).toBe(false);
  });
});
