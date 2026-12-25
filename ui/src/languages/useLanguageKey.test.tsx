// @vitest-environment happy-dom
//
// F8 swaps the case's two languages (#1690): when it does and when it does
// not, what is typed applied first, and where the focus goes. In the running
// application it is e2e/language-key.spec.ts's.

import { act, useMemo, useState } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { EditLanguages } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { FIELDS_OF } from '../properties/keptDraft';
import type { LanguageSide, LanguageView } from './languageView';
import { useLanguageKey } from './useLanguageKey';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const BOTH: EditLanguages = { interface: 'en', reads: 'en', english: 'en', second: 'ja', others: [] };

let host: HTMLDivElement;
let root: Root;
/** The texts the fields applied as they were left. */
let applied: string[];

function Panel({ languages, over }: { languages: EditLanguages | null; over?: string }) {
  const [on, choose] = useState<LanguageSide>('english');
  const view = useMemo<LanguageView>(() => ({ on, choose, replacing: null, replace: () => undefined }), [on]);
  const said = useLanguageKey({ view, languages, t });
  const id = on === 'english' ? 'statement' : 'statement-second';
  return (
    <div {...{ [FIELDS_OF]: 'G1' }}>
      <textarea key={id} data-testid={id} defaultValue={on === 'english' ? 'Safe' : '安全'} onBlur={(event) => applied.push(event.target.value)} />
      <input data-testid="identifier" defaultValue="G1" onBlur={(event) => applied.push(event.target.value)} />
      <button data-testid="button">Next</button>
      <output>{on}</output>
      <p aria-live="polite">{said && <span key={said.at}>{said.text}</span>}</p>
      {over === 'dialog' && <div role="dialog" />}
      {over === 'menu' && <div role="menu" />}
    </div>
  );
}

const draw = (languages: EditLanguages | null, over?: string) => act(async () => root.render(<Panel languages={languages} over={over} />));
const by = <E extends HTMLElement>(id: string) => host.querySelector<E>(`[data-testid="${id}"]`)!;
const press = async (init: KeyboardEventInit & { keyCode?: number } = {}) => {
  const event = new KeyboardEvent('keydown', { key: 'F8', bubbles: true, cancelable: true, ...init });
  if (init.keyCode !== undefined) Object.defineProperty(event, 'keyCode', { value: init.keyCode });
  await act(async () => void (document.activeElement ?? document.body).dispatchEvent(event));
  return event.defaultPrevented;
};
const shown = () => host.querySelector('output')!.textContent;
const said = () => host.querySelector('[aria-live]')!.textContent;

beforeEach(() => {
  applied = [];
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('F8', () => {
  it('swaps the two languages and back, and says which is shown', async () => {
    await draw(BOTH);
    expect(await press()).toBe(true);
    expect([shown(), said()]).toEqual(['second', 'Texts in Japanese']);
    await press();
    expect([shown(), said()]).toEqual(['english', 'Texts in English']);
  });

  it('applies what is typed, and goes on in the same text in the other language', async () => {
    await draw(BOTH);
    const field = by<HTMLTextAreaElement>('statement');
    field.focus();
    field.value = 'Safe to';
    await press();
    expect(applied).toEqual(['Safe to']);
    const other = by<HTMLTextAreaElement>('statement-second');
    expect(document.activeElement).toBe(other);
    expect(other.selectionStart).toBe(2);
  });

  it('keeps the focus on a field with no language of its own, with what is typed applied', async () => {
    await draw(BOTH);
    const field = by<HTMLInputElement>('identifier');
    field.focus();
    field.value = 'G12';
    field.setSelectionRange(1, 1);
    await press();
    expect(shown()).toBe('second');
    expect(applied).toEqual(['G12']);
    expect(document.activeElement).toBe(field);
    expect(field.selectionStart).toBe(1);
  });

  it('leaves a button focused', async () => {
    await draw(BOTH);
    by('button').focus();
    await press();
    expect(shown()).toBe('second');
    expect(document.activeElement).toBe(by('button'));
  });

  it('does nothing with one language, or before the core has said', async () => {
    await draw({ ...BOTH, second: null });
    expect(await press()).toBe(false);
    await draw(null);
    expect(await press()).toBe(false);
    expect([shown(), said()]).toEqual(['english', '']);
  });

  it.each(['dialog', 'menu'])('does nothing under an open %s', async (over) => {
    await draw(BOTH, over);
    expect(await press()).toBe(false);
    expect(shown()).toBe('english');
  });

  it('does nothing while an input method composes, or for a held key’s repeats', async () => {
    await draw(BOTH);
    expect(await press({ isComposing: true })).toBe(false);
    expect(await press({ keyCode: 229 })).toBe(false);
    // Kept from the browser, as the first press was.
    expect(await press({ repeat: true })).toBe(true);
    expect(await press({ ctrlKey: true })).toBe(false);
    expect(shown()).toBe('english');
  });
});
