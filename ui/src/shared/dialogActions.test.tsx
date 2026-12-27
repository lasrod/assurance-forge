// @vitest-environment happy-dom
//
// The primary action of each dialog that waits for the core (#1217): at
// work it is busy, not disabled, so it keeps the focus, and a second press
// asks nothing; refused, it can be pressed again. Where the focus goes after
// a refusal that is a field's error is here too, and that an answer to a
// dialog closed before it came is not the next one's. The same in a browser,
// on two dialogs, is in e2e/dialog-actions.spec.ts.

import { ENGLISH_ONLY } from '../languages/languages';
import { act, type ReactElement } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { AwayDialog } from '../modules/AwayDialog';
import { ContractModuleDialog } from '../modules/ContractModuleDialog';
import type { AwayChoices, Guidelines } from '../core/Core';
import { FindingDialog } from '../review/FindingDialog';
import { AddTermDialog } from '../panels/AddTermDialog';
import { translate, type MessageKey } from '../i18n/messages';
import { ModuleDialog } from '../modules/ModuleDialog';
import { ReferenceDialog } from '../panels/ReferenceDialog';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
/** How many times the dialog asked, and the answer it waits for. */
let asked: number;
let answer: (why: string | null) => Promise<void>;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  asked = 0;
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const none = () => undefined;

/** The core, which answers when the test says. */
function held(): Promise<string | null> {
  asked += 1;
  return new Promise((resolve) => {
    answer = (why) => act(async () => resolve(why));
  });
}

const choices = {
  revision: 4,
  kinds: [],
  modules: [
    {
      id: 'b',
      identifier: 'Braking',
      elements: [{ id: 'bg', kind: 'goal', identifier: 'BG1', name: null, statement: 'Braking is safe', nameLanguage: null, statementLanguage: null, refusal: null, contextRefusal: null }],
      interface: false,
      referenceRefusal: null,
      referenceContextRefusal: null,
      holdsModules: false,
      file: null,
    },
  ],
  reference: { refusal: null, contextRefusal: null },
} as AwayChoices;
const parent = { parent: 'G1', parentIdentifier: 'G1', about: 'goal' as const, revision: 4, choices };
const catalogue = {
  profiles: [{ id: 'claim', displayName: 'Claim review', passes: [], guidelineIds: ['CL.1'] }],
  guidelines: [{ id: 'CL.1', title: 'Claims are propositions', shortRule: 'A claim is true or false.', repairs: [] }],
  retired: [],
} as unknown as Guidelines;
const participant = (id: string) => ({ id, identifier: id, refusal: null }) as never;

const term = (open: boolean) => <AddTermDialog open={open} t={t} place={null} ask={null} category={null} checking={false} languages={ENGLISH_ONLY} side="english" onCancel={none} onAdd={held} />;

/** Each dialog ready to be confirmed, and its action. */
const DIALOGS: [string, ReactElement, string][] = [
  ['a module', <ModuleDialog ask={{ mode: 'rename', id: 'm', name: 'Vehicle' }} t={t} onCancel={none} onDone={held} />, 'module-confirm'],
  ['a contract module', <ContractModuleDialog ask={{ name: 'Supply', modules: [participant('a'), participant('b')] }} t={t} onCancel={none} onDone={held} />, 'contract-module-confirm'],
  ['a module reference', <ReferenceDialog ask={parent} t={t} onCancel={none} onDone={held} />, 'reference-confirm'],
  ['an away goal', <AwayDialog ask={{ ...parent, kind: 'goal', choice: { kind: 'goal', refusal: null, contextRefusal: null, described: [] } }} t={t} onCancel={none} onDone={held} />, 'away-confirm'],
  [
    'a finding',
    <FindingDialog
      filing={{ node: 'G3', name: 'Goal G3', profile: 'claim', guidelines: ['CL.1'], problem: 'Vague.' }}
      catalogue={catalogue}
      t={t}
      onCancel={none}
      onFile={() => held().then((text) => (text === null ? null : { code: 'AF-REVIEW-005', text }))}
    />,
    'finding-file',
  ],
  ['a term', term(true), 'add-term-confirm'],
];

const testid = <E extends HTMLElement = HTMLElement>(id: string) => document.querySelector<E>(`[data-testid="${id}"]`)!;

/** Types `text` in the field `id`, as React hears it. */
function type(id: string, text: string) {
  const field = testid<HTMLInputElement>(id);
  act(() => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(field, text);
    field.dispatchEvent(new Event('input', { bubbles: true }));
  });
}

async function press(id: string) {
  testid(id).focus();
  await act(async () => testid(id).click());
}

describe('the action of a dialog at work (#1217)', () => {
  it.each(DIALOGS)('for %s is busy, not disabled, asks once, and can be pressed again once refused', async (_, dialog, action) => {
    await act(async () => root.render(dialog));
    if (action === 'contract-module-confirm') for (const id of ['a', 'b']) await act(async () => testid(`contract-module-participant-${id}`).click());
    if (action === 'add-term-confirm') type('add-term-text', 'ODD');
    expect(testid(action).getAttribute('aria-disabled')).toBeNull();
    for (const [times, why] of [[1, 'Refused.'], [2, 'Refused again.']] as const) {
      await press(action);
      expect(testid(action).getAttribute('aria-busy')).toBe('true');
      expect(testid(action).hasAttribute('disabled')).toBe(false);
      await press(action);
      expect(asked).toBe(times);
      await answer(why);
      expect(testid(action).getAttribute('aria-busy')).toBeNull();
      expect(document.body.textContent).toContain(why);
    }
  });
});

describe('the focus after a refusal that is the field’s error', () => {
  it.each([
    ['module', DIALOGS[0]![1], 'module-confirm', 'module-name'],
    ['term', term(true), 'add-term-confirm', 'add-term-text'],
  ])('goes from the action to the field for a %s, and is not taken from elsewhere', async (_, dialog, action, field) => {
    await act(async () => root.render(dialog));
    type(field, 'ODD');
    await press(action);
    await answer('Refused.');
    expect(document.activeElement).toBe(testid(field));
    // Pressed with the mouse in Safari: the focus is on the dialog, not the button.
    await press(action);
    document.querySelector<HTMLElement>('[role="dialog"]')!.focus();
    expect(document.activeElement).toBe(document.querySelector('[role="dialog"]'));
    await answer('Refused.');
    expect(document.activeElement).toBe(testid(field));
    // The person has gone to Cancel while it is at work.
    await press(action);
    const cancel = [...document.querySelectorAll('button')].find((button) => button.textContent === 'Cancel')!;
    cancel.focus();
    await answer('Refused.');
    expect(document.activeElement).toBe(cancel);
  });
});

it('an answer to an Add term closed before it came is not the next one’s', async () => {
  await act(async () => root.render(term(true)));
  type('add-term-text', 'ODD');
  await press('add-term-confirm');
  await act(async () => root.render(term(false)));
  await act(async () => root.render(term(true)));
  expect(testid('add-term-confirm').getAttribute('aria-busy')).toBeNull();
  await answer('Refused.');
  expect(document.body.textContent).not.toContain('Refused.');
});

it('the same refusal of a finding twice is a new alert each time', async () => {
  const [, finding, action] = DIALOGS[4]!;
  await act(async () => root.render(finding));
  await press(action);
  await answer('Refused.');
  const first = testid('finding-refusal');
  await press(action);
  await answer('Refused.');
  expect(testid('finding-refusal')).not.toBe(first);
});
