import { describe, expect, it, vi } from 'vitest';
import type { Problem, ProblemRepair } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { renderToStaticMarkup } from 'react-dom/server';
import { hiddenKinds, hiding, problemElementName, problemName, repairRefusal, repairShown, repairText, revealWhenShown, showing, shown, toggled, type Frames } from './ProblemsPanel';

const problem = (fields: Partial<Problem>): Problem => ({
  source: 'gsn',
  severity: 'error',
  code: 'AF-GSN-004',
  requirement: null,
  template: null,
  arguments: [],
  elements: [],
  relationship: null,
  line: null,
  column: null,
  repairs: [],
  ...fields,
});

describe('the Problems panel filters (PL8, PF1 to PF3)', () => {
  it('shows a problem only when its severity is on and its kind, its code, is not hidden', () => {
    const info = problem({ source: 'glossary', severity: 'info', code: 'AF-GLOS-002' });
    expect(shown(info, { severities: [], kinds: [] })).toBe(true);
    expect(shown(info, { severities: ['info'], kinds: [] })).toBe(false);
    expect(shown(info, { severities: [], kinds: ['AF-GLOS-002'] })).toBe(false);
    // Another kind of the same source stays: a kind is a code, not a checker.
    expect(shown(problem({ source: 'glossary', code: 'AF-GLOS-003' }), { severities: [], kinds: ['AF-GLOS-002'] })).toBe(true);
  });

  it('turns a severity off, and on again, keeping the kinds hidden', () => {
    const off = toggled({ severities: [], kinds: ['SACM-MULT-001'] }, 'info');
    expect(off).toEqual({ severities: ['info'], kinds: ['SACM-MULT-001'] });
    expect(toggled(off, 'info')).toEqual({ severities: [], kinds: ['SACM-MULT-001'] });
  });

  it('hides a kind once, and shows it again alone', () => {
    const one = hiding({ severities: ['info'], kinds: [] }, 'SACM-MULT-001');
    expect(one).toEqual({ severities: ['info'], kinds: ['SACM-MULT-001'] });
    expect(hiding(one, 'SACM-MULT-001')).toBe(one);
    const two = hiding(one, 'AF-VIEW-003');
    expect(showing(two, 'SACM-MULT-001')).toEqual({ severities: ['info'], kinds: ['AF-VIEW-003'] });
  });

  it('lists the hidden kinds with the most problems here first, and those with none here last', () => {
    const problems = [
      problem({ code: 'AF-VIEW-003', severity: 'info' }),
      problem({ code: 'SACM-MULT-001', severity: 'warning' }),
      problem({ code: 'SACM-MULT-001', severity: 'warning' }),
    ];
    expect(hiddenKinds(problems, { severities: [], kinds: ['AF-GSN-001', 'AF-VIEW-003', 'SACM-MULT-001'] })).toEqual([
      { code: 'SACM-MULT-001', count: 2, severity: 'warning' },
      { code: 'AF-VIEW-003', count: 1, severity: 'info' },
      { code: 'AF-GSN-001', count: 0, severity: null },
    ]);
  });
});

