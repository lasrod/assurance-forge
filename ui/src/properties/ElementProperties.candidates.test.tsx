// @vitest-environment happy-dom
//
// Element Properties' pre-check candidates read as the findings above them
// do (#1103): the candidate's words, then its marks under them, the
// guideline a link to the Guidelines tab, and New finding… set apart as
// a control, not run on after the sentence.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Problem, ReviewFinding } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { ElementCandidate, filedAs } from './ElementProperties';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

const candidate = (more: Partial<Problem> = {}): Problem => ({
  source: 'guidelines',
  severity: 'info',
  code: 'check-evidence-trace',
  requirement: 'EV.1',
  template: null,
  arguments: [],
  elements: [{ id: 'id-G3', identifier: 'G3', kind: 'goal' }],
  relationship: null,
  line: null,
  column: null,
  repairs: [],
  ...more,
});

let host: HTMLElement;
let root: Root;
let opened: string[];
let filed: number;

function show(shown: Problem, file = true) {
  act(() =>
    root.render(
      <ul>
        <ElementCandidate candidate={shown} language="en" t={t} onOpen={(id) => opened.push(id)} onFile={file ? () => (filed += 1) : null} />
      </ul>,
    ),
  );
}

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  opened = [];
  filed = 0;
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('a pre-check candidate in Element Properties (#1103)', () => {
  it('is its words, then its marks under them, as a finding is; not one run-on line', () => {
    show(candidate());
    const item = host.querySelector('li')!;
    const summary = item.querySelector('[data-testid="element-candidate-summary"]');
    // Neither the node, the panel's subject, nor the guideline, which the marks say (#1119).
    expect(summary?.textContent).toBe('Has no evidence below it and is not marked undeveloped or to be supported by contract.');
    expect(item.querySelector('[data-testid="element-candidate-marks"]')?.textContent).toBe('EV.1');
    // Neither the link nor the button is in the sentence.
    expect(summary?.querySelector('button')).toBeNull();
  });

  it('keeps its guideline a link to the Guidelines tab', () => {
    show(candidate());
    const link = host.querySelector<HTMLElement>('[data-testid="element-candidate-marks"] button')!;
    act(() => link.click());
    expect(opened).toEqual(['EV.1']);
  });

  it('sets New finding… apart, a control, described by the candidate it files', () => {
    show(candidate());
    const file = host.querySelector<HTMLButtonElement>('[data-testid="element-candidate-file"]')!;
    expect(file.textContent).toBe('New finding…');
    // Named by its guideline, its words first, so it is told from the section's New finding… (#1305).
    expect(file.getAttribute('aria-label')).toBe('New finding… from EV.1');
    expect(file.closest('[data-testid="element-candidate-marks"]')).toBeNull();
    // Not a ghost: it reads as a control, not as words.
    expect(file.className).not.toContain('ghost');
    const described = (file.getAttribute('aria-describedby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent);
    expect(described).toContain(host.querySelector('[data-testid="element-candidate-summary"]')?.textContent);
    // And by its guideline, which its words do not say (#1119).
    expect(described).toContain('EV.1');
    act(() => file.click());
    expect(filed).toBe(1);
  });

  it('while it cannot be filed now, keeps New finding…, saying why, and files nothing', () => {
    act(() =>
      root.render(
        <ul>
          <ElementCandidate candidate={candidate()} language="en" t={t} onOpen={() => undefined} onFile={() => (filed += 1)} unavailable="Not while a proposal is previewed." />
        </ul>,
      ),
    );
    const file = host.querySelector<HTMLButtonElement>('[data-testid="element-candidate-file"]')!;
    expect(file.getAttribute('aria-disabled')).toBe('true');
    const described = (file.getAttribute('aria-describedby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent);
    expect(described).toContain('Not while a proposal is previewed.');
    act(() => file.click());
    expect(filed).toBe(0);
  });

  it('offers no New finding… where it cannot be filed, and no marks without a guideline', () => {
    show(candidate({ requirement: null }), false);
    expect(host.querySelector('[data-testid="element-candidate-file"]')).toBeNull();
    expect(host.querySelector('[data-testid="element-candidate-marks"]')).toBeNull();
  });
});

const finding = (id: string, guideline: string, more: Partial<ReviewFinding> = {}): ReviewFinding => ({
  id,
  node: { id: 'id-G3', identifier: 'G3', kind: 'goal' },
  guidelines: [guideline],
  pass: null,
  problem: 'Has no evidence below it.',
  repair: null,
  reviewer: null,
  client: null,
  filedAt: 0,
  editedAt: null,
  sccgVersion: '0.11.0',
  filedAgainst: { role: 'claim', identifier: 'G3', statement: [] },
  profile: 'claim_review',
  status: { status: 'open' },
  state: { state: 'current' },
  amended: [],
  stillApplies: null,
  noLongerApplies: null,
  ...more,
});

describe('a pre-check candidate already filed (#1150)', () => {
  it('is answered by an open finding on its node that cites its guideline, however it was filed', () => {
    expect(filedAs(candidate(), [finding('F1', 'EV.1')])).toEqual(['F1']);
    // With other guidelines beside it, and several.
    expect(filedAs(candidate(), [finding('F1', 'EV.1', { guidelines: ['EV.1', 'EV.2'] }), finding('F2', 'EV.1')])).toEqual(['F1', 'F2']);
    // Recorded in the case with its counter goal gone, it is open again (CR7).
    expect(filedAs(candidate(), [finding('F1', 'EV.1', { status: { status: 'resolved', at: 1, by: null, note: null }, recordedGone: true })])).toEqual(['F1']);
  });

  it('is not answered by another guideline, another node, or a finding resolved or withdrawn', () => {
    expect(filedAs(candidate(), [finding('F1', 'EV.2')])).toEqual([]);
    expect(filedAs(candidate(), [finding('F1', 'EV.1', { node: { id: 'id-G4', identifier: 'G4', kind: 'goal' } })])).toEqual([]);
    expect(filedAs(candidate(), [finding('F1', 'EV.1', { status: { status: 'resolved', at: 1, by: null, note: null } })])).toEqual([]);
    expect(filedAs(candidate(), [finding('F1', 'EV.1', { status: { status: 'withdrawn', at: 1 } })])).toEqual([]);
    // A candidate with no guideline is answered by none.
    expect(filedAs(candidate({ requirement: null }), [finding('F1', 'EV.1')])).toEqual([]);
  });

  it('says which finding answers it in place of New finding…', () => {
    act(() =>
      root.render(
        <ul>
          <ElementCandidate candidate={candidate()} language="en" t={t} onOpen={() => undefined} onFile={() => (filed += 1)} filed={['F1']} />
        </ul>,
      ),
    );
    expect(host.querySelector('[data-testid="element-candidate-file"]')).toBeNull();
    expect(host.querySelector('[data-testid="element-candidate-filed"]')?.textContent).toBe('Filed as F1');
    // Its words and its guideline stay.
    expect(host.querySelector('[data-testid="element-candidate-marks"]')?.textContent).toBe('EV.1');
  });

  it('is not answered by a challenge citing its guideline: a doubt is not the pre-check’s finding', () => {
    expect(filedAs(candidate(), [finding('F1', 'EV.1', { doubt: 'undermining' })])).toEqual([]);
  });

  /** A candidate whose New finding… hands the filing's end to `ended`, as Element Properties does. */
  const filing = (answered: boolean, ended: { then: ((filed: boolean) => void) | null }) => (
    <ul>
      <ElementCandidate
        candidate={candidate()}
        language="en"
        t={t}
        onOpen={() => undefined}
        onFile={(done) => {
          filed += 1;
          ended.then = done;
        }}
        filed={answered ? ['F1'] : []}
      />
    </ul>
  );
  /** A dialog that takes the focus, as the filing dialog does, and its closing. */
  const dialogOpen = () => {
    const dialog = document.createElement('div');
    dialog.setAttribute('role', 'dialog');
    const field = document.createElement('input');
    dialog.append(field);
    document.body.append(dialog);
    field.focus();
    return () => dialog.remove();
  };
  const frames = () => act(() => new Promise((done) => setTimeout(done, 100)));

  it('gives the focus to what says it is filed when the finding comes before its dialog closes (#1150)', async () => {
    const ended: { then: ((filed: boolean) => void) | null } = { then: null };
    act(() => root.render(filing(false, ended)));
    const file = host.querySelector<HTMLButtonElement>('[data-testid="element-candidate-file"]')!;
    file.focus();
    act(() => file.click());
    const close = dialogOpen();
    // The review answers it while the dialog still holds the focus.
    act(() => root.render(filing(true, ended)));
    await frames();
    expect(document.activeElement?.tagName).toBe('INPUT');
    // Filed: the dialog closes, and the focus it gives back to the button that is gone is lost.
    act(() => ended.then!(true));
    act(() => close());
    await frames();
    expect(document.activeElement).toBe(host.querySelector('[data-testid="element-candidate-filed"]'));
  });

  it('takes no focus for a filing cancelled, when the candidate is answered later from elsewhere (#1150)', async () => {
    const ended: { then: ((filed: boolean) => void) | null } = { then: null };
    act(() => root.render(filing(false, ended)));
    const file = host.querySelector<HTMLButtonElement>('[data-testid="element-candidate-file"]')!;
    act(() => file.click());
    const close = dialogOpen();
    act(() => ended.then!(false));
    act(() => close());
    // An agent files it later; the focus is wherever the user left it.
    (document.activeElement as HTMLElement | null)?.blur();
    act(() => root.render(filing(true, ended)));
    await frames();
    expect(document.activeElement).not.toBe(host.querySelector('[data-testid="element-candidate-filed"]'));
  });

  it('gives the focus its New finding… had, lost as it goes, to what says it is filed, when the finding comes after its dialog closed', () => {
    const ended: { then: ((filed: boolean) => void) | null } = { then: null };
    act(() => root.render(filing(false, ended)));
    const file = host.querySelector<HTMLButtonElement>('[data-testid="element-candidate-file"]')!;
    file.focus();
    act(() => file.click());
    // Filed: the dialog gives the focus back to the button, then the review answers it.
    act(() => ended.then!(true));
    file.focus();
    act(() => root.render(filing(true, ended)));
    expect(document.activeElement).toBe(host.querySelector('[data-testid="element-candidate-filed"]'));
  });
});
