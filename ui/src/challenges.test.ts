import { describe, expect, it } from 'vitest';
import { challengeable, sccgRole } from './challenges';

// The profiles as the core gives them, as SCCG 0.12.0 publishes them
// (#1024): SU.1 in a claim's, a strategy's, evidence's, an assumption's, a
// justification's and a context's; none in a challenge's.
const PROFILES = [
  { roles: ['claim'], guidelineIds: ['CL.1', 'SU.1'] },
  { roles: ['strategy'], guidelineIds: ['AR.1', 'SU.1'] },
  { roles: ['evidence'], guidelineIds: ['EV.1', 'SU.1'] },
  { roles: ['context'], guidelineIds: ['CL.5', 'SU.1'] },
  { roles: ['assumption'], guidelineIds: ['SU.2', 'SU.1'] },
  { roles: ['justification'], guidelineIds: ['AR.4', 'SU.1'] },
  { roles: ['challenge'], guidelineIds: ['SU.11'] },
];

const node = (id: string, kind: string, away?: { module: string }) => ({ id, kind, away });
// CG1 challenges G1; G1 is supported by G2.
const EDGES = [
  { from: 'CG1', kind: 'challenge' },
  { from: 'G1', kind: 'supportedBy' },
];

describe('the challenge a node is offered (CR6, #1024)', () => {
  it('reads the role as the core does: a Goal a challenge line leaves is a challenge', () => {
    expect(sccgRole(node('G1', 'goal'), EDGES)).toBe('claim');
    expect(sccgRole(node('CG1', 'goal'), EDGES)).toBe('challenge');
    expect(sccgRole(node('Sn1', 'solution'), EDGES)).toBe('evidence');
    expect(sccgRole(node('C1', 'context'), EDGES)).toBe('context');
    expect(sccgRole(node('G9', 'goal', { module: 'Braking' }), EDGES)).toBeNull();
    expect(sccgRole(node('M1', 'moduleReference'), EDGES)).toBeNull();
  });

  it('is offered where the profile has SU.1: an assumption, justification and context too, never a counter goal', () => {
    for (const [id, kind] of [
      ['G1', 'goal'],
      ['S1', 'strategy'],
      ['Sn1', 'solution'],
      ['A1', 'assumption'],
      ['J1', 'justification'],
      ['C1', 'context'],
    ]) {
      expect(challengeable(node(id, kind), EDGES, PROFILES), id).toBe(true);
    }
    expect(challengeable(node('CG1', 'goal'), EDGES, PROFILES)).toBe(false);
    expect(challengeable(node('G9', 'goal', { module: 'Braking' }), EDGES, PROFILES)).toBe(false);
    // No catalogue, no challenge offered.
    expect(challengeable(node('G1', 'goal'), EDGES, null)).toBe(false);
  });
});
