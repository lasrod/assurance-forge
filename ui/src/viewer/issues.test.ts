// @vitest-environment happy-dom
// Evidence locations, problems and review findings in the viewer (X7 of
// docs/roadmap/diagram-export.md, DX15 and DX16): read from the data only as
// far as it can show them, each problem in the app's own words in English and
// Japanese, each finding with its guidelines and never a name, a mark on each
// node with either, and a location a link only for a web address. The page
// itself is tried in the browsers (e2e/reader-evidence.spec.ts).

import { describe, expect, it } from 'vitest';

import { wordProblem } from '../i18n/problems';
import { findingsOf, onNode, problemsOf, type DiagramData, type DiagramNode, type TreeElement } from './data';
import { mount, type Page } from './viewer';
import { kindAndMarks, wordsFor } from './words';

const node = (id: string, identifier: string, more: Partial<DiagramNode> = {}): DiagramNode => ({
  id,
  element: `af-${id}`,
  kind: 'goal',
  identifier,
  undeveloped: false,
  uninstantiated: false,
  public: false,
  bounds: [0, 0, 100, 50],
  ...more,
});

/** Three nodes: G1 with an error and a finding, G2 with a warning, Sn1 with its locations. */
function diagram(language = 'en'): DiagramData {
  const g = (id: string): TreeElement => ({ name: 'g', attributes: { id, class: 'af-node' }, children: [] });
  return {
    format: 'af-diagram',
    version: 1,
    generator: 'x',
    language,
    title: 'Case',
    drawing: {
      name: 'svg',
      attributes: { viewBox: '0 0 400 300' },
      children: [{ name: 'g', attributes: { class: 'af-nodes' }, children: [g('af-g1'), g('af-g2'), g('af-sn1')] }],
    },
    nodes: [
      node('g1', 'G1', { bounds: [10, 10, 100, 50], problems: [0], findings: [0], mark: [110, 10] }),
      node('g2', 'G2', { bounds: [10, 100, 100, 50], problems: [1], mark: [110, 100] }),
      node('sn1', 'Sn1', { kind: 'solution', bounds: [10, 200, 60, 60], locations: ['https://example.org/a.pdf', 'javascript:alert(1)', 'C:\\Users\\author\\a.docx'] }),
    ],
    outline: [
      { node: 0, level: 1, reference: false },
      { node: 1, level: 2, reference: false },
      { node: 2, level: 3, reference: false },
    ],
    problems: [
      {
        code: 'AF-GSN-005',
        severity: 'error',
        requirement: 'GSN3-CORE-015',
        arguments: [],
        elements: [
          { id: 'g1', identifier: 'G1', kind: 'goal' },
          { id: 'g4', identifier: 'G4', kind: 'goal' },
        ],
      },
      { code: 'AF-GSN-010', severity: 'warning', arguments: [], elements: [{ id: 'g2', identifier: 'G2', kind: 'goal' }] },
    ],
    findings: [{ id: 'F1', node: 'g1', guidelines: [{ id: 'CL.1', title: 'Atomic claim' }], problem: '“Acceptably safe” is not defined.', repair: 'Name the criteria.', stale: true }],
  };
}

function pageFor(): Page {
  return { window, document, root: document, theme: { isDark: () => false, toggle: () => {}, watch: () => () => {} } };
}

/** The viewer of `data` with the row of `identifier` chosen, its details shown. */
function chosen(data: DiagramData, identifier: string): HTMLElement {
  const host = document.createElement('div');
  document.body.replaceChildren(host);
  mount(host, data, pageFor(), { elementId: null });
  const index = data.nodes.findIndex((each) => each.identifier === identifier);
  host.querySelector<HTMLElement>(`[role=treeitem][data-node="${index}"] .afv-row-label`)!.click();
  return host;
}

describe('the data (X7)', () => {
  it('gives each node the problems and findings its indices name, the worst a finding’s warning or an error', () => {
    const data = diagram();
    const problems = problemsOf(data);
    const findings = findingsOf(data);
    expect(onNode(data.nodes[0], problems, findings).worst).toBe('error');
    expect(onNode(data.nodes[1], problems, findings).worst).toBe('warning');
    expect(onNode(data.nodes[2], problems, findings).worst).toBeNull();
    expect(onNode({ findings: [0] }, problems, findings).worst).toBe('warning');
    // Indices that name nothing, and entries it cannot show, are left out.
    expect(onNode({ problems: [7, -1, 0.5, 'x' as unknown as number] }, problems, findings).problems).toEqual([]);
    const broken = { ...data, problems: [{ code: 7 }, data.problems![1]] as unknown as DiagramData['problems'], findings: 'no' as unknown as [] };
    expect(problemsOf(broken)).toEqual([null, data.problems![1]]);
    expect(findingsOf(broken)).toEqual([]);
    // Data written before X7 has neither.
    expect(problemsOf({ ...data, problems: undefined })).toEqual([]);
  });

  it('keeps of a problem only the arguments and elements it can word, so a node of data made elsewhere still opens', () => {
    const odd = {
      ...diagram(),
      problems: [
        {
          code: 'AF-GSN-005',
          severity: 'error',
          arguments: [{ name: 'text' }, null, { name: 'n', value: { type: 'count', value: 'x' } }, { name: 'ok', value: { type: 'text', value: 'kept' } }],
          elements: [null, 7, { identifier: 'G9' }, { id: 'g1', identifier: 'G1', kind: 'gaol' }, { id: 'g4', identifier: 'G4', kind: 'goal' }],
        },
      ],
    } as unknown as DiagramData;
    expect(problemsOf(odd)).toEqual([
      {
        code: 'AF-GSN-005',
        severity: 'error',
        arguments: [{ name: 'ok', value: { type: 'text', value: 'kept' } }],
        elements: [
          { id: 'g1', identifier: 'G1' },
          { id: 'g4', identifier: 'G4', kind: 'goal' },
        ],
      },
    ]);
    const details = chosen(odd, 'G1').querySelector('.afv-details')!;
    expect(details.querySelector('.afv-problems .afv-issue-text')?.textContent).not.toContain('undefined');
  });
});

