import { createElement, Fragment, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { EvidenceRow } from '../core/Core';
import { artifactFields, locationFields } from '../properties/ElementProperties';
import { arguesText, citesCell, citesText, evidenceCell, evidenceText, locationText, sortKeys, sortedRows, targetText } from './EvidencePanel';
import { translate, type Language, type MessageKey } from '../i18n/messages';

/** A location's values by language, which these tests do not read. */
const NO_TEXTS = { values: [], shown: null };

const words = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const t = words('en');

function row(id: string, fields: Partial<EvidenceRow> = {}): EvidenceRow {
  return {
    id,
    identifier: id,
    name: null,
    statement: null,
    nameLanguage: null,
    statementLanguage: null,
    counter: false,
    package: null,
    supports: [],
    challenges: [],
    awaySupports: [],
    awayChallenges: [],
    cites: [],
    hrefs: [],
    locations: [],
    artifacts: [],
    ...fields,
  };
}

const node = (identifier: string) => ({ type: 'node' as const, id: identifier, identifier });

describe('what a piece of evidence supports or challenges (V2)', () => {
  it('names a node by its identifier, a line by its ends, and a line of a line in turn', () => {
    expect(targetText(node('G1'), t)).toBe('G1');
    const line = { type: 'line' as const, relationship: 'AE2', from: { id: 'g2', identifier: 'G2' }, to: node('Sn2') };
    expect(targetText(line, t)).toBe('the line from G2 to Sn2');
    expect(targetText({ type: 'line', relationship: 'K2', from: { id: 'ce2', identifier: 'CE2' }, to: line }, t)).toBe(
      'the line from CE2 to the line from G2 to Sn2',
    );
    // Not drawn: no ends to name, and its id is not shown.
    expect(targetText({ type: 'relationship', relationship: '_5c1e9b2a' }, t)).toBe('a relationship not on the diagram');
  });

  it('says what it supports, then what it challenges, or that it is linked to nothing', () => {
    expect(arguesText(row('Sn1', { supports: [node('G2'), node('G3')] }), t)).toBe('G2, G3');
    expect(arguesText(row('CE1', { counter: true, challenges: [node('G1')] }), t)).toBe('Challenges G1');
    expect(arguesText(row('Sn9'), t)).toBe('Linked to nothing');
    expect(arguesText(row('CE1', { challenges: [node('G1')] }), words('ja'))).toBe('G1 に異議');
  });
});

describe('what it supports and challenges through away solutions (V32)', () => {
  const away = (target: string, id: string, module: string) => ({ target: node(target), away: id, module });

  it('lists them after its own, marked as away with the module each is in, one that reads the same once', () => {
    const cited = row('BSn1', {
      supports: [node('BG1')],
      awaySupports: [away('G1', 'away_solution', 'Vehicle'), away('G1', 'away_solution_interface', 'Vehicle')],
    });
    expect(arguesText(cited, t)).toBe('BG1, G1 (away, in Vehicle)');
    expect(arguesText(cited, words('ja'))).toBe('BG1、G1（外部、Vehicle 内）');
    // What it supports and what it challenges, each a list, apart (#1255).
    const both = row('CE1', { supports: [node('G1'), node('G2')], challenges: [node('G3')] });
    expect(arguesText(both, t)).toBe('G1, G2; Challenges G3');
    expect(arguesText(both, words('ja'))).toBe('G1、G2；G3 に異議');
    // Supporting nothing in its own module, it is not linked to nothing.
    expect(arguesText(row('BSn1', { awaySupports: [away('G1', 'a', 'Vehicle')] }), t)).toBe('G1 (away, in Vehicle)');
    expect(arguesText(row('BSn1', { counter: true, awayChallenges: [away('G2', 'a', 'Vehicle')] }), t)).toBe('Challenges G2 (away, in Vehicle)');
  });
});

describe('what a reference cites (V3, EV5)', () => {
  it('names each element by its class and name, an id of nothing as such, then each href as written', () => {
    const cites = [
      { id: 'a', class: 'Artifact', name: 'Test report', nameLanguage: null },
      { id: 'r', class: 'Resource', name: null, nameLanguage: null },
      { id: 'x', class: 'ArtifactAssetRelationship', name: 'holds', nameLanguage: null },
      { id: 'gone', class: null, name: null, nameLanguage: null },
    ];
    expect(citesText(row('Sn1', { cites, hrefs: ['other.sacm.xmi#A'] }), t)).toBe(
      'Artifact “Test report”; Resource; ArtifactAssetRelationship “holds”; gone, not in the file; other.sacm.xmi#A',
    );
    expect(citesText(row('Sn1', { cites: cites.slice(0, 1) }), words('ja'))).toBe('成果物「Test report」');
    const twice = row('Sn1', { cites: [cites[0]!, cites[0]!] });
    expect(citesText(twice, words('ja'))).toBe('成果物「Test report」；成果物「Test report」');
    expect(renderToStaticMarkup(createElement(Fragment, null, citesCell(twice, words('ja'))))).toContain('；');
    expect(citesText(row('Sn7'), t)).toBe('Cites nothing');
  });
});

describe('the evidence and its locations (EV4, EV6)', () => {
  it('reads its name, else its statement, and each location in full', () => {
    expect(evidenceText(row('Sn1', { name: 'Tests', statement: 'Test results' }))).toBe('Tests');
    expect(evidenceText(row('Sn1', { statement: 'Test results' }))).toBe('Test results');
    const locations = [
      { resource: 'r1', text: 'https://example.org/a', texts: NO_TEXTS, sharedWith: [] },
      { resource: 'r2', text: 'b.pdf', texts: NO_TEXTS, sharedWith: ['Sn5'] },
    ];
    expect(locationText(row('Sn6', { locations }))).toBe('https://example.org/a; b.pdf');
    expect(locationText(row('Sn7'))).toBe('');
  });
});

describe('the rows are sorted by the frontend (EV11)', () => {
  const rows = [row('Sn10'), row('Sn2', { locations: [{ resource: 'r', text: 'b', texts: NO_TEXTS, sharedWith: [] }] }), row('CE1'), row('Sn1', { locations: [{ resource: 'q', text: 'a', texts: NO_TEXTS, sharedWith: [] }] })];
  const keys = { identifier: (each: EvidenceRow) => each.identifier, location: locationText };

  it('keeps document order with no sort, and sorts numbers in identifiers by value', () => {
    expect(sortedRows(rows, null, keys, 'en')).toBe(rows);
    const ids = (direction: 'ascending' | 'descending') => sortedRows(rows, { column: 'identifier', direction }, keys, 'en').map((each) => each.id);
    expect(ids('ascending')).toEqual(['CE1', 'Sn1', 'Sn2', 'Sn10']);
    expect(ids('descending')).toEqual(['Sn10', 'Sn2', 'Sn1', 'CE1']);
  });

  it('puts a row with nothing to sort by last in either direction, in document order', () => {
    const ids = (direction: 'ascending' | 'descending') => sortedRows(rows, { column: 'location', direction }, keys, 'en').map((each) => each.id);
    expect(ids('ascending')).toEqual(['Sn1', 'Sn2', 'Sn10', 'CE1']);
    expect(ids('descending')).toEqual(['Sn2', 'Sn1', 'Sn10', 'CE1']);
  });
});

describe('a row with nothing in the sorted column goes last, though its cell says so', () => {
  const linked = row('Sn1', { supports: [node('G1')], cites: [{ id: 'a', class: 'Artifact', name: 'Zeta', nameLanguage: null }] });
  const bare = row('Sn7');
  const other = row('Sn2', { supports: [node('G2')], cites: [{ id: 'r', class: 'Resource', name: 'Alpha', nameLanguage: null }] });
  const rows = [bare, linked, other];

  it.each(['cites', 'argues'])('by %s, in either direction', (column) => {
    for (const direction of ['ascending', 'descending'] as const) {
      const sorted = sortedRows(rows, { column, direction }, sortKeys(t), 'en').map((each) => each.id);
      expect(sorted.at(-1)).toBe('Sn7');
    }
    // In Japanese too, whose words for nothing sort elsewhere.
    expect(sortedRows(rows, { column, direction: 'descending' }, sortKeys(words('ja')), 'ja').at(-1)?.id).toBe('Sn7');
  });
});

describe('the location fields of Element Properties (EV7, EV8, EV10)', () => {
  const resource = (id: string) => ({ id, class: 'Resource', name: null, nameLanguage: null });
  it('has one for each Resource cited, in order, located or not', () => {
    // An Artifact is no place for a location; a Resource cited twice has one field.
    const cites = [{ id: 'art', class: 'Artifact', name: 'Report', nameLanguage: null }, resource('r1'), resource('r2'), resource('r1')];
    const sn6 = row('Sn6', { cites, locations: [{ resource: 'r2', text: 'b.md', texts: NO_TEXTS, sharedWith: ['Sn5'] }] });
    const sn5 = row('Sn5', { cites: [resource('r2')] });
    expect(locationFields(sn6, [sn6, sn5])).toEqual([
      { resource: 'r1', text: '', texts: NO_TEXTS, sharedWith: [] },
      { resource: 'r2', text: 'b.md', texts: NO_TEXTS, sharedWith: [{ id: 'Sn5', identifier: 'Sn5' }] },
    ]);
  });

  it('names the others citing a Resource, located or not, and gives a new one where none is cited', () => {
    const sn4 = row('Sn4', { cites: [resource('shared')] });
    const sn5 = row('Sn5', { cites: [resource('shared')] });
    expect(locationFields(sn4, [sn4, sn5])[0].sharedWith).toEqual([{ id: 'Sn5', identifier: 'Sn5' }]);
    expect(locationFields(row('Sn7'), [])).toEqual([{ resource: null, text: '', texts: NO_TEXTS, sharedWith: [] }]);
  });

  it('has a name, a version and a date for each Artifact cited, in order, and three empty for a new one where none is (W53, #1362)', () => {
    const sn1 = row('Sn1', {
      artifacts: [
        { artifact: 'a1', name: '独立評価13', nameLanguage: 'ja', version: 'abc1234', date: null, owner: null, status: null, covers: [] },
        { artifact: 'a2', name: null, nameLanguage: null, version: null, date: 'spring 2026', owner: null, status: null, covers: [] },
      ],
    });
    const x1 = row('X1', { artifacts: [{ artifact: 'a2', name: null, nameLanguage: null, version: null, date: 'spring 2026', owner: null, status: null, covers: [] }] });
    expect(artifactFields(sn1, [sn1, x1])).toEqual([
      { artifact: 'a1', name: '独立評価13', nameLanguage: 'ja', version: 'abc1234', date: '', owner: '', status: '', sharedWith: [] },
      { artifact: 'a2', name: null, nameLanguage: null, version: '', date: 'spring 2026', owner: '', status: '', sharedWith: [{ id: 'X1', identifier: 'X1' }] },
    ]);
    expect(artifactFields(row('Sn7'), [])).toEqual([{ artifact: null, name: null, nameLanguage: null, version: '', date: '', owner: '', status: '', sharedWith: [] }]);
  });
});

// #1171 (WCAG 3.1.2): what a row says, and what it cites, each in its own language.
describe('the language of the evidence texts', () => {
  const html = (node: ReactNode) => renderToStaticMarkup(createElement(Fragment, null, node));
  it('gives the name, else the statement, its language', () => {
    expect(html(evidenceCell(row('Sn1', { name: 'Bremsprüfung', nameLanguage: 'de', statement: 'Test', statementLanguage: 'en' })))).toBe('<span lang="de">Bremsprüfung</span>');
    expect(html(evidenceCell(row('Sn1', { statement: 'Prüfbericht', statementLanguage: 'de' })))).toBe('<span lang="de">Prüfbericht</span>');
    // In no language: "" (unknown), never the interface's.
    expect(html(evidenceCell(row('Sn1', { name: 'Tests' })))).toBe('<span lang="en">Tests</span>');
  });
  it("gives each cited name its language, inside the interface's words", () => {
    const cites = [
      { id: 'A1', class: 'Artifact', name: "Rapport d'essai", nameLanguage: 'fr' },
      { id: 'R1', class: 'Resource', name: null, nameLanguage: null },
    ];
    const cell = html(citesCell(row('Sn1', { cites, hrefs: ['other.sacm.xmi#A'] }), t));
    expect(cell).toBe('<span>Artifact “<span lang="fr">Rapport d&#x27;essai</span>”</span>; Resource; other.sacm.xmi#A');
    expect(html(citesCell(row('Sn1', { cites: cites.slice(0, 1) }), words('ja')))).toBe('<span>成果物「<span lang="fr">Rapport d&#x27;essai</span>」</span>');
    expect(html(citesCell(row('Sn7'), t))).toBe('Cites nothing');
  });
});
