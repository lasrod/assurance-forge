import { describe, expect, it, vi } from 'vitest';
import type { Problem } from './core/Core';
import { translate } from './i18n/messages';
import { problemName, repairText, revealWhenShown, shown, sourceFilter, toggled, type Frames } from './ProblemsPanel';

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

describe('the Problems panel filters (PL8)', () => {
  it('names each source by where to look: the file holds what was read and what validation finds', () => {
    expect(sourceFilter('gsn')).toBe('argument');
    expect(sourceFilter('sacm')).toBe('file');
    expect(sourceFilter('read')).toBe('file');
    expect(sourceFilter('diagram')).toBe('diagram');
    expect(sourceFilter('evidence')).toBe('evidence');
    expect(sourceFilter('glossary')).toBe('glossary');
    expect(sourceFilter('cse')).toBe('cse');
  });

  it('shows a problem only when its severity and its source are both on', () => {
    const info = problem({ source: 'glossary', severity: 'info' });
    expect(shown(info, { severities: [], sources: [] })).toBe(true);
    expect(shown(info, { severities: ['info'], sources: [] })).toBe(false);
    expect(shown(info, { severities: [], sources: ['glossary'] })).toBe(false);
    expect(shown(problem({ source: 'read' }), { severities: [], sources: ['file'] })).toBe(false);
  });

  it('turns one filter off, and on again', () => {
    const off = toggled({ severities: [], sources: [] }, { severity: 'info' });
    expect(off).toEqual({ severities: ['info'], sources: [] });
    expect(toggled(off, { severity: 'info' })).toEqual({ severities: [], sources: [] });
    expect(toggled(off, { source: 'evidence' })).toEqual({ severities: ['info'], sources: ['evidence'] });
  });
});

describe('the repair of a resource nothing cites (W52)', () => {
  const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
  const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
  const named = (id: string) => id;

  it('is worded in both languages, saying what goes with it', () => {
    const repair = { kind: 'removeResource', resource: 'RES_old', refusal: null } as const;
    expect(repairText(repair, named, en)).toBe('Remove the resource, with its location and what is written for it.');
    expect(repairText(repair, named, ja)).toBe('リソースを、その場所と記載内容ごと削除します。');
  });

  it('words the repairs of a pattern in both languages (PT6, W55)', () => {
    const mark = { kind: 'markUninstantiated', element: 'G2', refusal: null } as const;
    expect(repairText(mark, named, en)).toBe('Mark G2 as uninstantiated.');
    expect(repairText(mark, named, ja)).toBe('G2 を未具体化にします。');
    const unlabel = { kind: 'removeLabel', relationship: 'I2', from: 'G2', to: 'G4', marks: false, refusal: null } as const;
    expect(repairText(unlabel, named, en)).toBe('Remove the label of the hollow ball on the line from G2 to G4.');
    expect(repairText(unlabel, named, ja)).toBe('G2 から G4 への線の白丸のラベルを削除します。');
    // Setting the hollow ball again marks a node not yet uninstantiated (PT6): the repair says so.
    const marking = { ...unlabel, marks: true };
    expect(repairText(marking, named, en)).toBe('Remove the label of the hollow ball on the line from G2 to G4, and mark G4 as uninstantiated.');
    expect(repairText(marking, named, ja)).toBe('G2 から G4 への線の白丸のラベルを削除し、G4 を未具体化にします。');
  });

  it('words the repairs of a case in both languages: notation removed, none added (W65)', () => {
    const ball = { kind: 'removeBall', relationship: 'I2', from: 'G2', to: 'G4', labelled: false, refusal: null } as const;
    expect(repairText(ball, named, en)).toBe('Remove the ball on the line from G2 to G4.');
    expect(repairText(ball, named, ja)).toBe('G2 から G4 への線の丸を外します。');
    // A labelled ball's label goes with it, and the repair says so.
    const labelled = { ...ball, labelled: true };
    expect(repairText(labelled, named, en)).toBe('Remove the ball on the line from G2 to G4, and its label.');
    expect(repairText(labelled, named, ja)).toBe('G2 から G4 への線の丸を、そのラベルと一緒に外します。');
    const label = { kind: 'clearLabel', element: 'G4', refusal: null } as const;
    expect(repairText(label, named, en)).toBe('Remove the label of G4, and keep its ball.');
    expect(repairText(label, named, ja)).toBe('G4 のラベルを削除し、丸はそのままにします。');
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
    expect(en('resourceRemoved', { name: 'Old report' })).toBe('Resource “Old report” removed.');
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
