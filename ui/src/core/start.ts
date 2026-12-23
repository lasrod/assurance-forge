// What starting a core takes, and how it fails, in either shell.

import type { StartCause } from './startCause';

/** The measured faces, as whole font files, in their fallback order. */
export interface FontBytes {
  sansRegular: Uint8Array;
  sansSemiBold: Uint8Array;
  japaneseRegular: Uint8Array;
  japaneseSemiBold: Uint8Array;
  monoRegular: Uint8Array;
  /**
   * The characters the Japanese faces have, for a core started without
   * them (#1124): ranges' first and last code points in turn, as the build
   * found them. Empty: any character the Latin faces lack wants them.
   */
  japaneseCoverage?: Uint32Array;
}

/** Why the core did not start: a code the interface words. */
export class StartError extends Error {
  constructor(
    readonly code: 'font-unreadable' | 'font-missing' | 'core',
    readonly detail = '',
    /** What was seen, in the browser (#1382); none in the desktop application, whose files are its own. */
    readonly cause: StartCause | null = null,
  ) {
    super(`${code}${detail ? `:${detail}` : ''}`);
  }
}
