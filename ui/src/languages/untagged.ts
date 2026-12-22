// Edit ▸ Set language of untagged texts… (#1195, W92): the texts of a case
// that have no language tagged with the one the person chooses, "mark
// unknown, tag later" (docs/roadmap/languages.md). Decided apart from React
// so it can be tested.
//
// Nothing is tagged without the person's choice (LG8): nothing is chosen
// at first. The languages offered are those the case's texts stay editable
// in afterwards (LG2): English, and the second language; and, while the
// file holds no second language of its own, another the person types as a
// tag, which then becomes the second (LG4).

import type { EditLanguages, UntaggedTexts } from '../core/Core';
import { primary } from './languages';

/** The choice that asks for a language tag typed. Not a tag: it starts with a character no tag has. */
export const OTHER_LANGUAGE = '*other';

/** The languages offered, as tags in that order, and whether another may be typed. */
export interface UntaggedOffer {
  tags: string[];
  other: boolean;
}

/**
 * English, the second language when the case has one (the file's, else
 * the interface's when it is not English), and another typed while the
 * file holds no second language: one it holds would then be a third,
 * shown read only (LG2).
 */
export function untaggedOffer(languages: EditLanguages, held: readonly string[]): UntaggedOffer {
  const { english, second } = languages;
  const tags = second === null ? [english] : [english, second];
  const secondHeld = second !== null && held.some((tag) => primary(tag) === primary(second));
  return { tags, other: !secondHeld };
}

/** The language a choice asks for: the tag chosen, or the one typed, without the space around it; null for none yet. */
export function askedLanguage(choice: string | null, typed: string): string | null {
  if (choice === null) return null;
  if (choice !== OTHER_LANGUAGE) return choice;
  const tag = typed.trim();
  return tag === '' ? null : tag;
}

/** Why the command is unavailable, as a message key: none, null; undefined while the core is asked. */
export type UntaggedMenuReason = 'exportSvgProposalOpen' | 'AF-EDIT-126' | 'untaggedNone' | null | undefined;

/**
 * Why Edit ▸ Set language of untagged texts… cannot be chosen: a proposal
 * shown, a file open read only, or no text without a language; undefined
 * while the core has not counted them for the diagram shown.
 */
export function untaggedMenuReason(untagged: UntaggedTexts | null, proposalOpen: boolean, readOnly: boolean): UntaggedMenuReason {
  if (proposalOpen) return 'exportSvgProposalOpen';
  if (readOnly) return 'AF-EDIT-126';
  if (untagged === null) return undefined;
  return untagged.texts === 0 ? 'untaggedNone' : null;
}

/**
 * Whether a tag typed is to be checked at once: when it holds a character
 * no tag has, which more typing cannot mend, and when it holds nothing, so
 * that Enter then says a tag is missing (#1244). Otherwise it is checked once
 * the person stops typing, leaves the field or presses Enter, so that
 * "de-" on the way to "de-DE" is not called wrong (#1195).
 */
export function checkTypedAtOnce(typed: string): boolean {
  return typed.trim() === '' || /[^A-Za-z0-9-]/.test(typed.trim());
}

/** Why the dialog's Tag button cannot be pressed, as a message key; null when it can. */
export type UntaggedTagReason = 'untaggedChoose' | 'untaggedTagReason' | 'patternChecking' | 'untaggedNothingIn' | 'AF-EDIT-126' | 'AF-EDIT-129' | null;

/**
 * Why the dialog's Tag button cannot be pressed: no language chosen, no
 * tag typed or one that is none, the count not in yet for the language
 * asked, or nothing to tag in it.
 */
export function untaggedTagReason(choice: string | null, asked: string | null, answer: UntaggedTexts | null): UntaggedTagReason {
  if (choice === null) return 'untaggedChoose';
  if (asked === null) return 'untaggedTagReason';
  if (answer === null) return 'patternChecking';
  if (answer.refusal === 'AF-EDIT-128') return 'untaggedTagReason';
  // A third language (AF-EDIT-129) is never offered; said if it comes.
  if (answer.refusal === 'AF-EDIT-129') return 'AF-EDIT-129';
  if (answer.refusal !== null) return 'AF-EDIT-126';
  return answer.tagged === 0 ? 'untaggedNothingIn' : null;
}
