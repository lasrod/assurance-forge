// @vitest-environment happy-dom
//
// What the Glossary tab does with an answer that comes after the person has
// gone on to another term (#1769): the panel stays where they are.

import { act, useState } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Glossary, GlossaryPackage } from '../core/Core';
import type { GlossaryAnswer } from '../document/documentState';
import { translate, type MessageKey } from '../i18n/messages';
import { GlossaryPanel, type GlossaryActions } from './GlossaryPanel';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const term = (id: string) => ({ id, kind: 'term', value: id, name: null, nameLanguage: null, definitionTexts: null, source: null, categories: [], uses: 0 });
const glossary = {
  revision: 1,
  packages: [{ id: 'p', name: 'Terms', nameLanguage: 'en', addable: true, terms: ['ALARP', 'HARA', 'ODD'].map(term), categories: [] } as unknown as GlossaryPackage],
} as unknown as Glossary;

describe('an answer that comes after another term was chosen (#1769)', () => {
  let host: HTMLDivElement;
  let root: Root;
  let answer: (value: GlossaryAnswer) => void;
  let choose: (id: string) => void;
  let selected: string | null;
  beforeEach(() => {
    host = document.createElement('div');
    document.body.append(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });
  const wait = () => new Promise<GlossaryAnswer>((resolve) => (answer = resolve));
  const actions = { removeTerm: wait, addCategory: wait, uses: async () => null } as unknown as GlossaryActions;
  function Panel() {
    const [now, setNow] = useState<string | null>('HARA');
    selected = now;
    choose = setNow;
    return <GlossaryPanel glossary={glossary} t={en} selected={now} onSelect={setNow} actions={actions} onAddTerm={() => {}} onAddGlossary={() => {}} />;
  }
  const press = (id: string) => act(async () => host.querySelector<HTMLElement>(`[data-testid="${id}"]`)!.click());
  const applied = (element: string | null) => act(async () => answer({ outcome: 'applied', element, code: null } as unknown as GlossaryAnswer));

  it('a term removed: the next takes its place, unless another was chosen', async () => {
    act(() => root.render(<Panel />));
    await press('glossary-remove');
    await applied(null);
    expect(selected).toBe('ODD');
    act(() => choose('HARA'));
    await press('glossary-remove');
    act(() => choose('ALARP'));
    await applied(null);
    expect(selected).toBe('ALARP');
  });

  it('two categories asked for at once: the last is shown (#1769)', async () => {
    act(() => root.render(<Panel />));
    await press('glossary-add-category');
    const first = answer;
    await press('glossary-add-category');
    const second = answer;
    answer = first;
    await applied('c1');
    answer = second;
    await applied('c2');
    expect(selected).toBe('c2');
  });

  it('a category added stays unshown while something is typed in the term chosen (#1769)', async () => {
    act(() => root.render(<Panel />));
    await press('glossary-add-category');
    act(() => host.querySelector<HTMLElement>('.af-text-property input, .af-text-property textarea')!.focus());
    await applied('c1');
    expect(selected).toBe('HARA');
  });

  it('a category added: it is shown, unless another was chosen', async () => {
    act(() => root.render(<Panel />));
    await press('glossary-add-category');
    act(() => choose('ALARP'));
    await applied('c1');
    expect(selected).toBe('ALARP');
    await press('glossary-add-category');
    await applied('c1');
    expect(selected).toBe('c1');
  });
});
