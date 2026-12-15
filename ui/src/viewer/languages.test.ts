// @vitest-environment happy-dom
// Each of the case's texts in the viewer in its own language (WCAG 3.1.2,
// Language of Parts, #1190), as the data says it, the words around it in the
// page's: a row of the Argument Navigator, a node's details, the glossary and
// a term's toggletip. Data written before says no language, and none is
// claimed for it.

import { describe, expect, it } from 'vitest';

import type { DiagramData, DiagramNode, TreeElement } from './data';
import { mount, refuse, type Page } from './viewer';

const node = (id: string, more: Partial<DiagramNode>): DiagramNode => ({
  id,
  element: `af-${id}`,
  kind: 'goal',
  identifier: id.toUpperCase(),
  undeveloped: false,
  uninstantiated: false,
  public: false,
  bounds: [0, 0, 100, 50],
  ...more,
});

function diagram(nodes: DiagramNode[], glossary: DiagramData['glossary']): DiagramData {
  const g = (id: string): TreeElement => ({ name: 'g', attributes: { id, class: 'af-node' }, children: [] });
  return {
    format: 'af-diagram',
    version: 1,
    generator: 'x',
    language: 'en',
    title: 'Case',
    drawing: { name: 'svg', attributes: { viewBox: '0 0 400 300' }, children: [{ name: 'g', attributes: { class: 'af-nodes' }, children: nodes.map((each) => g(each.element)) }] },
    nodes,
    outline: nodes.map((_, index) => ({ node: index, level: 1, reference: index === 2 })),
    glossary,
  };
}

function shown(data: DiagramData) {
  const host = document.createElement('div');
  document.body.replaceChildren(host);
  const page: Page = { document, window, root: document, theme: { isDark: () => false, toggle: () => {}, watch: () => () => {} } };
  mount(host, data, page);
  return host;
}

/** The details of the node `index`, opened from its row. */
function details(host: HTMLElement, index: number): HTMLElement {
  host.querySelectorAll<HTMLElement>('[role=treeitem]')[index].click();
  return host.querySelector<HTMLElement>('.afv-details')!;
}

/** The languages the elements of `host` that hold exactly `text` say; null for one that says none. */
const langs = (host: Element, text: string) =>
  [...host.querySelectorAll('*')].filter((each) => each.textContent === text && !each.closest('svg')).map((each) => each.getAttribute('lang'));

