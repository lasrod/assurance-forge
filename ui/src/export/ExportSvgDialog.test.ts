import { createElement, Fragment, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { Package } from '../core/Core';
import { candidateLabel, exportLabel, fragmentFrom, moduleFiles, shownLabel, shownModuleLanguage } from './ExportSvgDialog';
import { translate } from '../i18n/messages';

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
  theCase: false,
  caseModule: false,
  implements: null,
  publishes: [],
  description: null,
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

// #1190 (WCAG 3.1.2): a case's text in the dialog, in its own language; the identifier and the dialog's words keep the interface's.
describe('the language of the texts the dialog shows', () => {
  const html = (node: ReactNode) => renderToStaticMarkup(createElement(Fragment, null, node));
  const g2 = { id: 'g2', identifier: 'G2', name: 'Bremsen', language: 'de' };
  it('gives a node to cut at its language, in its checkbox and in the hint of the fragment it starts', () => {
    expect(html(candidateLabel(g2))).toBe('G2 <span lang="de">Bremsen</span>');
    expect(html(candidateLabel({ ...g2, name: '' }))).toBe('G2');
    expect(html(fragmentFrom(g2, 'g2', en))).toBe('<span>From G2 <span lang="de">Bremsen</span> down</span>');
    expect(html(fragmentFrom(g2, 'g2', ja))).toBe('<span>G2 <span lang="de">Bremsen</span> から下</span>');
    expect(html(fragmentFrom(undefined, 'g2', en))).toBe('From g2 down');
  });
  it("gives the module shown its name's language, and an unnamed one the interface's words", () => {
    // One box, which DATUM's segment does not part from its words.
    expect(html(shownLabel('Bremsen', 'de', en))).toBe('<span>The diagram shown: <span lang="de">Bremsen</span></span>');
    expect(html(shownLabel('Braking', null, en))).toBe('<span>The diagram shown: <span lang="en">Braking</span></span>');
    expect(html(shownLabel('Unnamed module', undefined, en))).toBe('The diagram shown: Unnamed module');
    expect(shownModuleLanguage({ ...pkg('p', 'argument', true), name: 'Bremsen', nameLanguage: 'de' })).toBe('de');
    expect(shownModuleLanguage({ ...pkg('p', 'argument', true), name: ' ', nameLanguage: 'de' })).toBeUndefined();
  });
});
