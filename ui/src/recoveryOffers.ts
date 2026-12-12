// The recovery copies offered when a file opens (plan decision R5): the
// file's own first, then, in the desktop, each copy an earlier session left
// beside the file and the desktop set aside (#1062), newest first, each
// once the one before it is answered (#1088). The browser keeps copies by
// the file's name and meets no other file's copy, so its shell has no
// `next` and offers the file's own alone.

import type { FoundRecovery, KeepResult, Recovery } from './core/Core';
import type { OfferedRecovery } from './RecoveryDialog';

/** What the question shows of a copy found; `earlier` for one set aside by an earlier session. */
export function offeredOf(found: Extract<FoundRecovery, { result: 'found' }>, earlier: boolean): OfferedRecovery {
  return {
    name: found.name,
    writtenAt: found.writtenAt,
    baseMatches: found.baseMatches,
    findings: found.findings,
    proposals: found.proposals,
    marks: found.marks,
    requests: found.requests,
    reviewOfOtherFile: found.reviewOfOtherFile,
    earlier,
  };
}

/** The next copy to offer, and the codes of those passed as unreadable on the way, each said (R7). */
export interface NextOffer {
  offered: OfferedRecovery | null;
  unreadable: string[];
}

/**
 * The next copy set aside beside the file to offer, asked of the shell once
 * the copy before it is answered or there was none: none in the browser, nor
 * while a copy is undecided, nor once one is restored. One that cannot be
 * read is set aside by the shell, and its code is said; the next is asked
 * for after it.
 */
export async function nextOffer(recovery: Pick<Recovery, 'next'>): Promise<NextOffer> {
  const unreadable: string[] = [];
  if (!recovery.next) return { offered: null, unreadable };
  // Each answer is a copy fewer: the shell sets each aside or offers it.
  for (;;) {
    const said = await recovery.next();
    if (said === null) return { offered: null, unreadable };
    if (said.result === 'found') return { offered: offeredOf(said, true), unreadable };
    unreadable.push(said.code);
  }
}

/**
 * What the status says of a keep (R8, #1088): a copy refused, once
 * (`notKeptSaid`), while its request is still the `current` one, or an
 * earlier one set aside, whatever request came since: the shell says that
 * once, and the copy was set aside all the same.
 */
export function keepSaid(
  kept: KeepResult,
  notKeptSaid: boolean,
  current = true,
): { kind: 'recoveryEarlierSetAside' } | { kind: 'recoveryNotKept'; code: string } | null {
  if (kept.result === 'setAside') return { kind: 'recoveryEarlierSetAside' };
  if (kept.result === 'refused' && !notKeptSaid && current) return { kind: 'recoveryNotKept', code: kept.code };
  return null;
}
