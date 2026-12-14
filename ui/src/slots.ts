// The place of a case's text in a sentence of the interface's words (WCAG
// 3.1.2, #1190): a private use character, which no translation holds. Kept
// apart from caseText.ts, which renders, so that the export's viewer, which
// words problems with the interface's code (X7), imports no React.

/** The marker that holds the place of the `index`th quoted text in a sentence. */
export function slot(index: number): string {
  return String.fromCharCode(0xe000 + index);
}

/** Any slot: U+E000 to U+E0FF. */
export const SLOTS = /([\uE000-\uE0FF])/;

/** `sentence` with each slot replaced by the text it holds the place of: the sentence as plain words. */
export function unslotted(sentence: string, texts: readonly { text: string }[]): string {
  return sentence
    .split(SLOTS)
    .map((part) => {
      const at = part.length === 1 ? part.charCodeAt(0) - 0xe000 : -1;
      return at >= 0 && at < 256 ? (texts[at]?.text ?? part) : part;
    })
    .join('');
}
