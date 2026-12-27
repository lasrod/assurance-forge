// @vitest-environment happy-dom
//
// The ID and the name in Element Properties, when the application does not
// answer the text sent (#1812): the field keeps it and says so, as it does a
// refusal with its reason (#1300), and never puts the old text back unsaid.

import { act, type ComponentProps } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { translate, type MessageKey } from '../i18n/messages';
import { ElementProperties, type Details } from './ElementProperties';
import { fileShown } from './keptDraft';
import type { TextOutcome } from './textDraft';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const details = {
  type: 'element',
  revision: 4,
  element: {
    id: 'g1',
    kind: 'goal',
    reference: null,
    identifier: 'G1',
    name: 'Braking',
    nameLanguage: 'en',
    statementTexts: { values: [{ lang: 'en', text: 'The vehicle is safe.' }], shown: 0 },
    furtherDescriptions: [],
    furtherDescriptionKeys: [],
    evidence: [],
    publicIn: [],
    confidenceFor: [],
    termContexts: [],
    sources: [],
    codes: [],
  },
} as unknown as Details;

let host: HTMLElement;
let root: Root;
let answer: TextOutcome;
/** What `onRefused` is told: null where the core did not answer, undefined where it is told nothing. */
let code: string | null | undefined;
const onText = vi.fn(async (...sent: unknown[]): Promise<TextOutcome> => {
  if (answer === 'refused' && code !== undefined) (sent.at(-1) as (code: string | null) => boolean)(code);
  return answer;
});

beforeEach(() => {
  fileShown();
  onText.mockClear();
  host = document.body.appendChild(document.createElement('div'));
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe.each(['en', 'ja'] as const)('a text the application did not answer for (#1812), in %s', (language) => {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  const field = (id: string) => host.querySelector<HTMLInputElement>(`input[data-testid="${id}"]`)!;
  const send = async (id: string) => {
    const props = { evidence: { row: null }, terms: { terms: null }, guidelines: { findings: [], candidates: [], proposals: [], passes: [], requests: [] }, details, selected: 'g1', t, onText, language, languages: { interface: language, english: 'en', second: null, others: [] } };
    act(() => root.render(<ElementProperties {...(props as unknown as ComponentProps<typeof ElementProperties>)} />));
    await act(async () => {
      field(id).focus();
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(field(id), 'G2');
      field(id).dispatchEvent(new Event('input', { bubbles: true }));
    });
    await act(async () => field(id).dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
  };
  it.each(['element-identifier', 'element-name'])('is kept in %s, which says so', async (id) => {
    answer = 'refused';
    code = null;
    await send(id);
    expect(onText).toHaveBeenCalledTimes(1);
    expect(field(id).value).toBe('G2');
    expect(field(id).getAttribute('aria-invalid')).toBe('true');
    const said = field(id).getAttribute('aria-describedby')!.split(' ').map((each) => document.getElementById(each)?.textContent);
    expect(said.join(' ')).toContain(t('textNotAnswered'));
    // Enter asks again.
    answer = 'applied';
    await act(async () => field(id).dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
    expect(onText).toHaveBeenCalledTimes(2);
    expect(field(id).hasAttribute('aria-invalid')).toBe(false);
  });

  it('one the status line alone was told of is said there, not as one not answered', async () => {
    answer = 'refused';
    code = undefined;
    await send('element-name');
    expect(field('element-name').value).toBe('Braking');
    expect(host.textContent).not.toContain(t('textNotAnswered'));
  });
});
