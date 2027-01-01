/**
 * When each of the reviews kept was saved, `savedAt` in milliseconds since
 * 1970, in the language `language`: to the second, as every time is; those of
 * one second to the millisecond, and those of one millisecond numbered, so
 * that no two are called the same in the question that discards one (#1821).
 */
export function keptTimes(savedAt: readonly number[], language: string): string[] {
  const inFull: Intl.DateTimeFormatOptions = {
    year: 'numeric',
    month: 'numeric',
    day: 'numeric',
    hour: 'numeric',
    minute: '2-digit',
    second: '2-digit',
    fractionalSecondDigits: 3,
  };
  const plain = savedAt.map((at) => new Date(at).toLocaleString(language));
  const twice = (all: readonly string[], each: string) => all.indexOf(each) !== all.lastIndexOf(each);
  const exact = plain.map((each, n) => (twice(plain, each) ? new Date(savedAt[n]!).toLocaleString(language, inFull) : each));
  return exact.map((each, n) => (twice(exact, each) ? `${each} (${exact.slice(0, n + 1).filter((other) => other === each).length})` : each));
}
