// Why a start in the browser failed (#1382): a code with what was seen,
// made where it was seen and carried as it is to the splash, which words
// it, and to the details a person copies. Only what was seen: a request
// with no answer names no firewall and no cache.

/**
 * - `AF-START-001`: the server or the network answered a file's request with an HTTP error, `status`.
 * - `AF-START-002`: a file's request had no answer.
 * - `AF-START-003`: a file's download stopped part way.
 * - `AF-START-004`: a web page came in place of a file.
 * - `AF-START-005`: a script of the application's could not be loaded.
 * - `AF-START-006`: the browser could not compile the core.
 * - `AF-START-007`: the core was loaded and did not start.
 * - `AF-START-008`: a font file could not be read.
 *
 * docs/user-guide/did-not-start.md says each to a person.
 */
export type StartCode = `AF-START-00${1 | 2 | 3 | 4 | 5 | 6 | 7 | 8}`;

export interface StartCause {
  code: StartCode;
  /** The HTTP status, where one was seen. */
  status: number | null;
  /** The file's own name, with no path: "af_wasm_bg-1a2b.wasm". */
  file: string | null;
  /** What the browser calls the error, "TypeError": never its message, which may hold anything. */
  error: string | null;
}

/** The last part of a URL's path, or null: no host, query or fragment. */
export function fileOf(url: string | URL): string | null {
  try {
    return new URL(url, 'https://file.invalid').pathname.split('/').pop()?.slice(0, 120) || null;
  } catch {
    return null;
  }
}

/** An error's name where it is a plain word. */
export function errorOf(error: unknown): string | null {
  const name = error instanceof Error ? error.name : null;
  return name !== null && /^[A-Za-z]{1,40}$/.test(name) ? name : null;
}

export function startCause(code: StartCode, seen: Partial<Omit<StartCause, 'code'>> = {}): StartCause {
  return { code, status: null, file: null, error: null, ...seen };
}

/** Why the answer to a request for `url` is not the file, or null where it may be: an error, or a web page, as a filter on the network puts in a file's place. */
export function answerCause(url: string | URL, answer: Response): StartCause | null {
  const file = fileOf(url);
  if (!answer.ok) return startCause('AF-START-001', { status: answer.status, file });
  if (/^\s*text\/html\b/i.test(answer.headers.get('content-type') ?? '')) return startCause('AF-START-004', { status: answer.status, file });
  return null;
}
