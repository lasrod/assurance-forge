import { describe, expect, it } from 'vitest';
import type { Guideline, Guidelines } from '../core/Core';
import { guidelineTree, roleText } from './GuidelinesPanel';
import { translate, type Language, type MessageKey } from '../i18n/messages';

const words = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const t = words('en');

const guideline = (id: string, category: string): Guideline => ({
  id,
  category,
  title: `Title of ${id}`,
  statement: '',
  shortRule: '',
  rationale: '',
  reviewPrompts: [],
  examples: { bad: '', good: '', problem: '' },
  references: [],
  repairs: [],
  distinguishFrom: [],
  roles: [],
});

const catalogue: Guidelines = {
  sccgVersion: '0.11.0',
  schemaVersion: '3.1.0',
  title: 'Safety Case Core Guidelines',
  copyright: '© 2026',
  licence: { id: 'CC-BY-4.0', name: 'CC BY 4.0', url: 'https://creativecommons.org/licenses/by/4.0/' },
  categories: [
    { id: 'CL', title: 'CL. Claim rules' },
    { id: 'EV', title: 'EV. Evidence rules' },
  ],
  guidelines: [guideline('CL.1', 'CL'), guideline('EV.1', 'EV'), guideline('EV.2', 'EV')],
  retired: [],
  profiles: [
    { id: 'claim_review', displayName: 'Claim review', description: '', roles: ['claim'], guidelineIds: ['CL.1', 'EV.1'], passes: [] },
    { id: 'evidence_review', displayName: 'Evidence review', description: '', roles: ['evidence'], guidelineIds: ['EV.1', 'EV.2'], passes: [] },
  ],
  prechecks: [], packages: [],
};

const shape = (tree: ReturnType<typeof guidelineTree>) => tree.map((group) => [group.value, group.meta, (group.children ?? []).map((child) => child.value)]);

describe('the Guidelines tab (SG4)', () => {
  it('lists each guideline once under its category', () => {
    expect(shape(guidelineTree(catalogue, 'category', t))).toEqual([
      ['c:CL', '1', ['g:CL:CL.1']],
      ['c:EV', '2', ['g:EV:EV.1', 'g:EV:EV.2']],
    ]);
  });

  it('lists a guideline under each role whose profile holds it, in the profile’s order', () => {
    const tree = guidelineTree(catalogue, 'role', t);
    expect(shape(tree)).toEqual([
      ['r:claim', '2', ['g:claim:CL.1', 'g:claim:EV.1']],
      ['r:evidence', '2', ['g:evidence:EV.1', 'g:evidence:EV.2']],
    ]);
    expect(tree[0].label).toBe('Claim');
  });

  it('names a role in the interface language, and one it does not know as written', () => {
    expect(roleText('challenge', t)).toBe('Challenge');
    expect(roleText('claim', words('ja'))).toBe('主張');
    expect(roleText('warrant', t)).toBe('warrant');
  });
});
