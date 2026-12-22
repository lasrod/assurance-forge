// The largest file of each kind the page reads, as the shells read one
// (SD14): a file the user chooses or drops is refused by its size before a
// byte of it is read, so a file of several gigabytes is never read whole
// into the tab (#910, ASVS V5.2.1). The caps are the core's, held equal to
// them by af-desktop's `the_pages_caps_are_the_cores`.

import type { ChangesOpened, OpenResult, ReviewOpened } from '../core/Core';

/** A case: libSACM's 32 MiB (`af_api::case_bytes_max`). */
export const CASE_BYTES_MAX = 32 * 1024 * 1024;
/** A review report: 64 MiB (`af_review::report::BYTES_MAX`). */
export const REPORT_BYTES_MAX = 64 * 1024 * 1024;
/** A pattern: 4 MiB (af-desktop's `library::MAX_BYTES`). */
export const PATTERN_BYTES_MAX = 4 * 1024 * 1024;
/** A change file: 4 MiB (`af_api::changes::changes_bytes_max`). */
export const CHANGES_BYTES_MAX = 4 * 1024 * 1024;

/** What is read of a file: its bytes, or its size when it is over the cap and was not read. */
export type CappedRead = { kind: 'bytes'; bytes: Uint8Array } | { kind: 'tooLarge'; size: number };

/**
 * The bytes of `file`, read only when its size is at most `max`; past it,
 * its size, unread. Rejects as `file.arrayBuffer()` does when the file
 * cannot be read.
 */
export async function readCapped(file: Pick<Blob, 'size' | 'arrayBuffer'>, max: number): Promise<CappedRead> {
  if (file.size > max) return { kind: 'tooLarge', size: file.size };
  const bytes = new Uint8Array(await file.arrayBuffer());
  // A file that grew while it was read is refused as the shells refuse it.
  if (bytes.length > max) return { kind: 'tooLarge', size: bytes.length };
  return { kind: 'bytes', bytes };
}

/**
 * A case of `size` bytes, over [`CASE_BYTES_MAX`]: refused as the core
 * refuses it (`af_api::Core::open_too_large`, SACM-SEC-003), with its size
 * and the cap.
 */
export function caseTooLarge(size: number): OpenResult {
  return {
    result: 'refused',
    code: 'SACM-SEC-003',
    template: 'SACM-SEC-003/input-bytes',
    arguments: [
      { name: 'size', value: { type: 'count', value: size } },
      { name: 'max', value: { type: 'count', value: CASE_BYTES_MAX } },
    ],
    line: null,
    column: null,
  };
}

/**
 * A review report of `size` bytes, over [`REPORT_BYTES_MAX`]: refused as
 * the core refuses it (`af_review::report::too_large`, AF-REPORT-012), with
 * its size and the cap.
 */
export function reportTooLarge(size: number): ReviewOpened {
  return { result: 'refused', code: 'AF-REPORT-012', arguments: [String(size), String(REPORT_BYTES_MAX)] };
}

/** A change file over [`CHANGES_BYTES_MAX`]: refused as the core refuses it (AF-CHANGE-001). */
export const changesTooLarge = (): ChangesOpened => ({ result: 'refused', code: 'AF-CHANGE-001', arguments: [] });
