// The place of a case's text in a sentence of the interface's words (WCAG
// 3.1.2, #1190): its number in private use characters, which no translation
// holds, between two that mark its ends, so that a sentence may quote any
// number of texts. Kept apart from caseText.ts, which renders, so that the
// export's viewer, which words problems with the interface's code (X7),
// imports no React.

/** U+E000 opens a slot, U+E001 to U+E00A are the digits 0 to 9, and U+E00B closes it. */
const OPEN = 0xe000;
const DIGIT = 0xe001;
const CLOSE = 0xe00b;
const [open, first, last, close] = [OPEN, DIGIT, DIGIT + 9, CLOSE].map((code) => String.fromCharCode(code));
const SLOTS = new RegExp(`${open}([${first}-${last}]+)${close}`);

/** The marker that holds the place of the `index`th quoted text in a sentence. */
export function slot(index: number): string {
  return open + String(index).replace(/\d/g, (digit) => String.fromCharCode(DIGIT + Number(digit))) + close;
}

/** `sentence` cut at its slots: its words, and the index of the text each slot holds the place of, in turn. */
export function slotted(sentence: string): (string | number)[] {
  return sentence
    .split(SLOTS)
    .map((part, at) => (at % 2 === 0 ? part : Number([...part].map((digit) => digit.charCodeAt(0) - DIGIT).join(''))));
}

/** `sentence` with each slot replaced by the text it holds the place of: the sentence as plain words. */
export function unslotted(sentence: string, texts: readonly { text: string }[]): string {
  return slotted(sentence)
    .map((part) => (typeof part === 'string' ? part : (texts[part]?.text ?? slot(part))))
    .join('');
}