describe('each text in its own language (#1190)', () => {
  const data = diagram(
    [
      node('g1', { name: 'Sicher', nameLanguage: 'de_DE', statement: 'Safe in its ODD.', statementLanguage: 'en', label: 'Sicher', labelLanguage: 'de_DE', terms: [{ term: 0, area: [0, 0, 1, 1], start: 12, end: 15 }] }),
      node('g2', { statement: '安全である', statementLanguage: 'ja', label: '安全である', labelLanguage: 'ja' }),
      node('g3', { name: 'Untagged', nameLanguage: null, label: 'Untagged', labelLanguage: null }),
    ],
    [
      { id: 't1', kind: 'term', name: 'Einsatzbereich', nameLanguage: 'de', value: 'ODD', definition: '条件', definitionLanguage: 'ja' },
      { id: 't2', kind: 'term', value: 'ASIL' },
    ],
  );

  it('in the Argument Navigator, an underscore read as a hyphen and a text with no language as English (#1307)', () => {
    const tree = shown(data).querySelector('[role=tree]')!;
    expect(langs(tree, 'Sicher')).toEqual(['de-DE']);
    expect(langs(tree, '安全である')).toEqual(['ja']);
    expect(langs(tree, 'Untagged')).toEqual(['en']);
    // The words for its kind and that it is here again are the page's.
    expect(tree.querySelectorAll('.afv-hidden-text[lang], [lang] .afv-hidden-text').length).toBe(0);
  });

  it('in the title, where it names the case', () => {
    const titled = { ...data, title: 'Fahrzeug: Brakes architecture' };
    const title = (parts: DiagramData['titleParts']) =>
      [...shown({ ...titled, titleParts: parts }).querySelector('.afv-title')!.childNodes].map((each) => [each.textContent, each instanceof Element ? each.getAttribute('lang') : null]);
    expect(title([{ text: 'Fahrzeug', language: 'de' }, { text: ': ' }, { text: 'Brakes', language: null }, { text: ' architecture' }])).toEqual([
      ['Fahrzeug', 'de'],
      [': ', null],
      ['Brakes', 'en'],
      [' architecture', null],
    ]);
    // The title describes the drawing's region, whose name is the page's word alone.
    const stage = shown(titled).querySelector('.afv-stage')!;
    expect(stage.getAttribute('aria-label')).toBe('Diagram');
    const described = stage.getAttribute('aria-describedby')!.split(' ');
    expect(described.map((id) => document.getElementById(id)?.textContent)).toEqual([titled.title, 'Arrow keys pan the diagram; + and − zoom.']);
    // The title as it is, where the data does not cut it, or not as it reads.
    expect(title(undefined)).toEqual([[titled.title, null]]);
    expect(title([{ text: 'Fahrzeug', language: 'de' }])).toEqual([[titled.title, null]]);
  });

  it('in the Diagram picker, where an option is one name of the case and nothing else', () => {
    const module = (title: string, titleParts: DiagramData['titleParts']) => ({ ...diagram([node('g9', {})], []), title, titleParts, module: { id: title, identifier: title } });
    const options = shown({
      ...data,
      title: 'Fahrzeug',
      titleParts: [{ text: 'Fahrzeug', language: 'de' }],
      modules: [module('Fahrzeug: Brakes', [{ text: 'Fahrzeug', language: 'de' }, { text: ': ' }, { text: 'Brakes', language: 'en' }]), module('Unnamed module', [{ text: 'Unnamed module' }])],
    }).querySelectorAll('option');
    expect([...options].map((each) => [each.textContent, each.getAttribute('lang')])).toEqual([
      ['Fahrzeug', 'de'],
      ['Fahrzeug: Brakes', null],
      ['Unnamed module', null],
    ]);
  });

  it('in an evidence location, a link or text', () => {
    const locations = ['https://example.org/a.pdf', 'Prüfbericht, Band 3', 'Untagged'];
    const host = shown(diagram([node('sn1', { kind: 'solution', locations, locationLanguages: [null, 'de', null] }), node('sn2', { kind: 'solution', locations })], []));
    const said = (index: number) => [...details(host, index).querySelectorAll('.afv-location')].map((each) => [each.tagName, each.textContent, each.getAttribute('lang')]);
    expect(said(0)).toEqual([
      ['A', locations[0], 'en'],
      ['SPAN', locations[1], 'de'],
      ['SPAN', locations[2], 'en'],
    ]);
    expect(said(1).map(([, , lang]) => lang)).toEqual([null, null, null]);
  });

  it('apart from the words around it, which say the language they are in', () => {
    document.documentElement.lang = 'ja';
    expect(shown(data).lang).toBe('en');
    const host = document.createElement('div');
    refuse(host, { refused: 'load' }, 'ja-JP');
    expect(host.lang).toBe('ja');
    document.documentElement.removeAttribute('lang');
  });

  it('in the details', () => {
    const host = shown(data);
    expect(langs(details(host, 0), 'Sicher')).toEqual(['de-DE']);
    expect(langs(details(host, 0), 'Safe in its ODD.')).toEqual(['en']);
    expect(langs(details(host, 2), 'Untagged')).toEqual(['en']);
    // Its kind is in the page's words.
    expect(langs(details(host, 0), 'Goal')).toEqual([null]);
  });

  it('in the glossary and a term’s toggletip, a term’s own text in none (LG7)', () => {
    const host = shown(data);
    const pane = host.querySelector('.afv-glossary')!;
    expect(langs(pane, 'Einsatzbereich')).toEqual(['de']);
    expect(langs(pane, '(ODD)')).toEqual(['']);
    expect(langs(pane, '条件')).toEqual(['ja']);
    expect(langs(pane, 'ASIL')).toContain('');
    expect(langs(pane, 'No definition')).toEqual([null]);
    details(host, 0).querySelector<HTMLElement>('.afv-term')!.click();
    const tip = host.querySelector('.afv-tip')!;
    expect([...tip.children].map((each) => [each.textContent, each.getAttribute('lang')])).toEqual([
      ['Einsatzbereich', 'de'],
      ['ODD', ''],
      ['条件', 'ja'],
    ]);
  });

  it('is not claimed for data written before, which does not say it', () => {
    const host = shown(diagram([node('g1', { name: 'Sicher', statement: 'Safe.', label: 'Sicher' })], [{ id: 't1', kind: 'term', name: 'Odd', value: 'ODD', definition: 'Conditions.' }]));
    details(host, 0);
    // A term's own text is in no language, whoever wrote the data.
    expect(langs(host.querySelector('.afv-glossary')!, '(ODD)')).toEqual(['']);
    for (const text of ['Case', 'Sicher', 'Safe.', 'Conditions.']) expect(langs(host, text).every((lang) => lang === null), text).toBe(true);
  });
});
