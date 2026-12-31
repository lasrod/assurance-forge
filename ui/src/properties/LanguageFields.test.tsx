// @vitest-environment happy-dom
//
// The fields of a text held in languages and a name with its language
// (LG1 to LG8; the interface design of 13 December 2026). The browser
// checks, against the core, are in e2e/languages.spec.ts.

import { act, useState, type ReactNode } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { EditLanguages, LangText } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { applyTyped } from '../shared/applyTyped';
import { NameInLanguages, TextInLanguages, type OnNameIn } from './LanguageFields';
import { ENGLISH_ONLY, LANGUAGES_UNKNOWN } from '../languages/languages';
import { FIELDS_OF, fileShown } from './keptDraft';
import { LanguageViewContext, type LanguageSide } from '../languages/languageView';
import { heardBy, type TextOutcome } from './textDraft';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const JA_SECOND: EditLanguages = { interface: 'ja', english: 'en', second: 'ja', others: [] };
const JA_SECOND_EN: EditLanguages = { interface: 'en', english: 'en', second: 'ja', others: [] };
const GERMAN: EditLanguages = { interface: 'en', english: 'en', second: 'de', others: ['fr'] };

let host: HTMLElement;
let root: Root;

beforeEach(() => {
  // Nothing is held from the test before (keptDraft.ts).
  fileShown();
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const testid = (id: string) => host.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const all = (id: string) => [...host.querySelectorAll<HTMLElement>(`[data-testid="${id}"]`)];

async function type(field: HTMLElement, text: string) {
  await act(async () => {
    const proto = field instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value')?.set?.call(field, text);
    field.dispatchEvent(new Event('input', { bubbles: true }));
  });
}

async function leave(field: HTMLElement) {
  await act(async () => {
    field.dispatchEvent(new FocusEvent('focusout', { bubbles: true }));
    field.dispatchEvent(new FocusEvent('blur'));
  });
}

function description(texts: LangText, languages: EditLanguages, onCommit = vi.fn(async () => 'applied' as const), readOnly = false) {
  act(() =>
    root.render(
      <TextInLanguages what="statement" label="Description" texts={texts} languages={languages} t={en} onCommit={onCommit} hint="" multiline readOnly={readOnly} data-testid="statement" />,
    ),
  );
  return onCommit;
}

describe('a text held in languages (LG1, LG2)', () => {
  it('an English-only case shown in English: one untagged field, written in English', async () => {
    const commit = description({ values: [{ lang: 'en', text: 'Stops.' }], shown: 0 }, ENGLISH_ONLY);
    const field = testid('statement')!;
    expect(field.getAttribute('lang')).toBeNull();
    expect(testid('statement-second')).toBeNull();
    await type(field, 'Stops in time.');
    await leave(field);
    expect(commit).toHaveBeenCalledWith('Stops in time.', 'en', expect.any(Function));
  });

  for (const drawnAnew of [false, true]) {
    it(`a text refused in the second language is not in the field of another, the panel ${drawnAnew ? 'opened again' : 'still shown'}`, async () => {
      const commit = vi.fn(async () => 'refused' as const);
      const second = (language: string) =>
        act(async () =>
          root.render(
            <div {...{ [FIELDS_OF]: 'G1' }}>
              <TextInLanguages what="statement" label="Description" texts={{ values: [{ lang: 'en', text: 'Stops.' }, { lang: 'fr', text: '' }], shown: 0 }} languages={{ ...JA_SECOND_EN, second: language }} t={en} onCommit={commit} hint="" multiline data-testid="statement" />
            </div>,
          ),
        );
      await second('ja');
      await type(testid('statement-second')!, '安全');
      await leave(testid('statement-second')!);
      if (drawnAnew) await act(async () => root.render(null));
      await second('de');
      const field = testid('statement-second') as HTMLTextAreaElement;
      expect([field.value, field.getAttribute('aria-invalid')]).toEqual(['', null]);
      await leave(field);
      expect(commit.mock.calls).toEqual([['安全', 'ja', expect.any(Function)]]);
    });
  }

  it('the Japanese field writes Japanese, and the English is not sent', async () => {
    const commit = description({ values: [{ lang: 'en', text: 'Stops.' }], shown: 0 }, JA_SECOND);
    const japanese = testid('statement-second')!;
    expect(japanese.getAttribute('lang')).toBe('ja');
    expect(testid('statement')!.getAttribute('lang')).toBe('en');
    // The English is shown in the Japanese interface: its field says so.
    // "Shown" on the screen; read as where it is shown.
    expect(testid('statement-shown')?.querySelector('[aria-hidden="true"]')?.textContent).toBe('Shown');
    expect(testid('statement-shown')?.querySelector('.af-visually-hidden')?.textContent).toBe('Shown in the diagram');
    expect(testid('statement')!.getAttribute('aria-describedby')).toContain(testid('statement-shown')!.parentElement!.id);
    await type(japanese, '止まる。');
    await leave(japanese);
    expect(commit).toHaveBeenCalledTimes(1);
    expect(commit).toHaveBeenCalledWith('止まる。', 'ja', expect.any(Function));
  });

  it('other languages and untagged values are rows read only, with a (?) on the first', () => {
    description(
      {
        values: [
          { lang: 'en', text: 'Stops.' },
          { lang: 'de', text: 'Hält an.' },
          { lang: 'fr', text: 'S’arrête.' },
          { lang: null, text: 'Untagged.' },
        ],
        shown: 0,
      },
      GERMAN,
    );
    const rows = all('statement-other');
    expect(rows.map((row) => row.textContent)).toEqual([expect.stringContaining('S’arrête.'), expect.stringContaining('Untagged.')]);
    expect(rows[0].querySelector('[lang="fr"]')).not.toBeNull();
    expect(rows[1].textContent).toContain('no language');
    expect(rows.flatMap((row) => [...row.querySelectorAll('input, textarea')])).toEqual([]);
    expect(all('statement-other-tip')).toHaveLength(1);
  });

  it('a single-line text in another language is a row on the label and field columns', () => {
    act(() =>
      root.render(
        <TextInLanguages what="label"
          label="Label"
          texts={{ values: [{ lang: 'en', text: 'Each' }, { lang: 'fr', text: 'Chaque' }], shown: 0 }}
          languages={GERMAN}
          t={en}
          onCommit={vi.fn(async () => 'applied' as const)}
          hint=""
          data-testid="label"
        />,
      ),
    );
    const row = testid('label-other')!;
    expect(row.textContent).toContain('Chaque');
    expect(row.parentElement!.hasAttribute('data-multiline')).toBe(false);
  });

  it('a location’s rows read only are in the monospace face, as its fields are (#1272)', () => {
    const location = (texts: LangText, languages: EditLanguages, readOnly: boolean) =>
      act(() =>
        root.render(
          <TextInLanguages what="location" label="Location" texts={texts} languages={languages} t={en} onCommit={vi.fn(async () => 'applied' as const)} hint="" readOnly={readOnly} mono data-testid="location" />,
        ),
      );
    const face = (id: string) => testid(id)!.querySelector('.datum-field-value')!.classList.contains('datum-mono');
    // Editable: the English field, and a value of no language read only under it.
    location({ values: [{ lang: 'en', text: '' }, { lang: null, text: 'reports/brakes.pdf' }], shown: 1 }, GERMAN, false);
    expect(testid('location')!.hasAttribute('data-mono')).toBe(true);
    expect(face('location-other')).toBe(true);
    // Read only: each language's row, and the other's.
    location({ values: [{ lang: 'en', text: 'reports/brakes.pdf' }, { lang: 'de', text: 'berichte/bremsen.pdf' }, { lang: 'fr', text: 'rapports/freins.pdf' }], shown: 0 }, GERMAN, true);
    expect([face('location'), face('location-second'), face('location-other')]).toEqual([true, true, true]);
    // Read only, in a case of one language: the text as the diagram shows it.
    location({ values: [{ lang: 'en', text: 'reports/brakes.pdf' }], shown: 0 }, ENGLISH_ONLY, true);
    expect(testid('location')!.hasAttribute('data-mono')).toBe(true);
  });

  it('read only, a text with no value in any language shows nothing', () => {
    description({ values: [{ lang: 'de', text: '' }], shown: null }, GERMAN, undefined, true);
    expect(host.childElementCount).toBe(0);
  });

  it('the English field keeps its draft and focus when the case gains a second language', async () => {
    description({ values: [{ lang: 'en', text: 'Stops.' }], shown: 0 }, ENGLISH_ONLY);
    const field = testid('statement') as HTMLTextAreaElement;
    await act(async () => field.focus());
    await type(field, 'Stops in time.');
    description({ values: [{ lang: 'en', text: 'Stops.' }], shown: 0 }, JA_SECOND);
    expect(testid('statement')).toBe(field);
    expect(field.value).toBe('Stops in time.');
    expect(document.activeElement).toBe(field);
  });

  it('before the languages are known, one field and no row read only; the field keeps its draft when they come', async () => {
    const texts: LangText = { values: [{ lang: 'en', text: 'Stops.' }, { lang: 'ja', text: '止まる。' }], shown: 0 };
    description(texts, LANGUAGES_UNKNOWN);
    expect(all('statement-other')).toHaveLength(0);
    expect(testid('statement-second')).toBeNull();
    const field = testid('statement') as HTMLTextAreaElement;
    expect(field.value).toBe('Stops.');
    await act(async () => field.focus());
    await type(field, 'Stops in time.');
    description(texts, JA_SECOND);
    expect(testid('statement')).toBe(field);
    expect(field.value).toBe('Stops in time.');
    expect(document.activeElement).toBe(field);
    expect((testid('statement-second') as HTMLTextAreaElement).value).toBe('止まる。');
  });

  it('read only, a text held only in another language keeps its (?)', () => {
    act(() =>
      root.render(
        <TextInLanguages what="participant-help"
          label="Participants"
          texts={{ values: [{ lang: 'fr', text: 'Le but' }], shown: 0 }}
          languages={GERMAN}
          t={en}
          onCommit={vi.fn(async () => 'applied' as const)}
          hint=""
          multiline
          readOnly
          help={<span data-testid="participant-help">?</span>}
          data-testid="participant"
        />,
      ),
    );
    expect(testid('participant-other')?.textContent).toContain('Le but');
    expect(all('participant-help')).toHaveLength(1);
  });

  it('read only, each value that holds text is a row, the shown one marked', () => {
    description({ values: [{ lang: 'de', text: 'Hält an.' }], shown: 0 }, GERMAN, undefined, true);
    expect(host.querySelectorAll('input, textarea')).toHaveLength(0);
    expect(testid('statement-second')?.textContent).toContain('Hält an.');
    expect(testid('statement-shown')?.textContent).toContain('Shown');
  });
});

describe('a name and its language (LG6)', () => {
  function name(props: { name: string; nameLanguage: string | null; revision?: number; onCommit?: OnNameIn; onUndo?: (revision: number) => unknown }, languages = JA_SECOND_EN) {
    const onCommit: OnNameIn = props.onCommit ?? vi.fn(async () => 'applied' as const);
    const onUndo = props.onUndo ?? vi.fn((revision: number) => revision);
    act(() =>
      root.render(
        <NameInLanguages what="name"
          label="Name"
          name={props.name}
          nameLanguage={props.nameLanguage}
          languages={languages}
          t={en}
          revision={props.revision ?? 1}
          onCommit={onCommit}
          onUndo={onUndo}
          hint=""
          data-testid="name"
        />,
      ),
    );
    return { onCommit, onUndo };
  }
  const radio = (label: string) => host.querySelector<HTMLInputElement>(`input[type="radio"][value="${label}"]`)!;

  it('the choice comes before the text, on the name’s language, and gives the text its lang', async () => {
    name({ name: 'Braking is safe', nameLanguage: 'en' });
    const input = testid('name') as HTMLInputElement;
    const group = host.querySelector('fieldset')!;
    expect(group.compareDocumentPosition(input) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(radio('en').checked).toBe(true);
    expect(input.lang).toBe('en');
    await act(async () => radio('ja').click());
    expect(input.lang).toBe('ja');
  });

  it('text and choice are committed together, once, and a changed language is said with Undo', async () => {
    const answer = { made: 2 };
    const onCommit = vi.fn(async (_text: string, _language: string, onMade: (revision: number) => void) => {
      onMade(answer.made);
      return 'applied' as const;
    });
    const { onUndo } = name({ name: 'Braking is safe', nameLanguage: 'en', onCommit });
    const input = testid('name') as HTMLInputElement;
    await act(async () => radio('ja').click());
    await type(input, '制動は安全である');
    await act(async () => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    });
    expect(onCommit).toHaveBeenCalledTimes(1);
    expect(onCommit.mock.calls[0].slice(0, 2)).toEqual(['制動は安全である', 'ja']);
    // Shown once the revision it made is.
    name({ name: '制動は安全である', nameLanguage: 'ja', revision: 2, onCommit, onUndo });
    const popup = document.querySelector('.datum-consequence');
    expect(popup?.textContent).toContain('The English name was replaced');
    const undo = [...document.querySelectorAll<HTMLButtonElement>('.datum-consequence button')].find((button) => button.textContent === 'Undo')!;
    await act(async () => undo.click());
    expect(onUndo).toHaveBeenCalledWith(2);
  });

  it('a commit in the same language says nothing', async () => {
    const onCommit = vi.fn(async (_text: string, _language: string, onMade: (revision: number) => void) => {
      onMade(2);
      return 'applied' as const;
    });
    name({ name: 'Braking is safe', nameLanguage: 'en', onCommit });
    const input = testid('name') as HTMLInputElement;
    await type(input, 'Braking is acceptably safe');
    await act(async () => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    });
    expect(onCommit.mock.calls[0].slice(0, 2)).toEqual(['Braking is acceptably safe', 'en']);
    name({ name: 'Braking is acceptably safe', nameLanguage: 'en', revision: 2, onCommit });
    expect(document.querySelector('.datum-consequence')?.textContent ?? '').not.toContain('replaced');
  });

  it('a name being typed keeps its draft and focus when the case’s languages come', async () => {
    name({ name: 'Braking', nameLanguage: 'en' }, LANGUAGES_UNKNOWN);
    expect(host.querySelectorAll('input[type="radio"]')).toHaveLength(0);
    const input = testid('name') as HTMLInputElement;
    await act(async () => input.focus());
    await type(input, 'Braking is safe');
    name({ name: 'Braking', nameLanguage: 'en' });
    expect(host.querySelectorAll('input[type="radio"]')).toHaveLength(2);
    // The choice's field takes the draft and the focus over.
    const now = testid('name') as HTMLInputElement;
    expect(now.value).toBe('Braking is safe');
    expect(document.activeElement).toBe(now);
    expect(host.querySelector('.datum-choice-field')?.getAttribute('data-state')).toBe('pending');
  });

  it('applied with the focus kept, as by Ctrl+S, the space around it stays until the field is left (#1958)', async () => {
    const { onCommit } = name({ name: 'Braking', nameLanguage: 'en' });
    const input = testid('name') as HTMLInputElement;
    await act(async () => input.focus());
    await type(input, ' Braking is ');
    input.setSelectionRange(3, 3);
    await act(async () => applyTyped(input));
    name({ name: 'Braking is', nameLanguage: 'en', revision: 2, onCommit });
    await act(async () => applyTyped(input));
    expect([input.value, input.selectionStart]).toEqual([' Braking is ', 3]);
    // Not marked as not applied.
    expect(host.querySelector('.datum-choice-field')?.getAttribute('data-state')).not.toBe('pending');
    await act(async () => input.blur());
    expect(input.value).toBe('Braking is');
    expect(vi.mocked(onCommit).mock.calls.map((call) => call[0])).toEqual(['Braking is']);
  });

  // A panel drawn anew takes the field with the focus in it, which sends no blur (#1251).
  it('what is typed is applied once, with its language, when the field goes', async () => {
    const { onCommit } = name({ name: 'Braking', nameLanguage: 'en' });
    await act(async () => radio('ja').click());
    await type(testid('name')!, '制動');
    await act(async () => root.render(null));
    expect(vi.mocked(onCommit).mock.calls.map((call) => call.slice(0, 2))).toEqual([['制動', 'ja']]);
  });

  it('a name sent and not yet answered is not sent again when the field goes', async () => {
    const onCommit = vi.fn<OnNameIn>(() => new Promise(() => {}));
    name({ name: 'Braking', nameLanguage: 'en', onCommit });
    const input = testid('name')!;
    await type(input, 'Braking is safe');
    await act(async () => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    });
    await act(async () => root.render(null));
    expect(onCommit).toHaveBeenCalledTimes(1);
  });

  it('a draft the choice’s field takes over is not applied until that field goes', async () => {
    const { onCommit } = name({ name: 'Braking', nameLanguage: 'en' }, LANGUAGES_UNKNOWN);
    const input = testid('name')!;
    await act(async () => input.focus());
    await type(input, 'Braking is safe');
    name({ name: 'Braking', nameLanguage: 'en', onCommit });
    expect(onCommit).not.toHaveBeenCalled();
    await act(async () => root.render(null));
    expect(vi.mocked(onCommit).mock.calls.map((call) => call.slice(0, 2))).toEqual([['Braking is safe', 'en']]);
  });

  // Sent, and drawn anew before the answer: what is typed next goes on from what was sent (#1262).
  describe('a name sent and not yet answered, as the panel is drawn anew', () => {
    const drawn = (key: string, stored: { name: string; lang: string }, onCommit: OnNameIn, revision = 1) =>
      act(async () =>
        root.render(
          <div key={key} {...{ [FIELDS_OF]: 'G1' }}>
            <NameInLanguages what="name" label="Name" name={stored.name} nameLanguage={stored.lang} languages={JA_SECOND_EN} t={en} revision={revision} onCommit={onCommit} onUndo={() => 1} hint="" data-testid="name" />
          </div>,
        ),
      );
    const stored = { name: 'Braking', lang: 'en' };
    const input = () => testid('name') as HTMLInputElement;
    const enter = () =>
      act(async () => {
        input().dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
      });

    async function sentAndDrawnAnew() {
      let answer!: (outcome: 'applied' | 'refused') => void;
      const onCommit = vi.fn<OnNameIn>(() => new Promise((resolve) => (answer = resolve)));
      await drawn('wide', stored, onCommit);
      await act(async () => radio('ja').click());
      await type(input(), '制動');
      await enter();
      await drawn('medium', stored, onCommit);
      return { onCommit, answer: (outcome: 'applied' | 'refused') => act(async () => answer(outcome)) };
    }
    const sent = (onCommit: OnNameIn) => vi.mocked(onCommit).mock.calls.map((call) => call.slice(0, 2));

    it('is shown with its language, and typing goes on from it', async () => {
      const { onCommit, answer } = await sentAndDrawnAnew();
      expect([input().value, radio('ja').checked]).toEqual(['制動', true]);
      await type(input(), '制動は安全');
      await answer('applied');
      await drawn('medium', { name: '制動', lang: 'ja' }, onCommit, 2);
      expect(input().value).toBe('制動は安全');
      await enter();
      expect(sent(onCommit)).toEqual([['制動', 'ja'], ['制動は安全', 'ja']]);
    });

    it('the name before, typed back while another is on its way, is sent too', async () => {
      const answers: ((outcome: 'applied') => void)[] = [];
      const onCommit = vi.fn<OnNameIn>(() => new Promise((resolve) => answers.push(resolve)));
      await drawn('wide', stored, onCommit);
      for (const text of ['Brakes', 'Braking']) {
        await type(input(), text);
        await enter();
      }
      expect(sent(onCommit)).toEqual([['Brakes', 'en'], ['Braking', 'en']]);
      await act(async () => answers.forEach((answer) => answer('applied')));
      expect(input().value).toBe('Braking');
    });

    describe('and what comes meanwhile', () => {
      /** The field as it is, with each name sent held until `answer` is given for it. */
      async function inFlight() {
        const asked: { made: (revision: number) => void; answer: (outcome: 'applied' | 'refused') => void }[] = [];
        const onCommit = vi.fn<OnNameIn>((_text, _language, made) => new Promise((answer) => asked.push({ made, answer })));
        const shown = (name: string, revision: number) => drawn('wide', { name, lang: 'en' }, onCommit, revision);
        await shown('Braking', 1);
        const send = async (text: string) => {
          await type(input(), text);
          await enter();
        };
        const answer = (at: number, made: number | null) =>
          act(async () => {
            if (made !== null) asked[at].made(made);
            asked[at].answer(made === null ? 'refused' : 'applied');
          });
        return { onCommit, shown, send, answer };
      }

      it('another edit’s revision does not put the name before in the field', async () => {
        const { onCommit, shown, send, answer } = await inFlight();
        await send('Brakes');
        await shown('Braking', 2);
        expect(input().value).toBe('Brakes');
        await answer(0, 3);
        expect(input().value).toBe('Brakes');
        await shown('Brakes', 3);
        await send('Brakes work');
        expect(sent(onCommit).map(([text]) => text)).toEqual(['Brakes', 'Brakes work']);
      });

      it('of two on their way, the last is shown, also at the first’s revision', async () => {
        const { shown, send, answer } = await inFlight();
        await send('Brakes');
        await send('Brakes work');
        await answer(0, 2);
        await shown('Brakes', 2);
        expect(input().value).toBe('Brakes work');
        await answer(1, 3);
        expect(input().value).toBe('Brakes work');
        // Undone before it was shown.
        await shown('Brakes', 4);
        expect(input().value).toBe('Brakes');
      });

      it('the first applied and the second refused, it is the first', async () => {
        const { shown, send, answer } = await inFlight();
        await send('Brakes');
        await send('Refused');
        await answer(0, 2);
        await answer(1, null);
        expect(input().value).toBe('Brakes');
        await shown('Brakes', 2);
        expect(input().value).toBe('Brakes');
      });

      // #1271: the second refused before the first is answered.
      for (const drawnAnew of [false, true]) {
        it(`of two on their way, the second refused first, the first is shown, not the name before${drawnAnew ? ', the panel drawn anew with both on their way' : ''}`, async () => {
          const { onCommit, shown, send, answer } = await inFlight();
          await send('Brakes');
          await send('Refused');
          if (drawnAnew) {
            await drawn('medium', { name: 'Braking', lang: 'en' }, onCommit, 1);
            expect(input().value).toBe('Refused');
          }
          await answer(1, null);
          expect(input().value).toBe('Brakes');
          await answer(0, 2);
          expect(input().value).toBe('Brakes');
          await shown('Brakes', 2);
          expect(input().value).toBe('Brakes');
          expect(sent(onCommit).map(([text]) => text)).toEqual(['Brakes', 'Refused']);
        });
      }

      it('the panel opened again after the second is refused shows the first, still on its way', async () => {
        const { onCommit, send, answer } = await inFlight();
        await send('Brakes');
        await send('Refused');
        await act(async () => root.render(null));
        await answer(1, null);
        // Every text the field is given as it is drawn: the refused name is never one, not even for a moment.
        const given: string[] = [];
        const value = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!;
        const spy = vi.spyOn(HTMLInputElement.prototype, 'value', 'set').mockImplementation(function (this: HTMLInputElement, text: string) {
          given.push(text);
          value.set!.call(this, text);
        });
        await drawn('wide', { name: 'Braking', lang: 'en' }, onCommit, 1);
        spy.mockRestore();
        expect(given).not.toContain('Refused');
        expect(input().value).toBe('Brakes');
        await answer(0, 2);
        expect(input().value).toBe('Brakes');
        expect(sent(onCommit).map(([text]) => text)).toEqual(['Brakes', 'Refused']);
      });

      it('the panel opened again after both are answered, before the first’s revision is shown, shows the first', async () => {
        const { onCommit, send, answer } = await inFlight();
        await send('Brakes');
        await send('Refused');
        await act(async () => root.render(null));
        await answer(0, 2);
        await answer(1, null);
        await drawn('wide', { name: 'Braking', lang: 'en' }, onCommit, 1);
        expect(input().value).toBe('Brakes');
        await drawn('wide', { name: 'Brakes', lang: 'en' }, onCommit, 2);
        expect(input().value).toBe('Brakes');
        expect(sent(onCommit).map(([text]) => text)).toEqual(['Brakes', 'Refused']);
      });

      it('a later name applied before an earlier one is answered stands, whatever the earlier’s answer', async () => {
        const { onCommit, shown, send, answer } = await inFlight();
        await send('Brakes');
        await send('Brakes work');
        await answer(1, 2);
        expect(input().value).toBe('Brakes work');
        // Typed back, the earlier is sent: it is not the name that stands.
        await send('Brakes');
        await answer(0, null);
        expect(input().value).toBe('Brakes');
        expect(sent(onCommit).map(([text]) => text)).toEqual(['Brakes', 'Brakes work', 'Brakes']);
        await answer(2, 3);
        await shown('Brakes', 3);
        expect(input().value).toBe('Brakes');
      });

      it('the name before, typed back while the first is on its way and the second refused, is sent', async () => {
        const { onCommit, send, answer } = await inFlight();
        await send('Brakes');
        await send('Refused');
        await answer(1, null);
        await send('Braking');
        expect(sent(onCommit).map(([text]) => text)).toEqual(['Brakes', 'Refused', 'Braking']);
        expect(input().value).toBe('Braking');
      });

      it('answered after its revision is shown, nothing is held over a later one', async () => {
        const { shown, send, answer } = await inFlight();
        await send('Brakes');
        await shown('Changed since', 3);
        await answer(0, 2);
        expect(input().value).toBe('Changed since');
      });
    });

    it('refused, is the name the element has', async () => {
      const { onCommit, answer } = await sentAndDrawnAnew();
      await answer('refused');
      expect([input().value, radio('en').checked]).toEqual(['Braking', true]);
      expect(sent(onCommit)).toHaveLength(1);
    });

    it('is shown by the panel opened again before the answer, and sent once', async () => {
      const { onCommit } = await sentAndDrawnAnew();
      await act(async () => root.render(null));
      await drawn('wide', stored, onCommit);
      expect([input().value, radio('ja').checked]).toEqual(['制動', true]);
      expect(sent(onCommit)).toHaveLength(1);
    });
  });

  it('a name in another language keeps it offered; with no second language there is no choice', () => {
    name({ name: 'Bremsen', nameLanguage: 'de' });
    expect([...host.querySelectorAll<HTMLInputElement>('input[type="radio"]')].map((each) => each.value)).toEqual(['en', 'ja', 'de']);
    expect(radio('de').checked).toBe(true);
    name({ name: 'Braking', nameLanguage: 'en' }, ENGLISH_ONLY);
    expect(host.querySelectorAll('input[type="radio"]')).toHaveLength(0);
  });
});