describe('the repair of a resource nothing cites (W52)', () => {
  const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
  const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
  const named = (id: string) => id;

  it('is worded in both languages, as the button that makes it (R8)', () => {
    const repair = { kind: 'removeResource', resource: 'RES_old', refusal: null } as const;
    expect(repairText(repair, named, en)).toBe('Remove the resource');
    expect(repairText(repair, named, ja)).toBe('リソースを削除');
  });

  it('words the removal of an artifact nothing cites in both languages (W103, #1380)', () => {
    const repair = { kind: 'removeArtifact', artifact: 'ART_old', refusal: null } as const;
    expect(repairText(repair, named, en)).toBe('Remove the artifact');
    expect(repairText(repair, named, ja)).toBe('成果物を削除');
    // What it did, with what it may break elsewhere: another file citing it by reference (#1407).
    expect(en('artifactRemoved', { name: 'Old report' })).toBe('Artifact “Old report” removed. Another file that cites it by reference now names nothing.');
    expect(ja('artifactRemoved', { name: 'Old report' })).toBe(
      '成果物「Old report」を削除しました。参照でこれを引用している他のファイルは、何も指さなくなります。',
    );
    expect(en('artifactRemovedUnnamed')).toContain('Another file that cites it by reference');
    expect(en('AF-EVID-014')).toBe('Something in the file refers to this artifact, or to something it holds, so it is not removed.');
  });

  it('words the repairs of a pattern’s parameters in both languages (T3, TP5)', () => {
    const declare = { kind: 'declareParameter', token: '{item}', refusal: null } as const;
    expect(repairText(declare, named, en)).toBe('Declare {item} as a parameter');
    expect(repairText(declare, named, ja)).toBe('{item} をパラメータとして宣言する');
    const remove = { kind: 'removeParameter', term: 'term_unused', token: '{unused}', refusal: null } as const;
    expect(repairText(remove, named, en)).toBe('Remove the parameter {unused}');
    expect(repairText(remove, named, ja)).toBe('パラメータ {unused} を削除する');
  });

  it('words the repairs of a pattern in both languages (PT6, W55)', () => {
    const mark = { kind: 'markUninstantiated', element: 'G2', refusal: null } as const;
    expect(repairText(mark, named, en)).toBe('Mark G2 as uninstantiated');
    expect(repairText(mark, named, ja)).toBe('G2 を未具体化にする');
    const unlabel = { kind: 'removeLabel', relationship: 'I2', from: 'G2', to: 'G4', marks: false, refusal: null } as const;
    expect(repairText(unlabel, named, en)).toBe('Remove the label on the line from G2 to G4');
    expect(repairText(unlabel, named, ja)).toBe('G2 から G4 への線のラベルを削除');
    // Setting the hollow ball again marks a node not yet uninstantiated (PT6): the repair says so.
    const marking = { ...unlabel, marks: true };
    expect(repairText(marking, named, en)).toBe('Remove the label on the line from G2 to G4, and mark G4 as uninstantiated');
    expect(repairText(marking, named, ja)).toBe('G2 から G4 への線のラベルを削除し、G4 を未具体化にする');
  });

  it('words the repairs of a case in both languages: notation removed, none added (W65)', () => {
    const ball = { kind: 'removeBall', relationship: 'I2', from: 'G2', to: 'G4', labelled: false, unmarks: false, refusal: null } as const;
    expect(repairText(ball, named, en)).toBe('Remove the ball on the line from G2 to G4');
    expect(repairText(ball, named, ja)).toBe('G2 から G4 への線の丸を外す');
    // A labelled ball's label goes with it, and the repair says so.
    const labelled = { ...ball, labelled: true };
    expect(repairText(labelled, named, en)).toBe('Remove the ball and its label on the line from G2 to G4');
    expect(repairText(labelled, named, ja)).toBe('G2 から G4 への線の丸とラベルを外す');
    const label = { kind: 'clearLabel', element: 'G4', refusal: null } as const;
    expect(repairText(label, named, en)).toBe('Remove the label of G4, keeping its ball');
    expect(repairText(label, named, ja)).toBe('G4 のラベルを削除し、丸は残す');
  });

  it('words the repair of an away element’s own text in both languages (W95, #742)', () => {
    const cleared = { kind: 'clearAwayText', element: 'Sn1', refusal: null } as const;
    expect(repairText(cleared, named, en)).toBe('Clear the own text of Sn1 in the file, keeping what it cites');
    expect(repairText(cleared, named, ja)).toBe('Sn1 のファイル内の自身の文を削除し、引用先の文を残す');
  });

  it('words every repair as its button: a phrase, with no full stop, in both languages (R8)', () => {
    const repairs = [
      { kind: 'makeContext', element: 'C1', relationship: 'I1', described: [] },
      { kind: 'removeLine', relationship: 'I1', from: 'G1', to: 'G2', refusal: null, held: null },
      { kind: 'clearUndeveloped', element: 'G1', refusal: null },
      { kind: 'markUninstantiated', element: 'G2', refusal: null },
      { kind: 'removeLabel', relationship: 'I2', from: 'G2', to: 'G4', marks: true, refusal: null },
      { kind: 'removeBall', relationship: 'I2', from: 'G2', to: 'G4', labelled: true, unmarks: false, refusal: null },
      { kind: 'clearLabel', element: 'G4', refusal: null },
      { kind: 'renumber', nodes: ['a', 'b'], given: [{ element: 'b', name: 'b', nameLanguage: 'en', identifier: 'G2' }], refusal: null },
      { kind: 'foldStrategy', strategy: 'S1', goal: 'G1', goalIdentifier: null, refusal: null },
      { kind: 'removeResource', resource: 'RES_old', refusal: null },
      { kind: 'clearAwayText', element: 'Sn1', refusal: null },
    ] satisfies ProblemRepair[];
    for (const repair of repairs) {
      for (const t of [en, ja]) {
        const text = repairText(repair, named, t);
        expect(text, repair.kind).not.toMatch(/[.。]$/);
        expect(text.split(/\s+/).length, repair.kind).toBeLessThanOrEqual(16);
      }
    }
    expect(repairText(repairs[0], named, en)).toBe('Join C1 as context');
    expect(repairText(repairs[0], named, ja)).toBe('C1 を文脈としてつなぐ');
    expect(repairText(repairs[7], named, en)).toBe('Keep a on the first, renumber the others: b as G2');
    expect(repairText(repairs[7], named, ja)).toBe('最初の要素は a のまま、ほかを振り直す：b を G2 に');
    // Several are listed as the language lists them.
    const several = { kind: 'renumber', nodes: ['a', 'b', 'c'], given: ['b', 'c'].map((id, at) => ({ element: id, name: id, nameLanguage: 'en', identifier: `G${at + 2}` })), refusal: null } as const;
    expect(repairText({ ...several, nodes: [...several.nodes] }, named, en)).toBe('Keep a on the first, renumber the others: b as G2, c as G3');
    expect(repairText({ ...several, nodes: [...several.nodes] }, named, ja)).toBe('最初の要素は a のまま、ほかを振り直す：b を G2 に、c を G3 に');
    // Nameless, the other reads as its new identifier: still "the others".
    const nameless = { ...repairs[7], given: [{ element: 'b', name: null, nameLanguage: null, identifier: 'G2' }] };
    expect(repairText(nameless, named, en)).toBe('Keep a on the first, renumber the others: G2');
    expect(repairText(repairs[8], named, en)).toBe('Make S1 the reasoning under G1');
  });

  it('quotes each name the renumbering keeps in its own language (#1190)', () => {
    const renumber: ProblemRepair = {
      kind: 'renumber',
      nodes: ['a', 'b', 'c'],
      given: [
        { element: 'b', name: 'Sicher', nameLanguage: 'de', identifier: 'G2' },
        { element: 'c', name: 'Untagged', nameLanguage: null, identifier: 'G3' },
        { element: 'd', name: null, nameLanguage: null, identifier: 'G4' },
      ],
      refusal: null,
    };
    expect(renderToStaticMarkup(repairShown(renumber, named, en))).toBe(
      '<span>Keep a on the first, renumber the others: <span lang="de">Sicher</span> as G2, <span lang="en">Untagged</span> as G3, G4</span>',
    );
    expect(repairText(renumber, named, en)).toBe('Keep a on the first, renumber the others: Sicher as G2, Untagged as G3, G4');
  });

  it('names the resource for the status as its problem does, or not at all', () => {
    const uncited = (name: string | null) =>
      problem({
        source: 'evidence',
        severity: 'info',
        code: 'AF-REG-003',
        arguments: name === null ? [] : [{ name: 'name', value: { type: 'text', value: name } }],
        elements: [{ id: 'RES_old', identifier: null, kind: null }],
      });
    expect(problemName(uncited('Old report'))).toBe('Old report');
    expect(problemName(uncited(null))).toBeNull();
    expect(problemName(uncited(''))).toBeNull();
    expect(en('resourceRemoved', { name: 'Old report' })).toBe('Resource “Old report” removed. Another file that cites it by reference now names nothing.');
  });
});

