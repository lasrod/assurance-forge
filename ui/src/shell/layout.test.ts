import { describe, expect, it, vi } from 'vitest';
import {
  BOTTOM_HEIGHT,
  FIND_HEIGHT,
  DEFAULT_FILTERS,
  DEFAULT_LAYOUT,
  PANELS,
  choosePanels,
  keptLayout,
  listedPanels,
  loadLanguage,
  loadPanels,
  loadProblemFilters,
  loadTheme,
  panelOn,
  readDevelopment,
  readSharedOnce,
  readLayout,
  readPanels,
  readProblemFilters,
  saveLanguage,
  saveTheme,
  shownLayout,
  viewShown,
} from './layout';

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

describe("Find's height", () => {
  const open = { start: true, end: true, bottom: true };
  it('is the default until the user drags it, and is not kept as theirs', () => {
    expect(shownLayout({ open, size: {} }, 'wide').viewSize).toEqual({ find: FIND_HEIGHT });
    expect(shownLayout({ open, size: {}, viewSize: { find: 12 } }, 'wide').viewSize).toEqual({ find: 12 });
    expect(shownLayout({ open, size: {} }, 'narrow').viewSize).toBeUndefined();
    expect(keptLayout({ open, size: {}, viewSize: { find: FIND_HEIGHT, caseExplorer: 9 } }, { open, size: {} }).viewSize).toEqual({ caseExplorer: 9 });
    expect(keptLayout({ open, size: {}, viewSize: { find: 30 } }, { open, size: {} }).viewSize).toEqual({ find: 30 });
    expect(keptLayout({ open, size: {}, viewSize: { find: FIND_HEIGHT } }, { open, size: {}, viewSize: { find: 30 } }).viewSize).toEqual({ find: FIND_HEIGHT });
  });
});

