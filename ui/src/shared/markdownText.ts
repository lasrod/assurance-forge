// Text put in a Markdown file the application makes: the review and the
// findings exported (EX4 of docs/security/threat-model.md).

/**
 * What GitHub, or another renderer, looks for in the words themselves once the
 * backslashes are read, so that no backslash stops it (GFM 6.9, autolinks): a
 * web address, `www.`, a mail address and `@name`, and what GitHub shows as
 * mathematics (`$x$`), as a picture (`:name:`) or as a box to tick (`[ ]` first
 * in a list's item). Each is put in a code span, where nothing is looked for
 * and a copy is exact.
 *
 * A `$` before a digit is an amount, and one between spaces neither opens nor
 * closes a formula. A `:` after a letter or a digit starts no picture (`3:2:1`,
 * `std::vector::x`). None holds a `|`, which a table reads before its code.
 * The counts keep a long text from being read again from each of its characters.
 */
const LOOKED_FOR = new RegExp(
  `(?:${[
    String.raw`(?:[a-z][a-z\d+.-]{0,30}:\/\/|(?<![a-z\d])www\.(?=[^\s|])|(?<![\p{L}\p{N}:/])\/\/(?=[^\s|/]))[!-{}~]*`,
    String.raw`(?:(?:mailto|xmpp):)?[\w.+-]{0,64}@[\w-][\w.-]*(?:\/[!-{}~]*)?`,
    String.raw`[$\x60]{0,99}\$(?!\d)(?<!\s\$(?=\s))[$\x60]{0,99}`,
    String.raw`^\[[\sx]\](?=\s|$)`,
    String.raw`(?<![\p{L}\p{N}:])(?::[\w+-]{1,60}:)+`,
  ].join('|')})+`,
  'giu',
);

/** What ends a sentence or a bracket around an address, not the address. */
const AFTER = /[?!.,:;'"\]}>]+$/;
const AFTER_OR_BRACKET = /[?!.,:;'"\]}>)]+$/;

/** An end that is part of what is looked for. */
const WHOLE = /:[\w+-]+:$|^\[.\]$/;

/** `text` as a code span: its fence longer than any run of backticks in it, and a space inside where one is at an end. */
function code(text: string): string {
  const longest = Math.max(0, ...(text.match(/`+/g) ?? []).map((run) => run.length));
  const fence = '`'.repeat(longest + 1);
  const space = text.startsWith('`') || text.endsWith('`') ? ' ' : '';
  return `${fence}${space}${text}${space}${fence}`;
}

const escaped = (text: string) => text.replace(/[\\`*_[\]#<>|~&$!]/g, '\\$&');

/**
 * Text from the case, a report or a person, so that a reader sees it as it is
 * written and nothing in it is read as Markdown (EX4). Every line break is a
 * space, a lone carriage return too (#1779). A backslash keeps a character
 * from starting markup or a character reference (CommonMark 2.4), and a list
 * or a heading's underline at the start of a line.
 */
export function markdownText(text: string): string {
  const line = text.replace(/\r\n|[\n\v\f\r\u0085\u2028\u2029]/g, ' ').trim();
  let made = '';
  let from = 0;
  for (const found of line.matchAll(LOOKED_FOR)) {
    const whole = found[0];
    const address = WHOLE.test(whole) ? whole : whole.replace(whole.includes('(') ? AFTER : AFTER_OR_BRACKET, '') || whole;
    made += escaped(line.slice(from, found.index)) + code(address);
    from = found.index + address.length;
  }
  return (made + escaped(line.slice(from))).replace(/^[-+=]|(?<=^\d+)[.)](?=\s|$)/, '\\$&');
}
