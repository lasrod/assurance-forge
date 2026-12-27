// @vitest-environment happy-dom
import { act, createElement, Fragment, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { OutlineRow } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { bareIdentifier, outlineLabel, saidBeside } from '../shared/nodeNames';
import { ancestors, DEEPEST, lineByNodes, lineName, nest, nodeOf, opensOnModules, outlineTree, packageTree, rowName, type ProblemCount } from './outline';

/** A node's parts drawn into the document by React, each in an element of its own. */
const parsed = (node: { label: ReactNode; meta?: ReactNode } | undefined) =>
  [node?.label, node?.meta].map((part) => {
    const host = document.createElement('div');
    const root = createRoot(host);
    act(() => root.render(createElement(Fragment, null, part)));
    const drawn = host.cloneNode(true) as HTMLElement;
    act(() => root.unmount());
    return drawn;
  });
/** The no-break space, which a screen reader reads as a space. */
const NBSP = String.fromCharCode(0xa0);
/** What a row's parts say, its unseen words too: its accessible name, as DATUM's row puts label then meta. */
const spoken = (node: { label: ReactNode; meta?: ReactNode } | undefined) =>
  parsed(node)
    .map((part) => part.textContent ?? '')
    .join('')
    .replaceAll(NBSP, ' ');
/** The text a row shows, its unseen words left out. */
const seen = (node: { label: ReactNode; meta?: ReactNode } | undefined) =>
  parsed(node)
    .map((part) => {
      part.querySelectorAll('.af-visually-hidden').forEach((hidden) => hidden.remove());
      return part.textContent ?? '';
    })
    .join(' ')
    .trim();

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
  supportedByContract: false,
  uninstantiated: false,
  public: false,
  away: null,
  relation: null,
  reviewable: true,
  lineDefeated: false,
  line: null,
  ...more,
});

describe('nest', () => {
  it('has a row deeper than the tree nests say its level, and no other', () => {
    const rows = Array.from({ length: DEEPEST + 1 }, (_, at) => row(`g${at + 1}`, at + 1));
    const { nodes } = outlineTree(rows);
    let list = nodes;
    while (list[0]?.children?.length) list = [...list[0].children];
    expect(list.map(seen)).toEqual([expect.not.stringContaining('Level'), expect.stringContaining(`Level ${DEEPEST + 1}`)]);
  });

  it('lists what is deeper than a tree nests at its last level, in order', () => {
    const rows = Array.from({ length: DEEPEST + 3 }, (_, at) => row(`g${at + 1}`, at + 1));
    const { nodes, parents } = nest([...rows, row('last', 2)], (r) => ({ label: r.id }));
    let [list, depth] = [nodes, 1];
    while (list[0]?.children?.length) [list, depth] = [[...list[0].children], depth + 1];
    expect(depth).toBe(DEEPEST);
    expect(list.map((n) => n.value)).toEqual(rows.slice(DEEPEST - 1).map((r) => r.id));
    expect(parents.get(`g${DEEPEST + 3}`)).toBe(`g${DEEPEST - 1}`);
    // And back at an outer level, the tree goes on as before.
    expect(parents.get('last')).toBe('g1');
  });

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
    expect(nodes[0].textValue).toBe('The vehicle is safe');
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

  it('shows the identifier after the name, and typeahead finds the name it shows first (#1294)', () => {
    const [node] = outlineTree([row('g1', 1)]).nodes;
    expect(node).toMatchObject({ value: 'g1', label: { props: { title: 'Name of g1', children: 'Name of g1' } }, textValue: 'Name of g1' });
    expect(seen(node)).toBe('Name of g1 G1');
  });

  it('keeps the identifier in its column for an element with no text, as a new one has', () => {
    const [bare] = outlineTree([row('g1', 1, { name: null })]).nodes;
    expect(bare).toMatchObject({ label: { props: { children: '' } }, textValue: 'G1' });
    expect(seen(bare)).toBe('G1');
    const [blank] = outlineTree([row('g1', 1, { name: '', statement: '' })]).nodes;
    expect(seen(blank)).toBe('G1');
  });

  it('says an identifier once when the name is the identifier again', () => {
    const [same] = outlineTree([row('g1', 1, { name: 'G1' })]).nodes;
    expect(same).toMatchObject({ label: { props: { children: '' } }, textValue: 'G1' });
    expect(seen(same)).toBe('G1');
    // With a statement, the statement is the row's text, as the diagram draws it.
    const [stated] = outlineTree([row('g1', 1, { name: 'G1', statement: 'The system is safe' })]).nodes;
    expect(stated).toMatchObject({ label: { props: { children: 'The system is safe' } }, textValue: 'The system is safe' });
    expect(seen(stated)).toBe('The system is safe G1');
  });
});

