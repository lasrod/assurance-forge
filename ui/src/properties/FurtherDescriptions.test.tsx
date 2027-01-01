// @vitest-environment happy-dom
//
// A node's further descriptions in Element Properties (#1364): under the
// statement, "Description 2" and on, each in its languages and never marked
// "Shown"; edited per language, removed, never added (#2017), and read only
// where they are not edited. The browser checks,
// against the core, are in e2e/further-descriptions.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { EditLanguages, ElementDetails, LangText } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { FurtherDescriptions, type FurtherDescriptionEdits } from './FurtherDescriptions';
import { fileShown } from './keptDraft';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const tIn = (language: 'en' | 'ja') => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const EN_JA: EditLanguages = { interface: 'en', english: 'en', second: 'ja', others: [] };
const JA_JA: EditLanguages = { interface: 'ja', english: 'en', second: 'ja', others: [] };

const SECOND: LangText = {
  values: [
    { lang: 'en', text: 'Top-level safety claim' },
    { lang: 'ja', text: '最上位の安全主張' },
  ],
  shown: 0,
};

function details(further: LangText[], more: Partial<ElementDetails> = {}): ElementDetails {
  return {
    id: 'G1',
    kind: 'goal',
    statementTexts: { values: [{ lang: 'en', text: 'The vehicle is safe.' }], shown: 0 },
    furtherDescriptions: further,
    furtherDescriptionKeys: further.map((_, at) => `D${at + 2}`),
    descriptionsRefusal: null,
    ...more,
  } as unknown as ElementDetails;
}

const english = (text: string): LangText => ({ values: [{ lang: 'en', text }], shown: null });

let host: HTMLElement;
let root: Root;
let edits: { [K in keyof FurtherDescriptionEdits]: ReturnType<typeof vi.fn> };

function show(shown: ElementDetails, more: { languages?: EditLanguages; language?: 'en' | 'ja'; edited?: boolean; revision?: number } = {}) {
  act(() =>
    root.render(
      <div className="af-text-properties">
        <FurtherDescriptions
          details={shown}
          revision={more.revision ?? 1}
          languages={more.languages ?? EN_JA}
          t={tIn(more.language ?? 'en')}
          behind={false}
          edits={more.edited === false ? undefined : (edits as unknown as FurtherDescriptionEdits)}
        />
      </div>,
    ),
  );
}

const testid = (id: string) => host.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const field = (id: string) => testid(id) as HTMLTextAreaElement | HTMLInputElement | null;

async function type(target: HTMLElement, text: string) {
  await act(async () => {
    const proto = target instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value')?.set?.call(target, text);
    target.dispatchEvent(new Event('input', { bubbles: true }));
  });
}

async function leave(target: HTMLElement, to: Element | null = null) {
  await act(async () => {
    target.dispatchEvent(new FocusEvent('focusout', { bubbles: true, relatedTarget: to }));
    target.dispatchEvent(new FocusEvent('blur', { relatedTarget: to }));
  });
}

async function press(button: HTMLElement) {
  await act(async () => {
    button.click();
  });
}

