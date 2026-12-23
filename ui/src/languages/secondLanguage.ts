// File ▸ Second language… (#1322; docs/roadmap/languages.md, LG4): the
// second language a case is written in besides English, chosen for the
// session, decided apart from React so it can be tested.
//
// The dialog offers ten common languages and another typed as a tag, as
// Set language of untagged texts… checks one, and None (English only) once
// the case has a second language to take back. Nothing is stored in the file
// until a text is written in the language; until then None or Undo takes it
// back. A file that holds another second language
// refuses the choice (AF-EDIT-132), with that language and how many texts
// hold it.

import type { EditLanguages, SecondLanguage } from '../core/Core';
import { primary } from './languages';
import { OTHER_LANGUAGE } from './untagged';

export { OTHER_LANGUAGE };

/** The choice of English alone. Not a tag: it starts with a character no tag has. */
export const ENGLISH_ALONE = '*none';

/** The common languages offered, by tag, in this order: the languages a safety case is most often written in besides English. */
export const COMMON_LANGUAGES: readonly string[] = ['de', 'fr', 'es', 'it', 'pt', 'nl', 'sv', 'ja', 'zh', 'ko'];

/** The languages offered: the common ones, and the case's second when it is none of them. */
export function offeredLanguages(languages: EditLanguages | null): string[] {
  const second = languages?.second ?? null;
  if (second === null || COMMON_LANGUAGES.some((tag) => primary(tag) === primary(second))) return [...COMMON_LANGUAGES];
  return [...COMMON_LANGUAGES, second];
}

/** What the dialog opens on: the case's second language as it is, by the option that is it; nothing chosen when it has none. */
export function initialChoice(languages: EditLanguages | null): string | null {
  const second = languages?.second ?? null;
  if (second === null) return null;
  return offeredLanguages(languages).find((tag) => primary(tag) === primary(second)) ?? second;
}

/**
 * Whether choosing `asked` would change nothing: it is the second language
 * the file holds or the person chose, or English alone where there is none
 * (an interface's language taken in its place is made the choice by it).
 */
export function unchanged(languages: EditLanguages | null, asked: string | null): boolean {
  if (languages === null) return false;
  const second = languages.second;
  if (second === null) return asked === null;
  return asked !== null && primary(asked) === primary(second) && languages.secondFrom !== 'interface';
}

/** The language a choice asks for: a tag, null for English alone, undefined while nothing is chosen or no tag is typed. */
export function askedSecond(choice: string | null, typed: string): string | null | undefined {
  if (choice === null) return undefined;
  if (choice === ENGLISH_ALONE) return null;
  if (choice !== OTHER_LANGUAGE) return choice;
  const tag = typed.trim();
  return tag === '' ? undefined : tag;
}

/** Why a choice was refused, to be said in words: the core's code and what it names. */
export interface SecondRefusal {
  code: string;
  arguments: string[];
}

/** The refusal of an answer, or null when the choice was made. */
export function secondRefusal(answer: SecondLanguage): SecondRefusal | null {
  return answer.result === 'refused' ? { code: answer.code, arguments: answer.arguments } : null;
}

/**
 * What takes a choice back (Undo, #1322): the choice there was before it,
 * as `before` says the case's languages were. A second language chosen
 * then is chosen again, English alone included; one the file held or the
 * interface gave is no choice, so the choice is cleared.
 */
export function undoOf(before: EditLanguages): { choose: string | null } | 'clear' {
  return before.secondFrom === 'chosen' ? { choose: before.second } : 'clear';
}