describe('reference rows', () => {
  it('lists a node again under another parent, as a leaf of its own value that selects the node', () => {
    // Sn1 is under g1 (its own row) and under g2 (a reference).
    const { nodes, parents } = outlineTree(
      [row('g1', 1), row('sn1', 2), row('g2', 1), row('sn1', 2, { reference: true })],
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
    expect(seen(reference)).toBe('↪ Name of sn1 SN1');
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
      (key, values) => translate('ja', key, values),
    );
    const [g1, g3] = nodes;
    const own = g1?.children?.[0];
    const again = g3?.children?.[0];
    const bare = g3?.children?.[1];
    for (const marked of [own, again, bare]) {
      const label = JSON.stringify(marked?.label);
      expect(label).toContain('af-tree-defeated');
      expect(spoken(marked)).toContain('、反駁済み');
    }
    // The text and the identifier are as they were; the reference still says it is one.
    expect(JSON.stringify(own?.label)).toContain('Name of g2');
    expect(own?.textValue).toBe('Name of g2');
    expect(JSON.stringify(again?.label)).toContain('ここにも');
    // A node that is not defeated has no mark.
    expect(JSON.stringify(g1?.label)).not.toContain('af-tree-defeated');
    expect(spoken(g1)).not.toContain('反駁済み');
  });
});