beforeEach(() => {
  fileShown();
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  edits = {
    set: vi.fn(async () => 'applied' as const),
    remove: vi.fn(async () => 'applied' as const),
  };
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('further descriptions in Element Properties (#1364)', () => {
  it('shows each after the statement as Description 2 and on, in both languages, none marked Shown', () => {
    show(details([SECOND, { values: [{ lang: 'en', text: 'A note' }], shown: 0 }]));
    expect(field('element-description-2')?.value).toBe('Top-level safety claim');
    expect(field('element-description-2-second')?.value).toBe('最上位の安全主張');
    expect(field('element-description-3')?.value).toBe('A note');
    expect(host.textContent).toContain('Description 2');
    expect(host.textContent).toContain('Description 3');
    expect(host.querySelector('[data-testid$="-shown"]')).toBeNull();
    // Each has the (?) that says it is not drawn on the diagram (#2017).
    expect([...host.querySelectorAll('[data-testid="element-description-tip"]')].map((tip) => tip.getAttribute('aria-label') ?? tip.querySelector('[aria-label]')?.getAttribute('aria-label'))).toEqual(['About Description 2', 'About Description 3']);
    // Each removes from its own menu.
    // DATUM's field menu, at the end of each first field's label row (decisions/0066).
    const triggers = [...host.querySelectorAll<HTMLElement>('.datum-field-label-row > .datum-field-label-action')];
    expect(triggers.map((trigger) => trigger.getAttribute('aria-label'))).toEqual(['Actions for Description 2, all its languages', 'Actions for Description 3, all its languages']);
  });

  it('labels them in Japanese', () => {
    show(details([SECOND]), { languages: JA_JA, language: 'ja' });
    expect(host.textContent).toContain('説明 2');
  });

  it('writes an edit of one language into its description, by its place', async () => {
    show(details([SECOND]));
    const second = field('element-description-2-second');
    expect(second).not.toBeNull();
    await type(second!, '最上位の主張');
    await leave(second!);
    expect(edits.set).toHaveBeenCalledWith('G1', 'goal', 'D2', 2, '最上位の主張', 'ja', expect.any(Function));
  });

  it('keeps what is typed in a description with it when an undo brings back one before it, focus still in its field', async () => {
    const text = (en: string): LangText => ({ values: [{ lang: 'en', text: en }], shown: null });
    const [a, b, c] = [text('Alpha'), text('Bravo'), text('Charlie')];
    // Description 2 is A, 3 is B; B's field is typed in and not left.
    show(details([a, b], { furtherDescriptionKeys: ['A', 'B'] }));
    const bravo = field('element-description-3')!;
    bravo.focus();
    await type(bravo, 'Bravo, typed');
    // An undo from the desktop's own menu, which leaves the focus where it
    // is, brings back C before A: B is Description 4 now.
    show(details([c, a, b], { furtherDescriptionKeys: ['C', 'A', 'B'] }), { revision: 2 });
    expect(field('element-description-2')?.value).toBe('Charlie');
    expect(field('element-description-3')?.value).toBe('Alpha');
    expect(field('element-description-4')?.value).toBe('Bravo, typed');
    expect(document.activeElement).toBe(field('element-description-4'));
    // Applied, the text is B's, at its place now, read among three.
    await leave(field('element-description-4')!);
    expect(edits.set).toHaveBeenCalledTimes(1);
    expect(edits.set).toHaveBeenCalledWith('G1', 'goal', 'B', 4, 'Bravo, typed', 'en', expect.any(Function));
  });

  it('a removal leaves the focus where the person types by then (#1769)', async () => {
    const elsewhere = document.createElement('input');
    document.body.append(elsewhere);
    show(details([english('First'), english('Second')]));
    await press(host.querySelector<HTMLElement>('.datum-field-label-action')!);
    await press(document.querySelector<HTMLElement>('[role="menuitem"]')!);
    expect(edits.remove).toHaveBeenCalledOnce();
    elsewhere.focus();
    show(details([english('Second')]), { revision: 2 });
    expect(document.activeElement).toBe(elsewhere);
    elsewhere.remove();
  });

  it('offers no way to add one (#2017), with none shown nothing at all', () => {
    show(details([SECOND]));
    expect(testid('element-description-add')).toBeNull();
    expect([...host.querySelectorAll('button')].filter((button) => /add/i.test(button.textContent ?? ''))).toEqual([]);
    show(details([]));
    expect(testid('element-descriptions')).toBeNull();
    expect(host.textContent).toBe('');
  });

  it('a removal gives the focus to the one that took its place, and after the last to the one before it (#2017)', async () => {
    const removeAt = async (at: number) => {
      await press(host.querySelectorAll<HTMLElement>('.datum-field-label-action')[at]!);
      await press(document.querySelector<HTMLElement>('[role="menuitem"]')!);
    };
    const [a, b, c] = ['First', 'Second', 'Third'].map(english);
    show(details([a, b, c], { furtherDescriptionKeys: ['A', 'B', 'C'] }));
    await removeAt(1);
    show(details([a, c], { furtherDescriptionKeys: ['A', 'C'] }), { revision: 2 });
    expect(document.activeElement).toBe(field('element-description-3'));
    await act(async () => (document.activeElement as HTMLElement).blur());
    await removeAt(1);
    show(details([a], { furtherDescriptionKeys: ['A'] }), { revision: 3 });
    expect(document.activeElement).toBe(field('element-description-2'));
  });

  it('shows them read only, with no field or menu, where they are not edited', () => {
    show(details([SECOND]), { edited: false });
    expect(host.querySelector('input, textarea')).toBeNull();
    expect(host.querySelector('.datum-field-label-action')).toBeNull();
    expect(host.textContent).toContain('Top-level safety claim');
    expect(host.textContent).toContain('最上位の安全主張');
    // Refused by the core (a choice, an away element): the same.
    show(details([SECOND], { descriptionsRefusal: 'AF-EDIT-067' }));
    expect(host.querySelector('input, textarea')).toBeNull();
    // And with none, nothing at all.
    show(details([]), { edited: false });
    expect(testid('element-descriptions')).toBeNull();
  });
});
