// @vitest-environment happy-dom
//
// A solid ball's label in Element Properties of its line (#1579): the
// element below's own field and command, inert while another selection's
// details are read; only removed in a case (W65), and none for a hollow
// ball. The browser checks, against the core, are in e2e/set-multiplicity.spec.ts.

import { act, type ComponentProps } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ElementDetails } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { ElementProperties, type Details } from './ElementProperties';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const LINE = 'i1 g1 g2';

function line(kind: 'many' | 'optional', below: Partial<ElementDetails> | null): Details {
  return {
    type: 'relationship',
    revision: 4,
    relationship: { id: 'i1', class: 'AssertedInference', kind: 'supportedBy', name: null, target: null, otherTargets: [], sources: [], reasoning: null, declaration: 'asserted', replaced: null, clearRefusal: null, isAbstract: false, cited: false, descriptionTexts: { values: [] }, descriptionRefusal: null, codes: [] },
    edge: { relationship: 'i1', from: 'g1', to: 'g2', toRelationship: false, multiplicity: { kind, centre: { x: 0, y: 0 }, radius: 4, label: null } },
    below: below && { id: 'g2', identifier: 'G2', kind: 'goal', uninstantiated: true, multiplicity: kind, multiplicityLabel: null, multiplicityLabelTexts: null, multiplicityLabelRefusal: null, editRefusal: null, ...below },
  } as unknown as Details;
}

let host: HTMLElement;
let root: Root;
const onText = vi.fn(async () => 'applied' as const);

beforeEach(() => {
  onText.mockClear();
  host = document.body.appendChild(document.createElement('div'));
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

function show(details: Details, selected = LINE) {
  const props = { details, selected, t, onText, language: 'en', languages: { interface: 'en', english: 'en', second: null, others: [] } };
  act(() => root.render(<ElementProperties {...(props as unknown as ComponentProps<typeof ElementProperties>)} />));
}
const field = () => host.querySelector<HTMLInputElement>('[data-testid="element-multiplicity-label"]');

function type(text: string) {
  act(() => {
    const input = field()!;
    input.focus();
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(input, text);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  });
  act(() => field()!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
}

describe('a solid ball’s label on its line (#1579)', () => {
  it('is typed there, and set on the element below', () => {
    show(line('many', {}));
    expect(field()?.value).toBe('');
    type('0..x');
    expect(onText).toHaveBeenCalledWith('g2', 'multiplicityLabel', '0..x', 'goal', undefined, 'en', expect.any(Function));
  });

  it('names the element it marks uninstantiated, for the status to say (PT6)', () => {
    show(line('many', { uninstantiated: false }));
    type('n');
    expect(onText).toHaveBeenCalledWith('g2', 'multiplicityLabel', 'n', 'goal', 'G2', 'en', expect.any(Function));
  });

  it('is not typed while another selection’s details are read (#737)', () => {
    show(line('many', {}), 'i1 g1 g3');
    expect(field()?.readOnly).toBe(true);
    const panel = () => host.querySelector<HTMLElement>('[data-testid="relationship-properties"]')!;
    expect(panel().inert).toBe(true);
    expect(panel().getAttribute('aria-busy')).toBe('true');
    show(line('many', {}));
    expect(panel().inert).toBe(false);
  });

  it('gives the focus to the panel when it goes with the control that has it (WCAG 2.4.3)', () => {
    show(line('many', { multiplicityLabel: 'n', multiplicityLabelRefusal: 'AF-EDIT-069' }));
    act(() => host.querySelector<HTMLButtonElement>('[data-testid="element-multiplicity-label-remove"]')!.focus());
    show(line('many', { multiplicityLabelRefusal: 'AF-EDIT-069' }));
    expect(host.querySelector('[data-testid="element-multiplicity-label-remove"]')).toBeNull();
    expect(document.activeElement?.getAttribute('aria-expanded')).toBe('true');
    expect(host.contains(document.activeElement)).toBe(true);
  });

  it('is only removed in a case, and there is none for a hollow ball', () => {
    show(line('many', { multiplicityLabel: 'n', multiplicityLabelRefusal: 'AF-EDIT-069' }));
    expect(field()).toBeNull();
    act(() => host.querySelector<HTMLButtonElement>('[data-testid="element-multiplicity-label-remove"]')!.click());
    expect(onText).toHaveBeenCalledWith('g2', 'multiplicityLabel', '', 'goal', undefined, 'en');
    show(line('optional', null));
    expect(host.textContent).toContain('Optional (hollow ball)');
    expect(host.textContent).not.toContain('Multiplicity label');
  });
});