describe('packageTree', () => {
  it('calls a package by its name, else its id, with its kind in words', () => {
    const { nodes } = packageTree(
      [
        { id: 'case', level: 1, kind: 'AssuranceCasePackage', name: 'Braking', elements: 1, removalRefusal: null, opens: false, architecture: true, holdsModules: false, insideRefusal: null, confidence: false, pattern: false, patternVersion: null, theCase: false, caseModule: false, implements: null, publishes: [], nameLanguage: null, description: null },
        { id: 'arg', level: 2, kind: 'ArgumentPackage', name: null, elements: 23, removalRefusal: 'AF-EDIT-061', opens: true, architecture: false, holdsModules: false, insideRefusal: null, confidence: false, pattern: false, patternVersion: null, theCase: false, caseModule: false, implements: null, publishes: [], nameLanguage: null, description: null },
      ],
      (item) => `<${item.kind}>`,
      'Public elements',
    );
    expect(nodes[0]).toMatchObject({ label: { props: { title: 'Braking', children: 'Braking' } }, meta: { props: { children: '<AssuranceCasePackage>' } } });
    expect(nodes[0]?.children?.[0]).toMatchObject({ label: { props: { children: 'arg' } }, meta: { props: { children: '<ArgumentPackage>' } } });
  });

  it('calls an argument interface without a name by what it holds, not by its id (#1643)', () => {
    const row = { id: 'argument_package_2_interface', level: 1, kind: 'ArgumentPackageInterface', name: null, elements: 1, removalRefusal: null, opens: false, architecture: false, holdsModules: false, insideRefusal: null, confidence: false, pattern: false, patternVersion: null, theCase: false, caseModule: false, implements: 'argument_package_2', publishes: ['claim_3'], nameLanguage: null, description: null };
    const { nodes } = packageTree([row, { ...row, id: 'named', name: 'BrakingInterface' }], (item) => item.kind, 'Public elements');
    expect(nodes.map((node) => node.textValue)).toEqual(['Public elements', 'BrakingInterface']);
    expect(nodes[0]?.value).toBe('argument_package_2_interface');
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
    description: null,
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
    const { nodes } = outlineTree([row('g1', 1), row('sn1', 2, { name: 'Prüfbericht', nameLanguage: 'de' }), row('g2', 1), row('sn1', 2, { name: 'Prüfbericht', nameLanguage: 'de', reference: true })]);
    const reference = html(nodes[1]?.children?.[0]?.label);
    expect(reference).toContain('<span lang="de">Prüfbericht</span>');
    expect(reference).toMatch(/<span class="af-visually-hidden">\s\(also here\)<\/span>/);
    const [choice] = outlineTree([row('c1', 1, { kind: 'choice', name: null, statement: '1 von 3', statementLanguage: 'de' })]).nodes;
    expect(html(choice?.label)).toContain('lang="de">1 von 3</span>');
  });
  it("gives a package's name its language, and its id none", () => {
    const base = { level: 1, kind: 'ArgumentPackage', elements: 0, removalRefusal: null, opens: true, architecture: false, holdsModules: false, insideRefusal: null, confidence: false, pattern: false, patternVersion: null, theCase: false, caseModule: false, implements: null, publishes: [], description: null };
    const { nodes } = packageTree(
      [
        { ...base, id: 'p1', name: 'Bremsen', nameLanguage: 'de' },
        { ...base, id: 'p2', name: null, nameLanguage: null },
      ],
      (item) => item.kind,
      'Public elements',
    );
    expect(html(nodes[0]?.label)).toContain('lang="de">Bremsen</span>');
    expect(html(nodes[1]?.label)).not.toContain('lang');
  });
});

