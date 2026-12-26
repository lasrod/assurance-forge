import { describe, expect, it } from 'vitest';
import type { ConnectTarget } from '../core/Core';
import { connectFilter, joinAsked, oneLine, type ConnectRow } from './ConnectDialog';

const target = (id: string, support: boolean, context: boolean): ConnectTarget => ({
  id,
  module: null,
  refusal: null,
  develops: false,
  described: [],
  held: null,
  support,
  context,
  reuses: null,
  cites: false,
});

const row = (id: string, identifier: string, module: string | null, name: string | null, statement: string | null, line = target(id, true, false)): ConnectRow => ({
  id,
  identifier,
  module,
  kind: 'Goal',
  name,
  nameLanguage: null,
  statement,
  statementLanguage: null,
  target: line,
});

describe('the list a connection is chosen from (#1324)', () => {
  const rows = [row('sg1', 'SG1', 'Steering', 'SteeringSafe', 'The steering system is acceptably safe.'), row('bg1', 'BG1', 'Braking', 'BrakingSafe', null)];

  it('is filtered by identifier, module, name or statement, as typed, in any width and case', () => {
    expect(connectFilter(rows, '  ')).toBe(rows);
    expect(connectFilter(rows, '\uFF53\uFF47\uFF11').map((each) => each.id)).toEqual(['sg1']);
    expect(connectFilter(rows, 'braking').map((each) => each.id)).toEqual(['bg1']);
    expect(connectFilter(rows, 'ACCEPTABLY').map((each) => each.id)).toEqual(['sg1']);
    expect(connectFilter(rows, 'nothing')).toEqual([]);
  });

  it('asks the line only where either is allowed', () => {
    expect(joinAsked(target('g', true, true))).toBe(true);
    expect(joinAsked(target('g', true, false))).toBe(false);
    expect(joinAsked(target('c', false, true))).toBe(false);
    expect(joinAsked(null)).toBe(false);
    // Where one line is allowed, it is sent: nothing is asked.
    expect(oneLine(target('g', true, true))).toBe(null);
    expect(oneLine(target('g', true, false))).toBe(false);
    expect(oneLine(target('g', false, true))).toBe(true);
    expect(oneLine(null)).toBe(null);
  });
});
