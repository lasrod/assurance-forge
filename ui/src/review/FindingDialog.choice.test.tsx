// @vitest-environment happy-dom
//
// The finding dialog's one choice of guideline (D1 of the SCCG 0.12 plan),
// across the passes, and a finding saved citing several, from before SCCG
// 0.12, which says so and is saved only once one is chosen (D2). The
// browser check against the core is in e2e/findings.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Guidelines } from '../core/Core';
import { FindingDialog, type Filing } from './FindingDialog';
import { translate, type MessageKey } from '../i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

// One profile of two passes.
const catalogue = {
  profiles: [
    {
      id: 'claim',
      displayName: 'Claim review',
      passes: [
        { id: 'wording', displayName: 'Wording', guidelineIds: ['CL.1', 'CL.2'] },
        { id: 'structure', displayName: 'Structure', guidelineIds: ['AR.1'] },
      ],
      guidelineIds: ['CL.1', 'CL.2', 'AR.1'],
    },
  ],
  guidelines: [
    { id: 'CL.1', title: 'Claims are propositions', shortRule: 'A claim is true or false.', repairs: [] },
    { id: 'CL.2', title: 'One claim per goal', shortRule: 'One claim.', repairs: [] },
    { id: 'AR.1', title: 'Each element its job', shortRule: 'Claims assert.', repairs: [] },
  ],
  retired: [],
} as unknown as Guidelines;

function opened(filing: Filing) {
  const filed: string[][] = [];
  act(() =>
    root.render(
      <FindingDialog
        filing={filing}
        catalogue={catalogue}
        t={t}
        onCancel={() => {}}
        onFile={(guidelines) => {
          filed.push(guidelines);
          return Promise.resolve(null);
        }}
      />,
    ),
  );
  return filed;
}

const radios = () => [...document.querySelectorAll<HTMLInputElement>('[data-testid="finding-picker"] input[type="radio"]')];
const radio = (id: string) => radios().find((each) => each.value === id)!;
const checked = () => radios().filter((each) => each.checked).map((each) => each.value);
const fileButton = () => document.querySelector<HTMLElement>('[data-testid="finding-file"]')!;
const earlier = () => document.querySelector('[data-testid="finding-earlier"]');

describe('the guideline a finding cites (D1)', () => {
  it('is one choice across the passes, filed alone', async () => {
    const filed = opened({ node: 'G3', name: 'Goal G3', profile: 'claim', guidelines: [], problem: 'Vague.' });
    expect(radios().map((each) => each.value)).toEqual(['CL.1', 'CL.2', 'AR.1']);
    // One group: every radio of one name.
    expect(new Set(radios().map((each) => each.name)).size).toBe(1);
    expect(document.querySelectorAll('[data-testid="finding-picker"] [role="radiogroup"]')).toHaveLength(1);
    expect(checked()).toEqual([]);
    act(() => radio('CL.1').click());
    // Another pass stays open to choose: choosing there replaces it.
    act(() => radio('AR.1').click());
    expect(checked()).toEqual(['AR.1']);
    expect(earlier()).toBeNull();
    await act(async () => fileButton().click());
    expect(filed).toEqual([['AR.1']]);
  });

  it('starts from the one a finding cites, in an edit', () => {
    opened({ node: 'G3', name: 'Goal G3', profile: 'claim', guidelines: ['CL.2'], problem: 'Vague.', edit: 'F1' });
    expect(checked()).toEqual(['CL.2']);
    expect(earlier()).toBeNull();
  });
});

describe('a finding saved citing several (D2)', () => {
  it('says what it cites, chooses none for the user, and saves only the one chosen', async () => {
    const filed = opened({ node: 'G3', name: 'Goal G3', profile: 'claim', guidelines: ['CL.1', 'CL.2'], problem: 'Vague.', edit: 'F1' });
    expect(earlier()?.textContent).toContain('Cites CL.1, CL.2, from before SCCG 0.12.');
    expect(checked()).toEqual([]);
    // The group is described by it, and each guideline it cites is tagged.
    const picker = document.querySelector('[data-testid="finding-picker"] [role="radiogroup"]')!;
    expect(document.getElementById(picker.getAttribute('aria-describedby') ?? '')?.textContent).toBe('Cites CL.1, CL.2, from before SCCG 0.12.');
    const cited = [...document.querySelectorAll('.af-finding-cited')].map((tag) => tag.closest('.datum-radio')?.querySelector('input')?.value);
    expect(cited).toEqual(['CL.1', 'CL.2']);
    await act(async () => fileButton().click());
    expect(filed).toEqual([]);
    act(() => radio('CL.2').click());
    await act(async () => fileButton().click());
    expect(filed).toEqual([['CL.2']]);
  });
});
