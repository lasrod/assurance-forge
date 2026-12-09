import { describe, expect, it } from 'vitest';
import { translate, type MessageKey } from './messages';
import { packageKind } from './packages';

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);

describe('packageKind', () => {
  it('words a SACM package class, its interface and its binding', () => {
    expect(packageKind('AssuranceCasePackage', en)).toBe('Assurance case');
    expect(packageKind('ArgumentPackage', en)).toBe('Argument');
    expect(packageKind('ArgumentPackageInterface', en)).toBe('Argument interface');
    expect(packageKind('TerminologyPackageBinding', en)).toBe('Terminology binding');
    expect(packageKind('ArtifactPackage', ja)).toBe('成果物');
    expect(packageKind('ArgumentPackageInterface', ja)).toBe('論証インターフェース');
  });

  it('words an argument package binding the view draws as a contract module', () => {
    expect(packageKind('ArgumentPackageBinding', en, true)).toBe('Contract module');
    expect(packageKind('ArgumentPackageBinding', ja, true)).toBe('契約モジュール');
    expect(packageKind('ArgumentPackageBinding', en)).toBe('Argument binding');
    expect(packageKind('AssuranceCasePackageBinding', en)).toBe('Assurance case binding');
  });

  it('words an argument package that holds modules as a module of modules (MX21 a)', () => {
    expect(packageKind('ArgumentPackage', en, false, true)).toBe('Modules');
    expect(packageKind('ArgumentPackage', ja, false, true)).toBe('モジュール群');
    // One that mixes them, as a file may, opens its argument.
    expect(packageKind('ArgumentPackage', en, true, true)).toBe('Argument and modules');
    expect(packageKind('ArgumentPackage', en, true, false)).toBe('Argument');
  });

  it('words a confidence module as a confidence argument (A11)', () => {
    expect(packageKind('ArgumentPackage', en, true, false, true)).toBe('Confidence argument');
    expect(packageKind('ArgumentPackage', ja, true, false, true)).toBe('確信論証');
    // Only an argument package is one.
    expect(packageKind('ArgumentPackageInterface', en, false, false, true)).toBe('Argument interface');
    // A module of modules keeps its own word: its modules' rows say which are confidence ones.
    expect(packageKind('ArgumentPackage', en, true, true, true)).toBe('Argument and modules');
    expect(packageKind('ArgumentPackage', en, false, true, true)).toBe('Modules');
  });

  it('shows a class it does not know by its name', () => {
    expect(packageKind('SomethingNew', en)).toBe('SomethingNew');
    expect(packageKind('Interface', en)).toBe('Interface');
  });
});
