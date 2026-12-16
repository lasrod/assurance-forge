// Imports nothing, so the export viewer, which words problems, stays small.

/**
 * Codes in a field of their own: guideline ids, AF- codes, a standard's
 * clauses, what a problem names. They are written the same in every
 * language, so the comma stays; a list in a sentence is joined with
 * `t('listSeparator')` (#1239).
 */
export function codeList(codes: readonly string[]): string {
  return codes.join(CODE_SEPARATOR);
}

/** What comes between two codes of a list, where each is drawn on its own: a comma, in every language. */
export const CODE_SEPARATOR = ', ';
