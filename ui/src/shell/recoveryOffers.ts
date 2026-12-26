// The recovery copies offered when a file opens (plan decision R5): the
// file's own first, then, in the desktop, each copy an earlier session left
// beside the file and the desktop set aside (#1062), newest first, each
// once the one before it is answered (#1088). The browser keeps copies by
// the file's name and meets no other file's copy, so its shell has no
// `next` and offers the file's own alone.

import type { FoundRecovery, KeepResult, Recovery } from '../core/Core';
import type { MessageKey } from '../i18n/messages';
import type { OfferedRecovery } from './RecoveryDialog';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A copy there but not read just now: left where it is, offered again when the file is next opened (#1106). */
export const RECOVER_NOT_READ = 'AF-RECOVER-007';

/** The browser did not answer whether it holds a copy of the file (#1747): the place is held, and one there is offered at the next open. */
export const RECOVER_NOT_KNOWN = 'AF-RECOVER-010';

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
    decisions: found.decisions,
    suggestions: found.suggestions,
    reviewOfOtherFile: found.reviewOfOtherFile,
    earlier,
  };
}

/**
 * An `AF-RECOVER-*` code in words, as a reason a copy was set aside or not
 * kept; another code as it is. Not AF-RECOVER-007, a copy not read just
 * now, which {@link unreadableSaid} says in words of its own.
 */
export function recoveryReason(code: string, t: T): string {
  return /^AF-RECOVER-00[1-689]$/.test(code) ? t(code as MessageKey) : code;
}

/**
 * What the status says of the copies found that cannot be read, by their
 * codes (R7, #1106, #1116): first those set aside, how many, with the first
 * one's reason; then those not read just now (AF-RECOVER-007), how many,
 * kept to be offered again, wherever they came among the codes. Null for
 * none.
 */
export function unreadableSaid(codes: readonly string[], t: T): string | null {
  // The browser's word alone: nothing else is looked for once it is said.
  if (codes.includes(RECOVER_NOT_KNOWN)) return t('recoveryNotKnown');
  const setAside = codes.filter((code) => code !== RECOVER_NOT_READ);
  const notRead = codes.length - setAside.length;
  const first = setAside[0];
  const aside =
    first === undefined
      ? null
      : setAside.length === 1
        ? t('recoverySetAside', { reason: recoveryReason(first, t) })
        : t('recoverySetAsideMany', { count: setAside.length, reason: recoveryReason(first, t) });
  const kept = notRead === 0 ? null : notRead === 1 ? t('recoveryNotRead') : t('recoveryNotReadMany', { count: notRead });
  if (aside !== null && kept !== null) return t('recoveryUnreadableBoth', { setAside: aside, notRead: kept });
  return aside ?? kept;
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
 * read is said by its code and the next is asked for after it: one not read
 * now (AF-RECOVER-007) is left in place, to be offered again at the next
 * open; one that can never be read (AF-RECOVER-008) is set aside.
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
