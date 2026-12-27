// @vitest-environment happy-dom
//
// A chosen alternative answered Leave out does not count (#1770): the count
// under the alternatives says how many of those ticked it leaves out.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import type { PatternForm } from '../core/Core';
import { translate, type Language, type MessageKey } from '../i18n/messages';
import { UsePatternDialog } from './UsePatternDialog';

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

const alternative = (element: string) => ({ element, identifier: element, statement: `${element} holds.`, statementLanguage: null });
const form: PatternForm = {
  name: 'Pattern',
  identifier: 'P',
  version: '1.0',
  intent: null,
  applicability: null,
  consequences: null,
  nameLanguage: null,
  intentLanguage: null,
  applicabilityLanguage: null,
  consequencesLanguage: null,
  top: 'G1',
  topStatement: 'Holds.',
  topStatementLanguage: null,
  parameters: [],
  balls: [{ element: 'G3', identifier: 'G3', kind: 'optional', statement: null, statementLanguage: null, label: null, labelLanguage: null, parameters: [], within: 'Ch1', alternative: 'G3', choice: null }],
  choices: [{ element: 'Ch1', goal: 'G1', label: null, labelLanguage: null, bound: null, alternatives: [alternative('G2'), alternative('G3')], within: null, alternative: null }],
};

function count(language: Language) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  act(() =>
    root.render(
      <UsePatternDialog
        ask={{ file: 'p.sacm.xmi', text: '', result: { kind: 'form', form }, revision: 1, goal: null, instantiate: false }}
        t={t}
        refusal={() => ''}
        preview={() => new Promise(() => undefined)}
        onApply={async () => null}
        onChooseAnother={() => undefined}
        onCancel={() => undefined}
      />,
    ),
  );
  const said = () => document.querySelector('[data-testid="use-pattern-chosen-G1"]')?.textContent;
  const press = (control: Element | null | undefined) => {
    if (!(control instanceof HTMLElement)) throw new Error('no such control');
    act(() => control.click());
  };
  for (const each of ['G2', 'G3']) {
    const box = document.querySelector(`[data-testid="use-pattern-alternative-${each}"]`);
    press(box instanceof HTMLInputElement ? box : box?.querySelector('input'));
  }
  const before = said();
  press(document.querySelector('[data-testid^="use-pattern-ball-"] input[value="leave"]') ?? [...document.querySelectorAll('[data-testid^="use-pattern-ball-"] button, [data-testid^="use-pattern-ball-"] label')].find((each) => each.textContent === t('usePatternLeaveOut')));
  return [before, said()];
}

it('says how many of those chosen are left out', () => {
  expect(count('en')).toEqual(['2 chosen', '1 chosen · 1 left out']);
});

it('says so in Japanese', () => {
  expect(count('ja')).toEqual(['2 個を選択', '1 個を選択 · 1 個は含めない']);
});
