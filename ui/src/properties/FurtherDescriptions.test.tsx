// @vitest-environment happy-dom
//
// A node's further descriptions in Element Properties (#1364): under the
// statement, "Description 2" and on, each in its languages and never marked
// "Shown"; added from an empty set that goes when left empty, edited per
// language, and read only where they are not edited. The browser checks,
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
    // The add answers with the key of the description it made: the next.
    add: vi.fn(async (_id: string, _about: string, _text: string, _language: string, place: number, made: (key: string) => void) => {
      made(`D${place}`);
      return 'applied' as const;
    }),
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
    // The first has the (?) that says where they are shown; the others none.
    expect(host.querySelectorAll('[data-testid="element-description-tip"]')).toHaveLength(1);
    // Each removes from its own menu.
    // DATUM's field menu, at the end of each first field's label row (decisions/0066).
    const triggers = [...host.querySelectorAll<HTMLElement>('.datum-field-label-row > .datum-field-label-action')];
    expect(triggers.map((trigger) => trigger.getAttribute('aria-label'))).toEqual(['Actions for Description 2, all its languages', 'Actions for Description 3, all its languages']);
    // Add a description is DATUM's text action, a button.
    expect(testid('element-description-add')?.matches('button.datum-field-action')).toBe(true);
  });

  it('labels them in Japanese', () => {
    show(details([SECOND]), { languages: JA_JA, language: 'ja' });
    expect(host.textContent).toContain('説明 2');
    expect(testid('element-description-add')?.textContent).toBe('説明を追加');
  });

  it('writes an edit of one language into its description, by its place', async () => {
    show(details([SECOND]));
    const second = field('element-description-2-second');
    expect(second).not.toBeNull();
    await type(second!, '最上位の主張');
    await leave(second!);
    expect(edits.set).toHaveBeenCalledWith('G1', 'goal', 'D2', 2, '最上位の主張', 'ja', undefined, expect.any(Function));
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
    expect(edits.set).toHaveBeenCalledWith('G1', 'goal', 'B', 4, 'Bravo, typed', 'en', undefined, expect.any(Function));
  });

  it('adds one from an empty set, focused on the interface language, as the next description', async () => {
    show(details([SECOND]), { languages: JA_JA, language: 'ja' });
    await press(testid('element-description-add')!);
    expect(testid('element-description-add')).toBeNull();
    const japanese = field('element-description-3-second');
    expect(japanese).not.toBeNull();
    expect(document.activeElement).toBe(japanese);
    await type(japanese!, '範囲：公道');
    await leave(japanese!);
    expect(edits.add).toHaveBeenCalledWith('G1', 'goal', '範囲：公道', 'ja', 3, expect.any(Function), expect.any(Function));
    // Once the details hold it, it is the description's own, with its menu.
    show(details([SECOND, { values: [{ lang: 'ja', text: '範囲：公道' }], shown: 0 }]), { languages: JA_JA, language: 'ja', revision: 2 });
    expect(testid('element-description-new')).toBeNull();
    expect(field('element-description-3-second')?.value).toBe('範囲：公道');
    expect(testid('element-description-add')).not.toBeNull();
  });

  it('becomes the description its add made, by the key the add answers, when another came back meanwhile', async () => {
    show(details([SECOND]));
    await press(testid('element-description-add')!);
    const set = field('element-description-3')!;
    await type(set, 'Scope');
    // Applied with Ctrl+Enter, the focus staying in the field.
    await act(async () => {
      set.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true }));
    });
    expect(edits.add).toHaveBeenCalledTimes(1);
    // An undo brought one back before it as the add was made: two more.
    const back: LangText = { values: [{ lang: 'en', text: 'Back' }], shown: null };
    const scope: LangText = { values: [{ lang: 'en', text: 'Scope' }], shown: null };
    show(details([back, SECOND, scope], { furtherDescriptionKeys: ['B', 'D2', 'D3'] }), { revision: 3 });
    expect(testid('element-description-new')).toBeNull();
    expect(field('element-description-4')?.value).toBe('Scope');
    expect(document.activeElement).toBe(field('element-description-4'));
    expect(field('element-description-2')?.value).toBe('Back');
  });

  /** Adds a set and types `text` in it, applied as the focus goes to `to`. */
  async function added(place: number, text: string, to: Element | null = null) {
    await press(testid('element-description-add')!);
    const set = field(`element-description-${place}`)!;
    set.focus();
    await type(set, text);
    if (to instanceof HTMLElement) to.focus();
    else await leave(set);
  }
  const english = (text: string): LangText => ({ values: [{ lang: 'en', text }], shown: null });

  it('one added keeps its field, focus and draft when another is added after it (#1769)', async () => {
    show(details([]));
    await added(2, 'First');
    show(details([english('First')]), { revision: 2 });
    const first = field('element-description-2')!;
    await added(3, 'Second', first);
    expect(edits.add).toHaveBeenCalledTimes(2);
    await type(first, 'First, half');
    show(details([english('First'), english('Second')]), { revision: 3 });
    expect(field('element-description-3')?.value).toBe('Second');
    expect(field('element-description-2')).toBe(first);
    expect(document.activeElement).toBe(first);
    expect(first.value).toBe('First, half');
    // Half typed, it is not applied.
    expect(edits.set).not.toHaveBeenCalled();
  });

  /** Holds each add until the test answers it. */
  function held() {
    let made: (key: string) => void = () => {};
    let answer: (outcome: 'applied' | 'refused') => void = () => {};
    edits.add = vi.fn((_id: string, _about: string, _text: string, _language: string, _place: number, tell: (key: string) => void) => {
      made = tell;
      return new Promise<'applied' | 'refused'>((resolve) => (answer = resolve));
    });
    return { made: (key: string) => act(async () => made(key)), answer: (outcome: 'applied' | 'refused') => act(async () => answer(outcome)) };
  }

  it('one removed before the add is answered is removed once it is made (#1769)', async () => {
    const add = held();
    show(details([]));
    await added(2, 'Scope');
    await press(host.querySelector<HTMLElement>('.datum-field-label-action')!);
    await press(document.querySelector<HTMLElement>('[role="menuitem"]')!);
    expect(testid('element-description-new')).toBeNull();
    expect(edits.remove).toHaveBeenCalledOnce();
    const [id, about, key, place] = edits.remove.mock.calls[0];
    expect([id, about, place]).toEqual(['G1', 'goal', 2]);
    await add.made('D2');
    expect(await key).toBe('D2');
  });

  it('a set removed with nothing sent removes nothing', async () => {
    show(details([]));
    await press(testid('element-description-add')!);
    await press(host.querySelector<HTMLElement>('.datum-field-label-action')!);
    await press(document.querySelector<HTMLElement>('[role="menuitem"]')!);
    expect(testid('element-description-new')).toBeNull();
    expect(edits.remove).not.toHaveBeenCalled();
  });

  it('one emptied before the add is answered is emptied, and typed in again is added anew (#1769)', async () => {
    const add = held();
    show(details([]));
    await press(testid('element-description-add')!);
    const set = field('element-description-2')!;
    const apply = () => act(async () => void set.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true })));
    set.focus();
    await type(set, 'Scope');
    await apply();
    await type(set, '');
    await apply();
    expect(edits.set).toHaveBeenCalledOnce();
    const [, , key, , text, language] = edits.set.mock.calls[0];
    expect([text, language]).toEqual(['', 'en']);
    await add.made('D2');
    expect(await key).toBe('D2');
    await add.answer('applied');
    await type(set, 'Another');
    await apply();
    expect(edits.add).toHaveBeenCalledTimes(2);
    expect(edits.set).toHaveBeenCalledOnce();
  });

  it('one emptied and typed in again before any answer is a new description, not a text of the one gone (#1769)', async () => {
    const add = held();
    show(details([]));
    await press(testid('element-description-add')!);
    const set = field('element-description-2')!;
    const apply = () => act(async () => void set.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true })));
    set.focus();
    await type(set, 'Scope');
    await apply();
    await type(set, '');
    await apply();
    await type(set, 'Another');
    await add.made('D2');
    await add.answer('applied');
    // The first is drawn until it is emptied: the set stays beside it, its field and draft kept.
    show(details([{ values: [{ lang: 'en', text: 'Scope' }], shown: 0 }]), { revision: 2 });
    show(details([]), { revision: 3 });
    expect(document.activeElement).toBe(set);
    expect(set.value).toBe('Another');
    await apply();
    expect(edits.add).toHaveBeenCalledTimes(2);
    expect(edits.add.mock.calls[1][2]).toBe('Another');
    expect(edits.set).toHaveBeenCalledOnce();
  });

  it('one of its two languages emptied before the answer leaves the description, which the set becomes (#1769)', async () => {
    const add = held();
    show(details([]));
    await press(testid('element-description-add')!);
    const [english, second] = [field('element-description-2')!, field('element-description-2-second')!];
    const apply = (at: HTMLElement) => act(async () => void at.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true })));
    english.focus();
    await type(english, 'Scope');
    await apply(english);
    second.focus();
    await type(second, '範囲');
    await apply(second);
    await type(second, '');
    await apply(second);
    await add.made('D2');
    await add.answer('applied');
    show(details([{ values: [{ lang: 'en', text: 'Scope' }], shown: 0 }]), { revision: 2 });
    expect(testid('element-description-new')).toBeNull();
    expect(field('element-description-2')).toBe(english);
    await type(second, '対象');
    await apply(second);
    expect(edits.add).toHaveBeenCalledOnce();
    expect(edits.set.mock.lastCall?.slice(2, 6)).toEqual(['D2', 2, '対象', 'ja']);
  });

  it('the add refused, what is sent after it is of the description the next text makes (#1769)', async () => {
    const add = held();
    let made: (key: string) => void = () => {};
    let applied: (outcome: 'applied') => void = () => {};
    // As the command: with no description to change, it makes one.
    edits.set = vi.fn(async (_id: string, _about: string, key: Promise<string | null>, _place: number, _text: string, _language: string, tell: (key: string) => void) => {
      if ((await key) !== null) return 'applied' as const;
      made = tell;
      return new Promise<'applied'>((resolve) => (applied = resolve));
    });
    show(details([]));
    await press(testid('element-description-add')!);
    const set = field('element-description-2')!;
    const apply = () => act(async () => void set.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true })));
    set.focus();
    await type(set, 'A');
    await apply();
    await type(set, 'B');
    await apply();
    await add.answer('refused');
    await type(set, 'C');
    await apply();
    await press(host.querySelector<HTMLElement>('.datum-field-label-action')!);
    await press(document.querySelector<HTMLElement>('[role="menuitem"]')!);
    await act(async () => {
      made('D9');
      applied('applied');
    });
    // One description made, C its text, and that one removed.
    expect(edits.add).toHaveBeenCalledOnce();
    expect(edits.set.mock.calls.map((call) => call[4])).toEqual(['B', 'C']);
    expect(await (edits.set.mock.calls[1][2] as Promise<string | null>)).toBe('D9');
    expect(await (edits.remove.mock.calls[0][2] as Promise<string | null>)).toBe('D9');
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

  it('takes the empty set away when it is left, or on Escape, and nothing is made', async () => {
    show(details([]));
    await press(testid('element-description-add')!);
    const english = field('element-description-2');
    expect(document.activeElement).toBe(english);
    await leave(english!, document.body);
    expect(testid('element-description-new')).toBeNull();
    expect(edits.add).not.toHaveBeenCalled();
    await press(testid('element-description-add')!);
    await act(async () => {
      field('element-description-2')!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    });
    expect(testid('element-description-new')).toBeNull();
    expect(document.activeElement).toBe(testid('element-description-add'));
    expect(edits.add).not.toHaveBeenCalled();
  });

  it('offers no add where the node has no statement, which a description would become', () => {
    show(details([], { statementTexts: { values: [], shown: null } }));
    expect(testid('element-description-add')).toBeNull();
  });

  it('shows them read only, with no field, menu or add, where they are not edited', () => {
    show(details([SECOND]), { edited: false });
    expect(host.querySelector('input, textarea')).toBeNull();
    expect(host.querySelector('.datum-field-label-action')).toBeNull();
    expect(testid('element-description-add')).toBeNull();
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