// #1294 (WCAG 1.1.1, 1.3.1): the Navigator is the diagram's text
// alternative, so a row's name says what the diagram draws: its text, its
// kind and identifier, then its marks, the line to its parent, and its
// errors and warnings, as DATUM's tree row asks.
describe('a row says what the diagram draws (#1294)', () => {
  const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
  const problems = new Map<string, ProblemCount>([
    ['g1', { errors: 1, warnings: 0 }],
    ['sn1', { errors: 2, warnings: 1 }],
  ]);
  const rows = [
    row('g1', 1, { name: 'TopClaim', identifier: 'cl_top', undeveloped: true }),
    row('c1', 2, { kind: 'context', name: 'Operating context', relation: 'inContextOf' }),
    row('s1', 2, { kind: 'strategy', name: null, statement: null, relation: 'supports' }),
    row('sn1', 3, { kind: 'solution', name: 'BrakeFMEA', relation: 'supports', public: true }),
    row('a1', 3, { kind: 'assumption', name: 'Drivers attentive', relation: 'inContextOf', away: 'Braking', defeated: true }),
    row('cg1', 3, { kind: 'goal', name: 'Too few trials', relation: 'challenges' }),
    row('cg2', 3, { kind: 'goal', name: 'Wrong scope', relation: 'challengesLine' }),
    row('g2', 3, { name: 'Wheels', relation: 'supports', supportedByContract: true, uninstantiated: true }),
    row('as1', 3, { kind: 'assumption', name: 'Dry roads', relation: 'supports' }),
    row('sn2', 3, { kind: 'solution', name: 'AbsTrials', relation: 'supports', lineDefeated: true }),
    row('cg3', 3, { kind: 'goal', name: 'Trials invalid', relation: 'challenges', lineDefeated: true }),
    row('x1', 3, { kind: 'goal', name: 'Cited', relation: 'neutral' }),
    row('sn1', 2, { kind: 'solution', name: 'BrakeFMEA', relation: 'supports', public: true, reference: true }),
  ];

  it('names each row by its text, kind and identifier, marks, line to its parent and problems', () => {
    const { nodes } = outlineTree(rows, undefined, problems);
    const top = nodes[0];
    const [context, strategy, again] = top?.children ?? [];
    const [solution, assumption, challenger, lineChallenger, contract, assumed, trials, invalid, cited] = strategy?.children ?? [];
    expect(spoken(top)).toBe('TopClaim, Goal cl_top, undeveloped, 1 error');
    expect(spoken(context)).toBe('Operating context, Context C1, in context of its parent');
    // A node with no text starts with its kind. Support, the usual line, goes unsaid.
    expect(spoken(strategy)).toBe('Strategy S1');
    expect(spoken(solution)).toBe('BrakeFMEA, Solution SN1, public, 2 errors, 1 warning');
    expect(spoken(assumption)).toBe('Drivers attentive, Assumption A1, away from Braking, defeated, in context of its parent');
    expect(spoken(challenger)).toBe('Too few trials, Goal CG1, challenges its parent');
    expect(spoken(lineChallenger)).toBe('Wrong scope, Goal CG2, challenges the line to its parent');
    expect(spoken(contract)).toBe('Wheels, Goal G2, to be supported by contract, uninstantiated');
    // An assumption a context line mostly joins says it supports.
    expect(spoken(assumed)).toBe('Dry roads, Assumption AS1, supports its parent');
    // GSN's cross on the line to the parent, the node's own defeat apart.
    expect(spoken(trials)).toBe('AbsTrials, Solution SN2, line defeated');
    expect(spoken(invalid)).toBe('Trials invalid, Goal CG3, challenges its parent, line defeated');
    // A cited relationship is not the usual support: it says so (E9).
    expect(spoken(cited)).toBe('Cited, Goal X1, line to its parent not drawn as GSN');
    // A reference row is the node again: it says so, and the node's problems.
    expect(spoken(again)).toBe('↪ BrakeFMEA (also here), Solution SN1, public, 2 errors, 1 warning');
    // None of it is shown: the row shows its text and identifier, as before.
    expect(seen(top)).toBe('TopClaim cl_top');
    expect(seen(solution)).toBe('BrakeFMEA SN1');
  });

  it('says it in Japanese', () => {
    const { nodes } = outlineTree(rows, ja, problems);
    const top = nodes[0];
    const [context, strategy] = top?.children ?? [];
    const [solution, assumption, , , , assumed, trials] = strategy?.children ?? [];
    expect(spoken(top)).toBe('TopClaim、ゴール cl_top、未展開、エラー 1 件');
    expect(spoken(context)).toBe('Operating context、コンテキスト C1、親の文脈');
    expect(spoken(solution)).toBe('BrakeFMEA、ソリューション SN1、公開、エラー 2 件、警告 1 件');
    expect(spoken(assumption)).toBe('Drivers attentive、仮定 A1、外部（Braking）、反駁済み、親の文脈');
    expect(spoken(assumed)).toBe('Dry roads、仮定 AS1、親を支持');
    expect(spoken(trials)).toBe('AbsTrials、ソリューション SN2、線は反駁済み');
  });

  it('names a choice by its label and kind', () => {
    const [choice] = outlineTree([row('c1', 1, { kind: 'choice', name: null, statement: '1 of 3', relation: 'supports' })]).nodes;
    expect(spoken(choice)).toBe('1 of 3, Choice');
    expect(choice).toMatchObject({ textValue: '1 of 3', meta: '' });
  });

  it('keeps the space at either end of its unseen words, which WebKit drops when it is a plain one', () => {
    // A visually hidden span is out of the flow and does not wrap: WebKit
    // drops a plain space at its start or end, and read "Goalcl_top".
    const { nodes } = outlineTree(rows, undefined, problems);
    const all = (list: readonly (typeof nodes)[number][]): (typeof nodes)[number][] => list.flatMap((node) => [node, ...all(node.children ?? [])]);
    const hidden = all(nodes).flatMap((node) => parsed(node).flatMap((part) => [...part.querySelectorAll('.af-visually-hidden')].map((span) => span.textContent ?? '')));
    expect(hidden.length).toBeGreaterThan(rows.length);
    for (const words of hidden) expect(words, JSON.stringify(words)).not.toMatch(/^ | $/);
    // The kind ends with a no-break space, and a reference's words begin with one.
    expect(hidden).toContain(`, Goal${NBSP}`);
    expect(hidden).toContain(`${NBSP}(also here)`);
  });

  it('finds a row by typeahead on the text it shows first, else its identifier', () => {
    const { nodes } = outlineTree(rows);
    const top = nodes[0];
    expect(top?.textValue).toBe('TopClaim');
    expect(top?.children?.[1]?.textValue).toBe('S1');
    expect(top?.children?.[1]?.children?.[0]?.textValue).toBe('BrakeFMEA');
  });
});

