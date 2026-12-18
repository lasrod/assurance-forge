import { describe, expect, it } from 'vitest';
import type { ModuleTarget, ModuleTargets } from './core/Core';
import { firstModule, moduleReason, movingText } from './MoveToModuleDialog';
import { translate, type MessageKey } from './i18n/messages';

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);

const module = (pkg: string, refusal: string | null = null): ModuleTarget => ({ package: pkg, identifier: pkg.toUpperCase(), refusal });

const targets = (nodes: string[], modules: ModuleTarget[]): ModuleTargets => ({ revision: 3, id: nodes[0] ?? 'G2', refusal: null, from: 'p', nodes, modules });

describe('Move to Module… (W105, #1359)', () => {
  it('chooses the first module that can take the node, else the first listed', () => {
    expect(firstModule([module('p', 'AF-EDIT-019'), module('m', 'AF-EDIT-086'), module('q')])).toBe('q');
    expect(firstModule([module('p', 'AF-EDIT-019'), module('m', 'AF-EDIT-086')])).toBe('p');
    expect(firstModule([])).toBeNull();
  });

  it('says in a few words why each module cannot take it, in both languages', () => {
    expect(moduleReason(module('q'), 'goal', en)).toBeNull();
    expect(moduleReason(module('p', 'AF-EDIT-019'), 'goal', en)).toBe('It is in this module');
    expect(moduleReason(module('c', 'AF-EDIT-080'), 'goal', en)).toBe('A contract module holds no element of its own');
    expect(moduleReason(module('m', 'AF-EDIT-086'), 'goal', en)).toBe('Holds modules, not elements');
    expect(moduleReason(module('pm', 'AF-EDIT-103'), 'goal', en)).toBe('Part of a pattern’s copy');
    expect(moduleReason(module('b', 'AF-EDIT-140'), 'goal', en)).toBe('Has an element with an identifier that moves');
    expect(moduleReason(module('b', 'AF-EDIT-142'), 'goal', en)).toBe('An away element would cite its own module');
    expect(moduleReason(module('b', 'AF-EDIT-076'), 'goal', en)).toBe('A module reference would name its own module');
    expect(moduleReason(module('p', 'AF-EDIT-019'), 'goal', ja)).toBe('このモジュールにあります');
    expect(moduleReason(module('b', 'AF-EDIT-142'), 'goal', ja)).toBe('外部要素が自身のモジュールを引用することになります');
  });

  it('says what moves: the node alone, or with how many under it', () => {
    const ask = (nodes: string[]) => ({ targets: targets(nodes, []), identifier: 'G2', about: 'goal' as const });
    expect(movingText(ask(['G2']), en)).toBe('Only G2 is moved');
    expect(movingText(ask(['G2', 'Sn1']), en)).toBe('G2 and the element under it are moved');
    expect(movingText(ask(['G2', 'Sn1', 'C1']), en)).toBe('G2 and 2 elements under it are moved');
    expect(movingText(ask(['G2', 'Sn1', 'C1']), ja)).toBe('G2 とその下の 2 個の要素が移動します');
  });
});
