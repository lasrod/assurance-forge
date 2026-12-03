import { describe, expect, it } from 'vitest';
import { BOTTOM_HEIGHT, DEFAULT_FILTERS, DEFAULT_LAYOUT, DEFAULT_OPTIONAL, keptLayout, readDevelopment, readLayout, readOptional, readProblemFilters, shownLayout } from './layout';

// The earlier version's `{ layout }` wrapper is unwrapped by loadLayout, by its key.

describe('readLayout', () => {
  it('reads a stored layout, hidden views and their sizes included', () => {
    const layout = {
      open: { start: true, end: false, bottom: true },
      size: { start: 20, end: null },
      hidden: ['caseExplorer'],
      viewSize: { argumentNavigator: 12 },
    };
    expect(readLayout(layout)).toEqual(layout);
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

describe("the bottom dock's height", () => {
  const open = { start: true, end: true, bottom: true };
  it('is the default where the user set none, or reset it, but not at the narrow tier', () => {
    expect(shownLayout({ open, size: {} }, 'wide').size).toEqual({ bottom: BOTTOM_HEIGHT });
    expect(shownLayout({ open, size: { bottom: null } }, 'medium').size).toEqual({ bottom: BOTTOM_HEIGHT });
    expect(shownLayout({ open, size: {} }, null).size).toEqual({ bottom: BOTTOM_HEIGHT });
    expect(shownLayout({ open, size: { bottom: 12 } }, 'wide').size).toEqual({ bottom: 12 });
    expect(shownLayout({ open, size: {} }, 'narrow').size).toEqual({});
  });

  it("keeps the user's own height, never the default it was shown", () => {
    const none = { open, size: {} };
    // Another dock changed: the default it was shown is not kept.
    expect(keptLayout({ open, size: { start: 20, bottom: BOTTOM_HEIGHT } }, none).size).toEqual({ start: 20 });
    // Dragged, or reset: the user's.
    expect(keptLayout({ open, size: { bottom: 25 } }, none).size).toEqual({ bottom: 25 });
    expect(keptLayout({ open, size: { bottom: null } }, { open, size: { bottom: 25 } }).size).toEqual({ bottom: null });
    // Once theirs, the same height stays theirs.
    expect(keptLayout({ open, size: { bottom: BOTTOM_HEIGHT } }, { open, size: { bottom: 25 } }).size).toEqual({ bottom: BOTTOM_HEIGHT });
    expect(DEFAULT_LAYOUT.size).toEqual({});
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
