import { describe, expect, it } from 'vitest';
import type { Package } from './core/Core';
import { freshModuleName, moduleDialogTitle } from './ModuleDialog';

const pkg = (id: string, kind: string, name: string | null): Package => ({ id, level: 2, kind, name, elements: 0, removalRefusal: null, opens: kind === 'ArgumentPackage', architecture: false, holdsModules: false, insideRefusal: null, confidence: false, pattern: false, patternVersion: null, nameLanguage: null });

describe('a new module’s name (W57)', () => {
  it('is the base, or the next number no module has as its name or id', () => {
    expect(freshModuleName('New module', [pkg('case', 'AssuranceCasePackage', 'New module')])).toBe('New module');
    expect(freshModuleName('New module', [pkg('a', 'ArgumentPackage', ' New module ')])).toBe('New module 2');
    expect(
      freshModuleName('New module', [
        pkg('a', 'ArgumentPackage', 'New module'),
        pkg('New module 2', 'ArgumentPackageInterface', null),
        pkg('c', 'ArgumentPackage', 'New module 3'),
      ]),
    ).toBe('New module 4');
  });
});

describe('a new contract module’s name (W71)', () => {
  it('is none a contract module has as its name or id', () => {
    expect(freshModuleName('New contract', [pkg('k', 'ArgumentPackageBinding', 'New contract')])).toBe('New contract 2');
    expect(freshModuleName('New module', [pkg('New module', 'ArgumentPackageBinding', null)])).toBe('New module 2');
  });
});

describe('the module dialog’s title (MX21 a)', () => {
  const t = (key: string, values?: Record<string, string | number>) => `${key}${values ? JSON.stringify(values) : ''}`;
  it('names the module a new one goes inside', () => {
    expect(moduleDialogTitle({ mode: 'add', beside: null, name: 'New module' }, t)).toBe('moduleAddTitle');
    expect(moduleDialogTitle({ mode: 'add', beside: null, inside: { id: 'pkg_system', name: 'System' }, name: 'New module' }, t)).toBe('moduleAddInsideTitle{"name":"System"}');
    expect(moduleDialogTitle({ mode: 'rename', id: 'k', name: 'K', contract: true }, t)).toBe('contractModuleRenameTitle');
  });
});
