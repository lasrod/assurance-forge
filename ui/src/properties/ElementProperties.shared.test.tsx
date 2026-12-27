// @vitest-environment happy-dom
//
// "Shared with" under a shared Artifact's or Resource's fields (#1380, EV8):
// each other citer a link that selects it, five at most, then "and N more",
// which opens every one; never "and 1 more".

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { translate, type MessageKey } from '../i18n/messages';
import { fieldKey, firstMade, SharedWith, type Citer } from './ElementProperties';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
const citers = (count: number): Citer[] => Array.from({ length: count }, (_, index) => ({ id: `id-Sn${index + 2}`, identifier: `Sn${index + 2}` }));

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

describe('Shared with (#1380)', () => {
  it('names each citer as a link that selects it', () => {
    const shown: string[] = [];
    act(() => root.render(<SharedWith citers={citers(2)} onShow={(id) => shown.push(id)} t={en} data-testid="shared" />));
    expect(host.textContent).toBe('Shared with Sn2, Sn3');
    const links = host.querySelectorAll<HTMLButtonElement>('[data-testid="shared-citer"]');
    expect(links).toHaveLength(2);
    act(() => links[1]!.click());
    expect(shown).toEqual(['id-Sn3']);
  });

  it('names five, then how many more, which opens them all', () => {
    act(() => root.render(<SharedWith citers={citers(7)} onShow={() => {}} t={en} data-testid="shared" />));
    expect(host.querySelectorAll('[data-testid="shared-citer"]')).toHaveLength(5);
    expect(host.textContent).toBe('Shared with Sn2, Sn3, Sn4, Sn5, Sn6 and 2 more');
    const more = host.querySelector<HTMLButtonElement>('[data-testid="shared-more"]');
    expect(more?.textContent).toBe('and 2 more');
  });

  it('names six, never "and 1 more"', () => {
    act(() => root.render(<SharedWith citers={citers(6)} onShow={() => {}} t={en} data-testid="shared" />));
    expect(host.querySelectorAll('[data-testid="shared-citer"]')).toHaveLength(6);
    expect(host.querySelector('[data-testid="shared-more"]')).toBeNull();
  });

  it('says it in Japanese, the list before its words', () => {
    act(() => root.render(<SharedWith citers={citers(7)} onShow={() => {}} t={ja} data-testid="shared" />));
    expect(host.textContent).toBe('Sn2、Sn3、Sn4、Sn5、Sn6 ほか 2 件 と共有');
  });
});

describe('the Evidence section’s field keys (#1380)', () => {
  it('keys "new" only the Resource the first set made, not one cited after it', () => {
    const created = new Set(['R_new']);
    // The set made R_new: it keeps the empty field's key.
    const made = firstMade(['RES_shared', 'R_new'], created);
    expect(made).toBe('R_new');
    // RES_shared, cited after with the Solution still selected, keeps its own: no two fields share one.
    const keys = ['RES_shared', 'R_new'].map((held) => fieldKey(held, made));
    expect(keys).toEqual(['RES_shared', 'new']);
    expect(fieldKey(null, null)).toBe('new');
    expect(firstMade([null, 'RES_shared'], created)).toBeNull();
  });
});
