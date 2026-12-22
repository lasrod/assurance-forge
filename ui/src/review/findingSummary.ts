// A finding's summary (#1031): the first sentence of its problem, as the
// Review tab's rows, the Problems panel and Export Findings show it. One rule,
// made here and nowhere else: the core sends a finding's problem as written
// (and the Problems source its first line, FI10), and the interface words it.
//
// A sentence is what the browser's sentence segmenter says it is (Unicode's
// sentence boundaries, UAX #29), so a Japanese problem ends at 。, an
// abbreviation followed by a lower-case word ("e.g. the") and a version
// ("v1.2") do not end one, and a line break does. So the first sentence of a
// problem is the first sentence of its first line with text, and the
// Problems panel, which is given that line, says the same as the Review tab.
// The text is the reviewer's or the agent's, kept as written (FI13): only
// cut, never changed.

/** The most characters a summary has, its ellipsis included. */
export const SUMMARY_LIMIT = 160;

/** Where a cut at a word is still near enough the limit; before it, the summary is cut at a character. */
const WORD_CUT_FROM = 120;

const sentences = typeof Intl.Segmenter === 'function' ? new Intl.Segmenter(undefined, { granularity: 'sentence' }) : null;
const graphemes = typeof Intl.Segmenter === 'function' ? new Intl.Segmenter(undefined, { granularity: 'grapheme' }) : null;

/** The first line of `text` with anything but white space on it, trimmed. */
function firstLine(text: string): string {
  return (
    text
      .split(/\r\n|[\r\n\u2028\u2029\u0085]/)
      .find((line) => line.trim() !== '')
      ?.trim() ?? ''
  );
}

/**
 * What ends no sentence though the segmenter, which knows no abbreviations,
 * ends one there when a capital follows, as a node's identifier does: an
 * abbreviation that practically never ends a sentence ("e.g. G3", "cf. Sn4"),
 * a title as one is written, capitalised ("Rev. B", "Dr. Smith"), and a
 * list's number or letter at the start ("1. The claim"). Not a unit or a
 * word that ends real sentences ("100 ms.", "vol.", "etc."), nor a number.
 */
const UNFINISHED = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;

/** The first sentence of `text`, whole; the first line where the browser has no segmenter. */
function firstSentence(text: string): string {
  const line = firstLine(text);
  if (sentences === null) return line;
  let sentence = '';
  for (const { segment } of sentences.segment(line)) {
    sentence += segment;
    if (!UNFINISHED.test(sentence.trimEnd())) break;
  }
  return sentence.trim();
}

/** `text` as user-perceived characters. */
function characters(text: string): string[] {
  return graphemes === null ? [...text] : Array.from(graphemes.segment(text), (each) => each.segment);
}

/**
 * The summary of a finding's problem: its first sentence, cut to
 * {@link SUMMARY_LIMIT} characters with an ellipsis, at a word where one ends
 * near the limit. Empty for a blank problem.
 */
export function findingSummary(problem: string): string {
  const sentence = firstSentence(problem);
  const chars = characters(sentence);
  if (chars.length <= SUMMARY_LIMIT) return sentence;
  const kept = chars.slice(0, SUMMARY_LIMIT - 1);
  let space = -1;
  for (let index = kept.length - 1; index >= WORD_CUT_FROM; index -= 1) {
    if (/^\s$/u.test(kept[index]!)) {
      space = index;
      break;
    }
  }
  return `${(space >= 0 ? kept.slice(0, space) : kept).join('').trimEnd()}…`;
}

/**
 * A finding's problem as the detail shows it: its first sentence, whole, as
 * the lead, and the rest after it as written, so that the two together are
 * the problem but for the white space around it.
 */
export function problemParts(problem: string): { lead: string; rest: string } {
  const lead = firstSentence(problem);
  const start = problem.indexOf(lead);
  const rest = start < 0 ? '' : problem.slice(start + lead.length).trimEnd();
  return { lead, rest };
}

/** A node of the case a finding's text names, by its identifier and its SACM id. */
export interface NamedNode {
  identifier: string;
  id: string;
}

const LATIN = /[\p{Script=Latin}\p{Nd}_]/u;

/**
 * The case's own nodes that `texts` name by identifier, other than the
 * finding's own (`own`, a SACM id), each once, in the order they first come:
 * "Also names" in the detail. Only an identifier of the case, whole: not one
 * inside a longer word or identifier (`G3` is not in `SG3`, `G30` or `G3.1`).
 * An identifier ending in a Latin letter or digit is whole where the text
 * goes on in another script, as Japanese does (`G3を`).
 */
export function alsoNames(texts: ReadonlyArray<string | null>, own: string | null, identifiers: ReadonlyMap<string, string>): NamedNode[] {
  const found: { at: number; node: NamedNode }[] = [];
  const text = texts.filter((each): each is string => each !== null).join('\n');
  // Longest first, so that C1.2 is found before C1 can claim its start.
  const known = [...identifiers.entries()].filter(([identifier, id]) => identifier !== '' && id !== own).sort(([a], [b]) => b.length - a.length);
  const taken: Array<[number, number]> = [];
  for (const [identifier, id] of known) {
    let from = 0;
    for (;;) {
      const at = text.indexOf(identifier, from);
      if (at < 0) break;
      from = at + 1;
      const end = at + identifier.length;
      if (!whole(text, at, end, identifier)) continue;
      if (taken.some(([start, stop]) => at < stop && end > start)) continue;
      taken.push([at, end]);
      // Its first place, as indexOf goes forward.
      if (!found.some((each) => each.node.id === id)) found.push({ at, node: { identifier, id } });
    }
  }
  return found.sort((a, b) => a.at - b.at).map((each) => each.node);
}

/** Whether `identifier`, at `at` to `end` in `text`, stands whole there. */
function whole(text: string, at: number, end: number, identifier: string): boolean {
  const before = text.slice(0, at);
  const after = text.slice(end);
  const first = identifier[0]!;
  const last = identifier[identifier.length - 1]!;
  const previous = [...before].pop();
  // Not part of a longer word, nor of a longer dotted identifier; a dash
  // joins two, as a range does (`G1-G3`).
  // Nor another module's, after its bracket (`[Brakes]G3`).
  if (previous !== undefined && LATIN.test(first) && (LATIN.test(previous) || previous === '.' || previous === ']')) return false;
  const next = [...after][0];
  if (next !== undefined && LATIN.test(last) && LATIN.test(next)) return false;
  // A dot goes on only when a letter or digit follows: `G3.1`; `G3.` ends a sentence.
  if (next === '.' && LATIN.test([...after][1] ?? '')) return false;
  return true;
}
