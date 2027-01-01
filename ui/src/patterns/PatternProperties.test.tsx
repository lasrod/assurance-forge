// @vitest-environment happy-dom
//
// A pattern's parameters in Pattern Properties (T3: TP5, R34, W79): each
// token with its definition, where it is used, and what it lacks with the
// button that repairs it. The browser checks, against the core, are in
// e2e/pattern-parameters.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { PatternFile, PatternParameter } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { PatternProperties, type ParameterActions } from './PatternProperties';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

const PATTERN: PatternFile = {
  name: 'Shell commands',
  identifier: 'AF-P1',
  version: '1.0',
  alias: null,
  intent: null,
  motivation: null,
  participants: null,
  collaboration: null,
  applicability: null,
  consequences: null,
  implementation: null,
  examples: null,
  knownUses: null,
  relatedPatterns: null,
  nameLanguage: 'en',
  topicTexts: [],
  parameters: [],
};

const DECLARED: PatternParameter = { token: '{command}', term: 'term_command', definition: 'A command of the shell.', definitionTexts: { values: [{ lang: 'en', text: 'A command of the shell.' }], shown: 0 }, nodes: ['g2', 'c2'], refusal: null };
const UNDECLARED: PatternParameter = { token: '{item}', term: null, definition: null, definitionTexts: { values: [], shown: null }, nodes: ['g1'], refusal: null };
const UNUSED: PatternParameter = { token: '{unused}', term: 'term_unused', definition: null, definitionTexts: { values: [], shown: null }, nodes: [], refusal: null };

let host: HTMLElement;
let root: Root;
let actions: ParameterActions & { declared: string[]; removed: [string, string][] };

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  const declared: string[] = [];
  const removed: [string, string][] = [];
  actions = {
    declared,
    removed,
    declare: vi.fn(async (token: string) => {
      declared.push(token);
      return { element: 'term_new' };
    }),
    define: vi.fn(async () => 'applied' as const),
    remove: vi.fn(async (term: string, token: string) => {
      removed.push([term, token]);
      return { outcome: 'applied' as const };
    }),
    nodes: (ids) => ids.map((id) => id.toUpperCase()).join(', '),
  };
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

function show(parameters: PatternParameter[], revision = 1) {
  act(() => root.render(<PatternProperties pattern={{ ...PATTERN, parameters }} revision={revision} t={t} onText={async () => 'applied'} parameters={actions} />));
}

/** What describes `element`, as aria-describedby points at it. */
const described = (element: HTMLElement) =>
  (element.getAttribute('aria-describedby') ?? '')
    .split(' ')
    .map((id) => document.getElementById(id)?.textContent ?? '')
    .join(' ');

const testid = (id: string) => host.querySelector<HTMLElement>(`[data-testid="${id}"]`);

