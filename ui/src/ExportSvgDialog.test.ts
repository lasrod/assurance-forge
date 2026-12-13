import { describe, expect, it } from 'vitest';
import type { Package } from './core/Core';
import { exportLabel, moduleFiles } from './ExportSvgDialog';
import { translate } from './i18n/messages';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);

const pkg = (id: string, kind: string, opens: boolean, architecture = false, holdsModules = false): Package => ({
  id,
  level: 2,
  kind,
  name: id,
  nameLanguage: null,
  elements: 0,
  removalRefusal: null,
  opens,
  architecture,
  holdsModules,
  confidence: false,
  insideRefusal: null,
  pattern: false,
  patternVersion: null,
});

describe('every module, one .zip (X2, R12 of the UI text plan)', () => {
  it('counts the files as the core makes them: one per diagram, and an architecture for each module of modules', () => {
    const caseRoot = pkg('case', 'AssuranceCasePackage', false, true);
    expect(moduleFiles([caseRoot, pkg('vehicle', 'ArgumentPackage', true), pkg('braking', 'ArgumentPackage', true)])).toBe(2);
    // A module of modules with no argument draws only its architecture; a mixed one both.
    expect(moduleFiles([caseRoot, pkg('system', 'ArgumentPackage', false, true, true), pkg('braking', 'ArgumentPackage', true)])).toBe(2);
    expect(moduleFiles([caseRoot, pkg('system', 'ArgumentPackage', true, true, true), pkg('braking', 'ArgumentPackage', true)])).toBe(3);
    // A contract module the view draws is a file too.
    expect(moduleFiles([caseRoot, pkg('braking', 'ArgumentPackage', true), pkg('contract', 'ArgumentPackageBinding', true)])).toBe(2);
    // A pattern's copy opens as the pattern's diagram, which no export takes (TP14).
    expect(moduleFiles([caseRoot, pkg('main', 'ArgumentPackage', true), { ...pkg('copy', 'ArgumentPackage', true), pattern: true }])).toBe(1);
    expect(moduleFiles([caseRoot])).toBe(0);
  });

  it('agrees in number with its count', () => {
    expect(en('exportSvgModules', { count: 1 })).toBe('Every module, one .zip (1 file)');
    expect(en('exportSvgModules', { count: 2 })).toBe('Every module, one .zip (2 files)');
    expect(en('exportSplitDropped', { count: 1 })).toBe('1 split point is gone.');
    expect(en('exportSplitDropped', { count: 3 })).toBe('3 split points are gone.');
  });
});

describe('the Export button says what it makes (R12)', () => {
  it('one file, the parts of a split in a .zip, or every module', () => {
    expect(exportLabel('shown', false, 0, en)).toBe('Export');
    // Split chosen, no node picked yet: still one file.
    expect(exportLabel('shown', true, 0, en)).toBe('Export');
    // Cuts kept from last time but One file chosen: one file.
    expect(exportLabel('shown', false, 2, en)).toBe('Export');
    expect(exportLabel('shown', true, 2, en)).toBe('Export 3 files (.zip)');
    expect(exportLabel('modules', false, 0, en)).toBe('Export every module (.zip)');
    expect(exportLabel('shown', true, 1, ja)).toBe('2 ファイルを書き出す（.zip）');
    expect(exportLabel('modules', false, 0, ja)).toBe('すべてのモジュールを書き出す（.zip）');
  });
});
