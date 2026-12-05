import { describe, expect, it } from 'vitest';
import type { AddChoice, ElementKind, RemovalCiter } from './core/Core';
import { addItems, citerNames, refusalText } from './addMenu';
import { translate } from './i18n/messages';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
const KINDS: ElementKind[] = ['goal', 'strategy', 'solution', 'context', 'assumption', 'justification'];
const choices = (refusal: (kind: ElementKind) => string | null): AddChoice[] =>
  KINDS.map((kind) => ({ kind, refusal: refusal(kind), develops: false }));

describe('the add menu', () => {
  it('lists the kinds that can be added, in the standard’s order, with no notes', () => {
    const items = addItems(choices(() => null), en);
    expect(items.map((item) => item.label)).toEqual([
      'Add Goal',
      'Add Strategy',
      'Add Solution',
      'Add Context',
      'Add Assumption',
      'Add Justification',
    ]);
    expect(items.every((item) => Object.keys(item).sort().join() === 'kind,label')).toBe(true);
  });

  it('leaves out what cannot be added: under a Strategy, a Strategy and a Solution', () => {
    const items = addItems(
      choices((kind) => (kind === 'strategy' || kind === 'solution' ? 'AF-EDIT-003' : null)),
      en,
    );
    expect(items.map((item) => item.kind)).toEqual(['goal', 'context', 'assumption', 'justification']);
    expect(addItems(choices(() => 'AF-EDIT-001'), en)).toEqual([]);
  });

  it('words every code in both languages, and leaves an unknown one as it is', () => {
    // To the last code the core sends: AF-EDIT-047 (W44), AF-TERM-011 (W42), AF-EVID-009 (W53).
    const codes = [
      ...Array.from({ length: 47 }, (_, n) => `AF-EDIT-${String(n + 1).padStart(3, '0')}`),
      ...Array.from({ length: 11 }, (_, n) => `AF-TERM-${String(n + 1).padStart(3, '0')}`),
      ...Array.from({ length: 9 }, (_, n) => `AF-EVID-${String(n + 1).padStart(3, '0')}`),
    ];
    for (const code of codes) {
      expect(refusalText(code, 'goal', en)).not.toBe(code);
      expect(refusalText(code, 'goal', ja)).not.toBe(code);
    }
    expect(refusalText('AF-EDIT-099', null, en)).toBe('AF-EDIT-099');
    expect(refusalText('AF-TERM-012', null, en)).toBe('AF-TERM-012');
    expect(refusalText('AF-EVID-010', null, en)).toBe('AF-EVID-010');
    expect(addItems(choices(() => null), ja)[0].label).toBe('ゴールを追加');
  });

  it('names the away elements a removal is refused for, telling apart two that would read the same (W63)', () => {
    const citer = (id: string, module: string): RemovalCiter => ({ id, kind: 'solution', identifier: 'BSn1', module });
    // Two of one module citing one element: the same identifier and module.
    const twins = [citer('away_solution', 'Vehicle'), citer('away_solution_interface', 'Vehicle')];
    expect(citerNames(twins, en)).toBe('BSn1 (Vehicle, SACM ID away_solution), BSn1 (Vehicle, SACM ID away_solution_interface)');
    expect(citerNames(twins, ja)).toBe('BSn1 (Vehicle、SACM ID away_solution), BSn1 (Vehicle、SACM ID away_solution_interface)');
    // Apart already: each by its identifier and module alone.
    expect(citerNames([citer('a1', 'Vehicle'), citer('a2', 'Steering')], en)).toBe('BSn1 (Vehicle), BSn1 (Steering)');
    expect(citerNames([], en)).toBe('');
    expect(refusalText('AF-EDIT-068', null, en, citerNames(twins, en))).toBe(
      'Away elements cite it or what goes with it: BSn1 (Vehicle, SACM ID away_solution), BSn1 (Vehicle, SACM ID away_solution_interface). Remove them first.',
    );
  });
});