describe('a pattern’s parameters (T3)', () => {
  it('a definition undone before its answer is not put back by Escape (#1812)', async () => {
    let answer: (outcome: 'applied') => void = () => {};
    const sent: unknown[] = [];
    actions.define = (term, text, _language, onMade) => {
      sent.push([term, text, typeof onMade]);
      onMade?.(2);
      return new Promise((resolve) => (answer = resolve));
    };
    show([DECLARED]);
    const field = host.querySelector<HTMLTextAreaElement>('[data-testid="pattern-parameter-0"]')!;
    const type = (text: string) =>
      act(async () => {
        field.focus();
        Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')?.set?.call(field, text);
        field.dispatchEvent(new Event('input', { bubbles: true }));
      });
    await type('Another.');
    await act(async () => void field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true })));
    expect(sent).toEqual([['term_command', 'Another.', 'function']]);
    show([DECLARED], 3);
    await act(async () => answer('applied'));
    await type('A third.');
    await act(async () => void field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    expect(field.value).toBe('A command of the shell.');
  });

  it('lists a declared parameter with its definition and where it is used, and offers nothing to repair', () => {
    show([DECLARED]);
    expect(testid('pattern-parameters-count')?.textContent).toBe('1 parameter');
    const field = testid('pattern-parameter-0') as HTMLTextAreaElement;
    expect(field.value).toBe('A command of the shell.');
    expect(host.querySelector(`label[for="${field.id}"]`)?.textContent).toBe('{command}');
    expect(testid('pattern-parameter-row-0')?.textContent).toContain('Used by G2, C2');
    expect(testid('pattern-parameter-state-0')).toBeNull();
    expect(testid('pattern-parameter-action-0')).toBeNull();
  });

  it('says None, with what a parameter is behind the (?), when the pattern has none', () => {
    show([]);
    expect(testid('pattern-parameters-count')?.textContent).toBe('None');
    expect(testid('pattern-parameters-tip')).not.toBeNull();
  });

  it('offers Declare for a token no parameter declares, and then takes the focus to its definition', async () => {
    show([UNDECLARED, DECLARED]);
    expect(testid('pattern-parameters-count')?.textContent).toBe('2 parameters');
    expect(testid('pattern-parameter-state-0')?.textContent).toBe('Not declared');
    const declare = testid('pattern-parameter-action-0') as HTMLButtonElement;
    expect(declare.textContent).toBe('Declare');
    // The token that describes it comes last, so that nothing shown moves for it.
    expect(testid('pattern-parameter-row-0')?.lastElementChild?.hasAttribute('hidden')).toBe(true);
    expect(testid('pattern-parameter-row-1')?.lastElementChild?.textContent).toBe('Used by G2, C2');
    // The token describes it and is not in its name (#1190).
    expect(declare.getAttribute('aria-label')).toBeNull();
    expect(described(declare)).toContain('{item}');
    await act(async () => declare.click());
    expect(actions.declared).toEqual(['{item}']);
    // The core's answer: the token declared, its definition empty.
    show([{ ...UNDECLARED, term: 'term_new' }, DECLARED]);
    expect(document.activeElement).toBe(testid('pattern-parameter-0'));
  });

  it('does not take the focus later when the declaration is not shown at the next revision', async () => {
    show([UNDECLARED, DECLARED], 1);
    const declare = testid('pattern-parameter-action-0') as HTMLButtonElement;
    await act(async () => declare.click());
    // Undone before it was shown: the next revision has it undeclared.
    show([UNDECLARED, DECLARED], 2);
    const count = testid('pattern-parameters-count') as HTMLElement;
    count.focus();
    // Declared again later, by another path: the focus stays where it is.
    show([{ ...UNDECLARED, term: 'term_new' }, DECLARED], 3);
    expect(document.activeElement).toBe(count);
    // Edited away, then declared: the same.
    show([UNDECLARED, DECLARED], 4);
    await act(async () => (testid('pattern-parameter-action-0') as HTMLButtonElement).click());
    show([DECLARED], 5);
    count.focus();
    show([{ ...UNDECLARED, term: 'term_new' }, DECLARED], 6);
    expect(document.activeElement).toBe(count);
  });

  it('offers Remove for a parameter no text uses, as one edit, and the focus goes on to the row before', async () => {
    show([DECLARED, UNUSED]);
    expect(testid('pattern-parameter-state-1')?.textContent).toBe('Not used');
    expect(testid('pattern-parameter-row-1')?.textContent).not.toContain('Used by');
    const remove = testid('pattern-parameter-action-1') as HTMLButtonElement;
    expect(remove.textContent).toBe('Remove');
    expect(described(remove)).toContain('{unused}');
    remove.focus();
    await act(async () => remove.click());
    expect(actions.removed).toEqual([['term_unused', '{unused}']]);
    // The core's answer: it is gone. The focus is not left on the page.
    show([DECLARED]);
    expect(document.activeElement).toBe(testid('pattern-parameter-0'));
  });

  it('gives the focus to the count when the last parameter is removed', async () => {
    show([UNUSED]);
    await act(async () => (testid('pattern-parameter-action-0') as HTMLButtonElement).click());
    show([]);
    expect(document.activeElement).toBe(testid('pattern-parameters-count'));
  });

  it('keeps the focus on Remove when the core refuses it', async () => {
    actions.remove = vi.fn(async () => ({ outcome: 'refused' as const }));
    show([DECLARED, UNUSED]);
    const remove = testid('pattern-parameter-action-1') as HTMLButtonElement;
    remove.focus();
    await act(async () => remove.click());
    show([DECLARED, UNUSED]);
    expect(document.activeElement).toBe(testid('pattern-parameter-action-1'));
  });

  it('says a declared parameter has no definition, and reads what its row says with its field', () => {
    show([{ ...UNUSED, nodes: ['g1'] }]);
    expect(testid('pattern-parameter-undefined-0')?.textContent).toBe('No definition');
    expect(testid('pattern-parameter-action-0')).toBeNull();
    const field = testid('pattern-parameter-0') as HTMLTextAreaElement;
    const described = (field.getAttribute('aria-describedby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '');
    expect(described.join(' | ')).toContain('Definition of {unused}');
    expect(described.join(' | ')).toContain('No definition');
    expect(described.join(' | ')).toContain('Used by G1');
  });

  it('names its buttons by their words in Japanese too, the token describing them', () => {
    const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
    act(() => root.render(<PatternProperties pattern={{ ...PATTERN, parameters: [UNDECLARED] }} revision={1} t={ja} onText={async () => 'applied'} parameters={actions} />));
    const declare = testid('pattern-parameter-action-0')!;
    expect(declare.textContent).toBe('宣言');
    expect(described(declare)).toContain('{item}');
  });

  it('says why a repair cannot be made, and does not make it', async () => {
    show([{ ...UNUSED, refusal: 'AF-TERM-009' }]);
    const remove = testid('pattern-parameter-action-0') as HTMLButtonElement;
    expect(remove.getAttribute('aria-disabled')).toBe('true');
    await act(async () => remove.click());
    expect(actions.removed).toEqual([]);
  });

  it('a definition refused is not in the field of the parameter that takes its row (#1262)', async () => {
    const define = vi.spyOn(actions, 'define').mockImplementation(async () => 'refused');
    const blank = (token: string, term: string): PatternParameter => ({ ...DECLARED, token, term, definition: '', definitionTexts: { values: [], shown: null } });
    const [first, second] = [blank('{System}', 't1'), blank('{Hazard}', 't2')];
    const field = (at: number) => testid(`pattern-parameter-${at}`) as HTMLTextAreaElement;
    show([first]);
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')?.set?.call(field(0), 'Refused');
      field(0).dispatchEvent(new Event('input', { bubbles: true }));
    });
    await act(async () => void field(0).dispatchEvent(new FocusEvent('focusout', { bubbles: true })));
    expect(field(0).getAttribute('aria-invalid')).toBe('true');
    // The panel closed: opened again it is there, until another parameter has the row.
    const closed = () => act(async () => root.render(null));
    await closed();
    show([first, second]);
    expect([field(0).value, field(1).value]).toEqual(['Refused', '']);
    await closed();
    show([second]);
    expect([field(0).value, field(0).getAttribute('aria-invalid')]).toEqual(['', null]);
    expect(define.mock.calls.map((call) => call[0])).toEqual(['t1']);
    define.mockRestore();
  });

  it('sets a definition through the glossary’s command', async () => {
    show([DECLARED]);
    const field = testid('pattern-parameter-0') as HTMLTextAreaElement;
    await act(async () => {
      const set = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')?.set;
      set?.call(field, 'A command the shell offers.');
      field.dispatchEvent(new Event('input', { bubbles: true }));
    });
    await act(async () => {
      field.dispatchEvent(new FocusEvent('focusout', { bubbles: true }));
      field.dispatchEvent(new FocusEvent('blur'));
    });
    expect(actions.define).toHaveBeenCalledWith('term_command', 'A command the shell offers.', 'en', expect.any(Function));
  });
});
