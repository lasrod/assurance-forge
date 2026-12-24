import { describe, expect, it } from 'vitest';

import type { Diagram } from '../core/Core';
import { instantiateOffered, isPatternNotation } from './instantiate';

// The 99-command argument drawn in a case (testdata/sacm/pattern.sacm.xmi),
// as far as the menu reads it: G1 over S1 over G2, uninstantiated on a solid
// ball, with C1 beside S1; and a second Goal, G9, with nothing below it.
const node = (id: string, kind: string, uninstantiated = false) => ({
  id,
  kind,
  decorators: uninstantiated ? [{ type: 'uninstantiated', centre: { x: 0, y: 0 }, half: 1 }] : [],
});
const edge = (from: string, to: string, ball = false, claims: string[] = []) => ({
  relationship: `${from}-${to}`,
  from,
  to,
  toRelationship: false,
  multiplicity: ball ? { kind: 'many' } : null,
  acps: claims.map((claim) => ({ claim })),
});
const diagram = {
  nodes: [node('G1', 'goal'), node('S1', 'strategy'), node('C1', 'context'), node('G2', 'goal', true), node('G9', 'goal')],
  edges: [edge('G1', 'S1'), edge('S1', 'C1'), edge('S1', 'G2', true)],
} as unknown as Diagram;

describe('Instantiate…', () => {
  it('is offered on pattern notation and on a Goal above it', () => {
    expect(isPatternNotation(diagram, 'G2')).toBe(true);
    expect(isPatternNotation(diagram, 'G1')).toBe(false);
    expect(instantiateOffered(diagram, 'G2')).toBe(true);
    expect(instantiateOffered(diagram, 'G1')).toBe(true);
  });

  it('is not offered where nothing is pattern notation', () => {
    // A Strategy is not where a branch hangs from; the core says which Goal.
    expect(instantiateOffered(diagram, 'S1')).toBe(false);
    expect(instantiateOffered(diagram, 'C1')).toBe(false);
    expect(instantiateOffered(diagram, 'G9')).toBe(false);
  });

  it('is offered above a line whose assurance claim point has pattern notation in its confidence argument', () => {
    const pointed = {
      nodes: [node('G1', 'goal'), node('G2', 'goal'), node('ACP1', 'goal', true)],
      edges: [edge('G1', 'G2', false, ['ACP1'])],
    } as unknown as Diagram;
    expect(instantiateOffered(pointed, 'G1')).toBe(true);
    expect(instantiateOffered(pointed, 'ACP1')).toBe(true);
    expect(instantiateOffered(pointed, 'G2')).toBe(false);
  });

  it('reads a ball on the line in as pattern notation, and a choice', () => {
    // Sn3 is drawn plainly, on a hollow ball below G3; K4 is a choice.
    const balled = {
      nodes: [node('G3', 'goal'), node('Sn3', 'solution'), node('G4', 'goal'), node('K4', 'choice')],
      edges: [edge('G3', 'Sn3', true), edge('G4', 'K4')],
    } as unknown as Diagram;
    expect(isPatternNotation(balled, 'Sn3')).toBe(true);
    expect(instantiateOffered(balled, 'G3')).toBe(true);
    expect(isPatternNotation(balled, 'K4')).toBe(true);
    expect(instantiateOffered(balled, 'G4')).toBe(true);
  });
});