describe('rowName', () => {
  /** Every node of a tree, depth first. */
  const flat = <N extends { children?: readonly N[] }>(nodes: readonly N[]): N[] => nodes.flatMap((node) => [node, ...flat(node.children ?? [])]);
  /** What a screen reader reads of a row: what is hidden from it left out, spaces run together. */
  const heard = (node: { label: ReactNode; meta?: ReactNode } | undefined) =>
    parsed(node)
      .map((part) => {
        part.querySelectorAll('[aria-hidden="true"]').forEach((hidden) => hidden.remove());
        return part.textContent ?? '';
      })
      .join('')
      .replaceAll(NBSP, ' ')
      .replace(/\s+/g, ' ')
      .trim();
  const say = (language: 'en' | 'ja') => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);

  it('says what the Navigator\'s row is read as, so the canvas\'s item and the row agree (#1293)', () => {
    const rows: OutlineRow[] = [
      row('g1', 1),
      row('c1', 2, { kind: 'context', relation: 'inContextOf', name: null, statement: 'Operating context' }),
      row('s1', 2, { kind: 'strategy', relation: 'supports', undeveloped: true }),
      row('g2', 3, { relation: 'supports', name: 'G2', statement: null }),
      row('g3', 3, { relation: 'supports', away: 'Braking', public: true }),
      row('g2', 3, { relation: 'supports', reference: true, name: 'G2' }),
      row('g3', 3, { relation: 'supports', reference: true }),
      row('ch', 2, { kind: 'choice', identifier: '', name: null, statement: '1 of 2', relation: 'supports', lineDefeated: true }),
      row('cg', 2, { relation: 'challengesLine', defeated: true }),
    ];
    const problems = new Map<string, ProblemCount>([['s1', { errors: 1, warnings: 2 }]]);
    for (const language of ['en', 'ja'] as const) {
      const tree = flat(outlineTree(rows, say(language), problems).nodes);
      expect(tree).toHaveLength(rows.length);
      rows.forEach((each, index) => {
        expect(rowName(each, say(language), problems.get(each.id))).toBe(heard(tree[index]));
      });
    }
  });

  it('names a row by its text, kind and identifier, then its marks', () => {
    expect(rowName(row('g1', 2, { undeveloped: true, relation: 'inContextOf' }), undefined, { errors: 0, warnings: 1 })).toBe(
      'Name of g1, Goal G1, undeveloped, in context of its parent, 1 warning',
    );
    expect(rowName(row('g1', 2, { reference: true }))).toBe('Name of g1 (also here), Goal G1');
    expect(rowName(row('g1', 1, { name: 'G1' }))).toBe('Goal G1');
  });
});

