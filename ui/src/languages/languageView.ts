// The language the case's texts are shown and edited in: one switch, EN | JA,
// in place of a field for each language of each text, in Element Properties
// (#1454), Pattern Properties and the Glossary (#1570). It is one choice: the
// panels' switches move together. A choice of what is seen, never an edit.
// Fields drawn with no view given show both languages; a name in a dialog
// has its own choice.

import { createContext, useContext } from 'react';
import type { EditLanguages } from '../core/Core';
import { languagesUnknown, primary } from './languages';

/** Which of the case's two languages the switch is on. */
export type LanguageSide = 'english' | 'second';

export interface LanguageView {
  on: LanguageSide;
  choose: (side: LanguageSide) => void;
  /**
   * The name being replaced by one in the language shown, as its field names
   * it; null for none. Kept here, not in the field, which goes and comes back
   * as the panel is drawn anew at another width (#1251).
   */
  replacing: string | null;
  replace: (name: string | null) => void;
}

export const LanguageViewContext = createContext<LanguageView | null>(null);

export const useLanguageView = () => useContext(LanguageViewContext);

/** Whether `languages` gives the switch two languages to choose between. */
export function switched(languages: EditLanguages): boolean {
  return languages.second !== null && !languagesUnknown(languages);
}

/** The side whose language `tag` is, or null for a language that is neither. A text in none is read as English (#1307). */
export function sideOf(tag: string | null | undefined, languages: EditLanguages): LanguageSide | null {
  const language = primary(tag || languages.english);
  if (language === primary(languages.english)) return 'english';
  return languages.second !== null && language === primary(languages.second) ? 'second' : null;
}

/** The tag of the language `side` writes. */
export function tagOf(side: LanguageSide, languages: EditLanguages): string {
  return side === 'second' && languages.second !== null ? languages.second : languages.english;
}

/**
 * Where the switch starts as a file opens: the interface's language where
 * the file holds texts in it, or where the case is new and holds none yet;
 * else English. A second language there only because of the interface has no
 * text in the file, and every field would look empty.
 */
export function startSide(languages: EditLanguages, isNew: boolean): LanguageSide {
  if (languages.second === null || primary(languages.second) !== primary(languages.interface)) return 'english';
  return isNew || languages.secondFrom === 'file' ? 'second' : 'english';
}
