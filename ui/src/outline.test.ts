import { createElement, Fragment, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { OutlineRow } from './core/Core';
import { ancestors, bareIdentifier, nest, nodeOf, opensOnModules, outlineLabel, outlineTree, packageTree, saidBeside } from './outline';

const row = (id: string, level: number, more: Partial<OutlineRow> = {}): OutlineRow => ({
  id,
  level,
  kind: 'goal',
  undeveloped: false,
  identifier: id.toUpperCase(),
  name: `Name of ${id}`,
  statement: null,
  nameLanguage: null,
  statementLanguage: null,
  reference: false,
  module: null,
  defeated: false,
  ...more,
});

describe('nest', () => {
  it('nests depth-first rows by level, and returns to an outer level', () => {
    const { nodes, parents, branches } = nest(
      [row('g1', 1), row('c1', 2), row('s1', 2), row('g2', 3), row('sn1', 4), row('g3', 3), row('g9', 1)],
      (r) => ({ label: r.id }),
    );
    const shape = (list: typeof nodes): unknown => list.map((n) => (n.children?.length ? [n.value, shape([...n.children])] : n.value));
    expect(shape(nodes)).toEqual([['g1', ['c1', ['s1', [['g2', ['sn1']], 'g3']]]], 'g9']);
    expect(parents.get('sn1')).toBe('g2');
    expect(parents.get('g9')).toBeNull();
    expect(branches).toEqual(['g1', 's1', 'g2']);
    expect(ancestors(parents, 'sn1')).toEqual(['g2', 's1', 'g1']);
    expect(ancestors(parents, 'g1')).toEqual([]);
  });

  it('gives nothing for no rows', () => {
    expect(nest([], () => ({ label: '' }))).toEqual({ nodes: [], parents: new Map(), branches: [] });
  });
});

describe('outlineTree', () => {
  it('shows the G1 of two modules as [Module]G1, and compares a name with the identifier itself (MX22)', () => {
    const vehicle = row('v_g1', 1, { identifier: '[Vehicle]G1', module: 'Vehicle', name: 'G1', statement: 'The vehicle is safe' });
    expect(bareIdentifier(vehicle)).toBe('G1');
    expect(bareIdentifier(row('g2', 1))).toBe('G2');
    // An identifier that only looks like one keeps its brackets.
    expect(bareIdentifier(row('x', 1, { identifier: '[A]G1' }))).toBe('[A]G1');
    // Anywhere a list says what it says beside `[Module]G1`.
    expect(saidBeside('[Vehicle]G1', 'G1', 'The vehicle is safe')).toBe('The vehicle is safe');
    const { nodes } = outlineTree([vehicle]);
    expect(nodes[0].textValue).toBe('[Vehicle]G1 The vehicle is safe');
  });

  it('shows a choice by its label, else its diamond, and no identifier (R37)', () => {
    const [labelled, bare] = outlineTree([
      row('c1', 1, { kind: 'choice', identifier: 'argument_reasoning_1', name: null, statement: '1 of 3' }),
      row('c2', 1, { kind: 'choice', identifier: 'argument_reasoning_2', name: null, statement: null }),
    ]).nodes;
    expect(labelled).toMatchObject({ textValue: '1 of 3', meta: '' });
    expect(bare).toMatchObject({ textValue: '◆', meta: '' });
  });

  it('calls a node by its name, else its statement, else nothing', () => {
    expect(outlineLabel({ name: 'Top', statement: 'The system is safe' })).toBe('Top');
    expect(outlineLabel({ name: null, statement: 'The system is safe' })).toBe('The system is safe');
    expect(outlineLabel({ name: null, statement: null })).toBe('');
    expect(outlineLabel({ name: '', statement: '' })).toBe('');
  });

  it('shows the identifier after the name, and typeahead finds either', () => {
    const [node] = outlineTree([row('g1', 1)]).nodes;
    expect(node).toMatchObject({ value: 'g1', label: { props: { title: 'Name of g1', children: 'Name of g1' } }, textValue: 'G1 Name of g1' });
    expect(node?.meta).toMatchObject({ props: { children: 'G1' } });
  });

  it('keeps the identifier in its column for an element with no text, as a new one has', () => {
    const [bare] = outlineTree([row('g1', 1, { name: null })]).nodes;
    expect(bare).toMatchObject({ label: { props: { children: '' } }, textValue: 'G1' });
    expect(bare?.meta).toMatchObject({ props: { children: 'G1' } });
    const [blank] = outlineTree([row('g1', 1, { name: '', statement: '' })]).nodes;
    expect(blank?.meta).toMatchObject({ props: { children: 'G1' } });
  });

  it('says an identifier once when the name is the identifier again', () => {
    const [same] = outlineTree([row('g1', 1, { name: 'G1' })]).nodes;
    expect(same).toMatchObject({ label: { props: { children: '' } }, textValue: 'G1' });
    expect(same?.meta).toMatchObject({ props: { children: 'G1' } });
    // With a statement, the statement is the row's text, as the diagram draws it.
    const [stated] = outlineTree([row('g1', 1, { name: 'G1', statement: 'The system is safe' })]).nodes;
    expect(stated).toMatchObject({ label: { props: { children: 'The system is safe' } }, textValue: 'G1 The system is safe' });
    expect(stated?.meta).toMatchObject({ props: { children: 'G1' } });
  });
});

describe('reference rows', () => {
  it('lists a node again under another parent, as a leaf of its own value that selects the node', () => {
    // Sn1 is under g1 (its own row) and under g2 (a reference).
    const { nodes, parents } = outlineTree(
      [row('g1', 1), row('sn1', 2), row('g2', 1), row('sn1', 2, { reference: true })],
      'also here',
    );
    const [, second] = nodes;
    const reference = second?.children?.[0];
    expect(reference?.value).not.toBe('sn1');
    expect(reference?.children ?? []).toEqual([]);
    expect(nodeOf(reference?.value ?? '')).toBe('sn1');
    expect(nodeOf('sn1')).toBe('sn1');
    // The node's own row keeps its id as its value, under its own parent.
    expect(parents.get('sn1')).toBe('g1');
    expect(parents.get(reference?.value ?? '')).toBe('g2');
    // Marked as a reference, in words a screen reader reads.
    expect(reference?.meta).toMatchObject({ props: { children: 'SN1' } });
    expect(JSON.stringify(reference?.label)).toContain('also here');
    // An id with a colon in it is given back whole, and an own row whose id
    // looks like anything is its own node.
    const [colon] = outlineTree([row('a', 1), row('x:y', 2, { reference: true })]).nodes;
    expect(nodeOf(colon?.children?.[0]?.value ?? '')).toBe('x:y');
    expect(nodeOf('reference:a:b')).toBe('reference:a:b');
    // The value is the parent's and the node's, whatever rows come before.
    const before = outlineTree([row('g2', 1), row('sn1', 2, { reference: true })]).nodes[0]?.children?.[0]?.value;
    const after = outlineTree([row('g0', 1), row('c0', 2), row('g2', 1), row('sn1', 2, { reference: true })]).nodes[1]?.children?.[0]?.value;
    expect(before).toBe(after);
  });
});

describe('defeated rows (DF10)', () => {
  it('marks a defeated node with the cross and says it to a screen reader, on its reference rows too', () => {
    const { nodes } = outlineTree(
      [row('g1', 1), row('g2', 2, { defeated: true }), row('g3', 1), row('g2', 2, { defeated: true, reference: true }), row('g4', 2, { name: null, defeated: true })],
      'also here',
      '反駁済み',
    );
    const [g1, g3] = nodes;
    const own = g1?.children?.[0];
    const again = g3?.children?.[0];
    const bare = g3?.children?.[1];
    for (const marked of [own, again, bare]) {
      const label = JSON.stringify(marked?.label);
      expect(label).toContain('af-tree-defeated');
      expect(label).toContain('(反駁済み)');
    }
    // The text and the identifier are as they were; the reference still says it is one.
    expect(JSON.stringify(own?.label)).toContain('Name of g2');
    expect(own?.textValue).toBe('G2 Name of g2');
    expect(JSON.stringify(again?.label)).toContain('also here');
    // A node that is not defeated has no mark.
    expect(JSON.stringify(g1?.label)).not.toContain('af-tree-defeated');
    expect(JSON.stringify(g1?.label)).not.toContain('反駁済み');
  });
});

describe('saidBeside', () => {
  it('passes over a name that is the identifier again, or blank, to the statement', () => {
    expect(saidBeside('G1', 'Top', 'The system is safe')).toBe('Top');
    expect(saidBeside('G1', 'G1', 'The system is safe')).toBe('The system is safe');
    expect(saidBeside('G1', ' G1 ', 'The system is safe')).toBe('The system is safe');
    expect(saidBeside('G1', '  ', 'The system is safe')).toBe('The system is safe');
    expect(saidBeside('G1', 'G1', null)).toBe('');
  });
});

describe('packageTree', () => {
  it('calls a package by its name, else its id, with its kind in words', () => {
    const { nodes } = packageTree(
      [
        { id: 'case', level: 1, kind: 'AssuranceCasePackage', name: 'Braking', elements: 1, removalRefusal: null, opens: false, architecture: true, holdsModules: false, insideRefusal: null, confidence: false, pattern: false, patternVersion: null, theCase: false, caseModule: false, implements: null, publishes: [], nameLanguage: null },
        { id: 'arg', level: 2, kind: 'ArgumentPackage', name: null, elements: 23, removalRefusal: 'AF-EDIT-061', opens: true, architecture: false, holdsModules: false, insideRefusal: null, confidence: false, pattern: false, patternVersion: null, theCase: false, caseModule: false, implements: null, publishes: [], nameLanguage: null },
      ],
      (item) => `<${item.kind}>`,
    );
    expect(nodes[0]).toMatchObject({ label: { props: { title: 'Braking', children: 'Braking' } }, meta: { props: { children: '<AssuranceCasePackage>' } } });
    expect(nodes[0]?.children?.[0]).toMatchObject({ label: { props: { children: 'arg' } }, meta: { props: { children: '<ArgumentPackage>' } } });
  });
});

describe('opensOnModules (#1304)', () => {
  const module = (id: string, caseModule: boolean) => ({
    id,
    level: 2,
    kind: 'ArgumentPackage',
    name: null,
    nameLanguage: null,
    elements: 1,
    removalRefusal: null,
    opens: true,
    architecture: false,
    holdsModules: false,
    insideRefusal: null,
    confidence: false,
    pattern: false,
    patternVersion: null,
    theCase: false,
    caseModule,
    implements: null,
    publishes: [],
  });
  it('shows the modules of a case that has more than one, and the argument of a case of one', () => {
    expect(opensOnModules([])).toBe(false);
    expect(opensOnModules([module('a', true)])).toBe(false);
    // A module inside a module of modules is not one the whole case's view draws.
    expect(opensOnModules([module('a', true), module('b', false)])).toBe(false);
    expect(opensOnModules([module('a', true), module('b', true)])).toBe(true);
  });
});

// #1171 (WCAG 3.1.2): a case's text in a row is in a span of its own with
// its language, so the row's other words keep the interface's.
describe('the language of a row text', () => {
  const html = (node: unknown) => renderToStaticMarkup(createElement(Fragment, null, node as ReactNode));
  it("puts the name's language on the name, and the statement's on a statement shown in its place", () => {
    const { nodes } = outlineTree([
      row('g2', 1, { name: 'Bremsen ist hinreichend sicher', nameLanguage: 'de', statementLanguage: 'en' }),
      row('g3', 1, { name: 'G3', statement: 'Auf nasser Straße', nameLanguage: 'en', statementLanguage: 'de' }),
      row('g4', 1, { name: 'Safe', nameLanguage: null }),
      row('g5', 1, { name: null, statement: null }),
    ]);
    const [german, stated, untagged, empty] = nodes.map((node) => html(node.label));
    expect(german).toBe('<span title="Bremsen ist hinreichend sicher" lang="de">Bremsen ist hinreichend sicher</span>');
    expect(stated).toContain('lang="de">Auf nasser Straße</span>');
    // In no language: "" (unknown), as DATUM's read-only rows say it, not the interface's.
    expect(untagged).toContain('lang="en">Safe</span>');
    // Nothing said: no language claimed.
    expect(empty).not.toContain('lang');
    // The identifier, the interface's words, has none.
    expect(html(nodes[0]?.meta)).not.toContain('lang');
  });
  it("marks a reference row's text, not its words, and a choice's label", () => {
    const { nodes } = outlineTree([row('g1', 1), row('sn1', 2, { name: 'Prüfbericht', nameLanguage: 'de' }), row('g2', 1), row('sn1', 2, { name: 'Prüfbericht', nameLanguage: 'de', reference: true })], 'also here');
    const reference = html(nodes[1]?.children?.[0]?.label);
    expect(reference).toContain('<span lang="de">Prüfbericht</span>');
    expect(reference).toMatch(/<span class="af-visually-hidden"> \(also here\)<\/span>/);
    const [choice] = outlineTree([row('c1', 1, { kind: 'choice', name: null, statement: '1 von 3', statementLanguage: 'de' })]).nodes;
    expect(html(choice?.label)).toContain('lang="de">1 von 3</span>');
  });
  it("gives a package's name its language, and its id none", () => {
    const base = { level: 1, kind: 'ArgumentPackage', elements: 0, removalRefusal: null, opens: true, architecture: false, holdsModules: false, insideRefusal: null, confidence: false, pattern: false, patternVersion: null, theCase: false, caseModule: false, implements: null, publishes: [] };
    const { nodes } = packageTree(
      [
        { ...base, id: 'p1', name: 'Bremsen', nameLanguage: 'de' },
        { ...base, id: 'p2', name: null, nameLanguage: null },
      ],
      (item) => item.kind,
    );
    expect(html(nodes[0]?.label)).toContain('lang="de">Bremsen</span>');
    expect(html(nodes[1]?.label)).not.toContain('lang');
  });
});
