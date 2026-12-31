// Text put in a Markdown file the application makes: the review and the
// findings exported (EX4 of docs/security/threat-model.md).

/**
 * A letter of a script written with no space between words. What follows an
 * address in it may be the address's or the sentence's, and nothing says which.
 */
const UNSPACED = String.raw`[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}\p{Script=Thai}\p{Script=Lao}\p{Script=Khmer}\p{Script=Myanmar}ー]`;
/** Another character that is not ASCII and no space, punctuation or control: `ü`, a Russian letter, an emoji. */
const OTHER = String.raw`(?!${UNSPACED})[^\x00-\x7f\s\p{P}\p{C}]`;

/**
 * Where an address in Japanese ends (EX4), as in 「https://example.org/を参照」:
 *
 * - A host's name, and a mail address's after its `@`, has such letters in a part
 *   that starts with one, digits, Latin letters and hyphens among them
 *   (`東京2駅.jp`), and in another part just before its dot (`a試験.jp`):
 *   `https://example.orgを参照` ends at `.org`.
 * - A path has them (`/安全性/試験`), but for hiragana right after an ASCII letter
 *   or digit (`index.htmlに`) and `を` after any ASCII character, which are the
 *   sentence's. A path that ends in another way with no space, as in `/a参照`,
 *   takes the words after it too: better than one cut short.
 * - Any other punctuation than ASCII's ends both: `」`, `。`, `）`. But a path
 *   goes on over `・` and the dashes U+2010 to U+2015, which titles have.
 *
 * Wherever it ends, no character is lost or changed: the rest follows it.
 */
/** A part of a host's name that starts with such a letter. */
const LABEL = String.raw`${UNSPACED}(?:${UNSPACED}|${OTHER}|[a-z\d-])*`;
const HOST = String.raw`(?:[!-"$-.0->@-{}~]|${OTHER}|${UNSPACED}+(?=\.[^\s.])|(?<=[/.@])${LABEL})*`;
const PATH = String.raw`(?:[!-{}~]|${OTHER}|(?<![a-z\d])(?!(?<=[!-~])を)\p{Script=Hiragana}|(?!\p{Script=Hiragana})${UNSPACED}|[・\u2010-\u2015])*`;
const MAIL_LETTER = String.raw`(?:[\w+-]|${OTHER})`;

/** The number of an issue, or a commit's id, and those joined to it: the start of one is none, but where a code span ends it. */
const NUMBER = String.raw`(?:#\d+|(?=gh-)(?:\b|(?<=\/[\w.-]{1,99}))gh-\d+|(?<![\w-]|(?<!\.)\.)[\da-f]{7,40})(?:(?:gh-|#)\d+)*`;

/**
 * What GitHub, or another renderer, looks for in the words themselves once the
 * backslashes are read, so that no backslash stops it (GFM 6.9, autolinks): a
 * web address, `www.`, a mail address and `@name`, and what GitHub shows as
 * mathematics (`$x$`), as a picture (`:name:`) or as a box to tick (`[ ]` first
 * in a list's item). Each is put in a code span, where nothing is looked for
 * and a copy is exact.
 *
 * In an issue or a comment GitHub looks for more (#1988, tried with its own
 * service on 31 December 2026): the number of an issue (`#12`, `GH-12`,
 * `/issues/12`), a commit's id, whole or from its first 7 digits on, and the
 * number of a vulnerability (`GHSA-…`, `CVE-…`). Each is taken to the end of its
 * word or not at all, as what is beside a code span is read afresh, and so with
 * a picture's name right after it. A commit's id may be digits alone, or letters
 * alone: a number as long (`20261231`) and a word such as `defaced` are in a code
 * span too, as nothing tells them apart. The decimals of a number (`0.0000001`)
 * are not, but as many digits before its point are. Not looked for: signs a repository has of its own (`JIRA-12`), and
 * `GH-12` joined to an account's name (`ownerGH-12`), which is as `high-12`.
 *
 * A `$` before a digit is an amount, and one between spaces neither opens nor
 * closes a formula. A `:` after a letter, a digit or another `:` starts no
 * picture (`3:2:1`, `std::vector::x`, `::smile:`). None holds a `|`, which a table reads before its code.
 * The counts keep a long text from being read again from each of its characters.
 */
const LOOKED_FOR = new RegExp(
  `(?:(?:(?:${NUMBER})?(?:${[
    String.raw`(?:[a-z][a-z\d+.-]{0,30}:\/\/|(?<![a-z\d])www\.(?=[^\s|])|(?<![\p{L}\p{N}:/])\/\/(?=[^\s|/]))${HOST}(?:[/?#]${PATH})?`,
    String.raw`(?:(?:mailto|xmpp):)?(?:(?:[\w.+-]|${OTHER}){1,64}|(?:${UNSPACED}|\.){1,64})?@(?=${MAIL_LETTER}|${LABEL}\.[^\s.])(?:${MAIL_LETTER}|\.|${UNSPACED}+(?=\.[^\s.])|(?<=[@.])${LABEL})*(?:\/${PATH})?`,
    String.raw`[$\x60]{0,99}\$(?!\d)(?<!\s\$(?=\s))[$\x60]{0,99}`,
    String.raw`^\[[\sx]\](?=\s|$)`,
    String.raw`(?<![\p{L}\p{N}:])(?::[\w+-]{1,60}:)+`,
    String.raw`ghsa(?:-[\da-z]{4}){3}\w*|cve-\d{4}-\d{4,}\w*|\/(?:issues|pull|discussions)\/\d+\w*`,
  ].join('|')})|${NUMBER}(?!\\w))(?::[\\w+-]{1,60}:)*)+`,
  'giu',
);

/** What ends a sentence or a bracket around an address, not the address. */
const AFTER = '?!.,:;\'"]}>';

/** A host that is an address of IPv6, whose closing bracket is its own. */
const IPV6 = /^[^/]*\/\/\[[\da-f:.]+\]/i;

/** `address` without what is after it at its end, read back from there once; all of it when there is nothing else. */
function trimmed(address: string): string {
  const after = address.includes('(') ? AFTER : `${AFTER})`;
  const least = IPV6.exec(address)?.[0].length ?? 0;
  let end = address.length;
  while (end > least && after.includes(address[end - 1])) end--;
  return end > 0 ? address.slice(0, end) : address;
}

/** An end that is part of what is looked for. */
const WHOLE = /:[\w+-]+:$|^\[.\]$/;

/** `text` as a code span: its fence longer than any run of backticks in it, and a space inside where one is at an end. */
function code(text: string): string {
  let longest = 0;
  for (const [run] of text.matchAll(/`+/g)) longest = Math.max(longest, run.length);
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
    const address = WHOLE.test(whole) ? whole : trimmed(whole);
    made += escaped(line.slice(from, found.index)) + code(address);
    from = found.index + address.length;
  }
  return (made + escaped(line.slice(from))).replace(/^[-+=]/, '\\$&').replace(/^(\d+)([.)])(?=\s|$)/, '$1\\$2');
}
