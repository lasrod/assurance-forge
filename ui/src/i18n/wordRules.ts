// The rules every English text of the interface keeps, for the tests that
// hold them: those of the interface's messages (length.test.ts,
// plurals.test.ts), and those of the words a view brings (views.test.ts).

type Texts = Readonly<Record<string, string>>;

/** The most words an English message may have. */
export const MOST_WORDS = 25;

/**
 * Its words: what white space separates. A placeholder ("{a}") is one, as
 * is a sign standing alone ("▸"), though a name put in its place may be more.
 */
export function words(text: string): number {
  return text.split(/\s+/).filter(Boolean).length;
}

/** The messages over `MOST_WORDS`, by name, with their counts: none, when all are within it. */
export function overLong(messages: Readonly<Record<string, string>>, allowed: ReadonlySet<string> = new Set()): Record<string, number> {
  return Object.fromEntries(
    Object.entries(messages)
      .filter(([name, text]) => !allowed.has(name) && words(text) > MOST_WORDS)
      .map(([name, text]) => [name, words(text)]),
  );
}

/**
 * Words that follow a placeholder and end in "s" but are no plural noun
 * counted by it: "{a} is", "{a} cites", "{b} as".
 */
const NOT_NOUNS = new Set(['as', 'is', 'was', 'has', 'does', 'holds', 'sends', 'supports', 'names', 'uses', 'cites', 'gives', 'shares', 'applies', 'keeps', 'makes', 'restates', 'states']);

/** Its placeholders' names, sorted. */
const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();
const has = (texts: Texts, key: string) => Object.prototype.hasOwnProperty.call(texts, key);

/** The singulars with no plural, or whose plural has other placeholders, but for the count, which a singular may say in words. */
export function singularsAmiss(texts: Texts): string[] {
  const but = (text: string) => placeholders(text).filter((name) => name !== 'count').join();
  return Object.keys(texts).filter((key) => {
    const plural = key.slice(0, -'One'.length);
    return key.endsWith('One') && (!has(texts, plural) || but(texts[key]) !== but(texts[plural]));
  });
}

/** The texts whose `{count}` a word follows and that have no singular, but those `listed`; every one, where singulars are not chosen (`chosen`). */
export function countsWithNoSingular(texts: Texts, listed: Texts, chosen = true): string[] {
  return Object.keys(texts).filter((key) => !key.endsWith('One') && !has(listed, key) && /\{count\} [a-z]/.test(texts[key]) && !(chosen && has(texts, `${key}One`)));
}

/** Where a placeholder other than `{count}` is followed by a plural noun. */
export function countsNotNamed(texts: Texts): string[] {
  return Object.entries(texts).flatMap(([key, text]) =>
    [...text.matchAll(/\{(\w+)\} ([a-z]+)\b/g)].filter(([, name, word]) => name !== 'count' && word.endsWith('s') && !NOT_NOUNS.has(word)).map(([, name, word]) => `${key}: {${name}} ${word}`),
  );
}