describe('a node’s problems, findings and locations (X7)', () => {
  it('are marked on the drawing, the worst of each node, and said to a screen reader in its row', () => {
    const host = chosen(diagram(), 'G1');
    expect(host.querySelectorAll('.afv-problem-mark.afv-error')).toHaveLength(1);
    expect(host.querySelectorAll('.afv-problem-mark.afv-warning')).toHaveLength(1);
    expect(host.querySelector('.afv-problem-marks')?.getAttribute('aria-hidden')).toBe('true');
    expect(host.querySelector('[role=treeitem][data-node="0"] .afv-hidden-text')?.textContent).toBe('Goal (Error) ');
    expect(kindAndMarks(wordsFor('ja'), { kind: 'goal', undeveloped: true, uninstantiated: false }, 'warning')).toBe('ゴール (未展開, 警告)');
  });

  it('show each problem in the app’s words, with its code and requirement', () => {
    const details = chosen(diagram(), 'G1').querySelector('.afv-details')!;
    const problem = details.querySelector('.afv-problems .afv-problem')!;
    expect(details.querySelector('.afv-problems h3')?.textContent).toBe('Problems');
    expect(problem.classList.contains('afv-error')).toBe(true);
    expect(problem.querySelector('.afv-severity')?.textContent).toBe('Error');
    expect(problem.querySelector('.afv-issue-text')?.textContent).toBe(
      wordProblem({ code: 'AF-GSN-005', arguments: [], elements: [{ id: 'g1', identifier: 'G1', kind: 'goal' }, { id: 'g4', identifier: 'G4', kind: 'goal' }] }, 'en'),
    );
    expect(problem.querySelector('.afv-issue-text')?.textContent).toContain('Goal G1 has Goal G4 as its context');
    expect(problem.querySelector('.afv-issue-meta')?.textContent).toBe('AF-GSN-005 · GSN3-CORE-015');
  });

  it('show each open finding with its guidelines, its problem and its repair, and nobody’s name', () => {
    const details = chosen(diagram(), 'G1').querySelector('.afv-details')!;
    const finding = details.querySelector('.afv-findings .afv-finding')!;
    expect(details.querySelector('.afv-findings h3')?.textContent).toBe('Review findings');
    expect(finding.querySelector('.afv-finding-head')?.textContent).toBe('Finding F1 (Changed since it was filed)');
    expect(finding.querySelector('.afv-guidelines')?.textContent).toBe('CL.1 Atomic claim');
    expect(finding.querySelector('.afv-issue-text')?.textContent).toBe('“Acceptably safe” is not defined.');
    expect(finding.querySelector('.afv-finding-repair')?.textContent).toBe('Suggested fixName the criteria.');
  });

  it('are in Japanese where the page is', () => {
    const details = chosen(diagram('ja'), 'G1').querySelector('.afv-details')!;
    expect(details.querySelector('.afv-problems h3')?.textContent).toBe('問題');
    expect(details.querySelector('.afv-severity')?.textContent).toBe('エラー');
    expect(details.querySelector('.afv-problems .afv-issue-text')?.textContent).toBe(
      wordProblem({ code: 'AF-GSN-005', arguments: [], elements: [{ id: 'g1', identifier: 'G1', kind: 'goal' }, { id: 'g4', identifier: 'G4', kind: 'goal' }] }, 'ja'),
    );
    expect(details.querySelector('.afv-findings h3')?.textContent).toBe('レビューの指摘');
    expect(details.querySelector('.afv-finding-head')?.textContent).toBe('指摘 F1 (記録後の変更)');
  });

  it('show the locations of a piece of evidence, a web address a link and anything else text', () => {
    const details = chosen(diagram(), 'Sn1').querySelector('.afv-details')!;
    const values = [...details.querySelectorAll('.afv-location-value')];
    expect(values.map((each) => each.textContent)).toEqual(['https://example.org/a.pdf', 'javascript:alert(1)', 'C:\\Users\\author\\a.docx']);
    const links = [...details.querySelectorAll('a')];
    expect(links).toHaveLength(1);
    expect(links[0].getAttribute('href')).toBe('https://example.org/a.pdf');
    expect(links[0].getAttribute('rel')).toBe('noopener noreferrer');
    expect([...details.querySelectorAll('dt')].filter((each) => each.textContent === 'Location')).toHaveLength(1);
    // Nothing of either on it.
    expect(details.querySelector('.afv-problems, .afv-findings')).toBeNull();
  });

  it('are not there when the data has none', () => {
    const data = diagram();
    const bare: DiagramData = { ...data, problems: undefined, findings: undefined, nodes: data.nodes.map(({ problems, findings, locations, mark, ...rest }) => (void [problems, findings, locations, mark], rest)) };
    const host = chosen(bare, 'G1');
    expect(host.querySelectorAll('.afv-problem-mark')).toHaveLength(0);
    expect(host.querySelector('.afv-problems, .afv-findings, .afv-location')).toBeNull();
  });
});
