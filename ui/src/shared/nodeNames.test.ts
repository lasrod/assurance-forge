import { describe, expect, it } from 'vitest';
import { drawnName, drawnText, saidBeside } from './nodeNames';

describe('saidBeside', () => {
  it('passes over a name that is the identifier again, or blank, to the statement', () => {
    expect(saidBeside('G1', 'Top', 'The system is safe')).toBe('Top');
    expect(saidBeside('G1', 'G1', 'The system is safe')).toBe('The system is safe');
    expect(saidBeside('G1', ' G1 ', 'The system is safe')).toBe('The system is safe');
    expect(saidBeside('G1', '  ', 'The system is safe')).toBe('The system is safe');
    expect(saidBeside('G1', 'G1', null)).toBe('');
  });
});

describe('drawnName (#1293)', () => {
  const line = (text: string) => ({ text, role: 'module' as const, x: 0, baseline: 0, width: 0, size: 12, weight: 600 });
  it('says a node the outline does not list by the text it is drawn with, then its kind', () => {
    expect(drawnText({ text: [line(' Vehicle '), line('braking')] })).toBe('Vehicle braking');
    expect(drawnName({ id: 'pkg_vehicle', kind: 'module', text: [line('Vehicle')] })).toBe('Vehicle, Module');
    // Its id only where nothing is drawn.
    expect(drawnName({ id: 'pkg_x', kind: 'module', text: [] })).toBe('Module pkg_x');
  });
});
