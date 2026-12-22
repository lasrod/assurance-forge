// @vitest-environment happy-dom
//
// Edit ▸ Set language of untagged texts… (#1195): refused because the case
// has moved on since the count, the dialog counts again, so that Tag pressed
// again asks from the case as it is now. The whole flow in a browser is in
// e2e/untagged.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { UntaggedDialog } from './UntaggedDialog';
import type { UntaggedTexts } from '../core/Core';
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

it('counts again after a refusal, and asks from the case as it is now', async () => {
  let revision = 5;
  const texts = () => document.querySelector('[data-testid="untagged-without"]')!.textContent;
  const made: number[] = [];
  const count = async (): Promise<UntaggedTexts> => ({ revision, texts: revision, tagged: revision, left: 0, held: ['en'], refusal: null });
  const done = async (_: string, at: number) => {
    made.push(at);
    return at === revision ? null : 'The case changed.';
  };
  const ask = { languages: { interface: 'en', english: 'en', second: null, others: [] }, untagged: await count() };
  await act(async () =>
    root.render(<UntaggedDialog ask={ask} t={t} locale="en" count={count} onCancel={() => undefined} onDone={done} />),
  );
  await act(async () => document.querySelector<HTMLElement>('[data-testid="untagged-language"] button')!.click());
  await act(async () => document.querySelector<HTMLElement>('[role="option"]')!.click());
  const tag = () => act(async () => document.querySelector<HTMLElement>('[data-testid="untagged-confirm"]')!.click());
  expect(texts()).toContain('5');
  // The case moves on after the count.
  revision = 6;
  await tag();
  expect(document.body.textContent).toContain('The case changed.');
  // The numbers are all of the case as it is now.
  expect(texts()).toContain('6');
  await tag();
  expect(made).toEqual([5, 6]);
});

// #1244: a tag is called wrong on its field, so Enter leaves the focus there, also before the core has said so.
it('keeps the focus on a tag’s field at Enter, while it is counted and once it is wrong', async () => {
  let answer: (counted: UntaggedTexts) => void = () => undefined;
  const counted: UntaggedTexts = { revision: 5, texts: 5, tagged: 0, left: 5, held: [], refusal: null };
  const count = () => new Promise<UntaggedTexts>((resolve) => (answer = resolve));
  const ask = { languages: { interface: 'en', english: 'en', second: null, others: [] }, untagged: counted };
  await act(async () => root.render(<UntaggedDialog ask={ask} t={t} locale="en" count={count} onCancel={() => undefined} onDone={async () => null} />));
  await act(async () => document.querySelector<HTMLElement>('[data-testid="untagged-language"] button')!.click());
  await act(async () => [...document.querySelectorAll<HTMLElement>('[role="option"]')].at(-1)!.click());
  const field = document.querySelector<HTMLInputElement>('[data-testid="untagged-tag"]')!;
  const enter = () => act(async () => field.form!.requestSubmit());
  await act(async () => {
    field.focus();
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(field, 'de_');
    field.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await enter();
  expect(document.activeElement).toBe(field);
  await act(async () => answer({ ...counted, refusal: 'AF-EDIT-128' }));
  expect(document.body.textContent).toContain(translate('en', 'untaggedTagBad'));
  await enter();
  expect(document.activeElement).toBe(field);
});
