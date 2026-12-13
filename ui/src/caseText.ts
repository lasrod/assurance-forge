// A case's text where the interface shows it as text: in a span of its own
// with the text's `lang`, so that a screen reader reads a German or
// Japanese name in its language while the words around it keep the
// interface's (WCAG 3.1.2, Language of Parts; #1171). The core gives each
// text's language with it (`nameLanguage`, `statementLanguage`).

import { createElement, Fragment, type ReactNode } from 'react';
import type { LangText } from './core/Core';

/**
 * The `lang` a case's text takes, as DATUM's language fields and Element
 * Properties' read-only rows give one (DATUM's `langOf`, which its package
 * does not export: lasrod/datum-ui#196): its own tag, an underscore read as
 * the hyphen BCP 47 has (`de_DE` as `de-DE`, as tools that write a Java
 * locale give it); "" for a text in no language (LG8), which says
 * "unknown" rather than a guess; undefined when the core has not said (an
 * older core), which leaves the attribute off.
 */
export function langOf(language: string | null | undefined): string | undefined {
  return language === undefined ? undefined : (language ?? '').replace(/_/g, '-');
}

/** The language of the value a text held in languages shows (LG5): null for one in none, undefined when the core has not said or none shows. */
export function shownLanguage(texts: LangText | null | undefined): string | null | undefined {
  if (!texts || texts.shown === null) return undefined;
  return texts.values[texts.shown]?.lang;
}

/** A case's text in a span with its `lang`; `title`, when given, the whole of it, for a row that cuts it short. */
export function caseText(text: string, language: string | null | undefined, title?: string): ReactNode {
  return createElement('span', { lang: langOf(language), title }, text);
}

/** A case's text to put in a sentence of the interface's words. */
export interface Quoted {
  text: string;
  language: string | null | undefined;
}

/** The marker that holds the place of the `index`th quoted text in a sentence: a private use character, which no translation holds. */
export function slot(index: number): string {
  return String.fromCharCode(0xe000 + index);
}

/** Any slot: U+E000 to U+E0FF. */
const SLOTS = /([\uE000-\uE0FF])/;

/**
 * A sentence of the interface's, made with each case text's place held by
 * its `slot`, with each text in its own span and language. A sentence with
 * no slot is itself.
 */
export function quoting(sentence: string, quoted: readonly Quoted[]): ReactNode {
  if (!SLOTS.test(sentence)) return sentence;
  return createElement(
    Fragment,
    null,
    ...sentence.split(SLOTS).map((part, index) => {
      const at = part.length === 1 ? part.charCodeAt(0) - 0xe000 : -1;
      const text = at >= 0 && at < 256 ? quoted[at] : undefined;
      return text ? createElement('span', { key: index, lang: langOf(text.language) }, text.text) : part;
    }),
  );
}
