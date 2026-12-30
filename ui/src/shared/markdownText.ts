// Text put in a Markdown file the application makes: the review and the
// findings exported (EX4 of docs/security/threat-model.md).

/** WORD JOINER: takes no room, is not seen, and ends whatever a renderer looks for in the words themselves. */
const JOINER = '\u2060';

/**
 * Text from the case, a report or a person, so that a reader sees it as it is
 * written and nothing in it is read as Markdown (EX4). Every line break is a
 * space, a lone carriage return too (#1779).
 *
 * A backslash keeps a character from starting markup or a character reference
 * (CommonMark 2.4), and a list or a heading's underline at the start of a
 * line. It does not keep an address from being made a link: GitHub, for a
 * file, looks for addresses in the words once the backslashes are read (GFM
 * 6.9, autolinks). It does so for `$`, `:name:` and `@name` too, which it
 * shows as mathematics, a picture and a mention. A joiner inside each stops it
 * there and in the other renderers tried (markdown-it, remark, marked).
 */
export function markdownText(text: string): string {
  return text
    .replace(/\r\n|[\n\v\f\r\u0085\u2028\u2029]/g, ' ')
    .trim()
    .replace(/\/(?=\/)|www(?=\.)|:(?=[a-z\d_+-]+:)(?!\d\d:)/gi, `$&${JOINER}`)
    .replace(/[$@]/g, `${JOINER}$&${JOINER}`)
    .replace(/[\\`*_[\]#<>|~&$!]/g, '\\$&')
    .replace(/^[-+=]|(?<=^\d+)[.)](?=\s|$)/, '\\$&');
}