describe('a problem asked for from the diagram (PL5)', () => {
  /** Frames run by hand, and a row that is there and shown from a given frame on. */
  const setup = (there: number, shownFrom: number) => {
    const waiting: (() => void)[] = [];
    const frames: Frames = { request: (run) => waiting.push(run), cancel: () => undefined };
    let frame = 0;
    const scrolled = vi.fn();
    const row = { getClientRects: () => (frame >= shownFrom ? [{}] : []), scrollIntoView: scrolled } as unknown as Element;
    const done = vi.fn();
    revealWhenShown(() => (frame >= there ? row : null), done, frames);
    const next = () => {
      frame += 1;
      waiting.shift()?.();
    };
    return { scrolled, done, next };
  };

  it('brings a row there and shown into view at once', () => {
    const { scrolled, done } = setup(0, 0);
    expect(scrolled).toHaveBeenCalledOnce();
    expect(done).toHaveBeenCalledOnce();
  });

  it('waits for a row not drawn chosen yet, then brings it into view', () => {
    const { scrolled, done, next } = setup(2, 0);
    expect(done).not.toHaveBeenCalled();
    next();
    expect(done).not.toHaveBeenCalled();
    next();
    expect(scrolled).toHaveBeenCalledOnce();
    expect(done).toHaveBeenCalledOnce();
  });

  it('waits for a row its dock does not show yet', () => {
    const { scrolled, done, next } = setup(0, 1);
    expect(done).not.toHaveBeenCalled();
    next();
    expect(scrolled).toHaveBeenCalledOnce();
    expect(done).toHaveBeenCalledOnce();
  });

  it('ends after a few frames when the row never comes', () => {
    const { scrolled, done, next } = setup(Infinity, 0);
    for (let frame = 0; frame < 10; frame += 1) next();
    expect(done).toHaveBeenCalledOnce();
    expect(scrolled).not.toHaveBeenCalled();
  });
});