describe('the panels a user turns on and off (CS11, amended 4 December 2026)', () => {
  it('has every panel on at first but Claims and evidence', () => {
    expect(PANELS.filter((id) => panelOn({}, id))).toEqual(['caseExplorer', 'argumentNavigator', 'elementProperties', 'patternProperties', 'problems', 'glossary', 'evidence', 'guidelines', 'review', 'patterns']);
    expect(panelOn({}, 'cse')).toBe(false);
    expect(panelOn({ cse: true, problems: false }, 'cse')).toBe(true);
    expect(panelOn({ cse: true, problems: false }, 'problems')).toBe(false);
  });

  it('reads only known panels with true or false', () => {
    expect(readPanels({ cse: true, glossary: false })).toEqual({ cse: true, glossary: false });
    expect(readPanels({ cse: 'yes', diagram: false, review: 1 })).toEqual({});
    expect(readPanels(null)).toEqual({});
    expect(readPanels(['cse'])).toEqual({});
    expect(readPanels('nonsense')).toEqual({});
  });

  it('keeps the choices made, and has the defaults for none or unreadable ones', () => {
    const stored: Record<string, string> = { 'assurance-forge.panels.v1': '{"glossary":false}' };
    vi.stubGlobal('localStorage', { getItem: (key: string) => stored[key] ?? null });
    try {
      expect(loadPanels()).toEqual({ glossary: false });
      stored['assurance-forge.panels.v1'] = '{not json';
      expect(loadPanels()).toEqual({});
      delete stored['assurance-forge.panels.v1'];
      expect(loadPanels()).toEqual({});
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it('records the panel whose check changed, and names one turned on', () => {
    const on = PANELS.filter((id) => panelOn({}, id));
    expect(choosePanels({}, on)).toEqual({ choices: {}, turnedOn: [] });
    expect(choosePanels({}, on.filter((id) => id !== 'glossary'))).toEqual({ choices: { glossary: false }, turnedOn: [] });
    expect(choosePanels({ glossary: false }, [...on, 'cse'])).toEqual({ choices: { glossary: true, cse: true }, turnedOn: ['glossary', 'cse'] });
    // A check that is no panel changes nothing.
    expect(choosePanels({}, [...on, 'development']).choices).toEqual({});
  });

  it('lists Pattern Properties only for a pattern file, and keeps its choice while a case is open (TP19)', () => {
    expect(listedPanels(true)).toContain('patternProperties');
    expect(listedPanels(false)).not.toContain('patternProperties');
    expect(listedPanels(false)).toEqual(PANELS.filter((id) => id !== 'patternProperties'));
    // A case's menu, with Glossary unchecked: Pattern Properties, which it did not list, stays as it was.
    const caseOn = listedPanels(false).filter((id) => panelOn({}, id) && id !== 'glossary');
    expect(choosePanels({}, caseOn, listedPanels(false))).toEqual({ choices: { glossary: false }, turnedOn: [] });
    expect(choosePanels({ patternProperties: false }, caseOn, listedPanels(false)).choices).toEqual({ patternProperties: false, glossary: false });
    // A pattern's menu changes it.
    const patternOn = listedPanels(true).filter((id) => panelOn({}, id) && id !== 'patternProperties');
    expect(choosePanels({}, patternOn, listedPanels(true)).choices).toEqual({ patternProperties: false });
  });
});

describe('readProblemFilters (PL8, PF4)', () => {
  it('keeps the severities turned off and the kinds hidden, and drops what is no filter', () => {
    expect(DEFAULT_FILTERS).toEqual({ severities: [], kinds: [] });
    expect(readProblemFilters({ severities: ['info', 'nonsense'], kinds: ['SACM-MULT-001', 3, 'SACM-MULT-001', 'not a code', 'x'.repeat(65)] })).toEqual({
      severities: ['info'],
      kinds: ['SACM-MULT-001'],
    });
    expect(readProblemFilters({ severities: 'info', kinds: 'AF-GSN-001' })).toEqual({ severities: [], kinds: [] });
    expect(readProblemFilters(null)).toEqual(DEFAULT_FILTERS);
  });
});

describe('loadProblemFilters', () => {
  function storage(stored: Record<string, string>) {
    vi.stubGlobal('localStorage', { getItem: (key: string) => stored[key] ?? null });
  }

  it('reads the severities and the kinds kept', () => {
    storage({ 'assurance-forge.problem-filters.v2': JSON.stringify({ severities: ['info'], kinds: ['AF-VIEW-003'] }) });
    expect(loadProblemFilters()).toEqual({ severities: ['info'], kinds: ['AF-VIEW-003'] });
    vi.unstubAllGlobals();
  });

  it('is everything shown with nothing kept, or what is kept unreadable', () => {
    storage({});
    expect(loadProblemFilters()).toEqual(DEFAULT_FILTERS);
    storage({ 'assurance-forge.problem-filters.v2': '{not json' });
    expect(loadProblemFilters()).toEqual(DEFAULT_FILTERS);
    vi.unstubAllGlobals();
  });
});

describe('the theme and the language kept (#2032)', () => {
  it('are what was chosen, and none where nothing, something else or no storage is there', () => {
    const stored: Record<string, string> = {};
    vi.stubGlobal('localStorage', { getItem: (key: string) => stored[key] ?? null, setItem: (key: string, value: string) => void (stored[key] = value) });
    expect([loadTheme(), loadLanguage()]).toEqual([null, null]);
    saveTheme('dark');
    saveLanguage('ja');
    expect([loadTheme(), loadLanguage()]).toEqual(['dark', 'ja']);
    saveTheme('system');
    expect(loadTheme()).toBe('system');
    for (const key of Object.keys(stored)) stored[key] = 'blue';
    expect([loadTheme(), loadLanguage()]).toEqual([null, null]);
    vi.stubGlobal('localStorage', undefined);
    saveTheme('light');
    expect([loadTheme(), loadLanguage()]).toEqual([null, null]);
    vi.unstubAllGlobals();
  });
});

describe('readSharedOnce (#996)', () => {
  it('draws shared leaves once only when the stored choice is true', () => {
    expect(readSharedOnce(true)).toBe(true);
    expect(readSharedOnce('true')).toBe(false);
    expect(readSharedOnce(null)).toBe(false);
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

describe('viewShown', () => {
  const measure = (views: { id: string; shown: boolean }[]) => ({
    tier: 'wide' as const,
    docks: [{ id: 'bottom' as const, name: 'Problems', open: true, size: 18, min: 7, max: 40, views }],
    centre: { inline: 60, block: 30 },
  });

  it('says a view shows only as the Workspace measured it', () => {
    expect(viewShown(measure([{ id: 'problems', shown: false }, { id: 'evidence', shown: true }]), 'evidence')).toBe(true);
    expect(viewShown(measure([{ id: 'problems', shown: true }, { id: 'evidence', shown: false }]), 'evidence')).toBe(false);
    expect(viewShown(measure([{ id: 'problems', shown: true }]), 'evidence')).toBe(false);
  });

  it('shows nothing before the first measure', () => {
    expect(viewShown(null, 'evidence')).toBe(false);
  });
});
