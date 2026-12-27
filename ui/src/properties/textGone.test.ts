// When a text not applied is of nothing the case has any more (S11, #1775).

import { describe, expect, it } from 'vitest';
import type { Core } from '../core/Core';
import { textNamed } from './keptDraft';
import { textGone } from './textGone';

const covered = { input: 'I1', key: 'unit', name: null, nameLanguage: null, version: '1' };
const core = {
  element: async (id: string) => (id === 'Sn1' ? { furtherDescriptionKeys: ['D1'] } : null),
  relationship: async (id: string) => (id === 'line' ? {} : null),
  packages: async () => [{ id: 'M1' }],
  glossary: async () => ({ packages: [{ id: 'terms', terms: [{ id: 'T1' }], categories: [{ id: 'C1' }] }] }),
  evidence: async () => ({ rows: [{ id: 'Sn1', cites: [{ id: 'A1' }, { id: 'R1' }], artifacts: [{ artifact: 'A1', covers: [covered] }] }] }),
} as unknown as Core;
const gone = (whose: string, id: string, what: string | null, of = core) => textGone(of, { whose, what: what!, writes: '', id });

describe('whether the case has a text no more', () => {
  it.each([
    ['an element', 'Sn1', 'element-statement', textNamed('statement'), 'G9'],
    ['a line', 'line', 'line-description', textNamed('description'), 'other'],
    ['a module', 'M1', 'package-description', textNamed('description'), 'M2'],
    ['a term', 'T1', 'glossary-definition', textNamed('definition'), 'T2'],
    ['a category', 'C1', 'glossary-category-name', textNamed('name'), 'C2'],
    ['a glossary', 'terms', 'glossary-package-name', textNamed('name'), 'others'],
    ['a parameter', 'T1', 'pattern-parameter-0', textNamed('definition'), 'T2'],
  ])('asks for %s', async (_what, there, id, what, removed) => {
    expect(await gone(there, id, what)).toBe(false);
    expect(await gone(removed, id, what)).toBe(true);
  });

  it.each([
    ['a further description', textNamed('description', 'D1'), textNamed('description', 'D2')],
    ['an artifact cited', textNamed('version', 'A1'), textNamed('version', 'A2')],
    ['a resource cited', textNamed('location', 'R1'), textNamed('location', 'R2')],
    ['a thing covered', textNamed('covered version', 'A1', 'key:unit'), textNamed('covered version', 'A1', 'key:rig')],
  ])('asks for %s of an element still there', async (_what, there, removed) => {
    expect(await gone('Sn1', 'element-x', there)).toBe(false);
    expect(await gone('Sn1', 'element-x', removed)).toBe(true);
  });

  it('is there where it is still to be made, is of the pattern, or the core does not say', async () => {
    expect(await gone('Sn1', 'element-version', textNamed('version', null))).toBe(false);
    expect(await gone('pattern', 'pattern-topic-name', textNamed('pattern name'))).toBe(false);
    const silent = { ...core, evidence: async () => null, glossary: async () => null } as unknown as Core;
    expect(await gone('Sn1', 'element-version', textNamed('version', 'A2'), silent)).toBe(false);
    expect(await gone('T2', 'glossary-text', textNamed('text'), silent)).toBe(false);
  });
});