describe('a choice in a problem is named by the Goal above it (G5-Q1, W91)', () => {
  const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
  const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
  const elements = [
    { id: 'G1', identifier: 'G1', kind: 'goal' },
    { id: 'Ch1', identifier: 'Ch1', kind: 'choice' },
  ] as const;
  it('in the repair that marks it, and a node that is no choice by its identifier', () => {
    expect(problemElementName(elements, 'Ch1', en)).toBe('G1’s choice');
    expect(problemElementName(elements, 'G1', en)).toBe('G1');
    const mark = { kind: 'markUninstantiated', element: 'Ch1', refusal: null } as const;
    expect(repairText(mark, (id) => problemElementName(elements, id, en), en)).toBe('Mark G1’s choice as uninstantiated');
    expect(repairText(mark, (id) => problemElementName(elements, id, ja), ja)).toBe('G1 の選択を未具体化にする');
    // A choice alone in its problem, with no Goal beside it, keeps what the view names it.
    expect(problemElementName([elements[1]], 'Ch1', en)).toBe('Ch1');
  });
});

describe('the repair of texts with no language (AF-LANG-001, #1307)', () => {
  it('is named as the dialog it opens is, in either language', () => {
    const repair: ProblemRepair = { kind: 'tagUntagged' };
    const named = (id: string) => id;
    expect(renderToStaticMarkup(repairShown(repair, named, (key, values) => translate('en', key, values)))).toBe('Set language of untagged texts…');
    expect(renderToStaticMarkup(repairShown(repair, named, (key, values) => translate('ja', key, values)))).toBe('言語のないテキストに言語を設定…');
  });

  it('is offered unless a proposal is shown, which it says', () => {
    const repair: ProblemRepair = { kind: 'tagUntagged' };
    expect(repairRefusal(repair, false)).toBeNull();
    const why = repairRefusal(repair, true);
    expect(why).not.toBeNull();
    expect(translate('en', why as MessageKey)).toBe('Not while previewing a proposal');
    // Another repair keeps the core's refusal, a proposal shown or not.
    const removal: ProblemRepair = { kind: 'removeResource', resource: 'r1', refusal: 'AF-EVID-001' };
    expect(repairRefusal(removal, true)).toBe('AF-EVID-001');
    expect(repairRefusal(removal, false)).toBe('AF-EVID-001');
  });
});
