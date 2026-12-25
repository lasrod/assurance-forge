// F8 swaps the case's two languages (#1690), as the language switch does,
// from the diagram, the Navigator, a panel or a field being typed in: what
// is typed is applied first, and the focus goes to the same text in the
// language now shown.

import { useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import type { EditLanguages } from '../core/Core';
import { languageName } from '../design';
import type { MessageKey } from '../i18n/messages';
import { FIELDS_OF } from '../properties/keptDraft';
import { languageShortcutOf } from '../shell/shortcuts';

import { switched, tagOf, type LanguageSide, type LanguageView } from './languageView';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What is over the window, and has its keys: a dialog, a popup of controls, a menu, a choice's list. */
const OVER = '[role="dialog"], [role="alertdialog"], dialog[open], [role="menu"], .datum-popover[data-kind="listbox"]';

/** A text's field, whichever of its languages it is drawn for: its test id without what tells them apart. */
const textOf = (testId: string) => testId.replace(/-(?:second|held|replace|other)$/, '');

type Typed = HTMLInputElement | HTMLTextAreaElement;
const isTyped = (element: Element | null): element is Typed =>
  element instanceof HTMLTextAreaElement || (element instanceof HTMLInputElement && !['radio', 'checkbox', 'button'].includes(element.type));

/** Where the focus goes once the other language is drawn: asked before, answered after. */
function follower(at: HTMLElement): () => HTMLElement | null {
  const bar = at.closest<HTMLElement>('.af-language-switch');
  const checked = (within: ParentNode | null | undefined) => within?.querySelector<HTMLElement>('.af-language-switch input:checked') ?? null;
  // On the switch, its other language; its (?) stays.
  if (bar && at.matches('input')) return () => bar.querySelector<HTMLElement>('input:checked');
  const root = at.closest<HTMLElement>(`[${FIELDS_OF}]`);
  // A field, or a control beside its label, such as its menu.
  const own = at.dataset.testid !== undefined ? at : at.closest('.af-text-property')?.querySelector<HTMLElement>('[data-testid]');
  const id = own?.dataset.testid;
  const text = id === undefined ? null : textOf(id);
  const menu = own !== at && at.matches('button[aria-haspopup]');
  const panel = at.closest('.datum-panel, .af-glossary-body');
  return () => {
    // Still drawn, as what has no language of its own is.
    if (at.isConnected) return at;
    const drawn = (testId: string) => root?.querySelector<HTMLElement>(`[data-testid="${testId}"]`) ?? null;
    // The field, or the command that opens one where the text is in the other language only.
    const same = text === null ? null : [`${text}-second`, text, `${text}-replace`].map(drawn).find((found) => found?.matches('input, textarea, button'));
    // From a text's menu to the same text's, which a key would open, not type into.
    const itsMenu = menu ? same?.closest('.af-text-property')?.querySelector<HTMLElement>('button[aria-haspopup]') : null;
    return itsMenu ?? same ?? checked(panel) ?? checked(root) ?? document.querySelector<HTMLElement>('.af-canvas-host');
  };
}

/** Swaps, what is typed at `at` applied first and the focus kept on its text. */
function swapAt(at: HTMLElement | null, swap: () => void) {
  if (at === null || at === document.body) {
    swap();
    return;
  }
  const typed = isTyped(at) ? at : null;
  const caret = typed && { start: typed.selectionStart, end: typed.selectionEnd };
  const follow = follower(at);
  // Left, a field applies what it holds. An empty one is not: a field only
  // just asked for goes as it is left, and one emptied applies that as the
  // other language's is drawn in its place (keptDraft.ts).
  if (typed && typed.value !== '') typed.blur();
  flushSync(swap);
  // The field stayed, having no language: it is left as well.
  if (typed?.isConnected && document.activeElement === typed) typed.blur();
  const to = follow();
  if (!to) return;
  to.focus();
  if (!isTyped(to)) return;
  try {
    // The same field keeps its caret; another text's is after its last character, to type on.
    const end = to.value.length;
    to.setSelectionRange(to === typed ? (caret?.start ?? end) : end, to === typed ? (caret?.end ?? end) : end);
  } catch {
    // A kind of field with no caret, as a date's.
  }
}

/** Answers what a screen reader is told of the last swap by the key: the switch's own radios say themselves. */
export function useLanguageKey({ view, languages, t }: { view: LanguageView; /** The languages of the case open, once the core has said. */ languages: EditLanguages | null; t: T }): { at: number; text: string } | null {
  const [said, setSaid] = useState<{ at: number; text: string } | null>(null);
  const now = useRef({ view, languages, t });
  now.current = { view, languages, t };
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const { view, languages, t } = now.current;
      const pressed = languageShortcutOf(event);
      if (pressed === null || event.defaultPrevented || languages === null || !switched(languages)) return;
      if (document.querySelector(OVER)) return;
      event.preventDefault();
      if (pressed === 'held') return;
      const at = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      // The switch's radio, which takes the focus, says its language itself.
      const says = at?.matches('.af-language-switch input') ?? false;
      const to: LanguageSide = view.on === 'english' ? 'second' : 'english';
      swapAt(at, () => {
        view.choose(to);
        if (!says) setSaid((last) => ({ at: (last?.at ?? 0) + 1, text: t('languageSwapped', { language: languageName(tagOf(to, languages), languages.interface) }) }));
      });
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  // Another file: nothing of the last is said of it.
  const none = languages === null;
  useEffect(() => {
    if (none) setSaid(null);
  }, [none]);
  return said;
}
