import { describe, expect, it } from 'vitest';
import type { ModuleTarget, ModuleTargets } from '../core/Core';
import { firstModule, moveQuestion, moduleOptions, moduleReason, moveMenuReason, movingText } from './MoveToModuleDialog';
import { reasonPhrase } from '../diagram/addMenu';
import { translate, type MessageKey } from '../i18n/messages';

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);

const module = (pkg: string, refusal: string | null = null, away: string | null = null): ModuleTarget => ({ package: pkg, identifier: pkg.toUpperCase(), refusal, away, reference: null, unpublished: [] });

const targets = (nodes: string[], modules: ModuleTarget[]): ModuleTargets => ({ revision: 3, id: nodes[0] ?? 'G2', refusal: null, from: 'p', nodes, modules });

describe('Move to Module… (W105, #1359)', () => {
  it('chooses the first module that can take the node, else none', () => {
    expect(firstModule([module('p', 'AF-EDIT-019'), module('m', 'AF-EDIT-086'), module('q')])).toBe('q');
    expect(firstModule([module('p', 'AF-EDIT-019'), module('m', 'AF-EDIT-086')])).toBeNull();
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

  it('names the away element that would cite its own module', () => {
    expect(moduleReason(module('v', 'AF-EDIT-142', 'BG2'), 'goal', en)).toBe('Away element BG2 would cite its own module');
    expect(moduleReason(module('v', 'AF-EDIT-142', 'BG2'), 'goal', ja)).toBe('外部要素 BG2 が自身のモジュールを引用することになります');
    expect(moduleReason({ ...module('s', 'AF-EDIT-143'), reference: 'M1' }, 'goal', en)).toBe('Module reference M1 would stand for other goals');
    expect(moduleReason({ ...module('s', 'AF-EDIT-143'), reference: 'M1' }, 'goal', ja)).toBe('モジュール参照 M1 が別のゴールを表すことになります');
  });

  it('lists every module, one that cannot take it unavailable with why', () => {
    expect(moduleOptions([module('v', 'AF-EDIT-142', 'BG2'), module('b', 'AF-EDIT-019'), module('s')], 'goal', en)).toEqual([
      { value: 'v', label: 'V', unavailable: 'Away element BG2 would cite its own module' },
      { value: 'b', label: 'B', unavailable: 'It is in this module' },
      { value: 's', label: 'S' },
    ]);
  });

  it('says what moves: named when three or fewer, else the node and how many under it', () => {
    const ask = (nodes: string[], names = nodes) => ({ targets: targets(nodes, []), identifier: 'G2', names, about: 'goal' as const });
    expect(movingText(ask(['G2']), en)).toBe('Only G2 is moved');
    expect(movingText(ask(['G2', 'Sn1']), en)).toBe('G2 and Sn1 are moved');
    expect(movingText(ask(['G2', 'Sn1', 'C1']), en)).toBe('G2, Sn1 and C1 are moved');
    expect(movingText(ask(['G2', 'Sn1', 'C1']), ja)).toBe('G2、Sn1、C1 が移動します');
    expect(movingText(ask(['G2', 'Sn1', 'C1', 'A1']), en)).toBe('G2 and 3 elements under it are moved');
    // One with no identifier to name: counted, not named.
    expect(movingText(ask(['G2', 'Sn1'], ['G2']), en)).toBe('G2 and the element under it are moved');
  });

  it('asks first, naming the away elements the move leaves citing what is not public (#1771)', () => {
    expect(moveQuestion(module('q'), ['G2'], en)).toBeNull();
    const citer = (id: string, identifier: string) => ({ id, kind: 'goal' as const, identifier, module: 'Vehicle' });
    // One that stays cites what moved; one that moves cites what stayed.
    const stays = { ...module('q'), unpublished: [citer('a2', 'BG2')] };
    expect(moveQuestion(stays, ['G2'], en)).toBe('Q would not publish what these cite: BG2 (Vehicle).');
    expect(moveQuestion(stays, ['G2'], ja)).toBe('移動先の Q は、次の外部要素が引用する要素を公開していません: BG2 (Vehicle)。');
    expect(moveQuestion(stays, ['G2', 'a2'], en)).toBe('From Q, these would cite what is not public: BG2 (Vehicle).');
    expect(moveQuestion(stays, ['G2', 'a2'], ja)).toBe('移動先の Q では、次の外部要素が引用する要素は公開されていません: BG2 (Vehicle)。');
    const both = { ...module('q'), unpublished: [citer('a2', 'BG2'), citer('a3', 'BG3')] };
    expect(moveQuestion(both, ['a3'], en)).toBe('Q would not publish what these cite: BG2 (Vehicle). From Q, these would cite what is not public: BG3 (Vehicle).');
  });

  it('gives the menu item a menu’s few words: checking, not checked, or why the node cannot move', () => {
    const node = (refusal: string | null): ModuleTargets => ({ ...targets(['G2'], []), refusal });
    expect(moveMenuReason('checking', 'goal', en, reasonPhrase)).toBe('Checking…');
    expect(moveMenuReason('failed', 'goal', en, reasonPhrase)).toBe('Could not be checked');
    expect(moveMenuReason(node(null), 'goal', en, reasonPhrase)).toBeNull();
    expect(moveMenuReason(node('AF-EDIT-141'), 'goal', en, reasonPhrase)).toBe('It, or an element under it, is public');
    expect(moveMenuReason(node('AF-EDIT-141'), 'goal', ja, reasonPhrase)).toBe('この要素、またはその下の要素が公開されています');
    expect(moveMenuReason(node('AF-EDIT-079'), 'goal', en, reasonPhrase)).toBe('In a contract module');
  });
});