describe('lineName (#1291)', () => {
  const ends: Record<string, { kind: OutlineRow['kind']; identifier: string }> = {
    g1: { kind: 'goal', identifier: 'G1' },
    s1: { kind: 'strategy', identifier: 'S1' },
    c1: { kind: 'context', identifier: 'C1' },
    cg1: { kind: 'goal', identifier: 'CG1' },
  };
  const end = (id: string) => ends[id] ?? null;
  const lines: Record<string, { from: string; to: string }> = { r1: { from: 'g1', to: 's1' } };
  const challenged = (relationship: string) => lines[relationship] ?? null;
  const edge = (more: Partial<Parameters<typeof lineName>[0]> = {}) => ({ kind: 'supportedBy' as const, from: 'g1', to: 's1', toRelationship: false, acps: [], multiplicity: null, ...more });
  const label = (text: string) => ({ text, x: 0, baseline: 0, width: 0, size: 12, weight: 400, role: 'acp' as const });

  it('says the kind in the Legend’s words and the two ends by kind and identifier', () => {
    expect(lineName(edge(), end, challenged, false)).toBe('Supported by line, Goal G1 to Strategy S1');
    expect(lineName(edge({ kind: 'inContextOf', to: 'c1' }), end, challenged, true)).toBe('In context of line, Goal G1 to Context C1, defeated');
  });

  it('says the line a challenge of a line points at', () => {
    expect(lineName(edge({ kind: 'challenge', from: 'cg1', to: 'r1', toRelationship: true }), end, challenged, false)).toBe(
      'Challenge line, Goal CG1 to the line from Goal G1 to Strategy S1',
    );
  });

  it('then its ACPs by label and its ball', () => {
    const acp = (text: string) => ({ claim: text, package: null, description: true, square: { x: 0, y: 0, width: 0, height: 0 }, label: label(text) });
    const ball = (kind: 'many' | 'optional', text: string | null) => ({ kind, centre: { x: 0, y: 0 }, radius: 3, label: text === null ? null : label(text) });
    expect(lineName(edge({ acps: [acp('A1'), acp('A2')], multiplicity: ball('optional', null) }), end, challenged, false)).toBe(
      'Supported by line, Goal G1 to Strategy S1, ACP A1, ACP A2, optional',
    );
    expect(lineName(edge({ multiplicity: ball('many', '1..n') }), end, challenged, false)).toBe('Supported by line, Goal G1 to Strategy S1, multiplicity 1..n');
  });

  it('says an end the outline does not list by its id, and is worded in Japanese', () => {
    expect(lineName(edge({ to: 'x9' }), end, challenged, false)).toBe('Supported by line, Goal G1 to x9');
    const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
    expect(lineName(edge(), end, challenged, true, ja)).toBe('サポート関係の線、ゴール G1 から 戦略 S1 へ、反駁済み');
  });
});

describe('lineByNodes (#1770)', () => {
  const node = (id: string) => (id.startsWith('r') ? undefined : id.toUpperCase());
  const edge = (relationship: string, from: string, to: string, toRelationship = false) => ({ relationship, from, to, toRelationship });

  it('names a line by the nodes it joins, and one it points at in brackets, as the core does', () => {
    const edges = [edge('r1', 'g1', 's1'), edge('r1', 's1', 'g2'), edge('r2', 'g5', 'r1', true)];
    expect(lineByNodes(edges, 'r1', node, ', ')).toBe('G1 – S1, G2');
    expect(lineByNodes(edges, 'r2', node, ', ')).toBe('G5 – (G1 – S1, G2)');
    expect(lineByNodes(edges, 'r9', node, ', ')).toBeUndefined();
  });

  it('ends where two lines point at each other', () => {
    expect(lineByNodes([edge('r1', 'g1', 'r2', true), edge('r2', 'g2', 'r1', true)], 'r1', node, ', ')).toBe('G1 – (G2 – (r1))');
  });

  it('names a line nested too deep by its id, however long the chain', () => {
    const chain = Array.from({ length: 20_000 }, (_, at) => edge(`r${at}`, `g${at}`, `r${at + 1}`, true));
    expect(lineByNodes(chain, 'r0', node, ', ')).toBe('G0 – (G1 – (G2 – (G3 – (r4))))');
  });
});