describe('a statement’s language menu (#1307)', () => {
  const GERMAN_MENU = (onAction = vi.fn(async () => 7)) => {
    act(() =>
      root.render(
        <TextInLanguages what="statement"
          label="Description"
          texts={{ values: [{ lang: 'en', text: 'Stops.' }, { lang: 'fr', text: 'Arrête.' }], shown: 0 }}
          languages={GERMAN}
          t={en}
          onCommit={vi.fn(async () => 'applied' as const)}
          hint=""
          multiline
          languageMenu={{ onAction, onUndo: vi.fn(), revision: 6 }}
          data-testid="statement"
        />,
      ),
    );
    return onAction;
  };

  it('is on each field and row that holds text, named for the text and its language', () => {
    GERMAN_MENU();
    // DATUM's field menus (decisions/0066), at the end of each label row: the
    // English field's and the French row's, none on the empty German field.
    const triggers = [...host.querySelectorAll<HTMLElement>('.datum-field-label-row > .datum-field-label-action')];
    expect(triggers.map((trigger) => trigger.getAttribute('aria-label'))).toEqual(['Actions for Description, English', 'Actions for Description, French']);
    expect(triggers[0].closest('.af-text-property')?.querySelector('[data-testid="statement"]')).not.toBeNull();
    expect(triggers[1].closest('[data-testid="statement-other"]')).not.toBeNull();
    // The row's (?) before its menu, the order seen; and the English field's menu before its control.
    const tip = testid('statement-other-tip')!;
    expect(tip.compareDocumentPosition(triggers[1]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(triggers[0].compareDocumentPosition(testid('statement')!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it('is on no field read only', () => {
    act(() =>
      root.render(
        <TextInLanguages what="statement"
          label="Description"
          texts={{ values: [{ lang: 'en', text: 'Stops.' }], shown: 0 }}
          languages={GERMAN}
          t={en}
          onCommit={vi.fn(async () => 'applied' as const)}
          hint=""
          multiline
          readOnly
          languageMenu={{ onAction: vi.fn(), onUndo: vi.fn(), revision: 6 }}
          data-testid="statement"
        />,
      ),
    );
    expect(host.querySelector('.datum-field-label-action')).toBeNull();
  });
});

describe('under the language switch (#1454)', () => {
  // The view as App holds it: which name is being replaced outlives its field.
  function View({ on, children }: { on: LanguageSide; children: ReactNode }) {
    const [replacing, replace] = useState<string | null>(null);
    return <LanguageViewContext.Provider value={{ on, choose: () => {}, replacing, replace }}>{children}</LanguageViewContext.Provider>;
  }
  const statement = (on: LanguageSide, texts: LangText, readOnly = false) =>
    act(() =>
      root.render(
        <View on={on}>
          <TextInLanguages what="statement" label="Description" texts={texts} languages={JA_SECOND_EN} t={en} onCommit={commit} hint="" multiline readOnly={readOnly} data-testid="statement" />
        </View>,
      ),
    );
  const commit = vi.fn(async () => 'applied' as const);
  const BOTH: LangText = { values: [{ lang: 'en', text: 'It stops.' }, { lang: 'ja', text: '停止する。' }], shown: 0 };
  const ENGLISH: LangText = { values: [{ lang: 'en', text: 'It stops.' }], shown: 0 };
  const value = (id: string) => (testid(id) as HTMLTextAreaElement | null)?.value;

  it('shows one field, in the language chosen, and writes that one', async () => {
    statement('english', BOTH);
    expect(value('statement')).toBe('It stops.');
    expect(testid('statement-second')).toBeNull();
    expect(testid('statement-held')).toBeNull();
    statement('second', BOTH);
    expect(testid('statement')).toBeNull();
    expect(value('statement-second')).toBe('停止する。');
    await type(testid('statement-second')!, '止まる。');
    await leave(testid('statement-second')!);
    expect(commit).toHaveBeenLastCalledWith('止まる。', 'ja', expect.any(Function));
  });

  describe('a text typed and left while Move to German is on its way (#1778)', () => {
    /** Asks for the move, sends `typed` one after the other, and draws the move's answer: English emptied, and its field gone for German's. */
    async function moved(...typed: string[]) {
      let on: LanguageSide = 'english';
      let texts: LangText = { values: [{ lang: 'en', text: 'A' }], shown: 0 };
      let revision = 1;
      let made!: (revision: number) => void;
      const onAction = vi.fn(() => new Promise<number>((resolve) => (made = resolve)));
      const sent: string[] = [];
      // Each waits in the core behind the move, until the test answers it.
      const answers: ((answer: TextOutcome) => void)[] = [];
      const onCommit = vi.fn((text: string, language: string) => {
        sent.push(`${language}:${text}`);
        return new Promise<TextOutcome>((resolve) => answers.push(resolve));
      });
      const drawn = () => (
        <LanguageViewContext.Provider value={{ on, choose: (side) => ((on = side), root.render(drawn())), replacing: null, replace: () => {} }}>
          <div {...{ [FIELDS_OF]: 'element G1' }}>
            <TextInLanguages what="statement" label="Description" texts={texts} languages={GERMAN} t={en} of={revision} onCommit={onCommit} hint="" multiline languageMenu={{ onAction, onUndo: vi.fn(), revision }} data-testid="statement" />
          </div>
        </LanguageViewContext.Provider>
      );
      await act(async () => root.render(drawn()));
      const trigger = host.querySelector<HTMLElement>('.datum-field-label-action')!;
      await act(async () => trigger.click());
      const move = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((item) => item.textContent === 'Move to German')!;
      await act(async () => move.click());
      expect(onAction).toHaveBeenCalledOnce();
      for (const text of typed) {
        await type(testid('statement')!, text);
        await leave(testid('statement')!);
      }
      texts = { values: [{ lang: 'de', text: 'A' }], shown: 0 };
      revision = 2;
      await act(async () => {
        made(2);
        root.render(drawn());
      });
      expect(testid('statement')).toBeNull();
      expect(value('statement-second')).toBe('A');
      return {
        sent,
        answer: (at: number, answer: TextOutcome) => act(async () => answers[at]!(answer)),
        english: () => act(async () => ((on = 'english'), root.render(drawn()))),
      };
    }

    it('is sent once, and no empty one after it', async () => {
      const { sent } = await moved('New English');
      expect(sent).toEqual(['en:New English']);
    });

    it('refused once its field is gone, is there and marked when English is shown again', async () => {
      const { sent, answer, english } = await moved('New English');
      await answer(0, 'refused');
      await english();
      expect(value('statement')).toBe('New English');
      expect(testid('statement')!.getAttribute('aria-invalid')).toBe('true');
      expect(sent).toEqual(['en:New English']);
    });

    it('two of them, the last refused first, is the last, marked, whatever becomes of the first', async () => {
      const { sent, answer, english } = await moved('First', 'Second');
      await answer(1, 'refused');
      await english();
      expect(value('statement')).toBe('Second');
      await answer(0, 'applied');
      expect(value('statement')).toBe('Second');
      expect(testid('statement')!.getAttribute('aria-invalid')).toBe('true');
      expect(sent).toEqual(['en:First', 'en:Second']);
    });
  });

  it('shows the other language’s text read only where this one has none, and says its language', () => {
    statement('second', ENGLISH);
    const field = testid('statement-second')!;
    expect(value('statement-second')).toBe('');
    expect(testid('statement-held')!.textContent).toContain('It stops.');
    expect(testid('statement-held')!.querySelector('textarea, input')).toBeNull();
    const described = field.getAttribute('aria-describedby')!.split(' ').map((id) => document.getElementById(id)?.textContent);
    expect(described).toContain('Written in English');
  });

  it('read only, shows the text in the language chosen, else the one there is', () => {
    statement('second', BOTH, true);
    expect(testid('statement-second')!.textContent).toContain('停止する。');
    expect(host.textContent).not.toContain('It stops.');
    statement('second', ENGLISH, true);
    expect(testid('statement')!.textContent).toContain('It stops.');
  });

  const named = (on: LanguageSide, name: string | null, nameLanguage: string | null, onCommit: OnNameIn, readOnly = false) =>
    act(() =>
      root.render(
        <View on={on}>
          <NameInLanguages what="name" label="Name" name={name} nameLanguage={nameLanguage} languages={JA_SECOND_EN} t={en} revision={1} onCommit={onCommit} onUndo={() => {}} hint="" readOnly={readOnly} data-testid="name" />
        </View>,
      ),
    );

  it('a statement moved to German leaves the panel as it is while the person types in another field (#1769)', async () => {
    for (const elsewhere of [true, false]) {
      const chosen: LanguageSide[] = [];
      let made!: (revision: number) => void;
      const onAction = () => new Promise<number>((resolve) => (made = resolve));
      const drawn = (revision: number, lang: string) => (
        <LanguageViewContext.Provider value={{ on: 'english', choose: (side) => void chosen.push(side), replacing: null, replace: () => {} }}>
          <TextInLanguages what="statement" label="Description" texts={{ values: [{ lang, text: 'A' }], shown: 0 }} languages={GERMAN} t={en} of={revision} onCommit={commit} hint="" multiline languageMenu={{ onAction, onUndo: vi.fn(), revision }} data-testid="statement" />
          <input data-testid="elsewhere" />
        </LanguageViewContext.Provider>
      );
      await act(async () => root.render(drawn(1, 'en')));
      await act(async () => host.querySelector<HTMLElement>('.datum-field-label-action')!.click());
      await act(async () => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((item) => item.textContent === 'Move to German')!.click());
      if (elsewhere) act(() => testid('elsewhere')!.focus());
      await act(async () => {
        made(2);
        root.render(drawn(2, 'de'));
      });
      expect(chosen.length > 0).toBe(!elsewhere);
      if (elsewhere) expect(document.activeElement).toBe(testid('elsewhere'));
      await act(async () => root.render(null));
    }
  });

  it('a name marked as another language is the newest one sent, not one before it (#1769)', async () => {
    const answers: (() => void)[] = [];
    const sent: string[] = [];
    let revision = 1;
    const onName: OnNameIn = (text, language, onMade) => {
      sent.push(`${language}:${text}`);
      const made = (revision += 1);
      return new Promise((resolve) =>
        answers.push(() => {
          onMade(made);
          resolve('applied');
        }),
      );
    };
    named('english', 'A', 'en', onName);
    await type(testid('name')!, 'B');
    await leave(testid('name')!);
    await act(async () => host.querySelector<HTMLElement>('.datum-field-label-action')!.click());
    await act(async () => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((item) => item.textContent?.includes('Japanese'))!.click());
    await type(testid('name')!, 'C');
    await leave(testid('name')!);
    expect(sent).toEqual(['en:B', 'en:C']);
    await act(async () => answers[0]());
    await act(async () => answers[1]());
    expect(sent).toEqual(['en:B', 'en:C', 'ja:C']);
  });

  it('a name marked is the newest one made, whichever is answered first (#1769)', async () => {
    const answers: (() => void)[] = [];
    const sent: string[] = [];
    let revision = 1;
    const onName: OnNameIn = (text, language, onMade) => {
      sent.push(`${language}:${text}`);
      const made = (revision += 1);
      return new Promise((resolve) =>
        answers.push(() => {
          onMade(made);
          resolve('applied');
        }),
      );
    };
    named('english', 'A', 'en', onName);
    for (const text of ['B', 'C']) {
      await type(testid('name')!, text);
      await leave(testid('name')!);
    }
    await act(async () => answers[1]());
    await act(async () => answers[0]());
    await markJapanese();
    expect(sent).toEqual(['en:B', 'en:C', 'ja:C']);
  });

  it('a name refused and given up by Escape no longer stops the one there from being marked (#1769)', async () => {
    const sent: string[] = [];
    const onName: OnNameIn = async (text, language) => {
      sent.push(`${language}:${text}`);
      return text === 'B' ? { outcome: 'refused', reason: 'No.' } : 'applied';
    };
    named('english', 'A', 'en', onName);
    await type(testid('name')!, 'B');
    await leave(testid('name')!);
    // Standing refused, it is seen to first.
    await markJapanese();
    expect(sent).toEqual(['en:B']);
    await act(async () => void testid('name')!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    await markJapanese();
    expect(sent).toEqual(['en:B', 'ja:A']);
  });

  const markJapanese = async () => {
    await act(async () => host.querySelector<HTMLElement>('.datum-field-label-action')!.click());
    await act(async () => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((item) => item.textContent?.includes('Japanese'))!.click());
  };

  it('a name marked after its panel is drawn anew is the newest one sent, not the one still shown (#1812)', async () => {
    const answers: (() => void)[] = [];
    const sent: string[] = [];
    let revision = 1;
    const onName: OnNameIn = (text, language, onMade) => {
      sent.push(`${language}:${text}`);
      const made = (revision += 1);
      return new Promise((resolve) =>
        answers.push(() => {
          onMade(made);
          resolve('applied');
        }),
      );
    };
    const drawn = (key: string, holds = 'G1') =>
      act(async () =>
        root.render(
          <View on="english">
            <NameInLanguages what="name" key={key} label="Name" name="A" nameLanguage="en" holds={holds} languages={JA_SECOND_EN} t={en} revision={1} onCommit={onName} onUndo={() => {}} hint="" data-testid="name" />
          </View>,
        ),
      );
    await drawn('wide');
    await type(testid('name')!, 'B');
    await leave(testid('name')!);
    await drawn('narrow');
    await markJapanese();
    expect(sent).toEqual(['en:B']);
    await act(async () => answers[0]());
    expect(sent).toEqual(['en:B', 'ja:B']);
    // Another element's name is its own.
    await drawn('another', 'G2');
    await markJapanese();
    expect(sent.at(-1)).toBe('ja:A');
  });

  /** A name's sending, each text answered by the test; `made`, the revision each makes. */
  const sentNames = () => {
    const sent: string[] = [];
    const answers: ((outcome: TextOutcome | 'failed') => Promise<void>)[] = [];
    let revision = 1;
    const onName: OnNameIn = (text, language, onMade) => {
      sent.push(`${language}:${text}`);
      return new Promise((resolve, reject) =>
        answers.push((outcome) =>
          act(async () => {
            if (outcome === 'failed') return reject(new Error('gone'));
            if (outcome === 'applied') onMade((revision += 1));
            resolve(outcome);
          }),
        ),
      );
    };
    const send = async (text: string) => {
      await type(testid('name')!, text);
      await leave(testid('name')!);
    };
    return { sent, answers, onName, send };
  };

  it('a name refused while it is waited for is not marked with the one before it (#1812)', async () => {
    const { sent, answers, onName, send } = sentNames();
    named('english', 'A', 'en', onName);
    await send('B');
    await markJapanese();
    await answers[0]!('refused');
    expect(sent).toEqual(['en:B']);
    // Chosen again, once it is given up and the name before is in the field, that one is.
    expect(value('name')).toBe('B');
    await markJapanese();
    expect(sent).toEqual(['en:B']);
    await act(async () => void testid('name')!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    expect(value('name')).toBe('A');
    await markJapanese();
    expect(sent).toEqual(['en:B', 'ja:A']);
  });

  it('a name whose sending failed keeps the one before it from being marked, until it is given up (#1812)', async () => {
    const { sent, answers, onName, send } = sentNames();
    named('english', 'A', 'en', onName);
    await send('B');
    await markJapanese();
    await answers[0]!('failed');
    expect(value('name')).toBe('B');
    await markJapanese();
    expect(sent).toEqual(['en:B']);
    await act(async () => void testid('name')!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    expect(value('name')).toBe('A');
    await markJapanese();
    expect(sent).toEqual(['en:B', 'ja:A']);
  });

  it('a name not answered, which its field could not say, keeps the one before it from being marked (#1812)', async () => {
    const sent: string[] = [];
    // As Element Properties answers where the field does not take the reason.
    const onName: OnNameIn = async (text, language) => {
      sent.push(`${language}:${text}`);
      heardBy()?.();
      return { outcome: 'refused', reason: 'No answer.', said: false };
    };
    named('english', 'A', 'en', onName);
    await type(testid('name')!, 'B');
    await leave(testid('name')!);
    expect(value('name')).toBe('B');
    await markJapanese();
    expect(sent).toEqual(['en:B']);
  });

  it('a name made while it is waited for is marked, though one sent after it is refused (#1812)', async () => {
    const { sent, answers, onName, send } = sentNames();
    named('english', 'A', 'en', onName);
    await send('B');
    await markJapanese();
    await send('C');
    await answers[0]!('applied');
    await answers[1]!('refused');
    expect(sent).toEqual(['en:B', 'en:C', 'ja:B']);
  });

  it('a name made between two refused while a mark waits is marked (#1812)', async () => {
    const { sent, answers, onName, send } = sentNames();
    named('english', 'A', 'en', onName);
    await send('B');
    await markJapanese();
    await send('C');
    await send('D');
    await answers[0]!('refused');
    await answers[1]!('applied');
    await answers[2]!('refused');
    expect(sent).toEqual(['en:B', 'en:C', 'en:D', 'ja:C']);
  });

  it('a mark that waits is not made of the file opened next (#1812)', async () => {
    const { sent, answers, onName, send } = sentNames();
    named('english', 'A', 'en', onName);
    await send('B');
    await markJapanese();
    fileShown();
    named('english', 'Other', 'en', onName);
    await answers[0]!('applied');
    expect(sent).toEqual(['en:B']);
  });

  describe('typed in again before the answer to its own change of language (#1811)', () => {
    const chosen: LanguageSide[] = [];
    function Switch({ children }: { children: ReactNode }) {
      const [on, choose] = useState<LanguageSide>('english');
      const [replacing, replace] = useState<string | null>(null);
      return (
        <LanguageViewContext.Provider value={{ on, choose: (side) => (chosen.push(side), choose(side)), replacing, replace }}>
          {children}
        </LanguageViewContext.Provider>
      );
    }
    const choose = async (words: string) => {
      await act(async () => host.querySelector<HTMLElement>('.datum-field-label-action')!.click());
      await act(async () => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((item) => item.textContent?.includes(words))!.click());
    };
    beforeEach(() => void (chosen.length = 0));

    for (const typed of [true, false]) {
      it(`a statement ${typed ? 'keeps its field and what is typed' : 'only focused takes the switch with it'}`, async () => {
        let made!: (revision: number) => void;
        const onAction = () => new Promise<number>((resolve) => (made = resolve));
        const onCommit = vi.fn(async () => 'applied' as const);
        const drawn = (revision: number, lang: string) => (
          <Switch>
            <TextInLanguages what="statement" label="Description" texts={{ values: [{ lang, text: 'A' }], shown: 0 }} languages={GERMAN} t={en} of={revision} onCommit={onCommit} hint="" multiline languageMenu={{ onAction, onUndo: vi.fn(), revision }} data-testid="statement" />
          </Switch>
        );
        await act(async () => root.render(drawn(1, 'en')));
        await choose('Move to German');
        const at = testid('statement') as HTMLTextAreaElement;
        act(() => at.focus());
        if (typed) await type(at, 'Hal');
        await act(async () => {
          made(2);
          root.render(drawn(2, 'de'));
        });
        expect(chosen).toEqual(typed ? [] : ['second']);
        expect(onCommit).not.toHaveBeenCalled();
        if (!typed) return;
        expect(testid('statement')).toBe(at);
        expect([at.value, document.activeElement]).toEqual(['Hal', at]);
        // Escape has nothing but the empty text to put back.
        await act(async () => void at.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
        expect(at.value).toBe('');
      });

      it(`a name ${typed ? 'keeps its field and what is typed, above the name as marked' : 'only focused takes the switch with it'}`, async () => {
        const answers: (() => void)[] = [];
        const sent: string[] = [];
        const onName: OnNameIn = (text, language, onMade) => {
          sent.push(`${language}:${text}`);
          return new Promise((resolve) =>
            answers.push(() => {
              onMade(2);
              resolve('applied');
            }),
          );
        };
        const drawn = (revision: number, lang: string) => (
          <Switch>
            <NameInLanguages what="name" label="Name" name="A" nameLanguage={lang} holds="G1" languages={JA_SECOND_EN} t={en} revision={revision} onCommit={onName} onUndo={() => {}} hint="" data-testid="name" />
          </Switch>
        );
        await act(async () => root.render(drawn(1, 'en')));
        await choose('Japanese');
        const at = testid('name') as HTMLInputElement;
        act(() => at.focus());
        if (typed) await type(at, 'Hal');
        // Drawn before the answer is given, or as it is.
        await act(async () => root.render(drawn(2, 'ja')));
        await act(async () => answers[0]());
        expect(chosen).toEqual(typed ? [] : ['second']);
        expect(sent).toEqual(['ja:A']);
        if (!typed) return;
        expect(testid('name')).toBe(at);
        expect([at.value, document.activeElement]).toEqual(['Hal', at]);
        expect(testid('name-held')!.textContent).toContain('A');
        // It is a name to put in place of that one, which Escape gives up, once it has closed what says the name is marked.
        const escape = () => act(async () => void testid('name')!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
        await escape();
        expect(at.value).toBe('Hal');
        await escape();
        expect(at.value).toBe('');
        await escape();
        expect(testid('name')).toBeNull();
        expect(sent).toEqual(['ja:A']);
      });
    }
  });

  it('writes a new name in the language chosen', async () => {
    const onName = vi.fn<OnNameIn>(async () => 'applied');
    named('second', null, null, onName);
    expect(testid('name')!.getAttribute('lang')).toBe('ja');
    await type(testid('name')!, '制動');
    await leave(testid('name')!);
    expect(onName.mock.calls[0].slice(0, 2)).toEqual(['制動', 'ja']);
  });

  it('shows a name in another language read only, and an empty replacement sends nothing', async () => {
    const onName = vi.fn<OnNameIn>(async () => 'applied');
    named('second', 'Braking', 'en', onName);
    expect(testid('name')).toBeNull();
    expect(testid('name-held')!.textContent).toContain('Braking');
    expect(testid('name-held')!.dataset.side).toBe('english');
    expect(testid('name-replace')!.textContent).toBe('Replace with a Japanese name');
    await act(async () => testid('name-replace')!.click());
    expect(value('name')).toBe('');
    await act(async () => {
      testid('name')!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    });
    expect(onName).not.toHaveBeenCalled();
    // One in a third language is neither side's: read only in both.
    named('english', 'Freinage', 'fr', onName);
    expect(testid('name-held')!.dataset.side).toBeUndefined();
    expect(testid('name-replace')!.textContent).toBe('Replace with an English name');
    named('second', 'Braking', 'en', onName, true);
    expect(testid('name-replace')).toBeNull();
  });
});
