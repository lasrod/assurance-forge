import { describe, expect, it } from 'vitest';
import type { Problem } from './core/Core';
import { shown, sourceFilter, toggled } from './ProblemsPanel';

const problem = (fields: Partial<Problem>): Problem => ({
  source: 'gsn',
  severity: 'error',
  code: 'AF-GSN-004',
  requirement: null,
  template: null,
  arguments: [],
  elements: [],
  relationship: null,
  line: null,
  column: null,
  repairs: [],
  ...fields,
});

describe('the Problems panel filters (PL8)', () => {
  it('names each source by where to look: the file holds what was read and what validation finds', () => {
    expect(sourceFilter('gsn')).toBe('argument');
    expect(sourceFilter('sacm')).toBe('file');
    expect(sourceFilter('read')).toBe('file');
    expect(sourceFilter('diagram')).toBe('diagram');
    expect(sourceFilter('evidence')).toBe('evidence');
    expect(sourceFilter('glossary')).toBe('glossary');
    expect(sourceFilter('cse')).toBe('cse');
  });

  it('shows a problem only when its severity and its source are both on', () => {
    const info = problem({ source: 'glossary', severity: 'info' });
    expect(shown(info, { severities: [], sources: [] })).toBe(true);
    expect(shown(info, { severities: ['info'], sources: [] })).toBe(false);
    expect(shown(info, { severities: [], sources: ['glossary'] })).toBe(false);
    expect(shown(problem({ source: 'read' }), { severities: [], sources: ['file'] })).toBe(false);
  });

  it('turns one filter off, and on again', () => {
    const off = toggled({ severities: [], sources: [] }, { severity: 'info' });
    expect(off).toEqual({ severities: ['info'], sources: [] });
    expect(toggled(off, { severity: 'info' })).toEqual({ severities: [], sources: [] });
    expect(toggled(off, { source: 'evidence' })).toEqual({ severities: ['info'], sources: ['evidence'] });
  });
});
